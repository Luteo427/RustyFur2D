# Записи 994001–995000

[По модулям](README.md) · [Предыдущий том](symbols-0994.md) · [Следующий том](symbols-0996.md)

<a id="sym-994001"></a>

## scheduler::TaskBase::DoExecute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 29 · prototype

```
void scheduler::TaskBase::DoExecute(void)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994002"></a>

## scheduler::TaskBase::OnChildAttach

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 31 · prototype

```
void scheduler::TaskBase::OnChildAttach(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993995)

<a id="sym-994003"></a>

## scheduler::TaskBase::OnChildDetach

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 32 · prototype

```
void scheduler::TaskBase::OnChildDetach(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993996)

<a id="sym-994004"></a>

## scheduler::TaskBase::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 38 · prototype

```
scheduler::TaskBase::LC_DISABLE_COPY(TaskBase)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994005"></a>

## scheduler::TaskBase::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 39 · prototype

```
scheduler::TaskBase::LC_DISABLE_ASSIGNMENT(TaskBase)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994006"></a>

## scheduler::TaskBase::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 40 · prototype

```
scheduler::TaskBase::LC_DISABLE_MOVE(TaskBase)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-994007"></a>

## scheduler::TaskBase::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 41 · prototype

```
scheduler::TaskBase::LC_DISABLE_MOVE_ASSIGNMENT(TaskBase)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-994008"></a>

## scheduler::Task::Task

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 50 · function

```
scheduler::Task::Task(TaskBase * parent,const F & function)
```

AST · строки 50–55

```
51 Инициализирует — : TaskBase(parent) , m_function(function) , m_result()
54 Пустое тело функции.
```

<a id="sym-994009"></a>

## scheduler::Task::Task

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 58 · function

```
scheduler::Task::Task(const F & function)
```

AST · строки 58–63

```
59 Инициализирует — : TaskBase(nullptr) , m_function(function) , m_result()
62 Пустое тело функции.
```

<a id="sym-994010"></a>

## scheduler::Task::~Task

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 65 · function

```
scheduler::Task::~Task(void)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-994011"></a>

## scheduler::Task::GetResult

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 67 · function

```
R scheduler::Task::GetResult(void) const
```

AST · строки 67–70

```
69 Возвращает m_result
```

<a id="sym-994012"></a>

## scheduler::Task::DoExecute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 73 · function

```
void scheduler::Task::DoExecute(void)
```

AST · строки 73–76

```
75 Записывает в m_result значение m_function()
```

<a id="sym-994013"></a>

## scheduler::Task::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 81 · prototype

```
scheduler::Task::LC_DISABLE_COPY(Task)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994014"></a>

## scheduler::Task::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 82 · prototype

```
scheduler::Task::LC_DISABLE_ASSIGNMENT(Task)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994015"></a>

## scheduler::Task::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 83 · prototype

```
scheduler::Task::LC_DISABLE_MOVE(Task)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-994016"></a>

## scheduler::Task::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 84 · prototype

```
scheduler::Task::LC_DISABLE_MOVE_ASSIGNMENT(Task)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-994017"></a>

## scheduler::WorkerThread::WorkerThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerWorkerThread.cpp, строка 14 · function

```
scheduler::WorkerThread::WorkerThread(TaskQueue * queue)
```

Границы Ctags · строки 14–20

```
18 Записывает в m_thread значение Thread::CreateFromMemberFunction("Live coding worker", 128u * 1024u, this, &scheduler::WorkerThread::ThreadFunction, queue)
```

<a id="sym-994018"></a>

## scheduler::WorkerThread::~WorkerThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerWorkerThread.cpp, строка 23 · function

```
scheduler::WorkerThread::~WorkerThread(void)
```

Передаёт управление Thread::Join с аргументами m_thread. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 23–26

```
25 Вызывает Thread::Join(m_thread)
```

<a id="sym-994019"></a>

## scheduler::WorkerThread::ThreadFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerWorkerThread.cpp, строка 29 · function

```
Thread::ReturnValue scheduler::WorkerThread::ThreadFunction(TaskQueue * queue)
```

Границы Ctags · строки 29–44

```
31 Цикл — for (;;)
34   Объявляет — TaskBase* task = queue->PopTask();
35   Если (task == nullptr)
37     Выходит из ближайшего цикла или switch — break;
40   Вызывает task->Execute()
43 Возвращает Thread::ReturnValue(0u)
```

<a id="sym-994020"></a>

## scheduler::WorkerThread::WorkerThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerWorkerThread.h, строка 21 · prototype

```
scheduler::WorkerThread::WorkerThread(TaskQueue * queue)
```

[Разбор связанной реализации](symbols-0995.md#sym-994017)

<a id="sym-994021"></a>

## scheduler::WorkerThread::~WorkerThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerWorkerThread.h, строка 22 · prototype

```
scheduler::WorkerThread::~WorkerThread(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994018)

<a id="sym-994022"></a>

## scheduler::WorkerThread::ThreadFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerWorkerThread.h, строка 25 · prototype

```
Thread::ReturnValue scheduler::WorkerThread::ThreadFunction(TaskQueue * queue)
```

[Разбор связанной реализации](symbols-0995.md#sym-994019)

<a id="sym-994023"></a>

## __anona8d413270111::AddVirtualDrive

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 65 · function

```
void __anona8d413270111::AddVirtualDrive(void)
```

AST · строки 65–73

```
67 Объявляет — const std::wstring virtualDriveLetter = appSettings::g_virtualDriveLetter->GetValue();
68 Объявляет — const std::wstring virtualDrivePath = appSettings::g_virtualDrivePath->GetValue();
69 Если ((virtualDriveLetter.size() != 0) && (virtualDrivePath.size() != 0))
71   Вызывает virtualDrive::Add(virtualDriveLetter.c_str(), virtualDrivePath.c_str())
```

<a id="sym-994024"></a>

## __anona8d413270111::RemoveVirtualDrive

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 75 · function

```
void __anona8d413270111::RemoveVirtualDrive(void)
```

AST · строки 75–83

```
77 Объявляет — const std::wstring virtualDriveLetter = appSettings::g_virtualDriveLetter->GetValue();
78 Объявляет — const std::wstring virtualDrivePath = appSettings::g_virtualDrivePath->GetValue();
79 Если ((virtualDriveLetter.size() != 0) && (virtualDrivePath.size() != 0))
81   Вызывает virtualDrive::Remove(virtualDriveLetter.c_str(), virtualDrivePath.c_str())
```

<a id="sym-994025"></a>

## __anona8d413270111::GetImageHeader

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 85 · function

```
executable::Header __anona8d413270111::GetImageHeader(const wchar_t * path)
```

AST · строки 85–97

```
87 Объявляет — executable::Image* image = executable::OpenImage(path, Filesystem::OpenMode::READ);
88 Если (!image)
90   Возвращает executable::Header {}
93 Объявляет — const executable::Header& imageHeader = executable::GetHeader(image);
94 Вызывает executable::CloseImage(image)
96 Возвращает imageHeader
```

<a id="sym-994026"></a>

## ServerCommandThread::ServerCommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 101 · function

```
ServerCommandThread::ServerCommandThread(MainFrame * mainFrame,const wchar_t * const processGroupName,RunMode::Enum runMode)
```

AST · строки 101–151

```
102 Инициализирует — : m_processGroupName(processGroupName) , m_runMode(runMode) , m_mainFrame(mainFrame) , m_serverThread() , m_compileThread() , m_liveModules() , m_liveProcesses() , m_imageHeaderToLiveModule() , m_actionCS() , m_exceptionCS() , m_inExceptionHandlerEvent(nullptr, Event::Type::MANUAL_RESET) , m_handleCommandsEvent(nullptr, Event::Type::MANUAL_RESET) , m_directoryCache(new DirectoryCache(2048u)) , m_connectionCS() , m_commandThreads() , m_manualRecompileTriggered(false) , m_liveModuleToModifiedOrNewObjFiles() // BEGIN EPIC MOD , m_liveModuleToAdditionalLibraries() // END EPIC MOD , m_restartCS() , m_restartJob(nullptr) , m_restartedProcessCount(0u) // BEGIN EPIC MOD #if WITH_VISUALSTUDIO_DTE // END EPIC MOD , m_restartedProcessIdToDebugger()
134 Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
136   Вызывает visualStudio::Startup()
142 Записывает в m_serverThread значение Thread::CreateFromMemberFunction("Live coding server", 64u * 1024u, this, &ServerCommandThread::ServerThread)
143 Записывает в m_compileThread значение Thread::CreateFromMemberFunction("Live coding compilation", 64u * 1024u, this, &ServerCommandThread::CompileThread)
146 Вызывает m_liveModules.reserve(256u)
147 Вызывает m_liveProcesses.reserve(8u)
148 Вызывает m_imageHeaderToLiveModule.reserve(256u)
150 Вызывает m_commandThreads.reserve(8u)
```

<a id="sym-994027"></a>

## ServerCommandThread::~ServerCommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 154 · function

```
ServerCommandThread::~ServerCommandThread(void)
```

AST · строки 154–169

```
160 Операция — delete m_directoryCache
163 Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
165   Вызывает visualStudio::Shutdown()
```

<a id="sym-994028"></a>

## ServerCommandThread::RestartTargets

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 172 · function

```
void ServerCommandThread::RestartTargets(void)
```

AST · строки 172–280

```
175 Вызывает m_restartCS.Enter()
180 Вызывает LC_LOG_USER("---------- Restarting target applications ----------")
183 Если (!m_restartJob)
185   Записывает в m_restartJob значение ::CreateJobObjectW(NULL, primitiveNames::JobGroup(m_processGroupName).c_str())
186   Вызывает ::AssignProcessToJobObject(m_restartJob, ::GetCurrentProcess())
190 Объявляет — CriticalSection::ScopedLock lock(&m_actionCS);
193 Цикл — for (auto processIt = m_liveProcesses.begin(); processIt != m_liveProcesses.end(); /* nothing */)
195   Объявляет — LiveProcess* liveProcess = *processIt;
196   Если (liveProcess->WasSuccessfulRestart())
198     Объявляет — Process::Handle processHandle = liveProcess->GetProcessHandle();
199     Вызывает Process::Close(processHandle)
202     Объявляет — const size_t moduleCount = m_liveModules.size();
203     Цикл — for (size_t j = 0u; j < moduleCount; ++j)
205       Объявляет — LiveModule* liveModule = m_liveModules[j];
206       Вызывает liveModule->UnregisterProcess(liveProcess)
210     Если (liveProcess->IsReinstancingFlowEnabled())
212       Операция — --m_reinstancingProcessCount
215     Если (liveProcess->IsDisableCompileFinishNotification())
217       Операция — --m_disableCompileFinishNotificationProcessCount
221     Операция — delete liveProcess
223     Записывает в processIt значение m_liveProcesses.erase(processIt)
225   Иначе
227     Операция — ++processIt
232 Объявляет — const size_t count = m_liveProcesses.size();
233 Цикл — for (size_t i = 0u; i < count; ++i)
235   Объявляет — LiveProcess* liveProcess = m_liveProcesses[i];
236   Объявляет — const bool success = liveProcess->PrepareForRestart();
237   Если (success)
239     Операция — ++m_restartedProcessCount
242     Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
245       Объявляет — const Process::Id processId = liveProcess->GetProcessId();
246       Объявляет — EnvDTE::DebuggerPtr debugger = visualStudio::FindDebuggerAttachedToProcess(processId);
247       Если (debugger)
249         Вызывает m_restartedProcessIdToDebugger.emplace(+processId, debugger)
258 Цикл — for (size_t i = 0u; i < count; ++i)
260   Объявляет — LiveProcess* liveProcess = m_liveProcesses[i];
261   Вызывает liveProcess->WaitForExitBeforeRestart()
265 Цикл — for (size_t i = 0u; i < count; ++i)
267   Объявляет — LiveProcess* liveProcess = m_liveProcesses[i];
269   Вызывает liveProcess->Restart(m_restartJob)
274 Если (m_restartJob != nullptr)
276   Вызывает CloseHandle(m_restartJob)
277   Записывает в m_restartJob значение nullptr
```

<a id="sym-994029"></a>

## ServerCommandThread::CompileChanges

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 283 · function

```
void ServerCommandThread::CompileChanges(void)
```

AST · строки 283–288

```
286 Объявляет — CriticalSection::ScopedLock lock(&m_actionCS);
287 Записывает в m_manualRecompileTriggered значение true
```

<a id="sym-994030"></a>

## ServerCommandThread::GetProcessImagePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 291 · function

```
std::wstring ServerCommandThread::GetProcessImagePath(void) const
```

AST · строки 291–302

```
296 Если (m_liveProcesses.size() == 0u)
298   Возвращает L"Unknown"
301 Возвращает Process::GetImagePath(m_liveProcesses[0]->GetProcessHandle()).GetString()
```

<a id="sym-994031"></a>

## ServerCommandThread::LoadModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 305 · function

```
scheduler::Task<LiveModule * > * ServerCommandThread::LoadModule(Process::Id processId,void * moduleBase,const wchar_t * givenModulePath,scheduler::TaskBase * taskRoot)
```

AST · строки 305–401

```
310 Объявляет — const std::wstring& modulePath = Filesystem::NormalizePath(givenModulePath).GetString();
311 Объявляет — const executable::Header imageHeader = GetImageHeader(modulePath.c_str());
312 Если (!executable::IsValidHeader(imageHeader))
314   Возвращает nullptr
317 Объявляет — LiveProcess* liveProcess = FindProcessById(processId);
318 Вызывает LC_ASSERT(liveProcess, "Invalid process ID.")
320 Если (liveProcess->TriedToLoadImage(imageHeader))
323   Возвращает nullptr
328 Объявляет — const size_t count = m_liveProcesses.size();
329 Цикл — for (size_t i = 0u; i < count; ++i)
331   Объявляет — LiveProcess* otherLiveProcess = m_liveProcesses[i];
332   Если (otherLiveProcess->TriedToLoadImage(imageHeader))
335     Вызывает LC_LOG_USER("Registering module %S (PID: %d)", modulePath.c_str(), +processId)
337     Объявляет — LiveModule* liveModule = m_imageHeaderToLiveModule[imageHeader];
338     Если (liveModule)
340       Вызывает liveModule->RegisterProcess(liveProcess, moduleBase, modulePath)
341       Вызывает liveModule->DisableControlFlowGuard(liveProcess, moduleBase)
343       Объявляет — const bool installedPatchesSuccessfully = liveModule->InstallCompiledPatches(liveProcess, moduleBase);
344       Если (!installedPatchesSuccessfully)
346         Вызывает LC_ERROR_USER("Compiled patches could not be installed (PID: %d)", +processId)
347         Вызывает liveModule->UnregisterProcess(liveProcess)
350       Вызывает liveProcess->AddLoadedImage(imageHeader)
353     Возвращает nullptr
358 Объявляет — symbols::Provider* moduleProvider = symbols::OpenEXE(modulePath.c_str(), symbols::OpenOptions::ACCUMULATE_SIZE);
359 Если (!moduleProvider)
361   Возвращает nullptr
364 Вызывает liveProcess->AddLoadedImage(imageHeader)
368 Объявляет — const Filesystem::PathAttributes attributes = Filesystem::GetAttributes(modulePath.c_str());
369 Объявляет — const uint64_t size = Filesystem::GetSize(attributes);
371 Вызывает g_loadedModuleSize.Accumulate(size)
372 Вызывает g_loadedModuleSize.Print()
373 Вызывает g_loadedModuleSize.ResetCurrent()
375 Вызывает LC_LOG_USER("Loading module %S (%.3f MB)", modulePath.c_str(), size / 1048576.0f)
379 Объявляет — LiveModule* liveModule = new LiveModule(modulePath.c_str(), imageHeader, m_runMode);
380 Вызывает m_imageHeaderToLiveModule.emplace(imageHeader, liveModule)
382 Объявляет — auto task = scheduler::CreateTask(taskRoot, [liveModule, liveProcess, modulePath, moduleBase, moduleProvider]() { telemetry::Scope scope("Loading module"); symbols::DiaCompilandDB* moduleDiaCompilandDb = symbols::GatherDiaCompilands(moduleProvider); liveModule->Load(moduleProvider, moduleDiaCompilandDb); liveModule->RegisterProcess(liveProcess, moduleBase, modulePath); liveModule->DisableControlFlowGuard(liveProcess, moduleBase); symbols::DestroyDiaCompilandDB(moduleDiaCompilandDb); symbols::Close(moduleProvider); return liveModule; });
398 Вызывает scheduler::RunTask(task)
400 Возвращает task
```

<a id="sym-994032"></a>

## ServerCommandThread::LoadModule::__anona8d413270202

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 383 · function

```
ServerCommandThread::LoadModule::__anona8d413270202()
```

Лямбда AST · строки 383–396

```
382 Захват лямбды — [liveModule, liveProcess, modulePath, moduleBase, moduleProvider]
384 Объявляет — telemetry::Scope scope("Loading module");
386 Объявляет — symbols::DiaCompilandDB* moduleDiaCompilandDb = symbols::GatherDiaCompilands(moduleProvider);
388 Вызывает liveModule->Load(moduleProvider, moduleDiaCompilandDb)
389 Вызывает liveModule->RegisterProcess(liveProcess, moduleBase, modulePath)
390 Вызывает liveModule->DisableControlFlowGuard(liveProcess, moduleBase)
392 Вызывает symbols::DestroyDiaCompilandDB(moduleDiaCompilandDb)
393 Вызывает symbols::Close(moduleProvider)
395 Возвращает liveModule
```

<a id="sym-994033"></a>

## ServerCommandThread::UnloadModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 404 · function

```
bool ServerCommandThread::UnloadModule(Process::Id processId,const wchar_t * givenModulePath)
```

AST · строки 404–449

```
409 Объявляет — const std::wstring& modulePath = Filesystem::NormalizePath(givenModulePath).GetString();
410 Объявляет — const executable::Header imageHeader = GetImageHeader(modulePath.c_str());
411 Если (!executable::IsValidHeader(imageHeader))
413   Возвращает false
416 Объявляет — LiveProcess* liveProcess = FindProcessById(processId);
417 Вызывает LC_ASSERT(liveProcess, "Invalid process ID.")
419 Если (!liveProcess->TriedToLoadImage(imageHeader))
422   Возвращает false
425 Вызывает LC_LOG_USER("Unloading module %S", modulePath.c_str())
427 Вызывает liveProcess->RemoveLoadedImage(imageHeader)
428 Вызывает m_imageHeaderToLiveModule.erase(imageHeader)
430 Цикл — for (auto it = m_liveModules.begin(); it != m_liveModules.end(); /* nothing */)
432   Объявляет — LiveModule* liveModule = *it;
433   Если (std::equal_to<executable::Header>()(liveModule->GetImageHeader(), imageHeader))
435     Вызывает liveModule->Unload()
436     Операция — delete liveModule
438     Записывает в it значение m_liveModules.erase(it)
440     Возвращает true
442   Иначе
444     Операция — ++it
448 Возвращает false
```

<a id="sym-994034"></a>

## ServerCommandThread::PrewarmCompilerEnvironmentCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 452 · function

```
void ServerCommandThread::PrewarmCompilerEnvironmentCache(void)
```

AST · строки 452–586

```
456 Объявляет — telemetry::Scope scope("Prewarming compiler/linker environment cache");
459 Объявляет — types::StringSet uniquePaths;
471 Объявляет — const bool useCompilerEnvironment = appSettings::g_useCompilerEnvironment->GetValue();
472 Если (useCompilerEnvironment && (m_runMode == RunMode::DEFAULT))
474   Объявляет — const std::wstring overriddenPath = appSettings::GetCompilerPath();
475   Объявляет — const bool useOverriddenPathAsFallback = appSettings::g_useCompilerOverrideAsFallback->GetValue();
478   Объявляет — const bool prewarmOverridenPath = (overriddenPath.length() != 0u);
480   Объявляет — const bool prewarmCompilandCompilerPath = prewarmOverridenPath ? useOverriddenPathAsFallback // overridden path is set. only prewarm compiland compiler paths if the override is only used as fallback : true;
484   Если (prewarmCompilandCompilerPath)
486     Объявляет — const size_t count = m_liveModules.size();
487     Цикл — for (size_t i = 0u; i < count; ++i)
489       Объявляет — const LiveModule* liveModule = m_liveModules[i];
491       Объявляет — const symbols::CompilandDB* compilandDB = liveModule->GetCompilandDatabase();
492       Цикл — for (auto it = compilandDB->compilands.begin(); it != compilandDB->compilands.end(); ++it)
494         Объявляет — const symbols::Compiland* compiland = it->second;
495         Вызывает LC_ASSERT(compiland->compilerPath.c_str(), "Invalid compiler path.")
497         Если (compiland->compilerPath.GetLength() != 0u)
499           Вызывает uniquePaths.insert(compiland->compilerPath)
501         Иначе
503           Вызывает LC_WARNING_USER("Not prewarming environment cache for empty compiler in module %S", liveModule->GetModuleName().c_str())
509   Если (prewarmOverridenPath)
511     Вызывает uniquePaths.insert(string::ToUtf8String(overriddenPath))
516 Объявляет — const bool useLinkerEnvironment = appSettings::g_useLinkerEnvironment->GetValue();
517 Если (useLinkerEnvironment)
519   Объявляет — const std::wstring overriddenPath = appSettings::GetLinkerPath();
520   Объявляет — const bool useOverriddenPathAsFallback = appSettings::g_useLinkerOverrideAsFallback->GetValue();
523   Объявляет — const bool prewarmOverridenPath = (overriddenPath.length() != 0u);
525   Объявляет — const bool prewarmLinkerPath = prewarmOverridenPath ? useOverriddenPathAsFallback // overridden path is set. only prewarm linker paths if the override is only used as fallback : true;
529   Если (prewarmLinkerPath)
531     Объявляет — const size_t count = m_liveModules.size();
532     Цикл — for (size_t i = 0u; i < count; ++i)
534       Объявляет — const LiveModule* liveModule = m_liveModules[i];
536       Объявляет — const symbols::LinkerDB* linkerDB = liveModule->GetLinkerDatabase();
537       Если (linkerDB->linkerPath.GetLength() != 0u)
539         Вызывает uniquePaths.insert(linkerDB->linkerPath)
541       Иначе
543         Вызывает LC_WARNING_USER("Not prewarming environment cache for empty linker in module %S", liveModule->GetModuleName().c_str())
548   Если (prewarmOverridenPath)
550     Вызывает uniquePaths.insert(string::ToUtf8String(overriddenPath))
555 Объявляет — auto taskRoot = scheduler::CreateEmptyTask();
557 Объявляет — types::vector<scheduler::TaskBase*> tasks;
558 Вызывает tasks.reserve(uniquePaths.size())
560 Цикл — for (auto it = uniquePaths.begin(); it != uniquePaths.end(); ++it)
562   Объявляет — auto task = scheduler::CreateTask(taskRoot, [it]() { const ImmutableString& path = *it; compiler::UpdateEnvironmentCache(string::ToWideString(path).c_str()); return true; });
569   Вызывает scheduler::RunTask(task)
571   Вызывает tasks.emplace_back(task)
575 Вызывает scheduler::RunTask(taskRoot)
576 Вызывает scheduler::WaitForTask(taskRoot)
579 Вызывает scheduler::DestroyTasks(tasks)
580 Вызывает scheduler::DestroyTask(taskRoot)
582 Если (uniquePaths.size() != 0u)
584   Вызывает LC_SUCCESS_USER("Prewarmed compiler/linker environment cache (%.3fs, %zu executables)", scope.ReadSeconds(), uniquePaths.size())
```

<a id="sym-994035"></a>

## ServerCommandThread::PrewarmCompilerEnvironmentCache::__anona8d413270302

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 563 · function

```
ServerCommandThread::PrewarmCompilerEnvironmentCache::__anona8d413270302()
```

Лямбда AST · строки 563–568

```
562 Захват лямбды — [it]
564 Объявляет — const ImmutableString& path = *it;
565 Вызывает compiler::UpdateEnvironmentCache(string::ToWideString(path).c_str())
567 Возвращает true
```

<a id="sym-994036"></a>

## ServerCommandThread::ServerThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 589 · function

```
Thread::ReturnValue ServerCommandThread::ServerThread(void)
```

AST · строки 589–630

```
592 Объявляет — Process::NamedSharedMemory* sharedMemory = Process::CreateNamedSharedMemory(primitiveNames::StartupNamedSharedMemory(m_processGroupName).c_str(), 4096u);
593 Вызывает Process::WriteNamedSharedMemory(sharedMemory, ::GetCurrentProcessId())
596 Объявляет — Event serverReadyEvent(primitiveNames::ServerReadyEvent(m_processGroupName).c_str(), Event::Type::AUTO_RESET);
599 Цикл — for (;;)
601   Объявляет — CommandThreadContext* context = new CommandThreadContext;
602   Вызывает context->pipe.Create(primitiveNames::Pipe(m_processGroupName).c_str())
603   Вызывает context->exceptionPipe.Create(primitiveNames::ExceptionPipe(m_processGroupName).c_str())
605   Записывает в context->readyEvent значение new Event(nullptr, Event::Type::AUTO_RESET)
608   Вызывает serverReadyEvent.Signal()
611   Вызывает context->pipe.WaitForClient()
612   Вызывает context->exceptionPipe.WaitForClient()
616   Записывает в context->commandThread значение Thread::CreateFromMemberFunction("Live coding client command communication", 64u * 1024u, this, &ServerCommandThread::CommandThread, &context->pipe, context->readyEvent)
617   Записывает в context->exceptionCommandThread значение Thread::CreateFromMemberFunction("Live coding client exception command communication", 64u * 1024u, this, &ServerCommandThread::ExceptionCommandThread, &context->exceptionPipe)
622   Объявляет — CriticalSection::ScopedLock lock(&m_connectionCS);
623   Вызывает m_commandThreads.push_back(context)
627 Вызывает Process::DestroyNamedSharedMemory(sharedMemory)
629 Возвращает Thread::ReturnValue(0u)
```

<a id="sym-994037"></a>

## ServerCommandThread::HasReinstancingProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 633 · function

```
bool ServerCommandThread::HasReinstancingProcess()
```

AST · строки 633–636

```
635 Возвращает m_reinstancingProcessCount.load() != 0
```

<a id="sym-994038"></a>

## ServerCommandThread::ShowCompileFinishNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 640 · function

```
bool ServerCommandThread::ShowCompileFinishNotification()
```

AST · строки 640–643

```
642 Возвращает m_disableCompileFinishNotificationProcessCount.load() == 0
```

<a id="sym-994039"></a>

## FocusApplicationWindows

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 647 · function

```
BOOL CALLBACK FocusApplicationWindows(HWND WindowHandle,LPARAM Lparam)
```

AST · строки 647–661

```
649 Объявляет — DWORD WindowProcessId;
650 Вызывает GetWindowThreadProcessId(WindowHandle, &WindowProcessId)
652 Объявляет — const types::vector<LiveProcess*>& Processes = *(const types::vector<LiveProcess*>*)Lparam;
653 Перебор — for (LiveProcess* Process : Processes)
655   Если (+Process->GetProcessId() == WindowProcessId && IsWindowVisible(WindowHandle))
657     Вызывает SetForegroundWindow(WindowHandle)
660 Возвращает Windows::TRUE
```

<a id="sym-994040"></a>

## ServerCommandThread::actions::FinishedLazyLoadingModules::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 665 · function

```
bool ServerCommandThread::actions::FinishedLazyLoadingModules::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 665–669

```
667 Вызывает pipe->SendAck()
668 Возвращает false
```

<a id="sym-994041"></a>

## ClientProxyThread::ProxyEnableModulesFinishedAction::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 677 · function

```
bool ClientProxyThread::ProxyEnableModulesFinishedAction::Execute(CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

AST · строки 677–681

```
679 Вызывает pipe->SendAck()
680 Возвращает false
```

<a id="sym-994042"></a>

## ClientProxyThread::ClientProxyThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 689 · function

```
ClientProxyThread::ClientProxyThread(LiveProcess * process,DuplexPipeClient * pipe,const std::vector<std::wstring> enableModules)
```

AST · строки 689–696

```
690 Инициализирует — : m_process(process) , m_pipe(pipe) , m_enableModules(enableModules)
694 Записывает в m_threadHandle значение Thread::Create(64u * 1024u, &StaticEntryPoint, this)
695 Вызывает Thread::Current::SetName("Live coding client proxy")
```

<a id="sym-994043"></a>

## ClientProxyThread::~ClientProxyThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 698 · function

```
ClientProxyThread::~ClientProxyThread()
```

AST · строки 698–702

```
700 Вызывает Thread::Join(m_threadHandle)
701 Вызывает Thread::Close(m_threadHandle)
```

<a id="sym-994044"></a>

## ClientProxyThread::StaticEntryPoint

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 704 · function

```
unsigned int __stdcall ClientProxyThread::StaticEntryPoint(void * context)
```

AST · строки 704–708

```
706 Вызывает static_cast<ClientProxyThread*>(context)->EntryPoint()
707 Возвращает 0
```

<a id="sym-994045"></a>

## ClientProxyThread::EntryPoint

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 710 · function

```
void ClientProxyThread::EntryPoint()
```

AST · строки 710–733

```
712 Объявляет — std::vector<commands::ModuleData> modules;
713 Вызывает modules.resize(m_enableModules.size())
715 Цикл — for (size_t Idx = 0; Idx < m_enableModules.size(); Idx++)
717   Объявляет — commands::ModuleData& module = modules[Idx];
718   Записывает в module.base значение m_process->GetLazyLoadedModuleBase(m_enableModules[Idx].c_str())
719   Вызывает wcscpy_s(module.path, m_enableModules[Idx].c_str())
722 Объявляет — commands::EnableModules enableModulesCommand;
723 Записывает в enableModulesCommand.processId значение m_process->GetProcessId()
724 Записывает в enableModulesCommand.moduleCount значение m_enableModules.size()
725 Записывает в enableModulesCommand.token значение nullptr
726 Вызывает m_pipe->SendCommandAndWaitForAck(enableModulesCommand, modules.data(), modules.size() * sizeof(commands::ModuleData))
728 Объявляет — CommandMap commandMap;
729 Вызывает commandMap.RegisterAction<ProxyEnableModulesFinishedAction>()
730 Вызывает commandMap.HandleCommands(m_pipe, m_process)
732 Вызывает m_pipe->SendCommandAndWaitForAck(commands::FinishedLazyLoadingModules(), nullptr, 0)
```

<a id="sym-994046"></a>

## ServerCommandThread::EnableRequiredModules

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 736 · function

```
bool ServerCommandThread::EnableRequiredModules(const TArray<FString> & RequiredModules)
```

AST · строки 736–776

```
738 Объявляет — bool bEnabledModule = false;
739 Перебор — for (LiveProcess* liveProcess : m_liveProcesses)
741   Объявляет — types::vector<std::wstring> LoadModuleFileNames;
742   Перебор — for (const FString& RequiredModule : RequiredModules)
744     Объявляет — std::wstring ModuleFileName = Filesystem::NormalizePath(*RequiredModule).GetString();
745     Если (liveProcess->IsPendingLazyLoadedModule(ModuleFileName))
747       Вызывает LoadModuleFileNames.push_back(ModuleFileName)
750   Если (LoadModuleFileNames.size() > 0)
752     Объявляет — const std::wstring PipeName = primitiveNames::Pipe(m_processGroupName + L"_ClientProxy");
754     Объявляет — DuplexPipeServer ServerPipe;
755     Вызывает ServerPipe.Create(PipeName.c_str())
757     Объявляет — DuplexPipeClient ClientPipe;
758     Вызывает ClientPipe.Connect(PipeName.c_str())
760     Объявляет — ClientProxyThread ClientThread(liveProcess, &ClientPipe, LoadModuleFileNames);
762     Объявляет — CommandMap commandMap;
763     Вызывает commandMap.RegisterAction<actions::EnableModules>()
764     Вызывает commandMap.RegisterAction<actions::FinishedLazyLoadingModules>()
765     Вызывает commandMap.HandleCommands(&ServerPipe, this)
767     Перебор — for (const std::wstring& loadModuleFileName : LoadModuleFileNames)
769       Вызывает liveProcess->SetLazyLoadedModuleAsLoaded(loadModuleFileName)
772     Записывает в bEnabledModule значение true
775 Возвращает bEnabledModule
```

<a id="sym-994047"></a>

## ServerCommandThread::CompileChanges

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 780 · function

```
void ServerCommandThread::CompileChanges(bool didAllProcessesMakeProgress,commands::PostCompileResult & postCompileResult)
```

AST · строки 780–1118

```
787 Объявляет — telemetry::Scope scope("Creating patch");
791 Вызывает LC_LOG_USER("---------- Creating patch ----------")
794 Вызывает GLiveCodingServer->GetCompileStartedDelegate().ExecuteIfBound()
796 Объявляет — const ILiveCodingServer::FCompileDelegate& CompileDelegate = GLiveCodingServer->GetCompileDelegate();
797 Если (CompileDelegate.IsBound())
800   Объявляет — TArray<FString> Targets;
801   Перебор — for (LiveProcess* liveProcess : m_liveProcesses)
803     Вызывает Targets.AddUnique(liveProcess->GetBuildArguments())
806   Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Compiling changes for live coding...")
809   Объявляет — FModuleToModuleFiles ModuleToModuleFiles;
810   Объявляет — ELiveCodingCompileReason CompileReason = ELiveCodingCompileReason::Initial;
811   Цикл — for (;;)
814     Объявляет — TArray<FString> ValidModules;
815     Перебор — for (LiveModule* liveModule : m_liveModules)
817       Вызывает ValidModules.Add(liveModule->GetModuleName().c_str())
821     Объявляет — TSet<FString> LazyLoadModules;
822     Перебор — for (LiveProcess* liveProcess : m_liveProcesses)
824       Объявляет — const std::unordered_map<std::wstring, LiveProcess::LazyLoadedModule>& lazyLoadedModules = liveProcess->GetLazyLoadedModules();
825       Перебор — for (const std::unordered_map<std::wstring, LiveProcess::LazyLoadedModule>::value_type& kvp : lazyLoadedModules)
827         Если (!kvp.second.m_loaded)
829           Вызывает LazyLoadModules.Add(FString(kvp.first.c_str()))
835     Объявляет — TArray<FString> RequiredModules;
836     Объявляет — ELiveCodingCompileResult CompileResult = CompileDelegate.Execute(Targets, ValidModules, LazyLoadModules, RequiredModules, ModuleToModuleFiles, CompileReason);
837     Если (CompileResult == ELiveCodingCompileResult::Success)
839       Выходит из ближайшего цикла или switch — break;
841     Иначе
841       Если (CompileResult == ELiveCodingCompileResult::Canceled)
843         Записывает в postCompileResult значение commands::PostCompileResult::Cancelled
844         Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Error, L"Compilation canceled.")
845         Завершает вызов без значения
847       Иначе
847         Если (CompileResult == ELiveCodingCompileResult::Failure)
849           Записывает в postCompileResult значение commands::PostCompileResult::Failure
850           Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Error, L"Compilation error.")
851           Завершает вызов без значения
855     Если (!RequiredModules.IsEmpty() && !EnableRequiredModules(RequiredModules))
857       Записывает в postCompileResult значение commands::PostCompileResult::Failure
858       Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Error, L"Compilation error.")
859       Завершает вызов без значения
862     Записывает в CompileReason значение ELiveCodingCompileReason::Retry
866   Вызывает symbols::ResetCachedUnityManifests()
869   Объявляет — types::unordered_map<std::wstring, const LiveModule*> EnabledModulesByName;
870   Перебор — for (const LiveModule* liveModule : m_liveModules)
872     Записывает в EnabledModulesByName[liveModule->GetModuleName()] значение liveModule
875   Перебор — for(const TPair<FString, FModuleFiles>& Pair : ModuleToModuleFiles)
877     Объявляет — const LiveModule* liveModule = nullptr;
878     Объявляет — std::wstring ModuleFileName = Filesystem::Devirtualize(Filesystem::NormalizePath(*Pair.Key).GetString());
879     Объявляет — types::unordered_map<std::wstring, const LiveModule*>::iterator ix = EnabledModulesByName.find(ModuleFileName);
880     Если (ix == EnabledModulesByName.end())
883       Объявляет — std::wstring ModuleFileNameOnly = Filesystem::GetFilename(ModuleFileName.c_str()).GetString();
885       Перебор — for (const LiveModule* testLiveModule : m_liveModules)
887         Если (ModuleFileNameOnly == Filesystem::GetFilename(testLiveModule->GetModuleName().c_str()).GetString())
889           Записывает в ModuleFileName значение testLiveModule->GetModuleName()
890           Записывает в liveModule значение testLiveModule
891           Выходит из ближайшего цикла или switch — break;
895       Если (liveModule == nullptr)
897         Вызывает LC_WARNING_USER("The module '%S' has not been loaded by any process. Changes will be ignored.", ModuleFileName.c_str())
898         Переходит к следующей итерации — continue;
901     Иначе
903       Записывает в liveModule значение ix->second
906     Объявляет — types::vector<symbols::ModifiedObjFile> ObjectFiles;
907     Перебор — for (const FString& ObjectFile : Pair.Value.Objects)
909       Объявляет — std::wstring NormalizedObjectFile = Filesystem::NormalizePath(*ObjectFile).GetString();
911       Если (!liveModule->IsModifiedSource(Filesystem::Devirtualize(NormalizedObjectFile).c_str()))
913         Переходит к следующей итерации — continue;
918       Объявляет — static const TCHAR Suffix[] = TEXT(".lc.obj");
919       Объявляет — static const size_t SuffixLen = UE_ARRAY_COUNT(Suffix) - 1;
920       Если (NormalizedObjectFile.length() >= SuffixLen && _wcsicmp(NormalizedObjectFile.c_str() + NormalizedObjectFile.length() - SuffixLen, Suffix) == 0)
923         Объявляет — std::wstring OriginalObjectFile(NormalizedObjectFile.c_str(), NormalizedObjectFile.c_str() + NormalizedObjectFile.length() - SuffixLen);
924         Обновляет OriginalObjectFile операцией += с L".obj"
927         Объявляет — Filesystem::PathAttributes OriginalFileAttributes = Filesystem::GetAttributes(OriginalObjectFile.c_str());
928         Если (Filesystem::DoesExist(OriginalFileAttributes))
930           Объявляет — std::wstring OriginalObjectFileBackup = OriginalObjectFile + L".lctmp";
931           Вызывает m_restoreFiles.push_back(std::make_pair(OriginalObjectFileBackup, OriginalObjectFile))
932           Вызывает Filesystem::DeleteIfExists(OriginalObjectFileBackup.c_str())
933           Вызывает Filesystem::Move(OriginalObjectFile.c_str(), OriginalObjectFileBackup.c_str())
937         Вызывает m_restoreFiles.push_back(std::make_pair(OriginalObjectFile, NormalizedObjectFile))
938         Вызывает Filesystem::Move(NormalizedObjectFile.c_str(), OriginalObjectFile.c_str())
939         Записывает в NormalizedObjectFile значение OriginalObjectFile
943       Объявляет — symbols::ModifiedObjFile ModifiedObjFile;
944       Записывает в ModifiedObjFile.objPath значение NormalizedObjectFile
945       Вызывает ObjectFiles.push_back(std::move(ModifiedObjFile))
948     Вызывает m_liveModuleToModifiedOrNewObjFiles.insert(std::make_pair(ModuleFileName, std::move(ObjectFiles)))
950     Объявляет — types::vector<std::wstring> AdditionalLibraries;
951     Перебор — for (const FString& ObjectFile : Pair.Value.Libraries)
953       Вызывает AdditionalLibraries.push_back(Filesystem::NormalizePath(*ObjectFile).GetString())
955     Вызывает m_liveModuleToAdditionalLibraries.insert(std::make_pair(ModuleFileName, std::move(AdditionalLibraries)))
959 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Creating patch...")
963 Объявляет — const size_t count = m_liveModules.size();
964 Если (count == 0u)
966   Вызывает LC_LOG_USER("No live modules enabled")
969 Объявляет — LiveModule::ErrorType::Enum updateError = LiveModule::ErrorType::NO_CHANGE;
972 Вызывает m_directoryCache->PrimeNotifications()
974 Объявляет — FileAttributeCache fileCache;
981 Объявляет — const bool inExceptionHandler = m_inExceptionHandlerEvent.WaitTimeout(0u);
982 Объявляет — const LiveModule::UpdateType::Enum updateType = (didAllProcessesMakeProgress && !inExceptionHandler) ? LiveModule::UpdateType::DEFAULT : LiveModule::UpdateType::NO_CLIENT_COMMUNICATION;
989 Объявляет — static const types::vector<std::wstring> emptyLibFiles;
990 Цикл — for (size_t i = 0u; i < count; ++i)
992   Объявляет — LiveModule* liveModule = m_liveModules[i];
995   Объявляет — const auto objFilesIt = m_liveModuleToModifiedOrNewObjFiles.find(liveModule->GetModuleName());
996   Если (objFilesIt == m_liveModuleToModifiedOrNewObjFiles.end() || objFilesIt->second.empty())
999     Переходит к следующей итерации — continue;
1002   Объявляет — const auto libFilesIt = m_liveModuleToAdditionalLibraries.find(liveModule->GetModuleName());
1003   Объявляет — const types::vector<std::wstring>& libFiles = libFilesIt != m_liveModuleToAdditionalLibraries.end() ? libFilesIt->second : emptyLibFiles;
1006   Объявляет — const types::vector<symbols::ModifiedObjFile>& objFiles = objFilesIt->second;
1007   Объявляет — LiveModule::ErrorType::Enum moduleUpdateError = liveModule->Update(&fileCache, m_directoryCache, updateType, objFiles, libFiles);
1011   Если (updateError == LiveModule::ErrorType::NO_CHANGE)
1013     Записывает в updateError значение moduleUpdateError
1019 Вызывает m_directoryCache->RestartNotifications()
1023 Если (updateError == LiveModule::ErrorType::SUCCESS)
1026   Если (appSettings::g_receiveFocusOnRecompile->GetValue() == appSettings::FocusOnRecompile::ON_SUCCESS)
1029     Вызывает GLiveCodingServer->GetBringToFrontDelegate().ExecuteIfBound()
1034   Объявляет — const std::wstring soundOnSuccess = appSettings::g_playSoundOnSuccess->GetValue();
1035   Если (soundOnSuccess.size() != 0u)
1038     Вызывает ::PlaySoundW(NULL, NULL, 0u)
1039     Вызывает ::PlaySoundW(soundOnSuccess.c_str(), NULL, SND_FILENAME | SND_ASYNC | SND_NODEFAULT)
1043 Если ((updateError == LiveModule::ErrorType::COMPILE_ERROR) || (updateError == LiveModule::ErrorType::LINK_ERROR) || (updateError == LiveModule::ErrorType::LOAD_PATCH_ERROR) || (updateError == LiveModule::ErrorType::ACTIVATE_PATCH_ERROR))
1049   Если (appSettings::g_receiveFocusOnRecompile->GetValue() == appSettings::FocusOnRecompile::ON_ERROR)
1052     Вызывает GLiveCodingServer->GetBringToFrontDelegate().ExecuteIfBound()
1057   Объявляет — const std::wstring soundOnError = appSettings::g_playSoundOnError->GetValue();
1058   Если (soundOnError.size() != 0u)
1061     Вызывает ::PlaySoundW(NULL, NULL, 0u)
1062     Вызывает ::PlaySoundW(soundOnError.c_str(), NULL, SND_FILENAME | SND_ASYNC | SND_NODEFAULT)
1067 Объявляет — bool setFocus = false;
1068 Выбор ветви — switch (updateError)
1070   Ветка LiveModule::ErrorType::NO_CHANGE
1071     Записывает в postCompileResult значение commands::PostCompileResult::NoChanges
1072     Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Success, L"No changes detected.")
1073     Записывает в setFocus значение !ShowCompileFinishNotification()
1074     Выходит из ближайшего цикла или switch — break;
1076   Ветка LiveModule::ErrorType::COMPILE_ERROR
1077     Записывает в postCompileResult значение commands::PostCompileResult::Failure
1078     Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Error, L"Compilation error.")
1079     Выходит из ближайшего цикла или switch — break;
1081   Ветка LiveModule::ErrorType::LINK_ERROR
1082     Записывает в postCompileResult значение commands::PostCompileResult::Failure
1083     Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Error, L"Linker error.")
1084     Выходит из ближайшего цикла или switch — break;
1086   Ветка LiveModule::ErrorType::LOAD_PATCH_ERROR
1087     Записывает в postCompileResult значение commands::PostCompileResult::Failure
1088     Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Error, L"Could not load patch image.")
1089     Выходит из ближайшего цикла или switch — break;
1091   Ветка LiveModule::ErrorType::ACTIVATE_PATCH_ERROR
1092     Записывает в postCompileResult значение commands::PostCompileResult::Failure
1093     Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Error, L"Could not activate patch.")
1094     Выходит из ближайшего цикла или switch — break;
1096   Ветка LiveModule::ErrorType::SUCCESS
1097     Записывает в postCompileResult значение commands::PostCompileResult::Success
1098     Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Success, L"Patch creation successful.")
1099     Записывает в setFocus значение true
1100     Выходит из ближайшего цикла или switch — break;
1102   Ветка default
1103     Записывает в postCompileResult значение commands::PostCompileResult::Success
1104     Вызывает GLiveCodingServer->GetCompileFinishedDelegate().ExecuteIfBound(ELiveCodingResult::Success, L"Finished.")
1105     Выходит из ближайшего цикла или switch — break;
1108 Если (setFocus)
1110   Вызывает EnumWindows(FocusApplicationWindows, (LPARAM)&m_liveProcesses)
1114 Вызывает LC_LOG_USER("---------- Finished (%.3fs) ----------", scope.ReadSeconds())
```

<a id="sym-994048"></a>

## ServerCommandThread::CallPrecompileHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1121 · function

```
void ServerCommandThread::CallPrecompileHooks(bool didAllProcessesMakeProgress)
```

AST · строки 1121–1144

```
1128 Объявляет — const bool inExceptionHandler = m_inExceptionHandlerEvent.WaitTimeout(0u);
1129 Объявляет — const LiveModule::UpdateType::Enum updateType = (didAllProcessesMakeProgress && !inExceptionHandler) ? LiveModule::UpdateType::DEFAULT : LiveModule::UpdateType::NO_CLIENT_COMMUNICATION;
1133 Если (updateType == LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
1135   Завершает вызов без значения
1138 Объявляет — const size_t count = m_liveProcesses.size();
1139 Цикл — for (size_t i = 0u; i < count; ++i)
1141   Объявляет — LiveProcess* liveProcess = m_liveProcesses[i];
1142   Вызывает liveProcess->GetPipe()->SendCommandAndWaitForAck(commands::PreCompile{}, nullptr, 0u)
```

<a id="sym-994049"></a>

## ServerCommandThread::CallPostcompileHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1146 · function

```
void ServerCommandThread::CallPostcompileHooks(bool didAllProcessesMakeProgress,commands::PostCompileResult postCompileResult)
```

AST · строки 1146–1169

```
1153 Объявляет — const bool inExceptionHandler = m_inExceptionHandlerEvent.WaitTimeout(0u);
1154 Объявляет — const LiveModule::UpdateType::Enum updateType = (didAllProcessesMakeProgress && !inExceptionHandler) ? LiveModule::UpdateType::DEFAULT : LiveModule::UpdateType::NO_CLIENT_COMMUNICATION;
1158 Если (updateType == LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
1160   Завершает вызов без значения
1163 Объявляет — const size_t count = m_liveProcesses.size();
1164 Цикл — for (size_t i = 0u; i < count; ++i)
1166   Объявляет — LiveProcess* liveProcess = m_liveProcesses[i];
1167   Вызывает liveProcess->GetPipe()->SendCommandAndWaitForAck(commands::PostCompile{ postCompileResult }, nullptr, 0u)
```

<a id="sym-994050"></a>

## ServerCommandThread::CompileThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1172 · function

```
Thread::ReturnValue ServerCommandThread::CompileThread(void)
```

AST · строки 1172–1430

```
1174 Объявляет — input::Key keyControl(VK_CONTROL);
1175 Объявляет — input::Key keyAlt(VK_MENU);
1176 Объявляет — input::Key keyShift(VK_SHIFT);
1177 Объявляет — input::Key keyShortcut(VK_F11);
1179 Объявляет — Event compilationEvent(primitiveNames::CompilationEvent(m_processGroupName).c_str(), Event::Type::MANUAL_RESET);
1181 Объявляет — ChangeNotification changeNotification;
1183 Если (appSettings::g_continuousCompilationEnabled->GetValue())
1185   Вызывает changeNotification.Create(appSettings::g_continuousCompilationPath->GetValue())
1188 Цикл — for (;;)
1191   Вызывает m_restartCS.Enter()
1193   Объявляет — const int shortcutValue = appSettings::g_compileShortcut->GetValue();
1194   Вызывает keyShortcut.AssignCode(shortcut::GetVirtualKeyCode(shortcutValue))
1196   Вызывает keyControl.Clear()
1197   Вызывает keyAlt.Clear()
1198   Вызывает keyShift.Clear()
1199   Вызывает keyShortcut.Clear()
1201   Вызывает keyControl.Update()
1202   Вызывает keyAlt.Update()
1203   Вызывает keyShift.Update()
1204   Вызывает keyShortcut.Update()
1207   Если (!m_active)
1209     Вызывает keyShortcut.Clear()
1213   Объявляет — const bool control = shortcut::ContainsControl(shortcutValue) ? keyControl.IsPressed() : !keyControl.IsPressed();
1214   Объявляет — const bool alt = shortcut::ContainsAlt(shortcutValue) ? keyAlt.IsPressed() : !keyAlt.IsPressed();
1215   Объявляет — const bool shift = shortcut::ContainsShift(shortcutValue) ? keyShift.IsPressed() : !keyShift.IsPressed();
1216   Объявляет — const bool isShortcutPressed = (control && alt && shift && keyShortcut.WentDown());
1219   Объявляет — const unsigned int changeNotificationTimeout = static_cast<unsigned int>(appSettings::g_continuousCompilationTimeout->GetValue());
1221   Объявляет — const bool foundAnyModification = changeNotification.CheckOnce();
1222   Если (isShortcutPressed || foundAnyModification || m_manualRecompileTriggered)
1225     Если (appSettings::g_clearLogOnRecompile->GetValue())
1228       Вызывает GLiveCodingServer->GetClearOutputDelegate().ExecuteIfBound()
1232     Если (foundAnyModification)
1234       Вызывает LC_SUCCESS_USER("Detected file modification, re-checking until timeout (%d ms)", changeNotificationTimeout)
1235       Вызывает changeNotification.CheckNext(changeNotificationTimeout)
1237     Иначе
1237       Если (isShortcutPressed)
1240         Вызывает LC_SUCCESS_USER("Accepted Live coding shortcut")
1243       Иначе
1243         Если (m_manualRecompileTriggered)
1245           Вызывает LC_SUCCESS_USER("Manual recompile triggered")
1249   Если (isShortcutPressed || foundAnyModification || m_manualRecompileTriggered)
1252     Вызывает m_handleCommandsEvent.Reset()
1257     Вызывает compilationEvent.Signal()
1261     Цикл — for (auto processIt = m_liveProcesses.begin(); processIt != m_liveProcesses.end(); /* nothing */)
1263       Объявляет — LiveProcess* liveProcess = *processIt;
1264       Объявляет — Process::Handle processHandle = liveProcess->GetProcessHandle();
1265       Если (!Process::IsActive(processHandle))
1267         Вызывает LC_WARNING_USER("Process %d is no longer valid, disconnecting", liveProcess->GetProcessId())
1269         Вызывает Process::Close(processHandle)
1272         Объявляет — const size_t moduleCount = m_liveModules.size();
1273         Цикл — for (size_t j = 0u; j < moduleCount; ++j)
1275           Объявляет — LiveModule* liveModule = m_liveModules[j];
1276           Вызывает liveModule->UnregisterProcess(liveProcess)
1280         Если (liveProcess->IsReinstancingFlowEnabled())
1282           Операция — --m_reinstancingProcessCount
1285         Если (liveProcess->IsDisableCompileFinishNotification())
1287           Операция — --m_disableCompileFinishNotificationProcessCount
1291         Операция — delete liveProcess
1293         Записывает в processIt значение m_liveProcesses.erase(processIt)
1295       Иначе
1298         Вызывает liveProcess->ReadHeartBeatDelta(m_processGroupName.c_str())
1300         Операция — ++processIt
1305     Объявляет — bool didAllProcessesMakeProgress = true;
1307     Объявляет — const size_t processCount = m_liveProcesses.size();
1308     Цикл — for (size_t i = 0u; i < processCount; ++i)
1310       Объявляет — LiveProcess* liveProcess = m_liveProcesses[i];
1311       Обновляет didAllProcessesMakeProgress операцией &= с liveProcess->MadeProgress()
1315     Если (!didAllProcessesMakeProgress)
1318       Вызывает LC_SUCCESS_USER("Possible debugger detected, can take a while to freeze threads")
1319       Вызывает LC_SUCCESS_USER("Do not continue the execution of the process until the threads have been thawed")
1325       Объявляет — const size_t processCount = m_liveProcesses.size();
1326       Цикл — for (size_t i = 0u; i < processCount; ++i)
1328         Объявляет — LiveProcess* liveProcess = m_liveProcesses[i];
1329         Вызывает liveProcess->HandleDebuggingPreCompile()
1333       Вызывает m_exceptionCS.Enter()
1339     Объявляет — CriticalSection::ScopedLock lock(&m_connectionCS);
1341     Объявляет — const size_t count = m_commandThreads.size();
1342     Цикл — for (size_t i = 0u; i < count; ++i)
1344       Объявляет — CommandThreadContext* threadContext = m_commandThreads[i];
1345       Вызывает threadContext->readyEvent->Wait()
1350     Объявляет — CriticalSection::ScopedLock actionLock(&m_actionCS);
1353     Вызывает AddVirtualDrive()
1356     Если (appSettings::g_receiveFocusOnRecompile->GetValue() == appSettings::FocusOnRecompile::ON_SHORTCUT)
1359       Вызывает GLiveCodingServer->GetBringToFrontDelegate().ExecuteIfBound()
1364     Вызывает CallPrecompileHooks(didAllProcessesMakeProgress)
1368     Объявляет — commands::PostCompileResult postCompileResult = commands::PostCompileResult::Success;
1369     Вызывает CompileChanges(didAllProcessesMakeProgress, postCompileResult)
1373     Вызывает CallPostcompileHooks(didAllProcessesMakeProgress, postCompileResult)
1378     Цикл — for (std::vector<std::pair<std::wstring, std::wstring>>::reverse_iterator it = m_restoreFiles.rbegin(); it != m_restoreFiles.rend(); it++)
1380       Вызывает Filesystem::DeleteIfExists(it->second.c_str())
1381       Вызывает Filesystem::Move(it->first.c_str(), it->second.c_str())
1383     Вызывает m_restoreFiles.clear()
1386     Вызывает RemoveVirtualDrive()
1388     Если (!didAllProcessesMakeProgress)
1391       Вызывает LC_SUCCESS_USER("Possible debugger detected, can take a while to thaw threads")
1394       Объявляет — const size_t processCount = m_liveProcesses.size();
1395       Цикл — for (size_t i = 0u; i < processCount; ++i)
1397         Объявляет — LiveProcess* liveProcess = m_liveProcesses[i];
1398         Вызывает liveProcess->HandleDebuggingPostCompile()
1402       Вызывает m_exceptionCS.Leave()
1405       Вызывает LC_SUCCESS_USER("Thawing process has completed. You may now resume process execution")
1409     Вызывает compilationEvent.Reset()
1411     Вызывает m_handleCommandsEvent.Signal()
1414     Вызывает changeNotification.Check(0u)
1417     Записывает в m_manualRecompileTriggered значение false
1418     Вызывает m_liveModuleToModifiedOrNewObjFiles.clear()
1420     Вызывает m_liveModuleToAdditionalLibraries.clear()
1424   Вызывает m_restartCS.Leave()
1426   Вызывает Thread::Current::SleepMilliSeconds(10u)
1429 Возвращает Thread::ReturnValue(0u)
```

<a id="sym-994051"></a>

## ServerCommandThread::CommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1433 · function

```
Thread::ReturnValue ServerCommandThread::CommandThread(DuplexPipeServer * pipe,Event * readyEvent)
```

AST · строки 1433–1498

```
1436 Объявляет — CommandMap commandMap;
1437 Вызывает commandMap.RegisterAction<actions::TriggerRecompile>()
1438 Вызывает commandMap.RegisterAction<actions::TriggerRestart>()
1439 Вызывает commandMap.RegisterAction<actions::LogMessage>()
1440 Вызывает commandMap.RegisterAction<actions::BuildPatch>()
1441 Вызывает commandMap.RegisterAction<actions::ReadyForCompilation>()
1442 Вызывает commandMap.RegisterAction<actions::DisconnectClient>()
1443 Вызывает commandMap.RegisterAction<actions::RegisterProcess>()
1444 Вызывает commandMap.RegisterAction<actions::EnableModules>()
1445 Вызывает commandMap.RegisterAction<actions::DisableModules>()
1446 Вызывает commandMap.RegisterAction<actions::ApplySettingBool>()
1447 Вызывает commandMap.RegisterAction<actions::ApplySettingInt>()
1448 Вызывает commandMap.RegisterAction<actions::ApplySettingString>()
1450 Вызывает commandMap.RegisterAction<actions::ShowConsole>()
1453 Вызывает commandMap.RegisterAction<actions::SetVisible>()
1456 Вызывает commandMap.RegisterAction<actions::SetActive>()
1459 Вызывает commandMap.RegisterAction<actions::SetBuildArguments>()
1462 Вызывает commandMap.RegisterAction<actions::EnableLazyLoadedModule>()
1465 Вызывает commandMap.RegisterAction<actions::SetReinstancingFlow>()
1466 Вызывает commandMap.RegisterAction<actions::DisableCompileFinishNotification>()
1469 Вызывает commandMap.RegisterAction<actions::EnableModulesEx>()
1472 Цикл — for (;;)
1474   Объявляет — const bool success = commandMap.HandleCommands(pipe, this);
1479   Вызывает readyEvent->Signal()
1481   Если ((!success) || (!pipe->IsValid()))
1485     Вызывает RemoveCommandThread(pipe)
1486     Возвращает Thread::ReturnValue(1u)
1490   Вызывает m_handleCommandsEvent.Wait()
1493   Вызывает pipe->SendCommandAndWaitForAck(commands::CompilationFinished {}, nullptr, 0u)
1496 Вызывает RemoveCommandThread(pipe)
1497 Возвращает Thread::ReturnValue(0u)
```

<a id="sym-994052"></a>

## ServerCommandThread::ExceptionCommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1501 · function

```
Thread::ReturnValue ServerCommandThread::ExceptionCommandThread(DuplexPipeServer * exceptionPipe)
```

AST · строки 1501–1518

```
1504 Объявляет — CommandMap commandMap;
1505 Вызывает commandMap.RegisterAction<actions::HandleException>()
1507 Цикл — for (;;)
1509   Объявляет — const bool success = commandMap.HandleCommands(exceptionPipe, this);
1510   Если ((!success) || (!exceptionPipe->IsValid()))
1513     Возвращает Thread::ReturnValue(1u)
1517 Возвращает Thread::ReturnValue(0u)
```

<a id="sym-994053"></a>

## ServerCommandThread::RemoveCommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1521 · function

```
void ServerCommandThread::RemoveCommandThread(const DuplexPipe * pipe)
```

AST · строки 1521–1539

```
1523 Объявляет — CriticalSection::ScopedLock lock(&m_connectionCS);
1525 Объявляет — const size_t count = m_commandThreads.size();
1526 Цикл — for (size_t i = 0u; i < count; ++i)
1528   Объявляет — CommandThreadContext* threadContext = m_commandThreads[i];
1529   Если (&threadContext->pipe == pipe)
1532     Объявляет — auto it = m_commandThreads.begin();
1533     Вызывает std::advance(it, i)
1534     Вызывает m_commandThreads.erase(it)
1536     Завершает вызов без значения
```

<a id="sym-994054"></a>

## ServerCommandThread::FindProcessById

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1542 · function

```
LiveProcess * ServerCommandThread::FindProcessById(Process::Id processId)
```

AST · строки 1542–1555

```
1544 Объявляет — const size_t count = m_liveProcesses.size();
1545 Цикл — for (size_t i = 0u; i < count; ++i)
1547   Объявляет — LiveProcess* process = m_liveProcesses[i];
1548   Если (process->GetProcessId() == processId)
1550     Возвращает process
1554 Возвращает nullptr
```

<a id="sym-994055"></a>

## ServerCommandThread::actions::TriggerRecompile::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1558 · function

```
bool ServerCommandThread::actions::TriggerRecompile::Execute(const CommandType *,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1558–1570

```
1560 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1563 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
1565 Вызывает pipe->SendAck()
1567 Записывает в commandThread->m_manualRecompileTriggered значение true
1569 Возвращает true
```

<a id="sym-994056"></a>

## ServerCommandThread::actions::TriggerRestart::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1573 · function

```
bool ServerCommandThread::actions::TriggerRestart::Execute(const CommandType *,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1573–1585

```
1575 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1578 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
1580 Вызывает pipe->SendAck()
1582 Вызывает commandThread->RestartTargets()
1584 Возвращает true
```

<a id="sym-994057"></a>

## ServerCommandThread::actions::LogMessage::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1588 · function

```
bool ServerCommandThread::actions::LogMessage::Execute(const CommandType *,const DuplexPipe * pipe,void *,const void * payload,size_t)
```

Границы Ctags · строки 1588–1595

```
1590 Вызывает LC_LOG_USER("%S", static_cast<const wchar_t*>(payload))
1592 Вызывает pipe->SendAck()
1594 Возвращает true
```

<a id="sym-994058"></a>

## ServerCommandThread::actions::BuildPatch::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1598 · function

```
bool ServerCommandThread::actions::BuildPatch::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void * payload,size_t payloadSize)
```

Границы Ctags · строки 1598–1619

```
1600 Вызывает pipe->SendAck()
1602 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1605 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
1607 Объявляет — memoryStream::Reader payloadStream(payload, payloadSize);
1608 Цикл — for (unsigned int i = 0u; i < command->fileCount; ++i)
1610   Объявляет — const commands::BuildPatch::PatchData patchData = payloadStream.Read<commands::BuildPatch::PatchData>();
1611   Объявляет — const symbols::ModifiedObjFile modifiedObjFile = { patchData.objPath, patchData.amalgamatedObjPath };
1613   Вызывает commandThread->m_liveModuleToModifiedOrNewObjFiles[patchData.moduleName].push_back(modifiedObjFile)
1616 Записывает в commandThread->m_manualRecompileTriggered значение true
1618 Возвращает true
```

<a id="sym-994059"></a>

## ServerCommandThread::actions::HandleException::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1622 · function

```
bool ServerCommandThread::actions::HandleException::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1622–1685

```
1624 Вызывает pipe->SendAck()
1627 Ветка препроцессора — #if 0
1628   Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1632   Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_exceptionCS);
1634   Объявляет — LiveProcess* liveProcess = commandThread->FindProcessById(command->processId);
1635   Если (!liveProcess)
1638     Вызывает pipe->SendCommandAndWaitForAck(commands::HandleExceptionFinished { nullptr, nullptr, nullptr, false }, nullptr, 0u)
1639     Возвращает true
1644   Вызывает commandThread->m_inExceptionHandlerEvent.Signal()
1647   Объявляет — const size_t processCount = commandThread->m_liveProcesses.size();
1648   Цикл — for (size_t i = 0u; i < processCount; ++i)
1650     Вызывает commandThread->m_liveProcesses[i]->InstallCodeCave()
1653   Объявляет — ExceptionHandlerDialog dialog(commandThread->m_processGroupName, liveProcess, command->threadId, command->exception, command->context, command->clientContextPtr);
1654   Объявляет — const INT_PTR result = dialog.DoModal();
1657   Цикл — for (size_t i = 0u; i < processCount; ++i)
1659     Вызывает commandThread->m_liveProcesses[i]->UninstallCodeCave()
1663   Вызывает commandThread->m_inExceptionHandlerEvent.Reset()
1665   Если (result == IDC_EXCEPTION_HANDLER_LEAVE)
1668     Объявляет — const ExceptionHandlerDialog::ParentFrameData& frameData = dialog.GetParentFrameData();
1669     Вызывает pipe->SendCommandAndWaitForAck(commands::HandleExceptionFinished { frameData.returnAddress, frameData.framePointer, frameData.stackPointer, true }, nullptr, 0u)
1670     Возвращает true
1672   Иначе
1672     Если (result == IDC_EXCEPTION_HANDLER_IGNORE)
1675       Вызывает pipe->SendCommandAndWaitForAck(commands::HandleExceptionFinished { nullptr, nullptr, nullptr, false }, nullptr, 0u)
1676       Возвращает true
1680   Вызывает pipe->SendCommandAndWaitForAck(commands::HandleExceptionFinished { nullptr, nullptr, nullptr, true }, nullptr, 0u)
1684 Возвращает true
```

<a id="sym-994060"></a>

## ServerCommandThread::actions::ReadyForCompilation::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1688 · function

```
bool ServerCommandThread::actions::ReadyForCompilation::Execute(const CommandType *,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 1688–1694

```
1690 Вызывает pipe->SendAck()
1693 Возвращает false
```

<a id="sym-994061"></a>

## ServerCommandThread::actions::DisconnectClient::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1697 · function

```
bool ServerCommandThread::actions::DisconnectClient::Execute(const CommandType *,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1697–1718

```
1699 Объявляет — ServerCommandThread* instance = static_cast<ServerCommandThread*>(context);
1703 Вызывает instance->RemoveCommandThread(pipe)
1705 Объявляет — CriticalSection::ScopedLock lock(&instance->m_connectionCS);
1706 Если (instance->m_commandThreads.size() == 0u)
1715 Вызывает pipe->SendAck()
1717 Возвращает true
```

<a id="sym-994062"></a>

## ServerCommandThread::actions::ShowConsole::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1721 · function

```
bool ServerCommandThread::actions::ShowConsole::Execute(const CommandType *,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1721–1728

```
1723 Вызывает pipe->SendAck()
1725 Вызывает GLiveCodingServer->GetShowConsoleDelegate().ExecuteIfBound()
1727 Возвращает true
```

<a id="sym-994063"></a>

## ServerCommandThread::actions::SetVisible::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1732 · function

```
bool ServerCommandThread::actions::SetVisible::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1732–1739

```
1734 Вызывает pipe->SendAck()
1736 Вызывает GLiveCodingServer->GetSetVisibleDelegate().ExecuteIfBound(command->visible)
1738 Возвращает true
```

<a id="sym-994064"></a>

## ServerCommandThread::actions::SetActive::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1743 · function

```
bool ServerCommandThread::actions::SetActive::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1743–1755

```
1745 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1748 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
1750 Вызывает pipe->SendAck()
1752 Записывает в commandThread->m_active значение command->active
1754 Возвращает true
```

<a id="sym-994065"></a>

## ServerCommandThread::actions::SetBuildArguments::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1759 · function

```
bool ServerCommandThread::actions::SetBuildArguments::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1759–1777

```
1761 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1764 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
1766 Перебор — for (LiveProcess* process : commandThread->m_liveProcesses)
1768   Если (process->GetProcessId() == command->processId)
1770     Вызывает process->SetBuildArguments(command->arguments)
1774 Вызывает pipe->SendAck()
1776 Возвращает true
```

<a id="sym-994066"></a>

## ServerCommandThread::actions::EnableLazyLoadedModule::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1781 · function

```
bool ServerCommandThread::actions::EnableLazyLoadedModule::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1781–1823

```
1783 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1786 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
1789 Объявляет — const std::wstring modulePath = Filesystem::NormalizePath(command->fileName).GetString();
1790 Перебор — for (LiveModule* module : commandThread->m_liveModules)
1792   Если (module->GetModuleName() == modulePath)
1794     Объявляет — EnableModules::CommandType EnableCmd = { };
1795     Записывает в EnableCmd.moduleCount значение 1
1796     Записывает в EnableCmd.processId значение command->processId
1797     Записывает в EnableCmd.token значение command->token
1799     Объявляет — commands::ModuleData Module;
1800     Записывает в Module.base значение command->moduleBase
1801     Вызывает wcscpy_s(Module.path, command->fileName)
1803     Возвращает EnableModules::Execute(&EnableCmd, pipe, context, &Module, sizeof(Module))
1808 Вызывает pipe->SendAck()
1811 Перебор — for (LiveProcess* process : commandThread->m_liveProcesses)
1813   Если (process->GetProcessId() == command->processId)
1815     Вызывает process->AddLazyLoadedModule(modulePath, command->moduleBase)
1816     Вызывает LC_LOG_DEV("Registered module %S for lazy-loading", modulePath.c_str())
1821 Вызывает pipe->SendCommandAndWaitForAck(commands::EnableModulesFinished { command->token }, nullptr, 0u)
1822 Возвращает true
```

<a id="sym-994067"></a>

## ServerCommandThread::actions::SetReinstancingFlow::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1827 · function

```
bool ServerCommandThread::actions::SetReinstancingFlow::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1827–1859

```
1829 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1832 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
1834 Перебор — for (LiveProcess* process : commandThread->m_liveProcesses)
1836   Если (process->GetProcessId() == command->processId)
1838     Если (command->enable)
1840       Если (!process->IsReinstancingFlowEnabled())
1842         Операция — ++commandThread->m_reinstancingProcessCount
1845     Иначе
1847       Если (process->IsReinstancingFlowEnabled())
1849         Операция — --commandThread->m_reinstancingProcessCount
1852     Вызывает process->SetReinstancingFlow(command->enable)
1856 Вызывает pipe->SendAck()
1858 Возвращает true
```

<a id="sym-994068"></a>

## ServerCommandThread::actions::DisableCompileFinishNotification::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1863 · function

```
bool ServerCommandThread::actions::DisableCompileFinishNotification::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 1863–1882

```
1865 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1868 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
1870 Перебор — for (LiveProcess* process : commandThread->m_liveProcesses)
1872   Если (process->GetProcessId() == command->processId)
1874     Операция — ++commandThread->m_disableCompileFinishNotificationProcessCount
1875     Вызывает process->DisableCompileFinishNotification()
1879 Вызывает pipe->SendAck()
1881 Возвращает true
```

<a id="sym-994069"></a>

## ServerCommandThread::actions::RegisterProcess::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 1885 · function

```
bool ServerCommandThread::actions::RegisterProcess::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void * payload,size_t)
```

Границы Ctags · строки 1885–2006

```
1887 Вызывает pipe->SendAck()
1889 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
1892 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
1894 Объявляет — Process::Handle processHandle = Process::Open(command->processId);
1898 Объявляет — const std::wstring& processPath = Process::GetImagePath(processHandle).GetString();
1900 Объявляет — bool registeredSuccessfully = true;
1901 Если (!appSettings::g_installCompiledPatchesMultiProcess->GetValue())
1904   Объявляет — bool processGroupHasPatches = false;
1905   Объявляет — const size_t count = commandThread->m_liveModules.size();
1906   Цикл — for (size_t i = 0u; i < count; ++i)
1908     Объявляет — LiveModule* liveModule = commandThread->m_liveModules[i];
1909     Если (liveModule->HasInstalledPatches())
1912       Объявляет — std::wstring caption(L"Live coding - Registering process ");
1914       Обновляет caption операцией += с Filesystem::GetFilename(processPath.c_str()).GetString()
1916       Записывает в processGroupHasPatches значение true
1918       Вызывает GLiveCodingServer->GetLogOutputDelegate().ExecuteIfBound(ELiveCodingLogVerbosity::Failure, L"This process cannot be added to the existing process group, because at least one module already has installed patches. Live coding is disabled for this process.")
1920       Выходит из ближайшего цикла или switch — break;
1924   Записывает в registeredSuccessfully значение !processGroupHasPatches
1927 Если (registeredSuccessfully)
1929   Объявляет — const wchar_t* imagePath = pointer::Offset<const wchar_t*>(payload, 0u);
1930   Объявляет — const wchar_t* commandLine = pointer::Offset<const wchar_t*>(imagePath, command->imagePathSize);
1931   Объявляет — const wchar_t* workingDirectory = pointer::Offset<const wchar_t*>(commandLine, command->commandLineSize);
1932   Объявляет — const void* environment = pointer::Offset<const wchar_t*>(workingDirectory, command->workingDirectorySize);
1934   Объявляет — LiveProcess* liveProcess = new LiveProcess(processHandle, command->processId, command->threadId, command->jumpToSelf, pipe, imagePath, commandLine, workingDirectory, environment, command->environmentSize);
1935   Вызывает commandThread->m_liveProcesses.push_back(liveProcess)
1940   Если (command->restartedProcessId == Process::Id(0u))
1943     Вызывает LC_SUCCESS_USER("Registered process %S (PID: %d)", processPath.c_str(), +command->processId)
1945   Иначе
1948     Вызывает LC_SUCCESS_USER("Registered restarted process %S (PID: %d, previous PID: %d)", processPath.c_str(), +command->processId, command->restartedProcessId)
1951     Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
1955       Объявляет — auto it = commandThread->m_restartedProcessIdToDebugger.find(+command->restartedProcessId);
1956       Если (it != commandThread->m_restartedProcessIdToDebugger.end())
1958         Вызывает LC_LOG_USER("Reattaching debugger to PID %d", +command->processId)
1960         Объявляет — const EnvDTE::DebuggerPtr& debugger = it->second;
1961         Объявляет — const bool success = visualStudio::AttachToProcess(debugger, command->processId);
1962         Если (!success)
1964           Вызывает LC_ERROR_USER("Failed to reattach debugger to PID %d", +command->processId)
1967         Вызывает commandThread->m_restartedProcessIdToDebugger.erase(it)
1974     Операция — --commandThread->m_restartedProcessCount
1975     Если (commandThread->m_restartedProcessCount == 0u)
1978       Если (commandThread->m_restartJob)
1980         Вызывает ::CloseHandle(commandThread->m_restartJob)
1981         Записывает в commandThread->m_restartJob значение nullptr
1983         Вызывает commandThread->m_restartCS.Leave()
1985         Вызывает LC_LOG_USER("---------- Restarting finished ----------")
1991       Иначе
1993         Вызывает commandThread->m_restartCS.Leave()
1994         Вызывает LC_LOG_USER("---------- Restarting finished ----------")
2002 Вызывает pipe->SendCommandAndWaitForAck(commands::RegisterProcessFinished { registeredSuccessfully }, nullptr, 0u)
2005 Возвращает true
```

<a id="sym-994070"></a>

## ServerCommandThread::actions::EnableModules::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 2009 · function

```
bool ServerCommandThread::actions::EnableModules::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void * payload,size_t payloadSize)
```

Границы Ctags · строки 2009–2115

```
2011 Вызывает pipe->SendAck()
2015 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
2019 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
2021 Объявляет — telemetry::Scope moduleLoadingScope("Module loading");
2024 Вызывает AddVirtualDrive()
2026 Объявляет — scheduler::TaskBase* rootTask = scheduler::CreateEmptyTask();
2027 Объявляет — types::vector<scheduler::Task<LiveModule*>*> loadModuleTasks;
2029 Объявляет — const unsigned int moduleCount = command->moduleCount;
2030 Вызывает loadModuleTasks.reserve(moduleCount)
2032 Объявляет — memoryStream::Reader payloadStream(payload, payloadSize);
2033 Цикл — for (unsigned int i = 0u; i < moduleCount; ++i)
2035   Объявляет — const commands::ModuleData moduleData = payloadStream.Read<commands::ModuleData>();
2036   Объявляет — scheduler::Task<LiveModule*>* task = commandThread->LoadModule(command->processId, moduleData.base, moduleData.path, rootTask);
2039   Если (task)
2041     Вызывает loadModuleTasks.push_back(task)
2046 Вызывает scheduler::RunTask(rootTask)
2047 Вызывает scheduler::WaitForTask(rootTask)
2049 Объявляет — const size_t loadModuleTaskCount = loadModuleTasks.size();
2050 Вызывает commandThread->m_liveModules.reserve(loadModuleTaskCount)
2052 Объявляет — size_t loadedTranslationUnits = 0u;
2055 Цикл — for (size_t i = 0u; i < loadModuleTaskCount; ++i)
2057   Объявляет — scheduler::Task<LiveModule*>* task = loadModuleTasks[i];
2058   Объявляет — LiveModule* liveModule = task->GetResult();
2060   Вызывает commandThread->m_liveModules.push_back(liveModule)
2063   Вызывает liveModule->UpdateDirectoryCache(commandThread->m_directoryCache)
2066   Обновляет loadedTranslationUnits операцией += с liveModule->GetCompilandDatabase()->compilands.size()
2069 Вызывает scheduler::DestroyTasks(loadModuleTasks)
2070 Вызывает scheduler::DestroyTask(rootTask)
2074 Операция — LC_LOG_INDENT_TELEMETRY
2075 Вызывает g_symbolAllocator.PrintStats()
2076 Вызывает g_immutableStringAllocator.PrintStats()
2077 Вызывает g_contributionAllocator.PrintStats()
2078 Вызывает g_compilandAllocator.PrintStats()
2079 Вызывает g_dependencyAllocator.PrintStats()
2083 Если (+commandThread->m_compileThread == nullptr || Thread::Current::GetId() != Thread::GetId(commandThread->m_compileThread))
2085   Если (loadModuleTaskCount > 0u)
2087     Вызывает LC_SUCCESS_USER("Loaded %zu module(s) (%.3fs, %zu translation units)", loadModuleTaskCount, moduleLoadingScope.ReadSeconds(), loadedTranslationUnits)
2094   Объявляет — static bool showedOnce = false;
2095   Если (!showedOnce)
2097     Записывает в showedOnce значение true
2098     Объявляет — const int shortcut = appSettings::g_compileShortcut->GetValue();
2099     Объявляет — const std::wstring& shortcutText = shortcut::ConvertShortcutToText(shortcut);
2100     Вызывает LC_SUCCESS_USER("Live coding ready - Save changes and press %S to re-compile code", shortcutText.c_str())
2107 Вызывает RemoveVirtualDrive()
2110 Вызывает pipe->SendCommandAndWaitForAck(commands::EnableModulesFinished { command->token }, nullptr, 0u)
2114 Возвращает true
```

<a id="sym-994071"></a>

## ServerCommandThread::actions::EnableModulesEx::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 2118 · function

```
bool ServerCommandThread::actions::EnableModulesEx::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void * payload,size_t payloadSize)
```

Границы Ctags · строки 2118–2269

```
2120 Вызывает pipe->SendAck()
2122 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
2126 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
2128 Объявляет — telemetry::Scope moduleLoadingScope("Module loading ex");
2131 Объявляет — LiveProcess* liveProcess = nullptr;
2132 Перебор — for (LiveProcess* process : commandThread->m_liveProcesses)
2134   Если (process->GetProcessId() == command->processId)
2136     Записывает в liveProcess значение process
2137     Выходит из ближайшего цикла или switch — break;
2142 Вызывает AddVirtualDrive()
2144 Объявляет — scheduler::TaskBase* rootTask = scheduler::CreateEmptyTask();
2145 Объявляет — types::vector<scheduler::Task<LiveModule*>*> loadModuleTasks;
2147 Объявляет — const unsigned int moduleCount = command->moduleCount;
2148 Вызывает loadModuleTasks.reserve(moduleCount)
2150 Объявляет — memoryStream::Reader payloadStream(payload, payloadSize);
2151 Цикл — for (unsigned int i = 0u; i < moduleCount; ++i)
2153   Объявляет — const commands::ModuleData moduleData = payloadStream.Read<commands::ModuleData>();
2154   Объявляет — scheduler::Task<LiveModule*>* task = commandThread->LoadModule(command->processId, moduleData.base, moduleData.path, rootTask);
2157   Если (task)
2159     Вызывает loadModuleTasks.push_back(task)
2163 Объявляет — const unsigned int lazyModuleCount = command->lazyLoadModuleCount;
2164 Объявляет — unsigned int loadedLazyModules = 0;
2165 Цикл — for (unsigned int i = 0u; i < lazyModuleCount; ++i)
2167   Объявляет — const commands::ModuleData moduleData = payloadStream.Read<commands::ModuleData>();
2170   Объявляет — bool isEnabled = false;
2171   Объявляет — const std::wstring modulePath = Filesystem::NormalizePath(moduleData.path).GetString();
2172   Перебор — for (LiveModule* module : commandThread->m_liveModules)
2174     Если (module->GetModuleName() == modulePath)
2176       Объявляет — scheduler::Task<LiveModule*>* task = commandThread->LoadModule(command->processId, moduleData.base, moduleData.path, rootTask);
2177       Если (task)
2179         Вызывает loadModuleTasks.push_back(task)
2181       Записывает в isEnabled значение true
2182       Выходит из ближайшего цикла или switch — break;
2186   Если (!isEnabled && liveProcess != nullptr)
2188     Вызывает liveProcess->AddLazyLoadedModule(modulePath, static_cast<Windows::HMODULE>(moduleData.base))
2189     Вызывает LC_LOG_DEV("Registered module %S for lazy-loading", modulePath.c_str())
2190     Операция — ++loadedLazyModules
2194 Объявляет — const unsigned int reservedPagesCount = command->reservedPagesCount;
2195 Цикл — for (unsigned int i = 0u; i < reservedPagesCount; ++i)
2197   Объявляет — const uintptr_t page = payloadStream.Read<uintptr_t>();
2198   Если (liveProcess != nullptr)
2200     Вызывает liveProcess->AddPage(reinterpret_cast<void*>(page))
2205 Вызывает scheduler::RunTask(rootTask)
2206 Вызывает scheduler::WaitForTask(rootTask)
2208 Объявляет — const size_t loadModuleTaskCount = loadModuleTasks.size();
2209 Вызывает commandThread->m_liveModules.reserve(loadModuleTaskCount)
2211 Объявляет — size_t loadedTranslationUnits = 0u;
2214 Цикл — for (size_t i = 0u; i < loadModuleTaskCount; ++i)
2216   Объявляет — scheduler::Task<LiveModule*>* task = loadModuleTasks[i];
2217   Объявляет — LiveModule* liveModule = task->GetResult();
2219   Вызывает commandThread->m_liveModules.push_back(liveModule)
2222   Вызывает liveModule->UpdateDirectoryCache(commandThread->m_directoryCache)
2225   Обновляет loadedTranslationUnits операцией += с liveModule->GetCompilandDatabase()->compilands.size()
2228 Вызывает scheduler::DestroyTasks(loadModuleTasks)
2229 Вызывает scheduler::DestroyTask(rootTask)
2233 Операция — LC_LOG_INDENT_TELEMETRY
2234 Вызывает g_symbolAllocator.PrintStats()
2235 Вызывает g_immutableStringAllocator.PrintStats()
2236 Вызывает g_contributionAllocator.PrintStats()
2237 Вызывает g_compilandAllocator.PrintStats()
2238 Вызывает g_dependencyAllocator.PrintStats()
2241 Если (+commandThread->m_compileThread == nullptr || Thread::Current::GetId() != Thread::GetId(commandThread->m_compileThread))
2243   Если (loadModuleTaskCount > 0u)
2245     Вызывает LC_SUCCESS_USER("Loaded %zu module(s), %u lazy load module(s), and %u reserved page ranges (%.3fs, %zu translation units)", loadModuleTaskCount, loadedLazyModules, reservedPagesCount, moduleLoadingScope.ReadSeconds(), loadedTranslationUnits)
2251   Объявляет — static bool showedOnce = false;
2252   Если (!showedOnce)
2254     Записывает в showedOnce значение true
2255     Объявляет — const int shortcut = appSettings::g_compileShortcut->GetValue();
2256     Объявляет — const std::wstring& shortcutText = shortcut::ConvertShortcutToText(shortcut);
2257     Вызывает LC_SUCCESS_USER("Live coding ready - Save changes and press %S to re-compile code", shortcutText.c_str())
2263 Вызывает RemoveVirtualDrive()
2266 Вызывает pipe->SendCommandAndWaitForAck(commands::EnableModulesFinished{ command->token }, nullptr, 0u)
2268 Возвращает true
```

<a id="sym-994072"></a>

## ServerCommandThread::actions::DisableModules::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 2272 · function

```
bool ServerCommandThread::actions::DisableModules::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void * payload,size_t payloadSize)
```

Границы Ctags · строки 2272–2310

```
2274 Вызывает pipe->SendAck()
2278 Объявляет — ServerCommandThread* commandThread = static_cast<ServerCommandThread*>(context);
2282 Объявляет — CriticalSection::ScopedLock lock(&commandThread->m_actionCS);
2284 Объявляет — telemetry::Scope moduleUnloadingScope("Module unloading");
2286 Объявляет — unsigned int unloadedModules = 0u;
2287 Объявляет — const unsigned int moduleCount = command->moduleCount;
2288 Объявляет — memoryStream::Reader payloadStream(payload, payloadSize);
2289 Цикл — for (unsigned int i = 0u; i < moduleCount; ++i)
2291   Объявляет — const commands::ModuleData moduleData = payloadStream.Read<commands::ModuleData>();
2292   Объявляет — const bool success = commandThread->UnloadModule(command->processId, moduleData.path);
2293   Если (success)
2295     Операция — ++unloadedModules
2299 Если (unloadedModules > 0u)
2301   Вызывает LC_SUCCESS_USER("Unloaded %u module(s) (%.3fs)", unloadedModules, moduleUnloadingScope.ReadSeconds())
2305 Вызывает pipe->SendCommandAndWaitForAck(commands::DisableModulesFinished { command->token }, nullptr, 0u)
2309 Возвращает true
```

<a id="sym-994073"></a>

## ServerCommandThread::actions::ApplySettingBool::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 2313 · function

```
bool ServerCommandThread::actions::ApplySettingBool::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 2313–2320

```
2315 Вызывает pipe->SendAck()
2317 Вызывает appSettings::ApplySettingBool(command->settingName, (command->settingValue == 0) ? false : true)
2319 Возвращает true
```

<a id="sym-994074"></a>

## ServerCommandThread::actions::ApplySettingInt::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 2323 · function

```
bool ServerCommandThread::actions::ApplySettingInt::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 2323–2330

```
2325 Вызывает pipe->SendAck()
2327 Вызывает appSettings::ApplySettingInt(command->settingName, command->settingValue)
2329 Возвращает true
```

<a id="sym-994075"></a>

## ServerCommandThread::actions::ApplySettingString::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.cpp, строка 2333 · function

```
bool ServerCommandThread::actions::ApplySettingString::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 2333–2340

```
2335 Вызывает pipe->SendAck()
2337 Вызывает appSettings::ApplySettingString(command->settingName, command->settingValue)
2339 Возвращает true
```

<a id="sym-994076"></a>

## ServerCommandThread::ServerCommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 33 · prototype

```
ServerCommandThread::ServerCommandThread(MainFrame * mainFrame,const wchar_t * const processGroupName,RunMode::Enum runMode)
```

[Разбор связанной реализации](symbols-0995.md#sym-994026)

<a id="sym-994077"></a>

## ServerCommandThread::~ServerCommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 34 · prototype

```
ServerCommandThread::~ServerCommandThread(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994027)

<a id="sym-994078"></a>

## ServerCommandThread::RestartTargets

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 36 · prototype

```
void ServerCommandThread::RestartTargets(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994028)

<a id="sym-994079"></a>

## ServerCommandThread::CompileChanges

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 37 · prototype

```
void ServerCommandThread::CompileChanges(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994029)

<a id="sym-994080"></a>

## ServerCommandThread::GetProcessImagePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 39 · prototype

```
std::wstring ServerCommandThread::GetProcessImagePath(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994030)

<a id="sym-994081"></a>

## ServerCommandThread::HasReinstancingProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 42 · prototype

```
bool ServerCommandThread::HasReinstancingProcess()
```

[Разбор связанной реализации](symbols-0995.md#sym-994037)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-994082"></a>

## ServerCommandThread::ShowCompileFinishNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 46 · prototype

```
bool ServerCommandThread::ShowCompileFinishNotification()
```

[Разбор связанной реализации](symbols-0995.md#sym-994038)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-994083"></a>

## ServerCommandThread::LoadModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 50 · prototype

```
scheduler::Task<LiveModule * > * ServerCommandThread::LoadModule(Process::Id processId,void * moduleBase,const wchar_t * modulePath,scheduler::TaskBase * taskRoot)
```

[Разбор связанной реализации](symbols-0995.md#sym-994031)

<a id="sym-994084"></a>

## ServerCommandThread::UnloadModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 51 · prototype

```
bool ServerCommandThread::UnloadModule(Process::Id processId,const wchar_t * modulePath)
```

[Разбор связанной реализации](symbols-0995.md#sym-994033)

<a id="sym-994085"></a>

## ServerCommandThread::PrewarmCompilerEnvironmentCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 53 · prototype

```
void ServerCommandThread::PrewarmCompilerEnvironmentCache(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994034)

<a id="sym-994086"></a>

## ServerCommandThread::ServerThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 55 · prototype

```
Thread::ReturnValue ServerCommandThread::ServerThread(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994036)

<a id="sym-994087"></a>

## ServerCommandThread::CompileThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 56 · prototype

```
Thread::ReturnValue ServerCommandThread::CompileThread(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994050)

<a id="sym-994088"></a>

## ServerCommandThread::CallPrecompileHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 59 · prototype

```
void ServerCommandThread::CallPrecompileHooks(bool didAllProcessesMakeProgress)
```

[Разбор связанной реализации](symbols-0995.md#sym-994048)

Комментарий исходника

```
BEGIN EPIC MOD - Add the ability for pre and post compile notifications
```

<a id="sym-994089"></a>

## ServerCommandThread::CallPostcompileHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 60 · prototype

```
void ServerCommandThread::CallPostcompileHooks(bool didAllProcessesMakeProgress,commands::PostCompileResult postCompileResult)
```

[Разбор связанной реализации](symbols-0995.md#sym-994049)

<a id="sym-994090"></a>

## ServerCommandThread::CommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 73 · prototype

```
Thread::ReturnValue ServerCommandThread::CommandThread(DuplexPipeServer * pipe,Event * readyEvent)
```

[Разбор связанной реализации](symbols-0995.md#sym-994051)

<a id="sym-994091"></a>

## ServerCommandThread::ExceptionCommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 74 · prototype

```
Thread::ReturnValue ServerCommandThread::ExceptionCommandThread(DuplexPipeServer * exceptionPipe)
```

[Разбор связанной реализации](symbols-0995.md#sym-994052)

<a id="sym-994092"></a>

## ServerCommandThread::RemoveCommandThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 76 · prototype

```
void ServerCommandThread::RemoveCommandThread(const DuplexPipe * pipe)
```

[Разбор связанной реализации](symbols-0995.md#sym-994053)

<a id="sym-994093"></a>

## ServerCommandThread::FindProcessById

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 78 · prototype

```
LiveProcess * ServerCommandThread::FindProcessById(Process::Id processId)
```

[Разбор связанной реализации](symbols-0995.md#sym-994054)

<a id="sym-994094"></a>

## ServerCommandThread::CompileChanges

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 81 · prototype

```
void ServerCommandThread::CompileChanges(bool didAllProcessesMakeProgress,commands::PostCompileResult & postCompileResult)
```

[Разбор связанной реализации](symbols-0995.md#sym-994047)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-994095"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 94 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(TriggerRecompile)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994096"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 95 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(TriggerRestart)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994097"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 96 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(LogMessage)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994098"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 97 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(BuildPatch)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994099"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 98 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(HandleException)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994100"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 99 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(ReadyForCompilation)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994101"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 100 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(DisconnectClient)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994102"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 101 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(RegisterProcess)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994103"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 103 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(EnableModules)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994104"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 104 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(DisableModules)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994105"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 106 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(ApplySettingBool)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994106"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 107 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(ApplySettingInt)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994107"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 108 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(ApplySettingString)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994108"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 111 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(ShowConsole)
```

[Одноимённые определения макроса](macros.md#macro-225)

Комментарий исходника

```
BEGIN EPIC MOD - Adding ShowConsole command
```

<a id="sym-994109"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 115 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(SetVisible)
```

[Одноимённые определения макроса](macros.md#macro-225)

Комментарий исходника

```
BEGIN EPIC MOD - Adding ShowConsole command
```

<a id="sym-994110"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 119 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(SetActive)
```

[Одноимённые определения макроса](macros.md#macro-225)

Комментарий исходника

```
BEGIN EPIC MOD - Adding SetActive command
```

<a id="sym-994111"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 123 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(SetBuildArguments)
```

[Одноимённые определения макроса](macros.md#macro-225)

Комментарий исходника

```
BEGIN EPIC MOD - Adding SetBuildArguments command
```

<a id="sym-994112"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 127 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(EnableLazyLoadedModule)
```

[Одноимённые определения макроса](macros.md#macro-225)

Комментарий исходника

```
BEGIN EPIC MOD - Adding support for lazy-loading modules
```

<a id="sym-994113"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 128 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(FinishedLazyLoadingModules)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-994114"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 132 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(SetReinstancingFlow)
```

[Одноимённые определения макроса](macros.md#macro-225)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-994115"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 136 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(DisableCompileFinishNotification)
```

[Одноимённые определения макроса](macros.md#macro-225)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-994116"></a>

## ServerCommandThread::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 140 · prototype

```
ServerCommandThread::actions::DECLARE_ACTION(EnableModulesEx)
```

[Одноимённые определения макроса](macros.md#macro-225)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-994117"></a>

## ServerCommandThread::EnableRequiredModules

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ServerCommandThread.h, строка 187 · prototype

```
bool ServerCommandThread::EnableRequiredModules(const TArray<FString> & RequiredModules)
```

[Разбор связанной реализации](symbols-0995.md#sym-994046)

Комментарий исходника

```
BEGIN EPIC MOD - Lazy loading modules
```

<a id="sym-994118"></a>

## __anonb2378e8a0111::LoadSetting

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 20 · function

```
UINT __anonb2378e8a0111::LoadSetting(const wchar_t * group,const wchar_t * name,int initialValue)
```

AST · строки 20–53

```
23 Ветка препроцессора — #if 1
24   Возвращает initialValue
25   Ветка препроцессора — #else
27     Объявляет — const std::wstring& projectSettingsPath = appSettings::GetProjectSettingsPath();
28     Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(projectSettingsPath.c_str());
29     Если (Filesystem::DoesExist(attributes))
32       Объявляет — const UINT ILLEGAL_VALUE = static_cast<UINT>(-1);
33       Объявляет — const UINT value = ::GetPrivateProfileIntW(group, name, ILLEGAL_VALUE, projectSettingsPath.c_str());
34       Если (value != ILLEGAL_VALUE)
36         Операция — ++g_projectSettingsLoaded
39         Возвращает value
43     Операция — ++g_userSettingsLoaded
47     Объявляет — const std::wstring& userSettingsPath = appSettings::GetUserSettingsPath();
48     Объявляет — const UINT value = ::GetPrivateProfileIntW(group, name, initialValue, userSettingsPath.c_str());
50     Возвращает value
```

<a id="sym-994119"></a>

## __anonb2378e8a0111::LoadSetting

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 56 · function

```
std::wstring __anonb2378e8a0111::LoadSetting(const wchar_t * group,const wchar_t * name,const wchar_t * initialValue)
```

AST · строки 56–92

```
59 Ветка препроцессора — #if 1
60   Возвращает initialValue
61   Ветка препроцессора — #else
63     Объявляет — const std::wstring& projectSettingsPath = appSettings::GetProjectSettingsPath();
64     Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(projectSettingsPath.c_str());
65     Если (Filesystem::DoesExist(attributes))
68       Объявляет — const wchar_t* ILLEGAL_VALUE = L"__ILLEGAL_STRING__";
70       Объявляет — wchar_t value[MAX_PATH] = {};
71       Вызывает ::GetPrivateProfileStringW(group, name, ILLEGAL_VALUE, value, MAX_PATH, projectSettingsPath.c_str())
72       Если (!string::Matches(value, ILLEGAL_VALUE))
74         Операция — ++g_projectSettingsLoaded
77         Возвращает std::wstring(value)
81     Операция — ++g_userSettingsLoaded
85     Объявляет — const std::wstring& userSettingsPath = appSettings::GetUserSettingsPath();
86     Объявляет — wchar_t value[MAX_PATH] = {};
87     Вызывает ::GetPrivateProfileStringW(group, name, initialValue, value, MAX_PATH, userSettingsPath.c_str())
89     Возвращает std::wstring(value)
```

<a id="sym-994120"></a>

## settings::GetLoadedUserSettingsCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 96 · function

```
unsigned int settings::GetLoadedUserSettingsCount(void)
```

AST · строки 96–99

```
98 Возвращает g_userSettingsLoaded
```

<a id="sym-994121"></a>

## settings::GetLoadedProjectSettingsCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 102 · function

```
unsigned int settings::GetLoadedProjectSettingsCount(void)
```

AST · строки 102–105

```
104 Возвращает g_projectSettingsLoaded
```

<a id="sym-994122"></a>

## Setting::Setting

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 108 · function

```
Setting::Setting(Type::Enum type)
```

AST · строки 108–111

```
109 Инициализирует — : m_type(type)
110 Пустое тело функции.
```

<a id="sym-994123"></a>

## Setting::GetType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 114 · function

```
Setting::Type::Enum Setting::GetType(void) const
```

AST · строки 114–117

```
116 Возвращает m_type
```

<a id="sym-994124"></a>

## SettingBool::SettingBool

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 120 · function

```
SettingBool::SettingBool(const wchar_t * group,const wchar_t * name,const wchar_t * shortDescription,const wchar_t * description,bool initialValue)
```

AST · строки 120–137

```
121 Инициализирует — : Setting(Type::BOOLEAN) , m_group(group) , m_name(name) , m_shortDescription(shortDescription) , m_description(description) , m_value(initialValue) , m_previousValue(initialValue) , m_initialValue(initialValue)
130 Объявляет — const UINT value = LoadSetting(m_group, m_name, initialValue);
133 Вызывает SetValue(value != 0u)
136 Записывает в m_initialValue значение m_value
```

<a id="sym-994125"></a>

## SettingBool::SetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 140 · function

```
void SettingBool::SetValue(bool value)
```

AST · строки 140–147

```
142 Вызывает SetValueWithoutSaving(value)
145 Объявляет — const std::wstring& iniPath = appSettings::GetUserSettingsPath();
146 Вызывает ::WritePrivateProfileStringW(m_group, m_name, std::to_wstring(m_value).c_str(), iniPath.c_str())
```

<a id="sym-994126"></a>

## SettingBool::SetValueWithoutSaving

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 150 · function

```
void SettingBool::SetValueWithoutSaving(bool value)
```

AST · строки 150–154

```
152 Записывает в m_previousValue значение m_value
153 Записывает в m_value значение value
```

<a id="sym-994127"></a>

## SettingBool::GetName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 157 · function

```
const wchar_t * SettingBool::GetName(void) const
```

AST · строки 157–160

```
159 Возвращает m_name
```

<a id="sym-994128"></a>

## SettingBool::GetShortDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 163 · function

```
const wchar_t * SettingBool::GetShortDescription(void) const
```

AST · строки 163–166

```
165 Возвращает m_shortDescription
```

<a id="sym-994129"></a>

## SettingBool::GetDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 169 · function

```
const wchar_t * SettingBool::GetDescription(void) const
```

AST · строки 169–172

```
171 Возвращает m_description
```

<a id="sym-994130"></a>

## SettingBool::GetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 175 · function

```
bool SettingBool::GetValue(void) const
```

AST · строки 175–178

```
177 Возвращает m_value
```

<a id="sym-994131"></a>

## SettingBool::GetPreviousValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 181 · function

```
bool SettingBool::GetPreviousValue(void) const
```

AST · строки 181–184

```
183 Возвращает m_previousValue
```

<a id="sym-994132"></a>

## SettingBool::GetInitialValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 187 · function

```
bool SettingBool::GetInitialValue(void) const
```

AST · строки 187–190

```
189 Возвращает m_initialValue
```

<a id="sym-994133"></a>

## SettingInt::SettingInt

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 193 · function

```
SettingInt::SettingInt(const wchar_t * group,const wchar_t * name,const wchar_t * shortDescription,const wchar_t * description,int initialValue)
```

AST · строки 193–210

```
194 Инициализирует — : Setting(Type::INTEGER) , m_group(group) , m_name(name) , m_shortDescription(shortDescription) , m_description(description) , m_value(initialValue) , m_previousValue(initialValue) , m_initialValue(initialValue)
203 Объявляет — const UINT value = LoadSetting(m_group, m_name, initialValue);
206 Вызывает SetValue(static_cast<int>(value))
209 Записывает в m_initialValue значение m_value
```

<a id="sym-994134"></a>

## SettingInt::SetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 213 · function

```
void SettingInt::SetValue(int value)
```

AST · строки 213–220

```
215 Вызывает SetValueWithoutSaving(value)
218 Объявляет — const std::wstring& iniPath = appSettings::GetUserSettingsPath();
219 Вызывает ::WritePrivateProfileStringW(m_group, m_name, std::to_wstring(m_value).c_str(), iniPath.c_str())
```

<a id="sym-994135"></a>

## SettingInt::SetValueWithoutSaving

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 223 · function

```
void SettingInt::SetValueWithoutSaving(int value)
```

AST · строки 223–227

```
225 Записывает в m_previousValue значение m_value
226 Записывает в m_value значение value
```

<a id="sym-994136"></a>

## SettingInt::GetName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 230 · function

```
const wchar_t * SettingInt::GetName(void) const
```

AST · строки 230–233

```
232 Возвращает m_name
```

<a id="sym-994137"></a>

## SettingInt::GetShortDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 236 · function

```
const wchar_t * SettingInt::GetShortDescription(void) const
```

AST · строки 236–239

```
238 Возвращает m_shortDescription
```

<a id="sym-994138"></a>

## SettingInt::GetDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 242 · function

```
const wchar_t * SettingInt::GetDescription(void) const
```

AST · строки 242–245

```
244 Возвращает m_description
```

<a id="sym-994139"></a>

## SettingInt::GetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 248 · function

```
int SettingInt::GetValue(void) const
```

AST · строки 248–251

```
250 Возвращает m_value
```

<a id="sym-994140"></a>

## SettingInt::GetPreviousValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 254 · function

```
int SettingInt::GetPreviousValue(void) const
```

AST · строки 254–257

```
256 Возвращает m_previousValue
```

<a id="sym-994141"></a>

## SettingInt::GetInitialValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 260 · function

```
int SettingInt::GetInitialValue(void) const
```

AST · строки 260–263

```
262 Возвращает m_initialValue
```

<a id="sym-994142"></a>

## SettingString::SettingString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 266 · function

```
SettingString::SettingString(const wchar_t * group,const wchar_t * name,const wchar_t * shortDescription,const wchar_t * description,const wchar_t * initialValue)
```

AST · строки 266–279

```
267 Инициализирует — : Setting(Type::STRING) , m_group(group) , m_name(name) , m_shortDescription(shortDescription) , m_description(description) , m_value(initialValue) , m_previousValue(initialValue)
275 Объявляет — const std::wstring value = LoadSetting(m_group, m_name, initialValue);
278 Вызывает SetValue(value.c_str())
```

<a id="sym-994143"></a>

## SettingString::SetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 282 · function

```
void SettingString::SetValue(const wchar_t * value)
```

AST · строки 282–289

```
284 Вызывает SetValueWithoutSaving(value)
287 Объявляет — const std::wstring& iniPath = appSettings::GetUserSettingsPath();
288 Вызывает ::WritePrivateProfileStringW(m_group, m_name, value, iniPath.c_str())
```

<a id="sym-994144"></a>

## SettingString::SetValueWithoutSaving

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 292 · function

```
void SettingString::SetValueWithoutSaving(const wchar_t * value)
```

AST · строки 292–296

```
294 Записывает в m_previousValue значение m_value
295 Записывает в m_value значение value
```

<a id="sym-994145"></a>

## SettingString::GetName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 299 · function

```
const wchar_t * SettingString::GetName(void) const
```

AST · строки 299–302

```
301 Возвращает m_name
```

<a id="sym-994146"></a>

## SettingString::GetShortDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 305 · function

```
const wchar_t * SettingString::GetShortDescription(void) const
```

AST · строки 305–308

```
307 Возвращает m_shortDescription
```

<a id="sym-994147"></a>

## SettingString::GetDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 311 · function

```
const wchar_t * SettingString::GetDescription(void) const
```

AST · строки 311–314

```
313 Возвращает m_description
```

<a id="sym-994148"></a>

## SettingString::GetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 317 · function

```
const wchar_t * SettingString::GetValue(void) const
```

Возвращает результат m_value.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает m_value.c_str()
```

<a id="sym-994149"></a>

## SettingString::GetPreviousValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 323 · function

```
const wchar_t * SettingString::GetPreviousValue(void) const
```

Возвращает результат m_previousValue.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает m_previousValue.c_str()
```

<a id="sym-994150"></a>

## SettingIntProxy::SettingIntProxy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 329 · function

```
SettingIntProxy::SettingIntProxy(SettingInt * setting)
```

AST · строки 329–333

```
330 Инициализирует — : Setting(Type::INTEGER_PROXY) , m_setting(setting)
332 Пустое тело функции.
```

<a id="sym-994151"></a>

## SettingIntProxy::AddMapping

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 336 · function

```
SettingIntProxy & SettingIntProxy::AddMapping(const wchar_t * str,int value)
```

Границы Ctags · строки 336–340

```
338 Вызывает m_mappings.emplace_back(Mapping { str, value })
339 Возвращает *this
```

<a id="sym-994152"></a>

## SettingIntProxy::MapIntToString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 343 · function

```
const wchar_t * SettingIntProxy::MapIntToString(int value) const
```

AST · строки 343–355

```
345 Объявляет — const size_t count = m_mappings.size();
346 Цикл — for (size_t i = 0u; i < count; ++i)
348   Если (m_mappings[i].value == value)
350     Возвращает m_mappings[i].str.c_str()
354 Возвращает L""
```

<a id="sym-994153"></a>

## SettingIntProxy::MapStringToInt

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 358 · function

```
int SettingIntProxy::MapStringToInt(const wchar_t * str) const
```

AST · строки 358–370

```
360 Объявляет — const size_t count = m_mappings.size();
361 Цикл — for (size_t i = 0u; i < count; ++i)
363   Если (wcscmp(m_mappings[i].str.c_str(), str) == 0)
365     Возвращает m_mappings[i].value
369 Возвращает -1
```

<a id="sym-994154"></a>

## SettingIntProxy::GetSetting

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 373 · function

```
SettingInt * SettingIntProxy::GetSetting(void)
```

AST · строки 373–376

```
375 Возвращает m_setting
```

<a id="sym-994155"></a>

## SettingIntProxy::GetMappingCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 379 · function

```
size_t SettingIntProxy::GetMappingCount(void) const
```

Возвращает результат m_mappings.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает m_mappings.size()
```

<a id="sym-994156"></a>

## SettingIntProxy::GetMappingString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 385 · function

```
const wchar_t * SettingIntProxy::GetMappingString(size_t index) const
```

AST · строки 385–388

```
387 Возвращает m_mappings[index].str.c_str()
```

<a id="sym-994157"></a>

## SettingIntProxy::GetMappingInt

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 391 · function

```
int SettingIntProxy::GetMappingInt(size_t index) const
```

AST · строки 391–394

```
393 Возвращает m_mappings[index].value
```

<a id="sym-994158"></a>

## SettingShortcut::SettingShortcut

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 397 · function

```
SettingShortcut::SettingShortcut(const wchar_t * group,const wchar_t * name,const wchar_t * shortDescription,const wchar_t * description,int initialValue)
```

AST · строки 397–409

```
398 Инициализирует — : Setting(Type::SHORTCUT) , m_group(group) , m_name(name) , m_shortDescription(shortDescription) , m_description(description) , m_value(initialValue)
405 Объявляет — const UINT value = LoadSetting(m_group, m_name, initialValue);
408 Вызывает SetValue(static_cast<int>(value))
```

<a id="sym-994159"></a>

## SettingShortcut::SetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 412 · function

```
void SettingShortcut::SetValue(int value)
```

AST · строки 412–419

```
414 Вызывает SetValueWithoutSaving(value)
417 Объявляет — const std::wstring& iniPath = appSettings::GetUserSettingsPath();
418 Вызывает ::WritePrivateProfileStringW(m_group, m_name, std::to_wstring(m_value).c_str(), iniPath.c_str())
```

<a id="sym-994160"></a>

## SettingShortcut::SetValueWithoutSaving

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 422 · function

```
void SettingShortcut::SetValueWithoutSaving(int value)
```

Выполняет присваивание m_value из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 422–425

```
424 Записывает в m_value значение value
```

<a id="sym-994161"></a>

## SettingShortcut::GetName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 428 · function

```
const wchar_t * SettingShortcut::GetName(void) const
```

AST · строки 428–431

```
430 Возвращает m_name
```

<a id="sym-994162"></a>

## SettingShortcut::GetShortDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 434 · function

```
const wchar_t * SettingShortcut::GetShortDescription(void) const
```

AST · строки 434–437

```
436 Возвращает m_shortDescription
```

<a id="sym-994163"></a>

## SettingShortcut::GetDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 440 · function

```
const wchar_t * SettingShortcut::GetDescription(void) const
```

AST · строки 440–443

```
442 Возвращает m_description
```

<a id="sym-994164"></a>

## SettingShortcut::GetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.cpp, строка 446 · function

```
int SettingShortcut::GetValue(void) const
```

AST · строки 446–449

```
448 Возвращает m_value
```

<a id="sym-994165"></a>

## settings::GetLoadedUserSettingsCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 15 · prototype

```
unsigned int settings::GetLoadedUserSettingsCount(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994120)

<a id="sym-994166"></a>

## settings::GetLoadedProjectSettingsCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 16 · prototype

```
unsigned int settings::GetLoadedProjectSettingsCount(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994121)

<a id="sym-994167"></a>

## Setting::Setting

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 36 · prototype

```
Setting::Setting(Type::Enum type)
```

[Разбор связанной реализации](symbols-0995.md#sym-994122)

<a id="sym-994168"></a>

## Setting::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 37 · prototype

```
Setting::LC_DISABLE_COPY(Setting)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994169"></a>

## Setting::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 38 · prototype

```
Setting::LC_DISABLE_ASSIGNMENT(Setting)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994170"></a>

## Setting::GetType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 40 · prototype

```
Type::Enum Setting::GetType(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994123)

<a id="sym-994171"></a>

## SettingBool::SettingBool

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 51 · prototype

```
SettingBool::SettingBool(const wchar_t * group,const wchar_t * name,const wchar_t * shortDescription,const wchar_t * description,bool initialValue)
```

[Разбор связанной реализации](symbols-0995.md#sym-994124)

<a id="sym-994172"></a>

## SettingBool::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 52 · prototype

```
SettingBool::LC_DISABLE_COPY(SettingBool)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994173"></a>

## SettingBool::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 53 · prototype

```
SettingBool::LC_DISABLE_ASSIGNMENT(SettingBool)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994174"></a>

## SettingBool::SetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 55 · prototype

```
void SettingBool::SetValue(bool value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994125)

<a id="sym-994175"></a>

## SettingBool::SetValueWithoutSaving

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 56 · prototype

```
void SettingBool::SetValueWithoutSaving(bool value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994126)

<a id="sym-994176"></a>

## SettingBool::GetName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 58 · prototype

```
const wchar_t * SettingBool::GetName(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994127)

<a id="sym-994177"></a>

## SettingBool::GetShortDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 59 · prototype

```
const wchar_t * SettingBool::GetShortDescription(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994128)

<a id="sym-994178"></a>

## SettingBool::GetDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 60 · prototype

```
const wchar_t * SettingBool::GetDescription(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994129)

<a id="sym-994179"></a>

## SettingBool::GetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 61 · prototype

```
bool SettingBool::GetValue(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994130)

<a id="sym-994180"></a>

## SettingBool::GetPreviousValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 62 · prototype

```
bool SettingBool::GetPreviousValue(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994131)

<a id="sym-994181"></a>

## SettingBool::GetInitialValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 63 · prototype

```
bool SettingBool::GetInitialValue(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994132)

<a id="sym-994182"></a>

## SettingInt::SettingInt

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 79 · prototype

```
SettingInt::SettingInt(const wchar_t * group,const wchar_t * name,const wchar_t * shortDescription,const wchar_t * description,int initialValue)
```

[Разбор связанной реализации](symbols-0995.md#sym-994133)

<a id="sym-994183"></a>

## SettingInt::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 80 · prototype

```
SettingInt::LC_DISABLE_COPY(SettingInt)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994184"></a>

## SettingInt::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 81 · prototype

```
SettingInt::LC_DISABLE_ASSIGNMENT(SettingInt)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994185"></a>

## SettingInt::SetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 83 · prototype

```
void SettingInt::SetValue(int value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994134)

<a id="sym-994186"></a>

## SettingInt::SetValueWithoutSaving

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 84 · prototype

```
void SettingInt::SetValueWithoutSaving(int value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994135)

<a id="sym-994187"></a>

## SettingInt::GetName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 86 · prototype

```
const wchar_t * SettingInt::GetName(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994136)

<a id="sym-994188"></a>

## SettingInt::GetShortDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 87 · prototype

```
const wchar_t * SettingInt::GetShortDescription(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994137)

<a id="sym-994189"></a>

## SettingInt::GetDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 88 · prototype

```
const wchar_t * SettingInt::GetDescription(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994138)

<a id="sym-994190"></a>

## SettingInt::GetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 89 · prototype

```
int SettingInt::GetValue(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994139)

<a id="sym-994191"></a>

## SettingInt::GetPreviousValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 90 · prototype

```
int SettingInt::GetPreviousValue(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994140)

<a id="sym-994192"></a>

## SettingInt::GetInitialValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 91 · prototype

```
int SettingInt::GetInitialValue(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994141)

<a id="sym-994193"></a>

## SettingString::SettingString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 107 · prototype

```
SettingString::SettingString(const wchar_t * group,const wchar_t * name,const wchar_t * shortDescription,const wchar_t * description,const wchar_t * initialValue)
```

[Разбор связанной реализации](symbols-0995.md#sym-994142)

<a id="sym-994194"></a>

## SettingString::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 108 · prototype

```
SettingString::LC_DISABLE_COPY(SettingString)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994195"></a>

## SettingString::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 109 · prototype

```
SettingString::LC_DISABLE_ASSIGNMENT(SettingString)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994196"></a>

## SettingString::SetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 111 · prototype

```
void SettingString::SetValue(const wchar_t * value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994143)

<a id="sym-994197"></a>

## SettingString::SetValueWithoutSaving

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 112 · prototype

```
void SettingString::SetValueWithoutSaving(const wchar_t * value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994144)

<a id="sym-994198"></a>

## SettingString::GetName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 114 · prototype

```
const wchar_t * SettingString::GetName(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994145)

<a id="sym-994199"></a>

## SettingString::GetShortDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 115 · prototype

```
const wchar_t * SettingString::GetShortDescription(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994146)

<a id="sym-994200"></a>

## SettingString::GetDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 116 · prototype

```
const wchar_t * SettingString::GetDescription(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994147)

<a id="sym-994201"></a>

## SettingString::GetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 117 · prototype

```
const wchar_t * SettingString::GetValue(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994148)

<a id="sym-994202"></a>

## SettingString::GetPreviousValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 118 · prototype

```
const wchar_t * SettingString::GetPreviousValue(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994149)

<a id="sym-994203"></a>

## SettingIntProxy::SettingIntProxy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 140 · prototype

```
SettingIntProxy::SettingIntProxy(SettingInt * setting)
```

[Разбор связанной реализации](symbols-0995.md#sym-994150)

<a id="sym-994204"></a>

## SettingIntProxy::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 141 · prototype

```
SettingIntProxy::LC_DISABLE_COPY(SettingIntProxy)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994205"></a>

## SettingIntProxy::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 142 · prototype

```
SettingIntProxy::LC_DISABLE_ASSIGNMENT(SettingIntProxy)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994206"></a>

## SettingIntProxy::AddMapping

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 144 · prototype

```
SettingIntProxy & SettingIntProxy::AddMapping(const wchar_t * str,int value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994151)

<a id="sym-994207"></a>

## SettingIntProxy::MapIntToString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 145 · prototype

```
const wchar_t * SettingIntProxy::MapIntToString(int value) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994152)

<a id="sym-994208"></a>

## SettingIntProxy::MapStringToInt

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 146 · prototype

```
int SettingIntProxy::MapStringToInt(const wchar_t * str) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994153)

<a id="sym-994209"></a>

## SettingIntProxy::GetSetting

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 148 · prototype

```
SettingInt * SettingIntProxy::GetSetting(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994154)

<a id="sym-994210"></a>

## SettingIntProxy::GetMappingCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 150 · prototype

```
size_t SettingIntProxy::GetMappingCount(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994155)

<a id="sym-994211"></a>

## SettingIntProxy::GetMappingString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 151 · prototype

```
const wchar_t * SettingIntProxy::GetMappingString(size_t index) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994156)

<a id="sym-994212"></a>

## SettingIntProxy::GetMappingInt

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 152 · prototype

```
int SettingIntProxy::GetMappingInt(size_t index) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994157)

<a id="sym-994213"></a>

## SettingShortcut::SettingShortcut

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 163 · prototype

```
SettingShortcut::SettingShortcut(const wchar_t * group,const wchar_t * name,const wchar_t * shortDescription,const wchar_t * description,int initialValue)
```

[Разбор связанной реализации](symbols-0995.md#sym-994158)

<a id="sym-994214"></a>

## SettingShortcut::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 164 · prototype

```
SettingShortcut::LC_DISABLE_COPY(SettingShortcut)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994215"></a>

## SettingShortcut::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 165 · prototype

```
SettingShortcut::LC_DISABLE_ASSIGNMENT(SettingShortcut)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994216"></a>

## SettingShortcut::SetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 167 · prototype

```
void SettingShortcut::SetValue(int value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994159)

<a id="sym-994217"></a>

## SettingShortcut::SetValueWithoutSaving

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 168 · prototype

```
void SettingShortcut::SetValueWithoutSaving(int value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994160)

<a id="sym-994218"></a>

## SettingShortcut::GetName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 170 · prototype

```
const wchar_t * SettingShortcut::GetName(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994161)

<a id="sym-994219"></a>

## SettingShortcut::GetShortDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 171 · prototype

```
const wchar_t * SettingShortcut::GetShortDescription(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994162)

<a id="sym-994220"></a>

## SettingShortcut::GetDescription

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 172 · prototype

```
const wchar_t * SettingShortcut::GetDescription(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994163)

<a id="sym-994221"></a>

## SettingShortcut::GetValue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Settings.h, строка 173 · prototype

```
int SettingShortcut::GetValue(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994164)

<a id="sym-994222"></a>

## SymbolInfo::SymbolInfo

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolInfo.cpp, строка 13 · function

```
SymbolInfo::SymbolInfo(const char * const function,const char * const filename,unsigned int line)
```

AST · строки 13–20

```
14 Инициализирует — : m_function() , m_filename() , m_line(line)
18 Вызывает strcpy_s(m_function, function)
19 Вызывает strcpy_s(m_filename, filename)
```

<a id="sym-994223"></a>

## SymbolInfo::SymbolInfo

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolInfo.h, строка 16 · prototype

```
SymbolInfo::SymbolInfo(const char * const function,const char * const filename,unsigned int line)
```

[Разбор связанной реализации](symbols-0995.md#sym-994222)

<a id="sym-994224"></a>

## SymbolInfo::GetFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolInfo.h, строка 18 · function

```
const char * SymbolInfo::GetFunction(void) const
```

AST · строки 18–21

```
20 Возвращает m_function
```

<a id="sym-994225"></a>

## SymbolInfo::GetFilename

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolInfo.h, строка 23 · function

```
const char * SymbolInfo::GetFilename(void) const
```

AST · строки 23–26

```
25 Возвращает m_filename
```

<a id="sym-994226"></a>

## SymbolInfo::GetLine

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolInfo.h, строка 28 · function

```
unsigned int SymbolInfo::GetLine(void) const
```

AST · строки 28–31

```
30 Возвращает m_line
```

<a id="sym-994227"></a>

## SymbolInfo::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolInfo.h, строка 34 · prototype

```
SymbolInfo::LC_DISABLE_ASSIGNMENT(SymbolInfo)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994228"></a>

## __anonab02b6310111::HasLowerRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolReconstruction.cpp, строка 18 · function

```
bool __anonab02b6310111::HasLowerRVA(const symbols::Contribution * lhs,uint32_t rva)
```

Результат определяет оператор < для левого операнда lhs->rva и правого операнда rva.

AST · строки 18–21

```
20 Возвращает lhs->rva < rva
```

<a id="sym-994229"></a>

## symbols::ReconstructFromExecutableCoff

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolReconstruction.cpp, строка 25 · function

```
void symbols::ReconstructFromExecutableCoff(const symbols::Provider * provider,const executable::Image * image,const executable::ImageSectionDB * imageSections,const coff::CoffDB * coffDb,const types::StringSet & strippedSymbols,const symbols::ObjPath & objPath,const symbols::ContributionDB * contributionDb,const symbols::ThunkDB * thunkDb,const symbols::ImageSectionDB * imageSectionDb,symbols::SymbolDB * symbolDB)
```

AST с фрагментами · строки 25–923

```
39 Объявляет — const executable::PreferredBase imageBase = executable::GetPreferredBase(image);
40 Объявляет — const uint32_t imageSize = executable::GetSize(image);
42 Вызывает LC_LOG_DEV("Gathering symbols from COFF file %s", objPath.c_str())
43 Операция — LC_LOG_INDENT_DEV
45 Вызывает LC_LOG_DEV("Symbols in COFF: %d", coffDb->symbols.size())
46 Вызывает LC_LOG_DEV("Symbols stripped: %d", strippedSymbols.size())
51 Объявляет — size_t unknownSymbolsToFind = 0u;
52 Объявляет — types::vector<const coff::Symbol*> openSymbols;
53 Вызывает openSymbols.reserve(coffDb->symbols.size())
55 Объявляет — const size_t count = coff::GetIndexCount(coffDb);
56 Цикл — for (size_t i = 0u; i < count; ++i)
59   Объявляет — const coff::Symbol* symbol = coff::GetSymbolByIndex(coffDb, i);
60   Если (symbol)
63     Объявляет — const ImmutableString& symbolName = coff::GetSymbolName(coffDb, symbol);
64     Объявляет — const symbols::Symbol* srcSymbol = symbols::FindSymbolByName(symbolDB, symbolName);
65     Если (srcSymbol)
67       Вызывает LC_LOG_DEV("Known symbol %s at 0x%X", symbolName.c_str(), srcSymbol->rva)
68       Вызывает openSymbols.push_back(symbol)
70     Иначе
70       Если (strippedSymbols.find(symbolName) != strippedSymbols.end())
72         Вызывает LC_LOG_DEV("Stripped symbol %s", symbolName.c_str())
74       Иначе
76         Объявляет — const coff::Section& coffSection = coffDb->sections[symbol->sectionIndex];
77         Если (coff::IsMSVCJustMyCodeSection(coffSection.name.c_str()))
79           Вызывает LC_LOG_DEV("JustMyCode symbol %s", symbolName.c_str())
81         Иначе
83           Вызывает LC_LOG_DEV("Unknown symbol %s", symbolName.c_str())
84           Операция — ++unknownSymbolsToFind
88   Иначе
92     Объявляет — const ImmutableString& symbolName = coff::GetUnresolvedSymbolName(coffDb, i);
93     Если (symbolName.GetLength() == 0u)
95       Переходит к следующей итерации — continue;
98     Если (symbols::FindSymbolByName(symbolDB, symbolName))
100       Вызывает LC_LOG_DEV("Publicly known symbol %s", symbolName.c_str())
102     Иначе
102       Если (!coff::IsInterestingSymbol(symbolName))
106         Вызывает LC_LOG_DEV("Non-interesting symbol %s", symbolName.c_str())
108       Иначе
108         Если (symbols::IsImageBaseRelatedSymbol(symbolName))
110           Вызывает LC_LOG_DEV("Linker-generated image base symbol %s", symbolName.c_str())
112         Иначе
112           Если (symbols::IsTlsArrayRelatedSymbol(symbolName))
114             Вызывает LC_LOG_DEV("Compiler-generated symbol %s", symbolName.c_str())
116           Иначе
116             Если (symbols::IsSectionSymbol(symbolName))
118               Вызывает LC_LOG_DEV("Section symbol %s", symbolName.c_str())
120             Иначе
120               Если (strippedSymbols.find(symbolName) != strippedSymbols.end())
122                 Вызывает LC_LOG_DEV("Stripped symbol %s", symbolName.c_str())
124               Иначе
124                 Если (symbolDB->symbolsWithoutRva.find(symbolName) != symbolDB->symbolsWithoutRva.end())
128                   Вызывает LC_LOG_DEV("Compiler- or linker-generated symbol %s without an RVA", symbolName.c_str())
130                 Иначе
130                   Если (string::Contains(symbolName.c_str(), "$__resumable"))
132                     Вызывает LC_LOG_DEV("Coroutine symbol %s", symbolName.c_str())
134                   Иначе
136                     Вызывает LC_LOG_DEV("Unknown unresolved symbol %s", symbolName.c_str())
137                     Операция — ++unknownSymbolsToFind
143 Вызывает LC_LOG_DEV("Unknown symbols left to find: %d", unknownSymbolsToFind)
146 Если (unknownSymbolsToFind == 0u)
148   Вызывает LC_LOG_DEV("Know all symbols already, nothing to do")
149   Завершает вызов без значения
153 Объявляет — types::unordered_set<const coff::Symbol*> walkedAlready;
154 Объявляет — types::unordered_set<const coff::Symbol*> triedReconstructingAlready;
156 Объявляет — unsigned int pass = 0u;
158 Операция — walkOpenSymbols: while (openSymbols.size() > 0u) { const coff::Symbol* symbol = openSymbols.back(); openSymbols.pop_back(); // check whether we walked this symbol already const auto it = walkedAlready.find(symbol); if (it != walkedAlready.end()) { // handled already, nothing more to do continue; } // check whether the symbol is actually the one that contributed its code. // in case of COMDATs available in both executable and static libraries, this might not // be true and would lead to completely wrong symbols being reconstructed. const ImmutableString& srcSymbolName = coff::GetSymbolName(coffDb, symbol); const symbols::Symbol* srcSymbol = symbols::FindSymbolByName(symbolDB, srcSymbolName); if (srcSymbol) { const symbols::Contribution* symbolContribution = symbols::FindContributionByRVA(contributionDb, srcSymbol->rva); if (symbolContribution) { const ImmutableString& contributingCompiland = symbols::GetContributionCompilandName(contributionDb, symbolContribution); if (contributingCompiland != objPath) { LC_LOG_DEV("Not walking symbol %s from contribution in different file %s", srcSymbolName.c_str(), contributingCompiland.c_str()); continue; } } } LC_LOG_DEV("Walking relocations of symbol %s", srcSymbolName.c_str()); LC_LOG_INDENT_DEV; const size_t relocationCount = symbol->relocations.size(); for (size_t i = 0u; i < relocationCount; ++i) { const coff::Relocation* relocation = symbol->relocations[i]; // ignore relocations to symbols in .msvcjmc (MSVC JustMyCode) sections if (relocation->dstSectionIndex >= 0) { const uint32_t index = static_cast<uint32_t>(relocation->dstSectionIndex); const coff::Section& section = coffDb->sections[index]; if (coff::IsMSVCJustMyCodeSection(section.name.c_str())) { LC_LOG_DEV("Ignoring relocation to symbol in section %s", section.name.c_str()); continue; } } const ImmutableString& dstSymbolName = coff::GetRelocationDstSymbolName(coffDb, relocation); // the symbol we are looking for might already be in the database because of the public symbols gathered from the PDB if (symbols::FindSymbolByName(symbolDB, dstSymbolName)) { LC_LOG_DEV("Publicly known symbol %s", dstSymbolName.c_str()); // we know this symbol already, but we might not have walked its relocations yet. // add it to the list and continue. const coff::Symbol* nextSymbol = coff::GetSymbolByIndex(coffDb, relocation->dstSymbolNameIndex); if (nextSymbol) { openSymbols.push_back(nextSymbol); } continue; } else if (strippedSymbols.find(dstSymbolName) != strippedSymbols.end()) { // the relocation points to a symbol we should ignore LC_LOG_DEV("Ignoring stripped symbol \"%s\"", dstSymbolName.c_str()); continue; } else if (symbols::IsImageBaseRelatedSymbol(dstSymbolName)) { // the linker-generated __ImageBase always sits at RVA zero, and relocations should never be patched LC_LOG_DEV("Ignoring destination symbol \"%s\"", dstSymbolName.c_str()); continue; } else if (symbols::IsTlsArrayRelatedSymbol(dstSymbolName)) { // compiler-generated symbols such as __tls_array don't have any RVA, because they always reside at
				// the same address, e.g. relative to a segment register.
				// one such example would be how thread-local storage variables are accessed:
				//   the generated code always fetches the flat address of the thread-local storage array from the TEB (https://en.wikipedia.org/wiki/Win32_Thread_Information_Block).
				//   the TEB itself can be accessed using segment register FS on x86, and GS on x64, so one of the first instructions of thread-local storage access is always going to
				//   access the member at 0x2C/0x58 relative to FS/GS, e.g.:
				//     mov eax, dword ptr fs:0x2C (x86)
				//     mov rax, qword ptr gs:0x58 (x64)
				//	 therefore, the "RVA" of __tls_array is 0x2C (x86) or 0x58 (x64).
				// see http://www.nynaeve.net/?p=180 for more in-depth information about thread-local storage on Windows.
				// NOTE: we do need the RVA of __tls_index because that is used to set the data segment register to the
				// table used for accessing TLS variables.
				LC_LOG_DEV("Ignoring destination symbol \"%s\"", dstSymbolName.c_str());
				continue;
			}
			else if (symbols::IsSectionSymbol(dstSymbolName))
			{
				LC_LOG_DEV("Ignoring section symbol \"%s\"", dstSymbolName.c_str());
				continue;
			}
			else if (string::Contains(dstSymbolName.c_str(), "$__resumable"))
			{
				LC_LOG_DEV("Ignoring Coroutine symbol %s", dstSymbolName.c_str());
				continue;
			}

			if (!srcSymbol)
			{
				LC_ERROR_DEV("Cannot find source symbol %s (%s)",
					srcSymbolName.c_str(),
					nameMangling::UndecorateSymbol(srcSymbolName.c_str(), 0u).c_str());
				continue;
			}

			const coff::Relocation::Type::Enum type = relocation->type;

			// the relocation's RVA is relative to the start of the function, and the executable already has all relocations // resolved. hence we can backtrack the RVA of the destination symbol by peeking into the executable's code
			// at the address of the relocation.
			const uint32_t relocationRva = srcSymbol->rva + relocation->srcRva;

			// check for invalid RVAs before trying to reconstruct the symbol.
			// these can occur when a COMDAT gets stripped in an .obj, but is needed by an .obj coming from a library.
			// the COMDAT will then be stripped from the executable, so we shouldn't try reconstructing it. { #if LC_64_BIT if (type == coff::Relocation::Type::VA_64) { const uint64_t rvaInCode = executable::ReadFromImage<uint64_t>(image, imageSections, relocationRva); if (rvaInCode == 0u) { continue; } } else #endif { const uint32_t rvaInCode = executable::ReadFromImage<uint32_t>(image, imageSections, relocationRva); if (rvaInCode == 0u) { continue; } } } // even though the final RVA can only be 32-bit because no image can ever be larger than 4GB, intermediate results // can point to addresses in the full 64-bit address space. #if LC_64_BIT uint64_t dstRva = 0u; #else uint32_t dstRva = 0u; #endif // backtrack to the real RVA of the destination symbol depending on the type of relocation. // 32-BIT NOTE: relative addresses are signed 32-bit offsets, but addressing performed by the CPU // works modulo 2^32. this means that it doesn't matter whether we go forward 3GB, or back 1GB - 
			// the resulting address will be the same.
			// we therefore carry out all calculations using *unsigned* 32-bit integers, because they have
			// natural overflow/underflow behaviour, and do *not* invoke undefined behaviour like signed integers.
			switch (type)
			{
				case coff::Relocation::Type::RELATIVE:

#if LC_64_BIT
				case coff::Relocation::Type::RELATIVE_OFFSET_1:
				case coff::Relocation::Type::RELATIVE_OFFSET_2:
				case coff::Relocation::Type::RELATIVE_OFFSET_3:
				case coff::Relocation::Type::RELATIVE_OFFSET_4:
				case coff::Relocation::Type::RELATIVE_OFFSET_5:
#endif
				{
					// relative relocations are used for e.g. JMP and CALL instructions and are relative to the address
					// of the next instruction.
					// example:
					//   00015DAA E8 1E B8 FF FF       call        _printf(0115CDh)
					// the CALL instruction sits at 0x00015DAA and calls printf at 0x0115CD, but this is *not* the address
					// encoded in the CALL instruction. the encoded relative address is 0xFFFFB81E, which is -18402.
					// adding 0xFFFFB81E to 0x00015DAA + 5 (the address of the next instruction!) yields 0x0115CD.
					// NOTE: the relocation points to the address of the *relocation*, not the beginning of
					// the *instruction* (hence we add 4, not 5).

					const uint32_t rva = executable::ReadFromImage<uint32_t>(image, imageSections, relocationRva);
					dstRva = relocationRva + rva + 4ull + coff::Relocation::Type::GetByteDistance(type);
				}
				break;

				case coff::Relocation::Type::SECTION_RELATIVE:
				{
					// section-relative relocations are used for thread-local storage, e.g. accessing __declspec(thread)
					// variables.
					// example:
					//	00016845 A1 14 35 02 00       mov         eax, dword ptr[_tls_index(023514h)]
					//	0001684A 64 8B 0D 2C 00 00 00 mov         ecx, dword ptr fs:[2Ch]
					//	00016851 8B 14 81             mov         edx, dword ptr[ecx + eax*4]
					//	00016854 8B 82 04 01 00 00    mov         eax, dword ptr[edx + 104h]
					// the code accesses a global variable in thread-local storage, which happens relative to the
					// .tls section. the section-relative offset of the variable in question is 0x104, and the relocation
					// directly stores this offset (0x00000104 in the last line).

					// grab RVA of the symbol's section const ImmutableString& sectionName = coff::GetTlsSectionName(); const symbols::ImageSection* section = symbols::FindImageSectionByName(imageSectionDb, sectionName); if (!section) { LC_ERROR_DEV("Cannot find section %s in image", sectionName.c_str()); continue; } // the relocation itself is 32-bit, always positive dstRva = executable::ReadFromImage<uint32_t>(image, imageSections, relocationRva) + section->rva; } break; case coff::Relocation::Type::VA_32: { #if LC_64_BIT // an absolute 32-bit virtual address cannot exist in a 64-bit image, otherwise the .exe/.dll could // not be loaded into the upper 32-bits of the address space. LC_ERROR_DEV("Ignoring relocation of type %s (%d)", coff::Relocation::Type::ToString(type), type); continue; #else // direct virtual addresses are used for accessing e.g. global symbols, string literals. // the instruction directly stores the absolute address of the symbol in question. // example: // 00015DA5 68 9C 11 02 00 push 2119Ch // this pushes the absolute address of a string literal to the stack. the address encoded // in the opcode is 0x0002119C, which is the direct address of the string literal in memory. dstRva = executable::ReadFromImage<uint32_t>(image, imageSections, relocationRva) - imageBase; #endif } break; case coff::Relocation::Type::RVA_32: { // in 32-bit, this type of relocation is only used for .debug and .rsrc (resource) sections. // the latter are only needed by the linker in order to know where to place resources in the executable. // in 64-bit, this type of relocation is used for addressing exception-relevant functions and data, // and seldomly for accessing data at an absolute offset to the image base, e.g. // mov rcx,qword ptr [r8+rcx*8+1771060h] // r8 stores the image base, 1771060h is the value of the RVA_32 relocation. dstRva = executable::ReadFromImage<uint32_t>(image, imageSections, relocationRva); } break; #if LC_64_BIT case coff::Relocation::Type::VA_64: { // direct virtual addresses are used for accessing e.g. global symbols, same as on 32-bit dstRva = executable::ReadFromImage<uint64_t>(image, imageSections, relocationRva) - imageBase; } break; #endif case coff::Relocation::Type::UNKNOWN: default: LC_ERROR_DEV("Unknown relocation type %s (%d)", coff::Relocation::Type::ToString(type), type); break; } // the original relocation might have been applied to the symbol at a certain offset. // subtract that offset (if any) to arrive at the symbol's original RVA.
			dstRva -= relocation->dstOffset;

			if (dstRva == 0u)
			{
				// this was reconstructed from a stripped COMDAT symbol that is referenced by an .obj where it
				// wasn't stripped (e.g. an .obj contained in a .lib). continue; } if (dstRva > imageSize) { // the RVA underflowed somewhere (the unsigned int would then surely be larger than 2 GB), // or the RVA lies outside the module. LC_ERROR_DEV("Detected wrong RVA 0x%X: Relocation %s (%d) from %s to %s in file %s", dstRva, coff::Relocation::Type::ToString(type), type, srcSymbolName.c_str(), dstSymbolName.c_str(), objPath.c_str()); LC_ERROR_DEV("Source symbol at 0x%X", srcSymbol->rva); LC_ERROR_DEV("Relocation srcRva: 0x%X, dstOffset: 0x%X", relocation->srcRva, relocation->dstOffset); continue; } // at this point, the RVA itself must fit into 32-bit, even in 64-bit uint32_t dstRva32 = static_cast<uint32_t>(dstRva); // when incremental linking is enabled, the linker links function calls against "@ILT+offset" thunks rather // than the real function address. we can follow these thunks and get the function's real RVA.
			const uint32_t thunkTarget = symbols::FindThunkTargetByRVA(thunkDb, dstRva32);
			if (thunkTarget != 0u)
			{
				// the real destination RVA is at the thunk's target dstRva32 = thunkTarget; } // we found a new symbol, add it to the database LC_LOG_DEV("Found new symbol %s at RVA 0x%X", dstSymbolName.c_str(), dstRva32); symbols::CreateNewSymbol(dstSymbolName, dstRva32, symbolDB); // walk the relocations of the new symbol as well const coff::Symbol* nextSymbol = coff::GetSymbolByIndex(coffDb, relocation->dstSymbolNameIndex); if (nextSymbol) { openSymbols.push_back(nextSymbol); } --unknownSymbolsToFind; // did we already find all symbols? if (unknownSymbolsToFind == 0u) { LC_LOG_DEV("All symbols known, exiting"); return; } } walkedAlready.insert(symbol); }
495 Вызывает LC_LOG_DEV("Reconstructing symbol RVAs from executable contributions")
496 Операция — LC_LOG_INDENT_DEV
499 Объявляет — const symbols::ContributionDB::ContributionsPerCompiland* contributionsForThisCompiland = symbols::GetContributionsForCompilandName(contributionDb, objPath);
500 Если (!contributionsForThisCompiland)
502   Вызывает LC_ERROR_DEV("Cannot find contributions for compiland %s", objPath.c_str())
503   Завершает вызов без значения
506 Объявляет — types::vector<const coff::Symbol*> missingSymbols;
507 Вызывает missingSymbols.reserve(unknownSymbolsToFind)
509 Объявляет — const size_t count = coffDb->symbols.size();
510 Цикл — for (size_t i = 0u; i < count; ++i)
512   Объявляет — const coff::Symbol* symbol = coffDb->symbols[i];
515   Если (pass > 0u)
517     Объявляет — const auto it = triedReconstructingAlready.find(symbol);
518     Если (it != triedReconstructingAlready.end())
521       Переходит к следующей итерации — continue;
524   Вызывает triedReconstructingAlready.insert(symbol)
526   Объявляет — const ImmutableString& symbolName = coff::GetSymbolName(coffDb, symbol);
527   Если (strippedSymbols.find(symbolName) != strippedSymbols.end())
530     Переходит к следующей итерации — continue;
534   Если ((symbol->type == coff::SymbolType::STATIC_FUNCTION) || (symbol->type == coff::SymbolType::STATIC_DATA))
537     Объявляет — const symbols::Symbol* srcSymbol = symbols::FindSymbolByName(symbolDB, symbolName);
538     Если (srcSymbol)
541       Вызывает LC_LOG_DEV("Ignoring known symbol \"%s\"", symbolName.c_str())
542       Переходит к следующей итерации — continue;
544     Иначе
544       Если (symbols::IsRuntimeCheckRelatedSymbol(symbolName))
548         Вызывает LC_LOG_DEV("Ignoring runtime-check-related symbol \"%s\"", symbolName.c_str())
549         Переходит к следующей итерации — continue;
551       Иначе
551         Если (symbols::IsControlFlowGuardRelatedSymbol(symbolName))
556           Вызывает LC_LOG_DEV("Ignoring control flow guard-related symbol \"%s\"", symbolName.c_str())
557           Переходит к следующей итерации — continue;
559         Иначе
559           Если (symbols::IsExceptionRelatedSymbol(symbolName))
566             Если (!symbols::IsExceptionClauseSymbol(symbolName))
569               Переходит к следующей итерации — continue;
573     Вызывает missingSymbols.push_back(symbol)
575   Иначе
588 Объявляет — const size_t missingSymbolCount = missingSymbols.size();
592 Объявляет — types::unordered_set<uint64_t> potentialContributionRVAsAcrossAllMissingSymbols;
593 Вызывает potentialContributionRVAsAcrossAllMissingSymbols.reserve(contributionsForThisCompiland->size())
595 Цикл — for (size_t i = 0u; i < missingSymbolCount; ++i)
597   Объявляет — const coff::Symbol* symbol = missingSymbols[i];
599   Объявляет — const ImmutableString& missingSymbolName = coff::GetSymbolName(coffDb, symbol);
600   Объявляет — const uint64_t isExceptionClauseSymbol = symbols::IsExceptionClauseSymbol(missingSymbolName) ? (1ull << 32ull) : 0ull;
602   Объявляет — const coff::Section& coffSection = coffDb->sections[symbol->sectionIndex];
603   Если (coff::IsMSVCJustMyCodeSection(coffSection.name.c_str()))
605     Вызывает LC_LOG_DEV("Ignoring JustMyCode symbol %s in section %s", missingSymbolName.c_str(), coffSection.name.c_str())
606     Переходит к следующей итерации — continue;
609   Вызывает LC_LOG_DEV("Trying to find RVA for static symbol %s in section %s", missingSymbolName.c_str(), coffSection.name.c_str())
610   Операция — LC_LOG_INDENT_DEV
617   Объявляет — const uint32_t sectionRelativeAddress = symbol->rva - coffSection.rawDataRva;
620   Объявляет — const symbols::ImageSection* imageSection = symbols::FindImageSectionByName(imageSectionDb, coffSection.name);
621   Если (!imageSection)
623     Вызывает LC_ERROR_DEV("Cannot find image section %s", coffSection.name.c_str())
624     Переходит к следующей итерации — continue;
627   Объявляет — const uint32_t startOfImageSection = imageSection->rva;
628   Объявляет — const uint32_t endOfImageSection = startOfImageSection + imageSection->size;
631   Объявляет — auto contributionIt = std::lower_bound(contributionsForThisCompiland->begin(), contributionsForThisCompiland->end(), startOfImageSection, &HasLowerRVA);
632   Цикл с условием — while (contributionIt != contributionsForThisCompiland->end())
634     Объявляет — const symbols::Contribution* contribution = *contributionIt;
635     Операция — ++contributionIt
637     Если (contribution->rva >= endOfImageSection)
640       Выходит из ближайшего цикла или switch — break;
643     Если (contribution->size != coffSection.rawDataSize)
646       Переходит к следующей итерации — continue;
648     Иначе
648       Если (sectionRelativeAddress >= contribution->size)
651         Переходит к следующей итерации — continue;
653       Иначе
656         Объявляет — const uint32_t rva = contribution->rva + sectionRelativeAddress;
657         Вызывает potentialContributionRVAsAcrossAllMissingSymbols.insert(isExceptionClauseSymbol | rva)
664 Операция — struct DiaRvaData { uint32_t rva; bool valid; }
669 Объявляет — types::StringMap<DiaRvaData> diaNameToRva;
671 Вызывает diaNameToRva.reserve(potentialContributionRVAsAcrossAllMissingSymbols.size())
673 Объявляет — types::unordered_map<uint32_t, IDiaSymbol*> rvaToDiaSymbol;
674 Вызывает rvaToDiaSymbol.reserve(potentialContributionRVAsAcrossAllMissingSymbols.size())
676 Перебор — for (auto potentialContributionsIt : potentialContributionRVAsAcrossAllMissingSymbols)
678   Объявляет — const uint64_t setData = potentialContributionsIt;
679   Объявляет — const uint32_t rva = setData & 0x00000000FFFFFFFFull;
680   Объявляет — const bool isExceptionClauseSymbol = (setData & 0xFFFFFFFF00000000ull) != 0ull;
684   Объявляет — IDiaSymbol* diaSymbol = isExceptionClauseSymbol ? dia::FindLabelByRva(provider->diaSession, rva) : dia::FindSymbolByRVA(provider->diaSession, rva);
688   Если (diaSymbol)
690     Объявляет — const std::wstring& diaName = dia::GetSymbolName(diaSymbol).GetString();
691     Объявляет — const ImmutableString& name = string::ToUtf8String(diaName);
694     Объявляет — auto ixb = diaNameToRva.insert(std::make_pair(name, DiaRvaData{ rva, true }));
695     Если (!ixb.second && ixb.first->second.rva != rva && ixb.first->second.valid)
697       Вызывает LC_LOG_DEV("Ignoring Dia symbol %s for fast path because multiple RVAs claim the symbol", name.c_str())
698       Записывает в ixb.first->second.valid значение false
701     Вызывает rvaToDiaSymbol.insert(std::make_pair(rva, diaSymbol))
706 Цикл — for (size_t i = 0u; i < missingSymbolCount; ++i)
708   Объявляет — const coff::Symbol* symbol = missingSymbols[i];
710   Объявляет — const ImmutableString& missingSymbolName = coff::GetSymbolName(coffDb, symbol);
711   Объявляет — const coff::Section& coffSection = coffDb->sections[symbol->sectionIndex];
712   Если (coff::IsMSVCJustMyCodeSection(coffSection.name.c_str()))
714     Вызывает LC_LOG_DEV("Ignoring JustMyCode symbol %s in section %s", missingSymbolName.c_str(), coffSection.name.c_str())
715     Переходит к следующей итерации — continue;
718   Объявляет — const std::string& coffUndecoratedName = symbols::UndecorateSymbolName(missingSymbolName);
720   Объявляет — auto diaNameIt = diaNameToRva.find(ImmutableString(coffUndecoratedName.c_str()));
722   Если (diaNameIt != diaNameToRva.end() && diaNameIt->second.valid)
728     Объявляет — const uint32_t rva = diaNameIt->second.rva;
731     Вызывает LC_LOG_DEV("Fast path, found symbol %s at 0x%X", missingSymbolName.c_str(), rva)
733     Вызывает symbols::CreateNewSymbol(missingSymbolName, rva, symbolDB)
735     Вызывает openSymbols.push_back(symbol)
737     Операция — --unknownSymbolsToFind
740     Если (unknownSymbolsToFind == 0u)
742       Вызывает LC_LOG_DEV("All symbols known, exiting")
743       Завершает вызов без значения
746   Иначе
756     Объявляет — const std::wstring& wideCoffUndecoratedName = string::ToWideString(coffUndecoratedName);
758     Объявляет — types::unordered_set<const symbols::Contribution*> potentialContributions;
759     Вызывает potentialContributions.reserve(contributionsForThisCompiland->size())
761     Объявляет — const uint32_t sectionRelativeAddress = symbol->rva - coffSection.rawDataRva;
764     Объявляет — const symbols::ImageSection* imageSection = symbols::FindImageSectionByName(imageSectionDb, coffSection.name);
765     Если (!imageSection)
768       Если (diaNameIt != diaNameToRva.end())
772         Объявляет — const uint32_t rva = diaNameIt->second.rva;
774         Вызывает LC_LOG_DEV("Fast path, found symbol %s at 0x%X", missingSymbolName.c_str(), rva)
776         Вызывает symbols::CreateNewSymbol(missingSymbolName, rva, symbolDB)
778         Вызывает openSymbols.push_back(symbol)
780         Операция — --unknownSymbolsToFind
783         Если (unknownSymbolsToFind == 0u)
785           Вызывает LC_LOG_DEV("All symbols known, exiting")
786           Завершает вызов без значения
789       Иначе
791         Вызывает LC_ERROR_DEV("Cannot find image section %s", coffSection.name.c_str())
794       Переходит к следующей итерации — continue;
797     Объявляет — const uint32_t startOfImageSection = imageSection->rva;
798     Объявляет — const uint32_t endOfImageSection = startOfImageSection + imageSection->size;
801     Объявляет — auto contributionIt = std::lower_bound(contributionsForThisCompiland->begin(), contributionsForThisCompiland->end(), startOfImageSection, &HasLowerRVA);
802     Цикл с условием — while (contributionIt != contributionsForThisCompiland->end())
804       Объявляет — const symbols::Contribution* contribution = *contributionIt;
805       Операция — ++contributionIt
807       Если (contribution->rva >= endOfImageSection)
810         Выходит из ближайшего цикла или switch — break;
813       Если (contribution->size != coffSection.rawDataSize)
816         Переходит к следующей итерации — continue;
818       Иначе
818         Если (sectionRelativeAddress >= contribution->size)
821           Переходит к следующей итерации — continue;
823         Иначе
826           Вызывает potentialContributions.emplace(contribution)
830     Объявляет — types::unordered_set<uint32_t> worthyCandidates;
831     Вызывает worthyCandidates.reserve(potentialContributions.size())
833     Цикл — for (auto it = potentialContributions.begin(); it != potentialContributions.end(); ++it)
835       Объявляет — const symbols::Contribution* contribution = *it;
836       Объявляет — const uint32_t rva = contribution->rva + sectionRelativeAddress;
840       Объявляет — auto cacheIt = rvaToDiaSymbol.find(rva);
841       Если (cacheIt != rvaToDiaSymbol.end())
843         Объявляет — IDiaSymbol* diaSymbol = cacheIt->second;
844         Объявляет — const std::wstring& diaName = dia::GetSymbolName(diaSymbol).GetString();
846         Если (string::Contains(wideCoffUndecoratedName.c_str(), diaName.c_str()))
849           Объявляет — bool doAllParentsMatch = true;
850           Объявляет — IDiaSymbol* parent = dia::GetParent(diaSymbol);
851           Цикл с условием — while (parent)
854             Если (!dia::IsFunction(parent))
856               Выходит из ближайшего цикла или switch — break;
859             Объявляет — const std::wstring& parentName = dia::GetSymbolName(parent).GetString();
860             Если (string::Contains(wideCoffUndecoratedName.c_str(), parentName.c_str()))
862               Записывает в parent значение dia::GetParent(parent)
864             Иначе
866               Записывает в doAllParentsMatch значение false
867               Выходит из ближайшего цикла или switch — break;
871           Если (doAllParentsMatch)
873             Вызывает worthyCandidates.emplace(rva)
880     Если (worthyCandidates.size() == 1u)
883       Объявляет — const uint32_t rva = *worthyCandidates.begin();
885       Вызывает LC_LOG_DEV("Slow path, found symbol %s at 0x%X", missingSymbolName.c_str(), rva)
887       Вызывает CreateNewSymbol(missingSymbolName, rva, symbolDB)
889       Вызывает openSymbols.push_back(symbol)
891       Операция — --unknownSymbolsToFind
894       Если (unknownSymbolsToFind == 0u)
896         Вызывает LC_LOG_DEV("All symbols known, exiting")
897         Завершает вызов без значения
900     Иначе
900       Если (worthyCandidates.size() == 0u)
905         Вызывает LC_WARNING_DEV("Could not find symbol %s in compiland %s, possibly stripped by linker", coff::GetSymbolName(coffDb, symbol).c_str(), objPath.c_str())
909       Иначе
911         Вызывает LC_ERROR_DEV("Contributions for symbol %s are ambiguous", missingSymbolName.c_str())
916 Если (openSymbols.size() != 0u)
919   Вызывает LC_LOG_DEV("Doing another pass")
920   Операция — ++pass
921   Переходит к метке — goto walkOpenSymbols;
```

<a id="sym-994230"></a>

## symbols::ReconstructFromExecutableCoff

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolReconstruction.h, строка 17 · prototype

```
void symbols::ReconstructFromExecutableCoff(const symbols::Provider * provider,const executable::Image * image,const executable::ImageSectionDB * imageSections,const coff::CoffDB * coffDb,const types::StringSet & strippedSymbols,const symbols::ObjPath & objPath,const symbols::ContributionDB * contributionDb,const symbols::ThunkDB * thunkDb,const symbols::ImageSectionDB * imageSectionDb,symbols::SymbolDB * symbolDB)
```

[Разбор связанной реализации](symbols-0995.md#sym-994229)

<a id="sym-994231"></a>

## symbolResolution::SymbolHelper::SymbolHelper

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolResolution.cpp, строка 31 · function

```
symbolResolution::SymbolHelper::SymbolHelper(void)
```

AST · строки 31–42

```
33 Вызывает ::SymSetOptions(SYMOPT_DEFERRED_LOADS | SYMOPT_LOAD_LINES | SYMOPT_UNDNAME | SYMOPT_INCLUDE_32BIT_MODULES)
34 Объявляет — const BOOL success = ::SymInitialize(::GetCurrentProcess(), "", true);
36 Если (success == Windows::FALSE)
39   Объявляет — const DWORD error = ::GetLastError();
40   Вызывает LC_ERROR_DEV("SymInitialize failed with error 0x%X", error)
```

<a id="sym-994232"></a>

## symbolResolution::SymbolHelper::~SymbolHelper

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolResolution.cpp, строка 44 · function

```
symbolResolution::SymbolHelper::~SymbolHelper(void)
```

AST · строки 44–54

```
46 Объявляет — const BOOL success = ::SymCleanup(::GetCurrentProcess());
48 Если (success == Windows::FALSE)
51   Объявляет — const DWORD error = ::GetLastError();
52   Вызывает LC_ERROR_DEV("SymCleanup failed with error 0x%X", error)
```

<a id="sym-994233"></a>

## symbolResolution::ResolveSymbolsForAddress

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolResolution.cpp, строка 57 · function

```
SymbolInfo symbolResolution::ResolveSymbolsForAddress(const void * const address)
```

AST · строки 57–84

```
60 Объявляет — static SymbolHelper s_symbolHelper;
63 Объявляет — DWORD64 displacement64 = 0;
64 Объявляет — ULONG64 buffer[(sizeof(SYMBOL_INFO) + MAX_SYM_NAME * sizeof(TCHAR) + sizeof(ULONG64) - 1) / sizeof(ULONG64)] = {};
65 Объявляет — SYMBOL_INFO* symbolInfo = reinterpret_cast<SYMBOL_INFO*>(buffer);
66 Записывает в symbolInfo->SizeOfStruct значение sizeof(SYMBOL_INFO)
67 Записывает в symbolInfo->MaxNameLen значение MAX_SYM_NAME
69 Объявляет — const HANDLE process = ::GetCurrentProcess();
70 Объявляет — const DWORD64 intAddress = pointer::AsInteger<DWORD64>(address);
72 Если (::SymFromAddr(process, intAddress, &displacement64, symbolInfo))
75   Объявляет — DWORD displacement = 0;
76   Объявляет — IMAGEHLP_LINE64 line = {};
77   Записывает в line.SizeOfStruct значение sizeof(IMAGEHLP_LINE64)
79   Если (::SymGetLineFromAddr64(process, intAddress, &displacement, &line))
80     Возвращает SymbolInfo(symbolInfo->Name, line.FileName, line.LineNumber)
83 Возвращает SymbolInfo("unknown", "unknown", 0)
```

<a id="sym-994234"></a>

## symbolResolution::ResolveSymbolsForAddress

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SymbolResolution.h, строка 13 · prototype

```
SymbolInfo symbolResolution::ResolveSymbolsForAddress(const void * const address)
```

[Разбор связанной реализации](symbols-0995.md#sym-994233)

Комментарий исходника

```
Resolves the symbol information for a given address
```

<a id="sym-994235"></a>

## __anonfec3c8e20111::SortContributionByAscendingRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 46 · function

```
bool __anonfec3c8e20111::SortContributionByAscendingRVA(const symbols::Contribution * lhs,const symbols::Contribution * rhs)
```

Результат определяет оператор < для левого операнда lhs->rva и правого операнда rhs->rva.

AST · строки 46–49

```
48 Возвращает lhs->rva < rhs->rva
```

<a id="sym-994236"></a>

## __anonfec3c8e20111::SortImageSectionByAscendingRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 52 · function

```
bool __anonfec3c8e20111::SortImageSectionByAscendingRVA(const symbols::ImageSection & lhs,const symbols::ImageSection & rhs)
```

Результат определяет оператор < для левого операнда lhs.rva и правого операнда rhs.rva.

AST · строки 52–55

```
54 Возвращает lhs.rva < rhs.rva
```

<a id="sym-994237"></a>

## __anonfec3c8e20111::ImageSectionHasLowerRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 58 · function

```
bool __anonfec3c8e20111::ImageSectionHasLowerRVA(uint32_t rva,const symbols::ImageSection & rhs)
```

Результат определяет оператор < для левого операнда rva и правого операнда rhs.rva.

AST · строки 58–61

```
60 Возвращает rva < rhs.rva
```

<a id="sym-994238"></a>

## __anonfec3c8e20111::ContributionHasLowerRvaUpperBound

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 64 · function

```
bool __anonfec3c8e20111::ContributionHasLowerRvaUpperBound(uint32_t rva,const symbols::Contribution * rhs)
```

Результат определяет оператор < для левого операнда rva и правого операнда rhs->rva.

AST · строки 64–67

```
66 Возвращает rva < rhs->rva
```

<a id="sym-994239"></a>

## __anonfec3c8e20111::ContributionHasLowerRvaLowerBound

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 70 · function

```
bool __anonfec3c8e20111::ContributionHasLowerRvaLowerBound(const symbols::Contribution * lhs,uint32_t rva)
```

Результат определяет оператор < для левого операнда lhs->rva и правого операнда rva.

AST · строки 70–73

```
72 Возвращает lhs->rva < rva
```

<a id="sym-994240"></a>

## __anonfec3c8e20111::LoadCallback::LoadCallback

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 79 · function

```
__anonfec3c8e20111::LoadCallback::LoadCallback(uint32_t openOptions)
```

AST · строки 79–82

```
80 Инициализирует — : m_openOptions(openOptions)
81 Пустое тело функции.
```

<a id="sym-994241"></a>

## __anonfec3c8e20111::LoadCallback::~LoadCallback

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 84 · function

```
__anonfec3c8e20111::LoadCallback::~LoadCallback(void)
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-994242"></a>

## __anonfec3c8e20111::LoadCallback::QueryInterface

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 88 · function

```
HRESULT STDMETHODCALLTYPE __anonfec3c8e20111::LoadCallback::QueryInterface(REFIID riid,_COM_Outptr_ void __RPC_FAR * __RPC_FAR * ppvObject)
```

AST · строки 88–109

```
93 Если (!ppvObject)
95   Возвращает E_INVALIDARG
98 Записывает в *ppvObject значение NULL
99 Если (riid == IID_IUnknown || riid == IID_IDiaLoadCallback)
102   Записывает в *ppvObject значение this
103   Вызывает AddRef()
105   Возвращает NOERROR
108 Возвращает E_NOINTERFACE
```

<a id="sym-994243"></a>

## __anonfec3c8e20111::LoadCallback::AddRef

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 111 · function

```
ULONG STDMETHODCALLTYPE __anonfec3c8e20111::LoadCallback::AddRef(void)
```

AST · строки 111–115

```
113 Вызывает ::InterlockedIncrement(&m_refCount)
114 Возвращает m_refCount
```

<a id="sym-994244"></a>

## __anonfec3c8e20111::LoadCallback::Release

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 117 · function

```
ULONG STDMETHODCALLTYPE __anonfec3c8e20111::LoadCallback::Release(void)
```

AST · строки 117–127

```
120 Объявляет — ULONG refCount = ::InterlockedDecrement(&m_refCount);
121 Если (0 == m_refCount)
123   Операция — delete this
126 Возвращает refCount
```

<a id="sym-994245"></a>

## __anonfec3c8e20111::LoadCallback::NotifyDebugDir

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 129 · function

```
HRESULT STDMETHODCALLTYPE __anonfec3c8e20111::LoadCallback::NotifyDebugDir(BOOL fExecutable,DWORD cbData,BYTE * pbData)
```

AST · строки 129–139

```
134 Вызывает LC_UNUSED(fExecutable)
135 Вызывает LC_UNUSED(cbData)
136 Вызывает LC_UNUSED(pbData)
138 Возвращает S_OK
```

<a id="sym-994246"></a>

## __anonfec3c8e20111::LoadCallback::NotifyOpenDBG

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 141 · function

```
HRESULT STDMETHODCALLTYPE __anonfec3c8e20111::LoadCallback::NotifyOpenDBG(LPCOLESTR dbgPath,HRESULT resultCode)
```

AST · строки 141–149

```
145 Вызывает LC_UNUSED(dbgPath)
146 Вызывает LC_UNUSED(resultCode)
148 Возвращает S_OK
```

<a id="sym-994247"></a>

## __anonfec3c8e20111::LoadCallback::NotifyOpenPDB

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 151 · function

```
HRESULT STDMETHODCALLTYPE __anonfec3c8e20111::LoadCallback::NotifyOpenPDB(LPCOLESTR pdbPath,HRESULT resultCode)
```

AST · строки 151–172

```
155 Если (resultCode == S_OK)
158   Объявляет — const Filesystem::PathAttributes attributes = Filesystem::GetAttributes(pdbPath);
159   Объявляет — const uint64_t size = Filesystem::GetSize(attributes);
161   Если (m_openOptions & symbols::OpenOptions::ACCUMULATE_SIZE)
163     Вызывает LC_LOG_DEV("Loading PDB %S", pdbPath)
165     Вызывает g_loadedPdbSize.Accumulate(size)
166     Вызывает g_loadedPdbSize.Print()
167     Вызывает g_loadedPdbSize.ResetCurrent()
171 Возвращает S_OK
```

<a id="sym-994248"></a>

## __anonfec3c8e20111::LoadCallback::RestrictRegistryAccess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 174 · function

```
HRESULT STDMETHODCALLTYPE __anonfec3c8e20111::LoadCallback::RestrictRegistryAccess(void)
```

AST · строки 174–177

```
176 Возвращает S_OK
```

<a id="sym-994249"></a>

## __anonfec3c8e20111::LoadCallback::RestrictSymbolServerAccess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 179 · function

```
HRESULT STDMETHODCALLTYPE __anonfec3c8e20111::LoadCallback::RestrictSymbolServerAccess(void)
```

AST · строки 179–182

```
181 Возвращает S_OK
```

<a id="sym-994250"></a>

## __anonfec3c8e20111::CreateProvider

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 190 · function

```
symbols::Provider * __anonfec3c8e20111::CreateProvider(const wchar_t * filename,uint32_t openOptions)
```

AST · строки 190–312

```
193 Объявляет — std::wstring msdiaPath = Process::Current::GetImagePath().GetString();
194 Записывает в msdiaPath значение Filesystem::GetDirectory(msdiaPath.c_str()).GetString()
195 Обновляет msdiaPath операцией += с L"\\"
196 Обновляет msdiaPath операцией += с L"msdia140.dll"
198 Объявляет — HMODULE diaModule = ::LoadLibraryW(msdiaPath.c_str());
199 Если (diaModule == NULL)
201   Вызывает LC_WARNING_USER("msdia140.dll seems to be missing in the Live++ directory at path %S (module: %S)", msdiaPath.c_str(), filename)
204   Записывает в diaModule значение ::LoadLibraryW(L"msdia140.dll")
205   Если (diaModule == NULL)
207     Вызывает LC_ERROR_USER("No msdia140.dll found by the operating system (module: %S)", filename)
208     Возвращает nullptr
212 Операция — typedef decltype(&DllGetClassObject) DllGetClassObjectFunction;
214 Объявляет — DllGetClassObjectFunction getClassObjectFunction = reinterpret_cast<DllGetClassObjectFunction>(reinterpret_cast<uintptr_t>(::GetProcAddress(diaModule, "DllGetClassObject")));
215 Если (!getClassObjectFunction)
217   Вызывает LC_ERROR_USER("Could not find DllGetClassObject function in DIA DLL (module: %S)", filename)
218   Возвращает nullptr
221 Объявляет — IClassFactory* classFactory = nullptr;
223 Объявляет — const HRESULT hr = getClassObjectFunction(__uuidof(DiaSource), IID_IClassFactory, reinterpret_cast<void**>(&classFactory));
224 Если (FAILED(hr))
226   Вызывает LC_ERROR_USER("Cannot create IClassFactory instance (module: %S, error: 0x%X)", filename, hr)
227   Возвращает nullptr
230 Если (!classFactory)
232   Вызывает LC_ERROR_USER("IClassFactory interface not supported by DIA DLL (module: %S, error: 0x%X)", filename, hr)
233   Возвращает nullptr
237 Объявляет — IDiaDataSource* diaDataSource = nullptr;
239 Объявляет — const HRESULT hr = classFactory->CreateInstance(NULL, __uuidof(IDiaDataSource), reinterpret_cast<void**>(&diaDataSource));
240 Если (FAILED(hr))
242   Вызывает LC_ERROR_USER("Cannot create IDiaDataSource instance (module: %S, error: 0x%X)", filename, hr)
243   Возвращает nullptr
246 Вызывает classFactory->Release()
249 Объявляет — LoadCallback* callback = new LoadCallback(openOptions);
251 Объявляет — HRESULT hr = S_OK;
252 Если (openOptions & symbols::OpenOptions::USE_SYMBOL_SERVER)
256   Объявляет — std::wstring symbolPath(L"srv*");
257   Обновляет symbolPath операцией += с appSettings::GetSymbolsDirectory()
258   Обновляет symbolPath операцией += с L"*https://msdl.microsoft.com/download/symbols"
260   Записывает в hr значение diaDataSource->loadDataForExe(filename, symbolPath.c_str(), callback)
262 Иначе
264   Записывает в hr значение diaDataSource->loadDataForExe(filename, NULL, callback)
267 Если (hr != S_OK)
270   Если (hr == E_PDB_NO_DEBUG_INFO)
272     Вызывает LC_WARNING_USER("PDB file for module %S does not contain debug info", filename)
275   Иначе
275     Если (hr != E_PDB_NOT_FOUND)
277       Вызывает LC_ERROR_USER("Cannot load PDB file for module %S. Error: 0x%X", filename, hr)
281   Если (hr == E_PDB_NOT_FOUND)
283     Вызывает LC_WARNING_USER("No PDB file found for module %S. If this is a packaged build, make sure that debug files are being staged. Live coding will be disabled for this module.", Filesystem::GetFilename(filename).GetString())
287   Возвращает nullptr
290 Объявляет — IDiaSession* diaSession = nullptr;
291 Записывает в hr значение diaDataSource->openSession(&diaSession)
292 Если (hr != S_OK)
294   Вызывает LC_ERROR_USER("Cannot open PDB session for module %S. Error: 0x%X", filename, hr)
296   Возвращает nullptr
299 Объявляет — IDiaSymbol* globalScope = nullptr;
300 Записывает в hr значение diaSession->get_globalScope(&globalScope)
301 Если (hr != S_OK)
303   Вызывает LC_ERROR_USER("Cannot retrieve PDB global scope for module %S. Error: 0x%X", filename, hr)
305   Возвращает nullptr
308 Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(filename);
309 Объявляет — const uint64_t lastModification = Filesystem::GetLastModificationTime(attributes);
310 Объявляет — symbols::Provider* provider = new symbols::Provider { diaDataSource, diaSession, globalScope, lastModification };
311 Возвращает provider
```

<a id="sym-994251"></a>

## __anonfec3c8e20111::DoesCompilandBelongToLibrary

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 315 · function

```
bool __anonfec3c8e20111::DoesCompilandBelongToLibrary(const dia::SymbolName & libraryName)
```

AST · строки 315–341

```
317 Если (libraryName.GetString())
320   Объявляет — const Filesystem::Path libExtension = Filesystem::GetExtension(libraryName.GetString());
321   Если (libExtension.GetLength() != 0u)
324     Объявляет — const Filesystem::Path uppercaseExtensionName = libExtension.ToUpper();
325     Если (string::Contains(uppercaseExtensionName.GetString(), L".LIB"))
327       Возвращает true
330   Иначе
332     Объявляет — const std::wstring& uppercaseLibraryName = string::ToUpper(libraryName.GetString());
333     Если (string::Contains(uppercaseLibraryName.c_str(), L".LIB"))
335       Возвращает true
340 Возвращает false
```

<a id="sym-994252"></a>

## __anonfec3c8e20111::AddFileDependency

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 344 · function

```
void __anonfec3c8e20111::AddFileDependency(symbols::CompilandDB * compilandDb,const ImmutableString & changedSrcFile,const ImmutableString & recompiledObjFile,uint64_t srcFileLastModificationTime)
```

AST · строки 344–361

```
347 Объявляет — const auto& insertPair = compilandDb->dependencies.emplace(changedSrcFile, nullptr);
348 Объявляет — symbols::Dependency*& dependency = insertPair.first->second;
350 Если (insertPair.second)
353   Записывает в dependency значение LC_NEW(&g_dependencyAllocator, symbols::Dependency)
354   Записывает в dependency->lastModification значение srcFileLastModificationTime
355   Записывает в dependency->parentDirectory значение nullptr
356   Записывает в dependency->hadInitialChange значение false
360 Вызывает dependency->objPaths.push_back(recompiledObjFile)
```

<a id="sym-994253"></a>

## symbols::CreateNewSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 367 · function

```
Symbol * symbols::CreateNewSymbol(const ImmutableString & name,uint32_t rva,SymbolDB * db)
```

AST с фрагментами · строки 367–380

```
369 Объявляет — Symbol* symbol = LC_NEW(&g_symbolAllocator, Symbol) { name, rva };
370 Вызывает db->symbolsByName.emplace(name, symbol)
371 Вызывает db->symbolsByRva.emplace(rva, symbol)
374 Если (string::Find(name.c_str(), symbolPatterns::ANONYMOUS_NAMESPACE_PATTERN))
376   Вызывает db->ansSymbols.push_back(symbol)
379 Возвращает symbol
```

<a id="sym-994254"></a>

## symbols::OpenEXE

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 383 · function

```
Provider * symbols::OpenEXE(const wchar_t * filename,uint32_t openOptions)
```

Возвращает результат CreateProvider с аргументами filename, openOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает CreateProvider(filename, openOptions)
```

<a id="sym-994255"></a>

## symbols::Close

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 389 · function

```
void symbols::Close(Provider * provider)
```

AST · строки 389–399

```
391 Если (provider)
393   Вызывает memory::ReleaseAndNull(provider->globalScope)
394   Вызывает memory::ReleaseAndNull(provider->diaSession)
395   Вызывает memory::ReleaseAndNull(provider->diaDataSource)
397   Операция — delete provider
```

<a id="sym-994256"></a>

## symbols::ResetCachedUnityManifests

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 406 · function

```
void symbols::ResetCachedUnityManifests()
```

AST · строки 406–410

```
408 Объявляет — CriticalSection::ScopedLock lock(&g_objFileToCompilandIdCS);
409 Вызывает g_checkedUnityManifests.clear()
```

<a id="sym-994257"></a>

## symbols::TryGetCompilandIdFromUnityManifest

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 412 · function

```
bool symbols::TryGetCompilandIdFromUnityManifest(const std::wstring & objFile,uint32_t & compilandId)
```

AST · строки 412–491

```
414 Объявляет — std::wstring normalizedObjFile = Filesystem::NormalizePath(objFile.c_str()).GetString();
415 Объявляет — CriticalSection::ScopedLock lock(&g_objFileToCompilandIdCS);
418 Объявляет — std::unordered_map<std::wstring, uint32_t>::iterator it = g_objFileToCompilandId.find(normalizedObjFile);
419 Если (it == g_objFileToCompilandId.end())
422   Объявляет — std::wstring BaseDir = Filesystem::GetDirectory(normalizedObjFile.c_str()).GetString();
423   Объявляет — std::wstring ManifestFile = BaseDir + L"\\LiveCodingInfo.json";
426   Если (!g_checkedUnityManifests.insert(ManifestFile).second)
428     Возвращает false
432   Объявляет — FString FileContents;
433   Если (!FFileHelper::LoadFileToString(FileContents, ManifestFile.c_str()))
435     Возвращает false
439   Объявляет — TSharedPtr< FJsonObject > Object;
440   Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(FileContents);
441   Если (!FJsonSerializer::Deserialize(Reader, Object) || !Object.IsValid())
443     Вызывает LC_WARNING_USER("%S could not be parsed", ManifestFile.c_str())
444     Возвращает false
447   Объявляет — const TSharedPtr<FJsonObject>* FilesObject;
448   Если (!Object->TryGetObjectField(TEXT("RemapUnityFiles"), FilesObject))
450     Вызывает LC_WARNING_USER("%S is not a valid manifest file", ManifestFile.c_str())
451     Возвращает false
454   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : FilesObject->Get()->Values)
456     Объявляет — std::wstring UnityObjectFile = Filesystem::NormalizePath((BaseDir + L"\\" + *Pair.Key).c_str()).GetString();
457     Объявляет — uint32_t UnityCompilandId = uniqueId::Generate(UnityObjectFile);
458     Вызывает g_objFileToCompilandId.insert(std::make_pair(UnityObjectFile, UnityCompilandId))
460     Объявляет — const FJsonValue* Value = Pair.Value.Get();
461     Если (Value->Type != EJson::Array)
463       Вызывает LC_WARNING_USER("%S is not a valid manifest file", ManifestFile.c_str())
464       Возвращает false
467     Объявляет — const TArray<TSharedPtr<FJsonValue>>& SourceFileValues = Value->AsArray();
468     Перебор — for (const TSharedPtr<FJsonValue>& SourceFileValue : SourceFileValues)
470       Если (SourceFileValue->Type != EJson::String)
472         Вызывает LC_WARNING_USER("%S is not a valid manifest file", ManifestFile.c_str())
473         Возвращает false
476       Объявляет — std::wstring MemberObjFile = Filesystem::NormalizePath((BaseDir + L"\\" + *SourceFileValue->AsString()).c_str()).GetString();
477       Вызывает g_objFileToCompilandId.insert(std::make_pair(MemberObjFile, UnityCompilandId))
482   Записывает в it значение g_objFileToCompilandId.find(normalizedObjFile)
483   Если (it == g_objFileToCompilandId.end())
485     Возвращает false
489 Записывает в compilandId значение it->second
490 Возвращает true
```

<a id="sym-994258"></a>

## symbols::GetCompilandIdFromPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 493 · function

```
uint32_t symbols::GetCompilandIdFromPath(const std::wstring & objPath)
```

AST · строки 493–504

```
495 Объявляет — uint32 compilandId;
496 Если (TryGetCompilandIdFromUnityManifest(objPath, compilandId))
498   Возвращает compilandId
500 Иначе
502   Возвращает uniqueId::Generate(Filesystem::NormalizePath(objPath.c_str()).GetString())
```

<a id="sym-994259"></a>

## symbols::GatherSymbols

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 507 · function

```
SymbolDB * symbols::GatherSymbols(Provider * provider)
```

AST · строки 507–564

```
509 Объявляет — telemetry::Scope telemetryScope("Gathering symbols");
511 Объявляет — SymbolDB* symbolDB = new SymbolDB;
515 Объявляет — const types::vector<IDiaSymbol*>& publicSymbols = dia::GatherChildSymbols(provider->globalScope, SymTagPublicSymbol);
516 Объявляет — const size_t symbolCount = publicSymbols.size();
517 Вызывает symbolDB->symbolsByName.reserve(symbolCount)
518 Вызывает symbolDB->symbolsByRva.reserve(symbolCount)
519 Вызывает symbolDB->patchableFunctionSymbols.reserve(symbolCount)
520 Вызывает symbolDB->ansSymbols.reserve(16u)
522 Цикл — for (size_t i = 0u; i < symbolCount; ++i)
524   Объявляет — IDiaSymbol* publicSymbol = publicSymbols[i];
527   Объявляет — const dia::SymbolName& name = dia::GetSymbolName(publicSymbol);
528   Объявляет — const ImmutableString& symbolName = string::ToUtf8String(name.GetString());
530   Объявляет — const uint32_t rva = dia::GetSymbolRVA(publicSymbol);
531   Если (rva == 0u)
547     Вызывает symbolDB->symbolsWithoutRva.insert(symbolName)
549   Иначе
551     Объявляет — Symbol* symbol = CreateNewSymbol(symbolName, rva, symbolDB);
553     Если (dia::IsFunction(publicSymbol))
555       Вызывает symbolDB->patchableFunctionSymbols.push_back(symbol)
559   Вызывает publicSymbol->Release()
563 Возвращает symbolDB
```

<a id="sym-994260"></a>

## symbols::GatherContributions

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 567 · function

```
ContributionDB * symbols::GatherContributions(Provider * provider)
```

AST с фрагментами · строки 567–649

```
569 Объявляет — telemetry::Scope telemetryScope("Gathering contributions");
571 Объявляет — ContributionDB* contributionDB = new ContributionDB;
572 Объявляет — IDiaEnumSectionContribs* enumSectionContributions = dia::FindSectionContributionsEnumerator(provider->diaSession);
573 Если (enumSectionContributions)
575   Объявляет — LONG count = 0;
576   Вызывает enumSectionContributions->get_Count(&count)
578   Если (count > 0)
580     Объявляет — types::vector<IDiaSectionContrib*> sectionContributions;
581     Вызывает sectionContributions.resize(static_cast<size_t>(count))
582     Вызывает contributionDB->contributions.reserve(static_cast<size_t>(count))
584     Объявляет — ULONG fetched = 0u;
585     Вызывает enumSectionContributions->Next(static_cast<ULONG>(count), &sectionContributions[0], &fetched)
588     Объявляет — DWORD highestId = 0u;
589     Цикл — for (ULONG i = 0u; i < fetched; ++i)
591       Объявляет — IDiaSectionContrib* sectionContribution = sectionContributions[i];
593       Объявляет — DWORD id = 0u;
594       Вызывает sectionContribution->get_compilandId(&id)
596       Записывает в highestId значение std::max<DWORD>(highestId, id)
600     Вызывает contributionDB->originalStringTable.resize(highestId + 1u)
602     Цикл — for (ULONG i = 0u; i < fetched; ++i)
604       Объявляет — IDiaSectionContrib* sectionContribution = sectionContributions[i];
606       Объявляет — DWORD rva = 0u;
607       Вызывает sectionContribution->get_relativeVirtualAddress(&rva)
609       Объявляет — DWORD size = 0u;
610       Вызывает sectionContribution->get_length(&size)
612       Объявляет — DWORD id = 0u;
613       Вызывает sectionContribution->get_compilandId(&id)
615       Если (contributionDB->originalStringTable[id].GetLength() == 0)
617         Объявляет — IDiaSymbol* contributingCompiland = nullptr;
618         Вызывает sectionContribution->get_compiland(&contributingCompiland)
620         Если (contributingCompiland)
625           Объявляет — const dia::SymbolName& compilandName = dia::GetSymbolName(contributingCompiland);
626           Записывает в contributionDB->originalStringTable[id] значение string::ToUtf8String(compilandName.GetString())
628           Вызывает contributingCompiland->Release()
632       Если ((rva != 0u) && (size != 0u))
634         Объявляет — Contribution* newContribution = LC_NEW(&g_contributionAllocator, Contribution) { id, rva, size };
635         Вызывает contributionDB->contributions.emplace_back(newContribution)
638       Вызывает sectionContribution->Release()
642   Вызывает enumSectionContributions->Release()
646 Вызывает std::sort(contributionDB->contributions.begin(), contributionDB->contributions.end(), &SortContributionByAscendingRVA)
648 Возвращает contributionDB
```

<a id="sym-994261"></a>

## symbols::FinalizeContributions

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 652 · function

```
void symbols::FinalizeContributions(const CompilandDB * compilandDb,ContributionDB * db)
```

AST · строки 652–717

```
656 Объявляет — const size_t count = db->originalStringTable.size();
657 Вызывает db->objOnDiskStringTable.reserve(count)
659 Цикл — for (size_t i = 0u; i < count; ++i)
661   Объявляет — const ImmutableString& originalCompilandName = db->originalStringTable[i];
664   Объявляет — const auto it = compilandDb->compilandNameToObjOnDisk.find(originalCompilandName);
665   Если (it != compilandDb->compilandNameToObjOnDisk.end())
668     Вызывает db->objOnDiskStringTable.emplace_back(it->second)
670   Иначе
673     Вызывает db->objOnDiskStringTable.emplace_back(originalCompilandName)
678 Вызывает db->originalStringTable.clear()
679 Вызывает db->originalStringTable.shrink_to_fit()
684 Объявляет — const size_t count = db->objOnDiskStringTable.size();
685 Вызывает db->contributionsPerCompilandNameIndex.resize(count)
688 Цикл — for (size_t i = 0u; i < count; ++i)
690   Вызывает db->contributionsPerCompilandNameIndex[i].reserve(256u)
695 Перебор — for (auto it : db->contributions)
697   Объявляет — symbols::Contribution* contribution = it;
698   Вызывает db->contributionsPerCompilandNameIndex[contribution->compilandNameIndex].emplace_back(contribution)
702 Цикл — for (size_t i = 0u; i < count; ++i)
704   Вызывает db->contributionsPerCompilandNameIndex[i].shrink_to_fit()
710 Объявляет — const uint32_t count = static_cast<uint32_t>(db->objOnDiskStringTable.size());
711 Цикл — for (uint32_t i = 0u; i < count; ++i)
713   Объявляет — const ImmutableString& compilandName = db->objOnDiskStringTable[i];
714   Вызывает db->compilandNameToCompilandNameIndex.emplace(compilandName, i)
```

<a id="sym-994262"></a>

## symbols::GatherDiaCompilands

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 720 · function

```
DiaCompilandDB * symbols::GatherDiaCompilands(Provider * provider)
```

AST · строки 720–728

```
722 Объявляет — telemetry::Scope telemetryScope("Gathering DIA compilands");
724 Объявляет — DiaCompilandDB* database = new DiaCompilandDB;
725 Записывает в database->symbols значение dia::GatherChildSymbols(provider->globalScope, SymTagCompiland)
727 Возвращает database
```

<a id="sym-994263"></a>

## symbols::GatherCompilands

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 731 · function

```
CompilandDB * symbols::GatherCompilands(const Provider * provider,const DiaCompilandDB * diaCompilandDb,unsigned int splitAmalgamatedFilesThreshold,uint32_t compilandOptions)
```

AST с фрагментами · строки 731–1184

```
733 Объявляет — telemetry::Scope telemetryScope("Gathering compilands");
736 Объявляет — const bool generateLogs = (compilandOptions & CompilandOptions::GENERATE_LOGS) != 0u;
737 Объявляет — const bool forcePchPdbs = (compilandOptions & CompilandOptions::FORCE_PCH_PDBS) != 0u;
738 Объявляет — const bool trackObjOnly = (compilandOptions & CompilandOptions::TRACK_OBJ_ONLY) != 0u;
740 Объявляет — FileAttributeCache fileCache;
742 Объявляет — const size_t count = diaCompilandDb->symbols.size();
744 Объявляет — CompilandDB* compilandDb = new CompilandDB;
745 Вызывает compilandDb->compilands.reserve(count)
747 Цикл — for (size_t i = 0u; i < count; ++i)
749   Объявляет — IDiaSymbol* diaSymbol = diaCompilandDb->symbols[i];
753   Объявляет — const dia::SymbolName& diaCompilandPath = dia::GetSymbolName(diaSymbol);
754   Объявляет — std::wstring compilandPath(diaCompilandPath.GetString());
755   Объявляет — const std::wstring& uppercaseCompilandPath = string::ToUpper(compilandPath);
757   Объявляет — const bool isObjPath = string::Contains(uppercaseCompilandPath.c_str(), L".OBJ") || string::Contains(uppercaseCompilandPath.c_str(), L".O");
758   Если (isObjPath)
778     Объявляет — std::wstring environmentCompilandPath;
780     Объявляет — const types::vector<IDiaSymbol*>& environments = dia::GatherChildSymbols(diaSymbol, SymTagCompilandEnv);
781     Объявляет — const size_t environmentCount = environments.size();
783     Объявляет — unsigned int foundOptions = 0u;
784     Объявляет — std::wstring optionsCache[5u];
785     Цикл — for (size_t j = 0u; j < environmentCount; ++j)
787       Объявляет — IDiaSymbol* environment = environments[j];
788       Объявляет — const dia::SymbolName& environmentName = dia::GetSymbolName(environment);
789       Объявляет — const dia::Variant& environmentOption = dia::GetSymbolEnvironmentOption(environment);
791       Если (string::Matches(environmentName.GetString(), L"src"))
793         Записывает в optionsCache[0] значение environmentOption.GetString()
794         Операция — ++foundOptions
796       Иначе
796         Если (string::Matches(environmentName.GetString(), L"obj"))
798           Записывает в environmentCompilandPath значение environmentOption.GetString()
800         Иначе
800           Если (string::Matches(environmentName.GetString(), L"pdb"))
802             Записывает в optionsCache[1] значение environmentOption.GetString()
803             Операция — ++foundOptions
805           Иначе
805             Если (string::Matches(environmentName.GetString(), L"cwd"))
807               Записывает в optionsCache[2] значение environmentOption.GetString()
808               Операция — ++foundOptions
810             Иначе
810               Если (string::Matches(environmentName.GetString(), L"cl"))
813                 Записывает в optionsCache[3] значение Filesystem::NormalizePath(environmentOption.GetString()).GetString()
814                 Операция — ++foundOptions
816               Иначе
816                 Если (string::Matches(environmentName.GetString(), L"cmd"))
818                   Записывает в optionsCache[4] значение environmentOption.GetString()
819                   Операция — ++foundOptions
822       Вызывает environment->Release()
829     Объявляет — const FileAttributeCache::Data& cacheData = fileCache.UpdateCacheData(optionsCache[1]);
830     Если (!cacheData.exists)
832       Вызывает optionsCache[1].clear()
836     Объявляет — ImmutableString envSrcPath(string::ToUtf8String(optionsCache[0]));
837     Объявляет — ImmutableString envPdbPath(string::ToUtf8String(optionsCache[1]));
838     Объявляет — ImmutableString envCompilerWorkingDirectory(string::ToUtf8String(optionsCache[2]));
839     Объявляет — ImmutableString envCompilerPath(string::ToUtf8String(optionsCache[3]));
840     Объявляет — ImmutableString envCompilerCommandLine(string::ToUtf8String(optionsCache[4]));
843     Если (foundOptions < 5u)
845       Если (generateLogs)
847         Вызывает LC_LOG_DEV("Compiland missing info:")
848         Операция — LC_LOG_INDENT_DEV
849         Вызывает LC_LOG_DEV("obj: %S (env: %S)", compilandPath.c_str(), environmentCompilandPath.c_str())
850         Вызывает LC_LOG_DEV("src: %s", envSrcPath.c_str())
851         Вызывает LC_LOG_DEV("pdb: %s", envPdbPath.c_str())
852         Вызывает LC_LOG_DEV("cmp: %s", envCompilerPath.c_str())
853         Вызывает LC_LOG_DEV("cmd: %s", envCompilerCommandLine.c_str())
854         Вызывает LC_LOG_DEV("cwd: %s", envCompilerWorkingDirectory.c_str())
857       Переходит к следующей итерации — continue;
864     Если (Filesystem::GetDriveType(compilandPath.c_str()) == Filesystem::DriveType::OPTICAL)
866       Если (generateLogs)
868         Вызывает LC_LOG_DEV("Ignoring file %S on optical drive", compilandPath.c_str())
871       Переходит к следующей итерации — continue;
874     Объявляет — FileAttributeCache::Data cacheData = fileCache.UpdateCacheData(compilandPath);
875     Если (!cacheData.exists)
877       Если (generateLogs)
879         Вызывает LC_LOG_DEV("File %S does not exist, trying next candidate", compilandPath.c_str())
884       Объявляет — std::wstring testPath;
885       Объявляет — bool testFileExists = (environmentCompilandPath.length() != 0);
886       Если (testFileExists)
888         Записывает в testPath значение Filesystem::GetDirectory(environmentCompilandPath.c_str()).GetString()
889         Обновляет testPath операцией += с L"\\"
890         Обновляет testPath операцией += с Filesystem::GetFilename(compilandPath.c_str()).GetString()
892         Если (Filesystem::GetDriveType(testPath.c_str()) == Filesystem::DriveType::OPTICAL)
894           Если (generateLogs)
896             Вызывает LC_LOG_DEV("Ignoring file %S on optical drive", testPath.c_str())
899           Переходит к следующей итерации — continue;
902         Записывает в cacheData значение fileCache.UpdateCacheData(testPath)
903         Если (!cacheData.exists)
905           Если (generateLogs)
907             Вызывает LC_LOG_DEV("File %S does not exist, trying final candidate", testPath.c_str())
911         Записывает в testFileExists значение cacheData.exists
914       Если (!testFileExists)
918         Если (Filesystem::IsRelativePath(compilandPath.c_str()))
920           Записывает в testPath значение optionsCache[2]
921           Обновляет testPath операцией += с L"\\"
922           Обновляет testPath операцией += с compilandPath
924           Если (Filesystem::GetDriveType(testPath.c_str()) == Filesystem::DriveType::OPTICAL)
926             Если (generateLogs)
928               Вызывает LC_LOG_DEV("Ignoring file %S on optical drive", testPath.c_str())
931             Переходит к следующей итерации — continue;
934           Записывает в cacheData значение fileCache.UpdateCacheData(testPath)
935           Записывает в testFileExists значение cacheData.exists
938         Если (!testFileExists)
940           Если (generateLogs)
942             Вызывает LC_LOG_DEV("Compiland does not exist on disk:")
943             Операция — LC_LOG_INDENT_DEV
944             Вызывает LC_LOG_DEV("obj: %S (env: %S)", testPath.c_str(), environmentCompilandPath.c_str())
945             Вызывает LC_LOG_DEV("src: %s", envSrcPath.c_str())
946             Вызывает LC_LOG_DEV("pdb: %s", envPdbPath.c_str())
947             Вызывает LC_LOG_DEV("cmp: %s", envCompilerPath.c_str())
948             Вызывает LC_LOG_DEV("cmd: %s", envCompilerCommandLine.c_str())
949             Вызывает LC_LOG_DEV("cwd: %s", envCompilerWorkingDirectory.c_str())
952           Переходит к следующей итерации — continue;
956       Записывает в compilandPath значение testPath
961     Если (cacheData.lastModificationTime > provider->lastModificationTime)
963       Вызывает LC_WARNING_USER("Ignoring compiland %S because it is newer than the module it belongs to.", compilandPath.c_str())
964       Переходит к следующей итерации — continue;
968     Объявляет — const std::wstring normalizedCompilandPath = Filesystem::NormalizePath(compilandPath.c_str()).GetString();
971     Объявляет — const bool splitAmalgamatedFiles = (splitAmalgamatedFilesThreshold > 1u);
972     Если (splitAmalgamatedFiles)
974       Если (compilerOptions::UsesMinimalRebuild(envCompilerCommandLine.c_str()))
976         Вызывает LC_ERROR_USER("Compiland %S uses compiler option \"Enable Minimal Rebuild (/Gm)\" which is incompatible with automatic splitting of amalgamated/unity files. Recompilation of this file will most likely be skipped by the compiler.", compilandPath.c_str())
984     Объявляет — bool usesLTCG = false;
985     Объявляет — bool isHotpatchable = false;
986     Объявляет — const types::vector<IDiaSymbol*>& details = dia::GatherChildSymbols(diaSymbol, SymTagCompilandDetails);
987     Объявляет — const size_t detailCount = details.size();
988     Цикл — for (size_t j = 0u; j < detailCount; ++j)
990       Объявляет — IDiaSymbol* detail = details[j];
991       Если (dia::WasCompiledWithLTCG(detail))
993         Записывает в usesLTCG значение true
995       Если (dia::WasCompiledWithHotpatch(detail))
997         Записывает в isHotpatchable значение true
999       Вызывает detail->Release()
1002     Если (!isHotpatchable)
1004       Вызывает LC_WARNING_USER("Compiland %S was not compiled with Hotpatch support, some functions might not be patchable", compilandPath.c_str())
1007     Если (usesLTCG)
1009       Вызывает LC_ERROR_USER("Compiland %S was compiled with unsupported option \"Whole Program Optimization (/GL)\" and cannot be analyzed", compilandPath.c_str())
1010       Переходит к следующей итерации — continue;
1014     Объявляет — const bool isPartOfLibrary = DoesCompilandBelongToLibrary(dia::GetSymbolLibraryName(diaSymbol));
1015     Объявляет — Compiland* compiland = LC_NEW(&g_compilandAllocator, Compiland)
1017     Операция — string::ToUtf8String(compilandPath), envSrcPath, envPdbPath, envCompilerPath, envCompilerCommandLine, envCompilerWorkingDirectory, ImmutableString(""), // amalgamation .obj path nullptr, // file indices // BEGIN EPIC MOD GetCompilandIdFromPath(normalizedCompilandPath), // unique ID // END EPIC MOD Compiland::Type::SINGLE_FILE, // type of file isPartOfLibrary, // isPartOfLibrary false
1036     Если (generateLogs)
1038       Вызывает LC_LOG_DEV("Adding compiland %S", compilandPath.c_str())
1039       Операция — LC_LOG_INDENT_DEV
1049     Объявляет — const std::wstring srcFileOnlyLowercase = string::ToLower(Filesystem::GetFilename(optionsCache[0].c_str()).GetString());
1051     Объявляет — const ObjPath objPath(string::ToUtf8String(normalizedCompilandPath));
1053     Если (trackObjOnly)
1058       Если (Filesystem::GetDriveType(normalizedCompilandPath.c_str()) == Filesystem::DriveType::OPTICAL)
1060         Если (generateLogs)
1062           Вызывает LC_LOG_DEV("Ignoring file %S on optical drive", normalizedCompilandPath.c_str())
1065         Переходит к следующей итерации — continue;
1068       Объявляет — const FileAttributeCache::Data& cacheData = fileCache.UpdateCacheData(normalizedCompilandPath);
1069       Если (cacheData.exists)
1071         Вызывает AddFileDependency(compilandDb, objPath, objPath, cacheData.lastModificationTime)
1072         Вызывает compilandDb->compilands.insert(std::make_pair(objPath, compiland))
1073         Вызывает compilandDb->compilandNameToObjOnDisk.emplace(string::ToUtf8String(diaCompilandPath.GetString()), objPath)
1076       Переходит к следующей итерации — continue;
1080     Объявляет — types::vector<IDiaSourceFile*> sourceFiles = dia::GatherCompilandFiles(provider->diaSession, diaSymbol);
1081     Объявляет — const size_t fileCount = sourceFiles.size();
1083     Объявляет — types::vector<std::wstring> includeFilePaths;
1084     Вызывает includeFilePaths.reserve(fileCount)
1086     Цикл — for (size_t j = 0u; j < fileCount; ++j)
1088       Объявляет — IDiaSourceFile* sourceFile = sourceFiles[j];
1089       Объявляет — const dia::SymbolName& filename = dia::GetSymbolFilename(sourceFile);
1090       Объявляет — const std::wstring wideFilename(filename.GetString());
1092       Вызывает includeFilePaths.push_back(wideFilename)
1094       Вызывает sourceFile->Release()
1101       Объявляет — const std::wstring lowercaseFilename = string::ToLower(wideFilename);
1102       Объявляет — const std::wstring lowercaseFilenameOnly = Filesystem::GetFilename(lowercaseFilename.c_str()).GetString();
1103       Если (string::Matches(lowercaseFilenameOnly.c_str(), srcFileOnlyLowercase.c_str()))
1111         Объявляет — const FileAttributeCache::Data& cacheData = fileCache.UpdateCacheData(wideFilename);
1112         Если (cacheData.exists)
1114           Записывает в compiland->srcPath значение string::ToUtf8String(lowercaseFilename)
1119     Вызывает amalgamation::SplitAmalgamatedCompilands(splitAmalgamatedFilesThreshold, compilandDb, compiland, includeFilePaths, diaCompilandPath.GetString(), compilandPath, fileCache, generateLogs, provider->lastModificationTime)
1131   Если (forcePchPdbs && !trackObjOnly)
1135     Операция — struct Hasher { inline size_t operator()(const std::string& key) const { return XXH32(key.c_str(), key.length() * sizeof(char), 0u); } }
1143     Объявляет — types::unordered_map_with_hash<std::string, ImmutableString, Hasher> pchPathToPdbPath;
1145     Перебор — for (auto it : compilandDb->compilands)
1147       Объявляет — symbols::Compiland* compiland = it.second;
1148       Если (compilerOptions::CreatesPrecompiledHeader(compiland->commandLine.c_str()))
1150         Объявляет — const std::string pchPath = compilerOptions::GetPrecompiledHeaderPath(compiland->commandLine.c_str());
1151         Если (pchPath.length() != 0u)
1153           Вызывает pchPathToPdbPath.emplace(pchPath, compiland->pdbPath)
1154           Вызывает LC_LOG_DEV("Found PCH %s using PDB %s", pchPath.c_str(), compiland->pdbPath.c_str())
1160     Перебор — for (auto it : compilandDb->compilands)
1162       Объявляет — Compiland* compiland = it.second;
1163       Если (compilerOptions::UsesPrecompiledHeader(compiland->commandLine.c_str()))
1165         Объявляет — const std::string pchPath = compilerOptions::GetPrecompiledHeaderPath(compiland->commandLine.c_str());
1166         Если (pchPath.length() != 0u)
1168           Объявляет — const auto findIt = pchPathToPdbPath.find(pchPath);
1169           Если (findIt != pchPathToPdbPath.end())
1171             Объявляет — const ImmutableString pchPdbPath = findIt->second;
1172             Объявляет — const ImmutableString& objPath = it.first;
1173             Вызывает LC_LOG_DEV("Forcing compiland %s to use PCH PDB %s", objPath.c_str(), pchPdbPath.c_str())
1174             Записывает в compiland->pdbPath значение ImmutableString(pchPdbPath.c_str())
1181   Вызывает LC_LOG_TELEMETRY("Compiland filecache touched %zu files", fileCache.GetEntryCount())
1183   Возвращает compilandDb
```

<a id="sym-994264"></a>

## symbols::GatherCompilands::Hasher::operator ()

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1137 · function

```
size_t symbols::GatherCompilands::Hasher::operator ()(const std::string & key) const
```

AST · строки 1137–1140

```
1139 Возвращает XXH32(key.c_str(), key.length() * sizeof(char), 0u)
```

<a id="sym-994265"></a>

## symbols::GatherLibraries

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1187 · function

```
LibraryDB * symbols::GatherLibraries(const DiaCompilandDB * diaCompilandDb)
```

AST · строки 1187–1226

```
1189 Объявляет — telemetry::Scope telemetryScope("Gathering libraries");
1196 Объявляет — LibraryDB* libraryDb = new LibraryDB;
1197 Вызывает libraryDb->libraries.reserve(64u)
1199 Объявляет — types::StringSet foundLibraries;
1200 Вызывает foundLibraries.reserve(64u)
1202 Объявляет — const size_t count = diaCompilandDb->symbols.size();
1203 Цикл — for (size_t i = 0u; i < count; ++i)
1205   Объявляет — IDiaSymbol* diaSymbol = diaCompilandDb->symbols[i];
1208   Объявляет — const dia::SymbolName& libraryName = dia::GetSymbolLibraryName(diaSymbol);
1209   Если (DoesCompilandBelongToLibrary(libraryName))
1211     Объявляет — ImmutableString lib = string::ToUtf8String(libraryName.GetString());
1216     Объявляет — const auto insertIt = foundLibraries.emplace(lib);
1217     Если (insertIt.second)
1220       Вызывает libraryDb->libraries.emplace_back(std::move(lib))
1225 Возвращает libraryDb
```

<a id="sym-994266"></a>

## symbols::FindLinkerSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1229 · function

```
IDiaSymbol * symbols::FindLinkerSymbol(const DiaCompilandDB * diaCompilandDb)
```

AST · строки 1229–1250

```
1231 Объявляет — telemetry::Scope telemetryScope("Finding linker symbol");
1233 Объявляет — const size_t count = diaCompilandDb->symbols.size();
1234 Цикл — for (size_t i = 0u; i < count; ++i)
1236   Объявляет — IDiaSymbol* diaSymbol = diaCompilandDb->symbols[i];
1239   Объявляет — const dia::SymbolName& compilandPath = dia::GetSymbolName(diaSymbol);
1240   Объявляет — const bool isLinkerInfo = string::Matches(compilandPath.GetString(), L"* Linker *");
1241   Если (isLinkerInfo)
1244     Вызывает diaSymbol->AddRef()
1245     Возвращает diaSymbol
1249 Возвращает nullptr
```

<a id="sym-994267"></a>

## symbols::GatherLinker

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1253 · function

```
LinkerDB * symbols::GatherLinker(IDiaSymbol * linkerSymbol)
```

AST · строки 1253–1308

```
1255 Объявляет — telemetry::Scope telemetryScope("Gathering linker");
1257 Объявляет — LinkerDB* linkerDb = new LinkerDB;
1258 Если (!linkerSymbol)
1260   Вызывает LC_ERROR_DEV("Invalid linker symbol in GatherLinker")
1261   Возвращает linkerDb
1265 Записывает в linkerDb->linkerPath значение ImmutableString("")
1268 Объявляет — unsigned int foundOptions = 0u;
1269 Объявляет — const types::vector<IDiaSymbol*>& environments = dia::GatherChildSymbols(linkerSymbol, SymTagCompilandEnv);
1270 Объявляет — const size_t count = environments.size();
1271 Цикл — for (size_t i = 0u; i < count; ++i)
1273   Объявляет — IDiaSymbol* environment = environments[i];
1274   Объявляет — const dia::SymbolName& environmentName = dia::GetSymbolName(environment);
1275   Объявляет — const dia::Variant& environmentOption = dia::GetSymbolEnvironmentOption(environment);
1277   Если (string::Matches(environmentName.GetString(), L"pdb"))
1279     Записывает в linkerDb->pdbPath значение string::ToUtf8String(environmentOption.GetString())
1280     Операция — ++foundOptions
1282   Иначе
1282     Если (string::Matches(environmentName.GetString(), L"cwd"))
1285       Записывает в linkerDb->workingDirectory значение string::ToUtf8String(environmentOption.GetString())
1287     Иначе
1287       Если (string::Matches(environmentName.GetString(), L"exe"))
1290         Записывает в linkerDb->linkerPath значение string::ToUtf8String(Filesystem::NormalizePath(environmentOption.GetString()).GetString())
1291         Операция — ++foundOptions
1293       Иначе
1293         Если (string::Matches(environmentName.GetString(), L"cmd"))
1296           Записывает в linkerDb->commandLine значение string::ToUtf8String(environmentOption.GetString())
1299   Вызывает environment->Release()
1302 Если (foundOptions < 2u)
1304   Вызывает LC_WARNING_USER("Could not find linker environment in PDB. Make sure to generate a full PDB (e.g. using /DEBUG:FULL) and not a partial PDB (e.g. using /DEBUG:FASTLINK)")
1307 Возвращает linkerDb
```

<a id="sym-994268"></a>

## symbols::GatherThunks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1311 · function

```
ThunkDB * symbols::GatherThunks(IDiaSymbol * linkerSymbol)
```

AST · строки 1311–1348

```
1314 Объявляет — telemetry::Scope telemetryScope("Gathering thunks");
1316 Объявляет — ThunkDB* thunkDb = new ThunkDB;
1317 Если (!linkerSymbol)
1319   Вызывает LC_ERROR_DEV("Invalid linker symbol in GatherThunks")
1320   Возвращает thunkDb
1323 Объявляет — const types::vector<IDiaSymbol*>& thunks = dia::GatherChildSymbols(linkerSymbol, SymTagThunk);
1324 Объявляет — const size_t count = thunks.size();
1325 Вызывает thunkDb->thunksFromTableEntryToTarget.reserve(count)
1326 Вызывает thunkDb->thunksFromTargetToTableEntries.reserve(count)
1328 Цикл — for (size_t i = 0u; i < count; ++i)
1330   Объявляет — IDiaSymbol* thunk = thunks[i];
1332   Объявляет — DWORD rva = 0u;
1333   Вызывает thunk->get_relativeVirtualAddress(&rva)
1335   Объявляет — DWORD targetRva = 0u;
1336   Вызывает thunk->get_targetRelativeVirtualAddress(&targetRva)
1338   Если ((rva != 0u) && (targetRva != 0u))
1340     Вызывает thunkDb->thunksFromTableEntryToTarget.emplace(rva, targetRva)
1341     Вызывает thunkDb->thunksFromTargetToTableEntries[targetRva].push_back(rva)
1344   Вызывает thunk->Release()
1347 Возвращает thunkDb
```

<a id="sym-994269"></a>

## symbols::GatherImageSections

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1351 · function

```
ImageSectionDB * symbols::GatherImageSections(IDiaSymbol * linkerSymbol)
```

AST · строки 1351–1388

```
1354 Объявляет — telemetry::Scope telemetryScope("Gathering image sections");
1356 Объявляет — ImageSectionDB* imageSectionDb = new ImageSectionDB;
1357 Если (!linkerSymbol)
1359   Вызывает LC_ERROR_DEV("Invalid linker symbol in GatherImageSections")
1360   Возвращает imageSectionDb
1363 Объявляет — const types::vector<IDiaSymbol*>& sections = dia::GatherChildSymbols(linkerSymbol, SymTagCoffGroup);
1364 Объявляет — const size_t count = sections.size();
1365 Вызывает imageSectionDb->sectionNames.reserve(count)
1366 Вызывает imageSectionDb->sectionsByName.reserve(count)
1367 Вызывает imageSectionDb->sections.reserve(count)
1369 Цикл — for (size_t i = 0u; i < count; ++i)
1371   Объявляет — IDiaSymbol* diaSection = sections[i];
1372   Объявляет — const dia::SymbolName& diaSectionName = dia::GetSymbolName(diaSection);
1374   Объявляет — const ImmutableString sectionName = string::ToUtf8String(diaSectionName.GetString());
1375   Объявляет — const ImageSection section = { static_cast<uint32_t>(i), dia::GetSymbolRVA(diaSection), dia::GetSymbolSize(diaSection) };
1377   Вызывает imageSectionDb->sectionNames.push_back(sectionName)
1378   Вызывает imageSectionDb->sections.push_back(section)
1379   Вызывает imageSectionDb->sectionsByName.emplace(std::move(sectionName), std::move(section))
1381   Вызывает diaSection->Release()
1385 Вызывает std::sort(imageSectionDb->sections.begin(), imageSectionDb->sections.end(), &SortImageSectionByAscendingRVA)
1387 Возвращает imageSectionDb
```

<a id="sym-994270"></a>

## symbols::GatherDynamicInitializers

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1391 · function

```
DynamicInitializerDB symbols::GatherDynamicInitializers(const Provider * provider,const executable::Image * image,const executable::ImageSectionDB * imageSections,const ImageSectionDB * imageSectionDb,const ContributionDB * contributionDb,const CompilandDB * compilandDb,const CoffCache<coff::CoffDB> * coffCache,SymbolDB * symbolDb)
```

AST · строки 1391–1677

```
1393 Объявляет — telemetry::Scope telemetryScope("Gathering dynamic initializers");
1395 Объявляет — DynamicInitializerDB initializerDb;
1398 Объявляет — const symbols::Symbol* firstInitializerSymbol = symbols::FindSymbolByName(symbolDb, ImmutableString(LC_IDENTIFIER("__xc_a")));
1399 Объявляет — const symbols::Symbol* lastInitializerSymbol = symbols::FindSymbolByName(symbolDb, ImmutableString(LC_IDENTIFIER("__xc_z")));
1401 Если (!firstInitializerSymbol)
1403   Вызывает LC_ERROR_DEV("Cannot find start of dynamic initializer range")
1404   Возвращает initializerDb
1407 Если (!lastInitializerSymbol)
1409   Вызывает LC_ERROR_DEV("Cannot find end of dynamic initializer range")
1410   Возвращает initializerDb
1413 Вызывает LC_LOG_DEV("Found dynamic initializer range from 0x%X to 0x%X", firstInitializerSymbol->rva, lastInitializerSymbol->rva)
1414 Операция — LC_LOG_INDENT_DEV
1417 Операция — typedef _PVFV DynamicInitializer;
1421 Объявляет — const uint32_t firstRva = firstInitializerSymbol->rva + sizeof(DynamicInitializer);
1422 Объявляет — const uint32_t lastRva = lastInitializerSymbol->rva - sizeof(DynamicInitializer);
1425 Объявляет — const symbols::ImageSection* firstSection = symbols::FindImageSectionByRVA(imageSectionDb, firstRva);
1426 Если (!firstSection)
1428   Вызывает LC_ERROR_USER("Could not find image section containing dynamic initializers.\nThis will lead to constructors of global and static variables being called again for the next patch, likely leading to unexpected behaviour.")
1429   Возвращает initializerDb
1432 Объявляет — const symbols::ImageSection* lastSection = symbols::FindImageSectionByRVA(imageSectionDb, lastRva);
1433 Если (!lastSection)
1435   Вызывает LC_ERROR_USER("Could not find image section containing dynamic initializers.\nThis will lead to constructors of global and static variables being called again for the next patch, likely leading to unexpected behaviour.")
1436   Возвращает initializerDb
1439 Объявляет — const size_t maxInitializerCount = (lastSection->rva + lastSection->size - firstSection->rva) / sizeof(DynamicInitializer);
1440 Вызывает initializerDb.dynamicInitializers.reserve(maxInitializerCount)
1443 Объявляет — auto contributionIt = std::lower_bound(contributionDb->contributions.begin(), contributionDb->contributions.end(), firstRva, &ContributionHasLowerRvaLowerBound);
1444 Цикл — for (const symbols::ImageSection* section = firstSection; section <= lastSection; ++section)
1446   Объявляет — const uint32_t sectionStart = section->rva;
1447   Объявляет — const uint32_t sectionEnd = sectionStart + section->size;
1448   Объявляет — const ImmutableString& sectionName = symbols::GetImageSectionName(imageSectionDb, section);
1449   Вызывает LC_LOG_DEV("Section %s from 0x%X to 0x%X", sectionName.c_str(), sectionStart, sectionEnd)
1450   Операция — LC_LOG_INDENT_DEV
1452   Объявляет — types::StringMap<uint32_t> unknownInitializers;
1453   Вызывает unknownInitializers.reserve(64u)
1454   Цикл с условием — while (contributionIt != contributionDb->contributions.end())
1456     Объявляет — const symbols::Contribution* contribution = *contributionIt;
1459     Если (contribution->rva < sectionStart)
1461       Переходит к следующей итерации — continue;
1465     Если (contribution->rva >= sectionEnd)
1467       Выходит из ближайшего цикла или switch — break;
1470     Объявляет — const ImmutableString& compilandName = symbols::GetContributionCompilandName(contributionDb, contribution);
1471     Вызывает LC_LOG_DEV("Contribution from file %s at RVA 0x%X with size %d", compilandName.c_str(), contribution->rva, contribution->size)
1472     Операция — ++contributionIt
1476     Объявляет — const coff::CoffDB* coffDb = coffCache->Lookup(compilandName);
1477     Если (coffDb)
1480       Объявляет — const std::vector<const coff::CrtSection*>& crtSections = coff::FindMatchingCrtSections(coffDb, sectionName, contribution->size);
1481       Если (crtSections.size() == 1u)
1484         Объявляет — const coff::CrtSection* crtSection = crtSections[0];
1485         Объявляет — const size_t count = crtSection->symbols.size();
1486         Цикл — for (size_t i = 0u; i < count; ++i)
1488           Объявляет — const coff::Symbol* symbol = crtSection->symbols[i];
1489           Объявляет — const ImmutableString& symbolName = coff::GetSymbolName(coffDb, symbol);
1490           Объявляет — const uint32_t sectionRelativeRva = symbol->rva - crtSection->rawDataRva;
1491           Объявляет — const uint32_t rva = contribution->rva + sectionRelativeRva;
1492           Вызывает LC_LOG_DEV("Found dynamic initializer %s at 0x%X (fast path)", symbolName.c_str(), rva)
1496           Объявляет — symbols::Symbol* newSymbol = CreateNewSymbol(symbolName, rva, symbolDb);
1498           Вызывает initializerDb.dynamicInitializers.push_back(newSymbol)
1501       Иначе
1516         Объявляет — size_t symbolIndex = 0u;
1517         Цикл — for (uint32_t initializerRva = contribution->rva; initializerRva < contribution->rva + contribution->size; initializerRva += sizeof(DynamicInitializer), ++symbolIndex)
1519           Объявляет — const symbols::Symbol* knownSymbol = symbols::FindSymbolByRVA(symbolDb, initializerRva);
1520           Если (knownSymbol)
1522             Вызывает LC_LOG_DEV("Known dynamic initializer %s at 0x%X (slow path)", knownSymbol->name.c_str(), initializerRva)
1523             Вызывает initializerDb.dynamicInitializers.push_back(knownSymbol)
1525             Переходит к следующей итерации — continue;
1530           Ветка препроцессора — #if LC_64_BIT
1531             Объявляет — const uint64_t dynamicInitializerAddress = executable::ReadFromImage<uint64_t>(image, imageSections, initializerRva);
1532             Ветка препроцессора — #else
1533               Объявляет — const uint32_t dynamicInitializerAddress = executable::ReadFromImage<uint32_t>(image, imageSections, initializerRva);
1538           Объявляет — const uint32_t dynamicInitializerRva = static_cast<uint32_t>(dynamicInitializerAddress - executable::GetPreferredBase(image));
1541           Объявляет — IDiaSymbol* dynamicInitializerSymbol = dia::FindSymbolByRVA(provider->diaSession, dynamicInitializerRva);
1542           Если (dynamicInitializerSymbol)
1547             Объявляет — std::wstring diaSymbolName(dia::GetSymbolName(dynamicInitializerSymbol).GetString());
1553             Объявляет — size_t crtSectionSymbolCount = 0u;
1554             Объявляет — const size_t crtSectionCount = crtSections.size();
1555             Цикл — for (size_t i = 0u; i < crtSectionCount; ++i)
1557               Объявляет — const coff::CrtSection* crtSection = crtSections[i];
1558               Обновляет crtSectionSymbolCount операцией += с crtSection->symbols.size()
1561               Если (crtSection->symbols.size() == 0u)
1563                 Переходит к следующей итерации — continue;
1565               Если (symbolIndex >= crtSection->symbols.size())
1567                 Переходит к следующей итерации — continue;
1570               Объявляет — const coff::Symbol* coffSymbol = crtSection->symbols[symbolIndex];
1571               Объявляет — const size_t relocationCount = coffSymbol->relocations.size();
1575               Если (relocationCount == 1u)
1577                 Объявляет — const coff::Relocation* relocation = coffSymbol->relocations[0];
1578                 Объявляет — const ImmutableString& dstSymbolName = coff::GetRelocationDstSymbolName(coffDb, relocation);
1582                 Объявляет — std::wstring dstSymbolUndecoratedName = string::ToWideString(UndecorateSymbolName(dstSymbolName));
1583                 Если (string::Contains(dstSymbolUndecoratedName.c_str(), diaSymbolName.c_str()))
1587                   Объявляет — const ImmutableString& coffSymbolName = coff::GetSymbolName(coffDb, coffSymbol);
1588                   Вызывает LC_LOG_DEV("Found dynamic initializer %s at 0x%X (points to %s at 0x%X) (slow path)", coffSymbolName.c_str(), initializerRva, dstSymbolName.c_str(), dynamicInitializerRva)
1594                   Объявляет — symbols::Symbol* newSymbol = CreateNewSymbol(coffSymbolName, initializerRva, symbolDb);
1596                   Вызывает initializerDb.dynamicInitializers.push_back(newSymbol)
1598                   Переходит к метке — goto symbolFound;
1605             Если (crtSectionSymbolCount != 0u)
1607               Вызывает LC_ERROR_DEV("Could not find dynamic initializer symbol %S for compiland %s", diaSymbolName.c_str(), compilandName.c_str())
1610             Операция — symbolFound: dynamicInitializerSymbol->Release();
1613           Иначе
1615             Вызывает LC_ERROR_DEV("Could not find DIA dynamic initializer symbol at 0x%X in compiland %s", dynamicInitializerRva, compilandName.c_str())
1620     Иначе
1622       Объявляет — const Compiland* compiland = FindCompiland(compilandDb, compilandName);
1623       Если (compiland)
1628         Цикл — for (uint32_t initializerRva = contribution->rva; initializerRva < contribution->rva + contribution->size; initializerRva += sizeof(DynamicInitializer))
1630           Объявляет — const symbols::Symbol* knownSymbol = symbols::FindSymbolByRVA(symbolDb, initializerRva);
1631           Если (knownSymbol)
1633             Вызывает LC_LOG_DEV("Known dynamic initializer %s at 0x%X (compiland, no DB)", knownSymbol->name.c_str(), initializerRva)
1634             Вызывает initializerDb.dynamicInitializers.push_back(knownSymbol)
1638       Иначе
1650         Объявляет — const auto counterIt = unknownInitializers.emplace(compilandName, 0u);
1651         Объявляет — uint32_t& compilandCounter = counterIt.first->second;
1652         Цикл — for (uint32_t rva = contribution->rva; rva < contribution->rva + contribution->size; rva += sizeof(DynamicInitializer))
1657           Объявляет — std::string symbolName("$di$");
1658           Обновляет symbolName операцией += с std::to_string(compilandCounter)
1659           Обновляет symbolName операцией += с coff::GetCoffSuffix()
1660           Обновляет symbolName операцией += с std::to_string(uniqueId::Generate(string::ToWideString(compilandName)))
1662           Объявляет — ImmutableString fullPath(symbolName.c_str());
1663           Вызывает LC_LOG_DEV("Found dynamic initializer %s at 0x%X", fullPath.c_str(), rva)
1665           Объявляет — symbols::Symbol* newSymbol = CreateNewSymbol(fullPath, rva, symbolDb);
1667           Вызывает initializerDb.dynamicInitializers.push_back(newSymbol)
1669           Операция — ++compilandCounter
1676 Возвращает initializerDb
```

<a id="sym-994271"></a>

## symbols::DestroyLinkerSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1680 · function

```
void symbols::DestroyLinkerSymbol(IDiaSymbol * symbol)
```

AST · строки 1680–1686

```
1682 Если (symbol)
1684   Вызывает symbol->Release()
```

<a id="sym-994272"></a>

## symbols::DestroyDiaCompilandDB

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1689 · function

```
void symbols::DestroyDiaCompilandDB(DiaCompilandDB * db)
```

AST · строки 1689–1699

```
1691 Объявляет — const size_t count = db->symbols.size();
1692 Цикл — for (size_t i = 0u; i < count; ++i)
1694   Объявляет — IDiaSymbol* symbol = db->symbols[i];
1695   Вызывает symbol->Release()
1698 Операция — delete db
```

<a id="sym-994273"></a>

## symbols::DestroyModuleDB

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1702 · function

```
void symbols::DestroyModuleDB(ModuleDB * db)
```

AST · строки 1702–1705

```
1704 Операция — delete db
```

<a id="sym-994274"></a>

## symbols::DestroyCompilandDB

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1708 · function

```
void symbols::DestroyCompilandDB(CompilandDB * db)
```

AST · строки 1708–1724

```
1710 Цикл — for (auto it = db->compilands.begin(); it != db->compilands.end(); ++it)
1712   Объявляет — Compiland* compiland = it->second;
1713   Операция — delete compiland->sourceFiles
1714   Вызывает LC_FREE(&g_compilandAllocator, compiland, sizeof(Compiland))
1717 Цикл — for (auto it = db->dependencies.begin(); it != db->dependencies.end(); ++it)
1719   Объявляет — Dependency* dependency = it->second;
1720   Вызывает LC_FREE(&g_dependencyAllocator, dependency, sizeof(Dependency))
1723 Операция — delete db
```

<a id="sym-994275"></a>

## symbols::MergeCompilandsAndDependencies

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1727 · function

```
void symbols::MergeCompilandsAndDependencies(CompilandDB * existingDb,CompilandDB * mergedDb)
```

AST · строки 1727–1781

```
1730 Цикл — for (auto compilandIt = mergedDb->compilands.begin(); compilandIt != mergedDb->compilands.end(); ++compilandIt)
1732   Объявляет — const symbols::FilePath& filePath = compilandIt->first;
1733   Объявляет — symbols::Compiland* newCompiland = compilandIt->second;
1735   Объявляет — auto it = existingDb->compilands.find(filePath);
1736   Если (it == existingDb->compilands.end())
1739     Вызывает existingDb->compilands.emplace(filePath, newCompiland)
1741   Иначе
1744     Записывает в it->second->sourceFiles значение newCompiland->sourceFiles
1747   Записывает в newCompiland->sourceFiles значение nullptr
1751 Цикл — for (auto compilandIt = mergedDb->dependencies.begin(); compilandIt != mergedDb->dependencies.end(); ++compilandIt)
1753   Объявляет — const symbols::FilePath& filePath = compilandIt->first;
1754   Объявляет — symbols::Dependency* newDependency = compilandIt->second;
1757   Объявляет — auto it = existingDb->dependencies.find(filePath);
1758   Если (it != existingDb->dependencies.end())
1762     Объявляет — symbols::Dependency* existingDependency = it->second;
1764     Объявляет — types::StringSet paths;
1765     Вызывает paths.insert(existingDependency->objPaths.begin(), existingDependency->objPaths.end())
1766     Вызывает paths.insert(newDependency->objPaths.begin(), newDependency->objPaths.end())
1768     Вызывает existingDependency->objPaths.clear()
1769     Цикл — for (auto pathIt = paths.begin(); pathIt != paths.end(); ++pathIt)
1771       Объявляет — const ImmutableString& obj = *pathIt;
1772       Вызывает existingDependency->objPaths.push_back(std::move(obj))
1775   Иначе
1778     Вызывает existingDb->dependencies.emplace(filePath, newDependency)
```

<a id="sym-994276"></a>

## symbols::MarkCompilandAsRecompiled

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1784 · function

```
void symbols::MarkCompilandAsRecompiled(Compiland * compiland)
```

Выполняет присваивание compiland->wasRecompiled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1784–1787

```
1786 Записывает в compiland->wasRecompiled значение true
```

<a id="sym-994277"></a>

## symbols::ClearCompilandAsRecompiled

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1790 · function

```
void symbols::ClearCompilandAsRecompiled(Compiland * compiland)
```

Выполняет присваивание compiland->wasRecompiled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1790–1793

```
1792 Записывает в compiland->wasRecompiled значение false
```

<a id="sym-994278"></a>

## symbols::IsCompilandRecompiled

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1796 · function

```
bool symbols::IsCompilandRecompiled(const Compiland * compiland)
```

AST · строки 1796–1799

```
1798 Возвращает compiland->wasRecompiled
```

<a id="sym-994279"></a>

## symbols::FindCompiland

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1802 · function

```
Compiland * symbols::FindCompiland(CompilandDB * db,const ObjPath & objPath)
```

AST · строки 1802–1811

```
1804 Объявляет — auto it = db->compilands.find(objPath);
1805 Если (it != db->compilands.end())
1807   Возвращает it->second
1810 Возвращает nullptr
```

<a id="sym-994280"></a>

## symbols::FindCompiland

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1814 · function

```
const Compiland * symbols::FindCompiland(const CompilandDB * db,const ObjPath & objPath)
```

AST · строки 1814–1823

```
1816 Объявляет — const auto it = db->compilands.find(objPath);
1817 Если (it != db->compilands.end())
1819   Возвращает it->second
1822 Возвращает nullptr
```

<a id="sym-994281"></a>

## symbols::FindAmalgamatedCompiland

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1826 · function

```
AmalgamatedCompiland * symbols::FindAmalgamatedCompiland(CompilandDB * db,const ObjPath & objPath)
```

AST · строки 1826–1835

```
1828 Объявляет — auto it = db->amalgamatedCompilands.find(objPath);
1829 Если (it != db->amalgamatedCompilands.end())
1831   Возвращает it->second
1834 Возвращает nullptr
```

<a id="sym-994282"></a>

## symbols::FindAmalgamatedCompiland

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1838 · function

```
const AmalgamatedCompiland * symbols::FindAmalgamatedCompiland(const CompilandDB * db,const ObjPath & objPath)
```

AST · строки 1838–1847

```
1840 Объявляет — const auto it = db->amalgamatedCompilands.find(objPath);
1841 Если (it != db->amalgamatedCompilands.end())
1843   Возвращает it->second
1846 Возвращает nullptr
```

<a id="sym-994283"></a>

## symbols::IsAmalgamation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1850 · function

```
bool symbols::IsAmalgamation(const Compiland * compiland)
```

AST · строки 1850–1853

```
1852 Возвращает (compiland->type == Compiland::Type::AMALGAMATION)
```

<a id="sym-994284"></a>

## symbols::IsPartOfAmalgamation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1856 · function

```
bool symbols::IsPartOfAmalgamation(const Compiland * compiland)
```

AST · строки 1856–1859

```
1858 Возвращает (compiland->type == Compiland::Type::PART_OF_AMALGAMATION)
```

<a id="sym-994285"></a>

## symbols::FindSymbolByName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1862 · function

```
const symbols::Symbol * symbols::FindSymbolByName(const SymbolDB * db,const ImmutableString & name)
```

AST · строки 1862–1871

```
1864 Объявляет — const auto it = db->symbolsByName.find(name);
1865 Если (it != db->symbolsByName.end())
1867   Возвращает it->second
1870 Возвращает nullptr
```

<a id="sym-994286"></a>

## symbols::FindSymbolByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1874 · function

```
const symbols::Symbol * symbols::FindSymbolByRVA(const SymbolDB * db,uint32_t rva)
```

AST · строки 1874–1883

```
1876 Объявляет — const auto it = db->symbolsByRva.find(rva);
1877 Если (it != db->symbolsByRva.end())
1879   Возвращает it->second
1882 Возвращает nullptr
```

<a id="sym-994287"></a>

## symbols::FindImageSectionByName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1886 · function

```
const ImageSection * symbols::FindImageSectionByName(const ImageSectionDB * db,const ImmutableString & name)
```

AST · строки 1886–1895

```
1888 Объявляет — const auto it = db->sectionsByName.find(name);
1889 Если (it != db->sectionsByName.end())
1891   Возвращает &it->second
1894 Возвращает nullptr
```

<a id="sym-994288"></a>

## symbols::FindImageSectionByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1898 · function

```
const ImageSection * symbols::FindImageSectionByRVA(const ImageSectionDB * db,uint32_t rva)
```

AST · строки 1898–1916

```
1900 Объявляет — auto it = std::upper_bound(db->sections.begin(), db->sections.end(), rva, &ImageSectionHasLowerRVA);
1903 Если (it == db->sections.begin())
1905   Возвращает nullptr
1908 Операция — --it
1909 Объявляет — const ImageSection& section = *it;
1910 Если ((rva >= section.rva) && (rva < section.rva + section.size))
1912   Возвращает &section
1915 Возвращает nullptr
```

<a id="sym-994289"></a>

## symbols::FindThunkTargetByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1919 · function

```
uint32_t symbols::FindThunkTargetByRVA(const ThunkDB * db,uint32_t tableEntryRva)
```

AST · строки 1919–1928

```
1921 Объявляет — const auto it = db->thunksFromTableEntryToTarget.find(tableEntryRva);
1922 Если (it != db->thunksFromTableEntryToTarget.end())
1924   Возвращает it->second
1927 Возвращает 0u
```

<a id="sym-994290"></a>

## symbols::FindThunkTableEntriesByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1931 · function

```
types::vector<uint32_t> symbols::FindThunkTableEntriesByRVA(const ThunkDB * db,uint32_t targetRva)
```

AST · строки 1931–1940

```
1933 Объявляет — const auto it = db->thunksFromTargetToTableEntries.find(targetRva);
1934 Если (it != db->thunksFromTargetToTableEntries.end())
1936   Возвращает it->second
1939 Возвращает types::vector<uint32_t>()
```

<a id="sym-994291"></a>

## symbols::UndecorateSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1943 · function

```
std::string symbols::UndecorateSymbolName(const ImmutableString & symbolName)
```

AST · строки 1943–1961

```
1945 Объявляет — const uint32_t coffSuffixPos = coff::FindCoffSuffix(symbolName);
1946 Если (coffSuffixPos != ImmutableString::NOT_FOUND)
1950   Объявляет — char* tempName = static_cast<char*>(_alloca(coffSuffixPos + 1u));
1951   Вызывает memcpy(tempName, symbolName.c_str(), coffSuffixPos)
1952   Записывает в tempName[coffSuffixPos] значение '\0'
1957   Возвращает string::EraseAll(nameMangling::UndecorateSymbol(tempName, 0x1000u), " __ptr64")
1960 Возвращает string::EraseAll(nameMangling::UndecorateSymbol(symbolName.c_str(), 0x1000u), " __ptr64")
```

<a id="sym-994292"></a>

## symbols::FindContributionByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1964 · function

```
const Contribution * symbols::FindContributionByRVA(const ContributionDB * db,uint32_t rva)
```

AST · строки 1964–1982

```
1966 Объявляет — auto it = std::upper_bound(db->contributions.begin(), db->contributions.end(), rva, &ContributionHasLowerRvaUpperBound);
1969 Если (it == db->contributions.begin())
1971   Возвращает nullptr
1974 Операция — --it
1975 Объявляет — const Contribution* contribution = *it;
1976 Если ((rva >= contribution->rva) && (rva < contribution->rva + contribution->size))
1978   Возвращает contribution
1981 Возвращает nullptr
```

<a id="sym-994293"></a>

## symbols::GetContributionCompilandName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1985 · function

```
ImmutableString symbols::GetContributionCompilandName(const ContributionDB * db,const Contribution * contribution)
```

Возвращает результат индексирования db->objOnDiskStringTable значением contribution->compilandNameIndex. Проверка допустимости индекса внутри оператора [] зависит от типа db->objOnDiskStringTable.

AST · строки 1985–1988

```
1987 Возвращает db->objOnDiskStringTable[contribution->compilandNameIndex]
```

<a id="sym-994294"></a>

## symbols::GetContributionsForCompilandName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 1991 · function

```
const ContributionDB::ContributionsPerCompiland * symbols::GetContributionsForCompilandName(const ContributionDB * db,const ImmutableString & compilandName)
```

AST · строки 1991–2002

```
1993 Объявляет — const auto it = db->compilandNameToCompilandNameIndex.find(compilandName);
1994 Если (it != db->compilandNameToCompilandNameIndex.end())
1997   Объявляет — const uint32_t compilandNameIndex = it->second;
1998   Возвращает GetContributionsForCompilandNameIndex(db, compilandNameIndex)
2001 Возвращает nullptr
```

<a id="sym-994295"></a>

## symbols::GetContributionsForCompilandNameIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2005 · function

```
const ContributionDB::ContributionsPerCompiland * symbols::GetContributionsForCompilandNameIndex(const ContributionDB * db,uint32_t compilandNameIndex)
```

AST · строки 2005–2008

```
2007 Возвращает &db->contributionsPerCompilandNameIndex[compilandNameIndex]
```

<a id="sym-994296"></a>

## symbols::GetImageSectionName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2011 · function

```
const ImmutableString & symbols::GetImageSectionName(const ImageSectionDB * db,const ImageSection * imageSection)
```

Возвращает результат индексирования db->sectionNames значением imageSection->nameIndex. Проверка допустимости индекса внутри оператора [] зависит от типа db->sectionNames.

Границы Ctags · строки 2011–2014

```
2013 Возвращает db->sectionNames[imageSection->nameIndex]
```

<a id="sym-994297"></a>

## symbols::GetCompilandId

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2017 · function

```
uint32_t symbols::GetCompilandId(const Compiland * compiland,const wchar_t * const objPath,const types::vector<ModifiedObjFile> & modifiedObjFiles)
```

AST · строки 2017–2045

```
2020 Цикл — for (size_t i = 0u; i < modifiedObjFiles.size(); ++i)
2022   Объявляет — const ModifiedObjFile& objFile = modifiedObjFiles[i];
2025   Если (!objFile.amalgamatedObjPath.empty())
2027     Если (string::Matches(objPath, objFile.objPath.c_str()))
2029       Возвращает uniqueId::Generate(Filesystem::NormalizePath(objFile.amalgamatedObjPath.c_str()).GetString())
2034 Если (compiland)
2037   Возвращает compiland->uniqueId
2039 Иначе
2042   Возвращает GetCompilandIdFromPath(objPath)
```

<a id="sym-994298"></a>

## symbols::TransformAnonymousNamespacePattern

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2047 · function

```
ImmutableString symbols::TransformAnonymousNamespacePattern(const ImmutableString & immutableString,uint32_t uniqueId)
```

AST · строки 2047–2114

```
2063 Объявляет — const char* str = immutableString.c_str();
2064 Объявляет — const char* anonNamespaceCursor = string::Find(str, symbolPatterns::ANONYMOUS_NAMESPACE_PATTERN);
2065 Если (!anonNamespaceCursor)
2067   Возвращает immutableString
2071 Объявляет — const char hexUniqueId[8u] = { "0123456789ABCDEF"[(uniqueId >> 28u) & 15u], "0123456789ABCDEF"[(uniqueId >> 24u) & 15u], "0123456789ABCDEF"[(uniqueId >> 20u) & 15u], "0123456789ABCDEF"[(uniqueId >> 16u) & 15u], "0123456789ABCDEF"[(uniqueId >> 12u) & 15u], "0123456789ABCDEF"[(uniqueId >> 8u) & 15u], "0123456789ABCDEF"[(uniqueId >> 4u) & 15u], "0123456789ABCDEF"[(uniqueId >> 0u) & 15u] };
2083 Объявляет — const size_t patternLength = strlen(symbolPatterns::ANONYMOUS_NAMESPACE_PATTERN);
2087 Объявляет — std::string newStr;
2088 Вызывает newStr.reserve(immutableString.GetLength())
2090 Объявляет — const char* lastFound = str;
2091 Тело цикла — do
2094   Обновляет anonNamespaceCursor операцией += с patternLength
2097   Вызывает newStr.append(lastFound, static_cast<size_t>(anonNamespaceCursor - lastFound))
2100   Вызывает newStr.append(hexUniqueId, 8u)
2103   Записывает в anonNamespaceCursor значение string::Find(anonNamespaceCursor, "@")
2104   Записывает в lastFound значение anonNamespaceCursor
2107   Записывает в anonNamespaceCursor значение string::Find(anonNamespaceCursor, symbolPatterns::ANONYMOUS_NAMESPACE_PATTERN)
2091 Условие продолжения — (anonNamespaceCursor)
2111 Вызывает newStr.append(lastFound, static_cast<size_t>(str + immutableString.GetLength() - lastFound))
2113 Возвращает ImmutableString(newStr.c_str())
```

<a id="sym-994299"></a>

## symbols::TransformAnonymousNamespaceSymbols

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2117 · function

```
void symbols::TransformAnonymousNamespaceSymbols(SymbolDB * symbolDb,ContributionDB * contributionDb,CompilandDB * compilandDb,const types::vector<ModifiedObjFile> & modifiedObjFiles)
```

AST · строки 2117–2146

```
2119 Объявляет — const size_t count = symbolDb->ansSymbols.size();
2120 Цикл — for (size_t i = 0u; i < count; ++i)
2122   Объявляет — symbols::Symbol* symbol = symbolDb->ansSymbols[i];
2125   Объявляет — const symbols::Contribution* contribution = symbols::FindContributionByRVA(contributionDb, symbol->rva);
2126   Если (contribution)
2128     Объявляет — const ImmutableString compilandName = symbols::GetContributionCompilandName(contributionDb, contribution);
2129     Объявляет — const symbols::Compiland* compiland = symbols::FindCompiland(compilandDb, compilandName);
2130     Если (compiland)
2133       Вызывает symbolDb->symbolsByName.erase(symbol->name)
2135       Объявляет — const uint32_t uniqueId = GetCompilandId(compiland, string::ToWideString(compilandName).c_str(), modifiedObjFiles);
2136       Записывает в symbol->name значение TransformAnonymousNamespacePattern(symbol->name, uniqueId)
2139       Вызывает symbolDb->symbolsByName.emplace(symbol->name, symbol)
2145 Вызывает symbolDb->ansSymbols.clear()
```

<a id="sym-994300"></a>

## symbols::ContainsPatterns

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2150 · function

```
bool symbols::ContainsPatterns(const char * name,const T (& patterns)[N])
```

AST · строки 2150–2161

```
2152 Цикл — for (size_t i = 0u; i < N; ++i)
2154   Если (string::Contains(name, patterns[i]))
2156     Возвращает true
2160 Возвращает false
```

<a id="sym-994301"></a>

## symbols::StartsWithPatterns

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2165 · function

```
bool symbols::StartsWithPatterns(const char * name,const T (& patterns)[N])
```

AST · строки 2165–2176

```
2167 Цикл — for (size_t i = 0u; i < N; ++i)
2169   Если (string::StartsWith(name, patterns[i]))
2171     Возвращает true
2175 Возвращает false
```

<a id="sym-994302"></a>

## symbols::StartsWithPatternsEx

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2181 · function

```
const char * symbols::StartsWithPatternsEx(const char * name,const T (& patterns)[N])
```

AST · строки 2181–2193

```
2183 Цикл — for (size_t i = 0u; i < N; ++i)
2185   Объявляет — const char* out = string::StartsWithEx(name, patterns[i]);
2186   Если (out != nullptr)
2188     Возвращает out
2192 Возвращает nullptr
```

<a id="sym-994303"></a>

## symbols::StartsWithPatternsEx

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2197 · function

```
const char * symbols::StartsWithPatternsEx(const char * name,const char * & outName,size_t & outNameLength,const T (& patterns)[N])
```

AST · строки 2197–2221

```
2199 Записывает в name значение StartsWithPatternsEx(name, patterns)
2200 Если (name == nullptr)
2202   Возвращает nullptr
2205 Записывает в outName значение name
2206 Цикл — for (;;)
2208   Объявляет — char c = *name++;
2209   Если (c == 0)
2211     Возвращает nullptr
2213   Если (c == '$' || c == '@')
2215     Выходит из ближайшего цикла или switch — break;
2219 Записывает в outNameLength значение name - outName - 1
2220 Возвращает name
```

<a id="sym-994304"></a>

## symbols::MatchWildcardPatterns

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2224 · function

```
bool symbols::MatchWildcardPatterns(const char * name,const T (& patterns)[N])
```

AST · строки 2224–2235

```
2226 Цикл — for (size_t i = 0u; i < N; ++i)
2228   Если (string::MatchWildcard(name, patterns[i]))
2230     Возвращает true
2234 Возвращает false
```

<a id="sym-994305"></a>

## symbols::IsPchSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2239 · function

```
bool symbols::IsPchSymbol(const ImmutableString & symbolName)
```

AST · строки 2239–2242

```
2241 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::PCH_SYMBOL_PATTERNS)
```

<a id="sym-994306"></a>

## symbols::IsVTable

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2245 · function

```
bool symbols::IsVTable(const ImmutableString & symbolName)
```

AST · строки 2245–2248

```
2247 Возвращает StartsWithPatterns(symbolName.c_str(), symbolPatterns::VTABLE_PATTERNS)
```

<a id="sym-994307"></a>

## symbols::IsRttiObjectLocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2251 · function

```
bool symbols::IsRttiObjectLocator(const ImmutableString & symbolName)
```

AST · строки 2251–2254

```
2253 Возвращает StartsWithPatterns(symbolName.c_str(), symbolPatterns::RTTI_OBJECT_LOCATOR_PATTERNS)
```

<a id="sym-994308"></a>

## symbols::IsDynamicInitializer

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2257 · function

```
bool symbols::IsDynamicInitializer(const ImmutableString & symbolName)
```

AST · строки 2257–2260

```
2259 Возвращает StartsWithPatterns(symbolName.c_str(), symbolPatterns::DYNAMIC_INITIALIZER_PATTERNS)
```

<a id="sym-994309"></a>

## symbols::IsDynamicAtexitDestructor

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2263 · function

```
bool symbols::IsDynamicAtexitDestructor(const ImmutableString & symbolName)
```

AST · строки 2263–2266

```
2265 Возвращает StartsWithPatterns(symbolName.c_str(), symbolPatterns::DYNAMIC_ATEXIT_DESTRUCTORS)
```

<a id="sym-994310"></a>

## symbols::IsPointerToDynamicInitializer

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2269 · function

```
bool symbols::IsPointerToDynamicInitializer(const ImmutableString & symbolName)
```

AST · строки 2269–2272

```
2271 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::POINTER_TO_DYNAMIC_INITIALIZER_PATTERNS)
```

<a id="sym-994311"></a>

## symbols::IsStringLiteral

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2275 · function

```
bool symbols::IsStringLiteral(const ImmutableString & symbolName)
```

AST · строки 2275–2278

```
2277 Возвращает StartsWithPatterns(symbolName.c_str(), symbolPatterns::STRING_LITERAL_PATTERNS)
```

<a id="sym-994312"></a>

## symbols::IsLineNumber

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2281 · function

```
bool symbols::IsLineNumber(const ImmutableString & symbolName)
```

AST · строки 2281–2284

```
2283 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::LINE_NUMBER_PATTERNS)
```

<a id="sym-994313"></a>

## symbols::IsFloatingPointSseAvxConstant

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2287 · function

```
bool symbols::IsFloatingPointSseAvxConstant(const ImmutableString & symbolName)
```

AST · строки 2287–2290

```
2289 Возвращает StartsWithPatterns(symbolName.c_str(), symbolPatterns::FLOATING_POINT_CONSTANT_PATTERNS)
```

<a id="sym-994314"></a>

## symbols::IsExceptionRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2293 · function

```
bool symbols::IsExceptionRelatedSymbol(const ImmutableString & symbolName)
```

AST · строки 2293–2296

```
2295 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::EXCEPTION_RELATED_PATTERNS)
```

<a id="sym-994315"></a>

## symbols::IsExceptionClauseSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2299 · function

```
bool symbols::IsExceptionClauseSymbol(const ImmutableString & symbolName)
```

AST · строки 2299–2302

```
2301 Возвращает StartsWithPatterns(symbolName.c_str(), symbolPatterns::EXCEPTION_CLAUSE_PATTERNS)
```

<a id="sym-994316"></a>

## symbols::IsExceptionUnwindSymbolForDynamicInitializer

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2305 · function

```
bool symbols::IsExceptionUnwindSymbolForDynamicInitializer(const ImmutableString & symbolName)
```

AST · строки 2305–2309

```
2307 Возвращает (StartsWithPatterns(symbolName.c_str(), symbolPatterns::EXCEPTION_UNWIND_PATTERNS) && ContainsPatterns(symbolName.c_str(), symbolPatterns::DYNAMIC_INITIALIZER_PATTERNS))
```

<a id="sym-994317"></a>

## symbols::IsRuntimeCheckRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2312 · function

```
bool symbols::IsRuntimeCheckRelatedSymbol(const ImmutableString & symbolName)
```

AST · строки 2312–2315

```
2314 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::RTC_PATTERNS)
```

<a id="sym-994318"></a>

## symbols::IsSdlCheckRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2318 · function

```
bool symbols::IsSdlCheckRelatedSymbol(const ImmutableString & symbolName)
```

AST · строки 2318–2321

```
2320 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::SDL_CHECK_PATTERNS)
```

<a id="sym-994319"></a>

## symbols::IsControlFlowGuardRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2324 · function

```
bool symbols::IsControlFlowGuardRelatedSymbol(const ImmutableString & symbolName)
```

AST · строки 2324–2327

```
2326 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::CFG_PATTERNS)
```

<a id="sym-994320"></a>

## symbols::IsImageBaseRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2330 · function

```
bool symbols::IsImageBaseRelatedSymbol(const ImmutableString & symbolName)
```

AST · строки 2330–2333

```
2332 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::IMAGE_BASE_PATTERNS)
```

<a id="sym-994321"></a>

## symbols::IsTlsArrayRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2336 · function

```
bool symbols::IsTlsArrayRelatedSymbol(const ImmutableString & symbolName)
```

AST · строки 2336–2339

```
2338 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::TLS_ARRAY_PATTERNS)
```

<a id="sym-994322"></a>

## symbols::IsTlsIndexRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2342 · function

```
bool symbols::IsTlsIndexRelatedSymbol(const ImmutableString & symbolName)
```

AST · строки 2342–2345

```
2344 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::TLS_INDEX_PATTERNS)
```

<a id="sym-994323"></a>

## symbols::IsTlsInitRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2348 · function

```
bool symbols::IsTlsInitRelatedSymbol(const ImmutableString & symbolName)
```

AST · строки 2348–2351

```
2350 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::TLS_INIT_PATTERNS)
```

<a id="sym-994324"></a>

## symbols::IsTlsStaticsRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2354 · function

```
bool symbols::IsTlsStaticsRelatedSymbol(const ImmutableString & symbolName)
```

AST · строки 2354–2357

```
2356 Возвращает ContainsPatterns(symbolName.c_str(), symbolPatterns::TLS_STATICS_PATTERNS)
```

<a id="sym-994325"></a>

## symbols::IsSectionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2360 · function

```
bool symbols::IsSectionSymbol(const ImmutableString & symbolName)
```

AST · строки 2360–2363

```
2362 Возвращает symbolName.c_str()[0] == '.'
```

<a id="sym-994326"></a>

## symbols::IsUERegisterSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2366 · function

```
bool symbols::IsUERegisterSymbol(const ImmutableString & symbolName,const char * & name,size_t & nameLength)
```

AST · строки 2366–2370

```
2368 Объявляет — const char* remaining = StartsWithPatternsEx(symbolName.c_str(), name, nameLength, symbolPatterns::UE_REGISTER_PATTERNS);
2369 Возвращает remaining != nullptr && string::StartsWith(remaining, "initializer$")
```

<a id="sym-994327"></a>

## symbols::IsUERegisterSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2372 · function

```
bool symbols::IsUERegisterSymbol(const ImmutableString & symbolName)
```

AST · строки 2372–2377

```
2374 Объявляет — const char* name;
2375 Объявляет — size_t nameLength;
2376 Возвращает IsUERegisterSymbol(symbolName, name, nameLength)
```

<a id="sym-994328"></a>

## symbols::IsUENoStripSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2379 · function

```
bool symbols::IsUENoStripSymbol(const ImmutableString & symbolName)
```

Возвращает результат IsUEStaticsSymbol с аргументами symbolName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2379–2382

```
2381 Возвращает IsUEStaticsSymbol(symbolName)
```

<a id="sym-994329"></a>

## symbols::IsUEInitializerSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2384 · function

```
bool symbols::IsUEInitializerSymbol(const ImmutableString & symbolName)
```

AST · строки 2384–2387

```
2386 Возвращает IsUERegisterSymbol(symbolName) || IsUEStaticsSymbol(symbolName)
```

<a id="sym-994330"></a>

## symbols::IsUEReversePatchSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2389 · function

```
bool symbols::IsUEReversePatchSymbol(const ImmutableString & symbolName)
```

Возвращает результат IsUEStaticsSymbol с аргументами symbolName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2389–2392

```
2391 Возвращает IsUEStaticsSymbol(symbolName)
```

<a id="sym-994331"></a>

## symbols::IsUEStaticsSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.cpp, строка 2394 · function

```
bool symbols::IsUEStaticsSymbol(const ImmutableString & symbolName)
```

AST · строки 2394–2397

```
2396 Возвращает MatchWildcardPatterns(symbolName.c_str(), symbolPatterns::UE_STATICS_BLOCK_PATTERNS)
```

<a id="sym-994332"></a>

## symbols::Symbol::Symbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 36 · function

```
symbols::Symbol::Symbol(ImmutableString _name,uint32_t _rva)
```

AST · строки 36–36

```
36 Инициализирует — : name(_name), rva(_rva)
36 Пустое тело функции.
```

<a id="sym-994333"></a>

## symbols::Symbol::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 39 · prototype

```
symbols::Symbol::LC_DISABLE_ASSIGNMENT(Symbol)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994334"></a>

## symbols::Symbol::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 40 · prototype

```
symbols::Symbol::LC_DISABLE_COPY(Symbol)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994335"></a>

## symbols::Compiland::Compiland

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 123 · function

```
symbols::Compiland::Compiland(ImmutableString _originalObjPath,ImmutableString _srcPath,ImmutableString _pdbPath,ImmutableString _compilerPath,ImmutableString _commandLine,ImmutableString _workingDirectory,ImmutableString _amalgamationPath,CompilandSourceFiles * _sourceFiles,uint32_t _uniqueId,Type::Enum _type,bool _isPartOfLibrary,bool _wasRecompiled)
```

AST · строки 123–126

```
123 Инициализирует — : originalObjPath(_originalObjPath), srcPath(_srcPath), pdbPath(_pdbPath), compilerPath(_compilerPath), commandLine(_commandLine), workingDirectory(_workingDirectory), amalgamationPath(_amalgamationPath), sourceFiles(_sourceFiles), uniqueId(_uniqueId), type(_type), isPartOfLibrary(_isPartOfLibrary), wasRecompiled(_wasRecompiled)
125 Пустое тело функции.
```

<a id="sym-994336"></a>

## symbols::Compiland::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 129 · prototype

```
symbols::Compiland::LC_DISABLE_ASSIGNMENT(Compiland)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994337"></a>

## symbols::Compiland::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 130 · prototype

```
symbols::Compiland::LC_DISABLE_COPY(Compiland)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-994338"></a>

## symbols::LinkerDB::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 202 · prototype

```
symbols::LinkerDB::LC_DISABLE_ASSIGNMENT(LinkerDB)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-994339"></a>

## symbols::CreateNewSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 262 · prototype

```
Symbol * symbols::CreateNewSymbol(const ImmutableString & name,uint32_t rva,SymbolDB * db)
```

[Разбор связанной реализации](symbols-0995.md#sym-994253)

Комментарий исходника

```
TODO: helper function to make fixing and refactoring easier for now
```

<a id="sym-994340"></a>

## symbols::OpenEXE

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 265 · prototype

```
Provider * symbols::OpenEXE(const wchar_t * filename,uint32_t openOptions)
```

[Разбор связанной реализации](symbols-0995.md#sym-994254)

<a id="sym-994341"></a>

## symbols::Close

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 266 · prototype

```
void symbols::Close(Provider * provider)
```

[Разбор связанной реализации](symbols-0995.md#sym-994255)

<a id="sym-994342"></a>

## symbols::ResetCachedUnityManifests

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 269 · prototype

```
void symbols::ResetCachedUnityManifests()
```

[Разбор связанной реализации](symbols-0995.md#sym-994256)

Комментарий исходника

```
BEGIN EPIC MOD - Static grouping of compilands by unity blobs
```

<a id="sym-994343"></a>

## symbols::TryGetCompilandIdFromUnityManifest

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 270 · prototype

```
bool symbols::TryGetCompilandIdFromUnityManifest(const std::wstring & objPath,uint32_t & compilandId)
```

[Разбор связанной реализации](symbols-0995.md#sym-994257)

<a id="sym-994344"></a>

## symbols::GetCompilandIdFromPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 271 · prototype

```
uint32_t symbols::GetCompilandIdFromPath(const std::wstring & objPath)
```

[Разбор связанной реализации](symbols-0995.md#sym-994258)

<a id="sym-994345"></a>

## symbols::GatherSymbols

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 278 · prototype

```
SymbolDB * symbols::GatherSymbols(Provider * provider)
```

[Разбор связанной реализации](symbols-0995.md#sym-994259)

Комментарий исходника

```
CACHE: must be kept per module
```

<a id="sym-994346"></a>

## symbols::GatherContributions

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 281 · prototype

```
ContributionDB * symbols::GatherContributions(Provider * provider)
```

[Разбор связанной реализации](symbols-0995.md#sym-994260)

Комментарий исходника

```
CACHE: must be kept per module
```

<a id="sym-994347"></a>

## symbols::FinalizeContributions

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 285 · prototype

```
void symbols::FinalizeContributions(const CompilandDB * compilandDb,ContributionDB * db)
```

[Разбор связанной реализации](symbols-0995.md#sym-994261)

Комментарий исходника

```
converts the string table of .obj files to a string table of real .obj files on disk,
and builds a per-compiland array of contributions.
```

<a id="sym-994348"></a>

## symbols::GatherDiaCompilands

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 288 · prototype

```
DiaCompilandDB * symbols::GatherDiaCompilands(Provider * provider)
```

[Разбор связанной реализации](symbols-0995.md#sym-994262)

Комментарий исходника

```
CACHE: temporary, throw away after use
```

<a id="sym-994349"></a>

## symbols::GatherCompilands

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 303 · prototype

```
CompilandDB * symbols::GatherCompilands(const Provider * provider,const DiaCompilandDB * diaCompilandDb,unsigned int splitAmalgamatedFilesThreshold,uint32_t compilandOptions)
```

[Разбор связанной реализации](symbols-0995.md#sym-994263)

Комментарий исходника

```
CACHE: stored only ONCE, after initial load, cannot change
```

<a id="sym-994350"></a>

## symbols::GatherLibraries

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 306 · prototype

```
LibraryDB * symbols::GatherLibraries(const DiaCompilandDB * diaCompilandDb)
```

[Разбор связанной реализации](symbols-0995.md#sym-994265)

Комментарий исходника

```
CACHE: stored only ONCE, after initial load, cannot change
```

<a id="sym-994351"></a>

## symbols::FindLinkerSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 310 · prototype

```
IDiaSymbol * symbols::FindLinkerSymbol(const DiaCompilandDB * diaCompilandDb)
```

[Разбор связанной реализации](symbols-0995.md#sym-994266)

Комментарий исходника

```
CACHE: temporary, throw away after use
```

<a id="sym-994352"></a>

## symbols::GatherLinker

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 313 · prototype

```
LinkerDB * symbols::GatherLinker(IDiaSymbol * linkerSymbol)
```

[Разбор связанной реализации](symbols-0995.md#sym-994267)

Комментарий исходника

```
CACHE: stored only ONCE, after initial load, cannot change
```

<a id="sym-994353"></a>

## symbols::GatherThunks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 316 · prototype

```
ThunkDB * symbols::GatherThunks(IDiaSymbol * linkerSymbol)
```

[Разбор связанной реализации](symbols-0995.md#sym-994268)

Комментарий исходника

```
CACHE: must be kept per module
```

<a id="sym-994354"></a>

## symbols::GatherImageSections

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 319 · prototype

```
ImageSectionDB * symbols::GatherImageSections(IDiaSymbol * linkerSymbol)
```

[Разбор связанной реализации](symbols-0995.md#sym-994269)

Комментарий исходника

```
CACHE: must be kept per module
```

<a id="sym-994355"></a>

## symbols::GatherDynamicInitializers

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 322 · prototype

```
DynamicInitializerDB symbols::GatherDynamicInitializers(const Provider * provider,const executable::Image * image,const executable::ImageSectionDB * imageSections,const ImageSectionDB * imageSectionDb,const ContributionDB * contributionDb,const CompilandDB * compilandDb,const CoffCache<coff::CoffDB> * coffCache,SymbolDB * symbolDb)
```

[Разбор связанной реализации](symbols-0995.md#sym-994270)

Комментарий исходника

```
CACHE: must be kept per module, stores symbols directly into the given symbol database
```

<a id="sym-994356"></a>

## symbols::DestroyLinkerSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 326 · prototype

```
void symbols::DestroyLinkerSymbol(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0995.md#sym-994271)

<a id="sym-994357"></a>

## symbols::DestroyDiaCompilandDB

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 328 · prototype

```
void symbols::DestroyDiaCompilandDB(DiaCompilandDB * db)
```

[Разбор связанной реализации](symbols-0995.md#sym-994272)

<a id="sym-994358"></a>

## symbols::DestroyModuleDB

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 329 · prototype

```
void symbols::DestroyModuleDB(ModuleDB * db)
```

[Разбор связанной реализации](symbols-0995.md#sym-994273)

<a id="sym-994359"></a>

## symbols::DestroyCompilandDB

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 331 · prototype

```
void symbols::DestroyCompilandDB(CompilandDB * db)
```

[Разбор связанной реализации](symbols-0995.md#sym-994274)

<a id="sym-994360"></a>

## symbols::MergeCompilandsAndDependencies

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 333 · prototype

```
void symbols::MergeCompilandsAndDependencies(CompilandDB * existingDb,CompilandDB * mergedDb)
```

[Разбор связанной реализации](symbols-0995.md#sym-994275)

<a id="sym-994361"></a>

## symbols::MarkCompilandAsRecompiled

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 337 · prototype

```
void symbols::MarkCompilandAsRecompiled(Compiland * compiland)
```

[Разбор связанной реализации](symbols-0995.md#sym-994276)

<a id="sym-994362"></a>

## symbols::ClearCompilandAsRecompiled

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 338 · prototype

```
void symbols::ClearCompilandAsRecompiled(Compiland * compiland)
```

[Разбор связанной реализации](symbols-0995.md#sym-994277)

<a id="sym-994363"></a>

## symbols::IsCompilandRecompiled

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 340 · prototype

```
bool symbols::IsCompilandRecompiled(const Compiland * compiland)
```

[Разбор связанной реализации](symbols-0995.md#sym-994278)

<a id="sym-994364"></a>

## symbols::FindCompiland

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 344 · prototype

```
Compiland * symbols::FindCompiland(CompilandDB * db,const ObjPath & objPath)
```

[Разбор связанной реализации](symbols-0995.md#sym-994279)

Комментарий исходника

```
ACCESS
```

<a id="sym-994365"></a>

## symbols::FindCompiland

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 345 · prototype

```
const Compiland * symbols::FindCompiland(const CompilandDB * db,const ObjPath & objPath)
```

[Разбор связанной реализации](symbols-0995.md#sym-994280)

<a id="sym-994366"></a>

## symbols::FindAmalgamatedCompiland

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 346 · prototype

```
AmalgamatedCompiland * symbols::FindAmalgamatedCompiland(CompilandDB * db,const ObjPath & objPath)
```

[Разбор связанной реализации](symbols-0995.md#sym-994281)

<a id="sym-994367"></a>

## symbols::FindAmalgamatedCompiland

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 347 · prototype

```
const AmalgamatedCompiland * symbols::FindAmalgamatedCompiland(const CompilandDB * db,const ObjPath & objPath)
```

[Разбор связанной реализации](symbols-0995.md#sym-994282)

<a id="sym-994368"></a>

## symbols::IsAmalgamation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 349 · prototype

```
bool symbols::IsAmalgamation(const Compiland * compiland)
```

[Разбор связанной реализации](symbols-0995.md#sym-994283)

<a id="sym-994369"></a>

## symbols::IsPartOfAmalgamation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 350 · prototype

```
bool symbols::IsPartOfAmalgamation(const Compiland * compiland)
```

[Разбор связанной реализации](symbols-0995.md#sym-994284)

<a id="sym-994370"></a>

## symbols::FindSymbolByName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 353 · prototype

```
const Symbol * symbols::FindSymbolByName(const SymbolDB * db,const ImmutableString & name)
```

Комментарий исходника

```
finds a symbol by name. must match exactly
```

<a id="sym-994371"></a>

## symbols::FindSymbolByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 354 · prototype

```
const Symbol * symbols::FindSymbolByRVA(const SymbolDB * db,uint32_t rva)
```

Реализация для этой записи пока не установлена.

<a id="sym-994372"></a>

## symbols::FindImageSectionByName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 357 · prototype

```
const ImageSection * symbols::FindImageSectionByName(const ImageSectionDB * db,const ImmutableString & name)
```

[Разбор связанной реализации](symbols-0995.md#sym-994287)

Комментарий исходника

```
finds a section by name. must match exactly
```

<a id="sym-994373"></a>

## symbols::FindImageSectionByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 360 · prototype

```
const ImageSection * symbols::FindImageSectionByRVA(const ImageSectionDB * db,uint32_t rva)
```

[Разбор связанной реализации](symbols-0995.md#sym-994288)

Комментарий исходника

```
finds a section by RVA, binary search. RVA need not be exact, only must lie inside any of the sections
```

<a id="sym-994374"></a>

## symbols::FindThunkTargetByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 363 · prototype

```
uint32_t symbols::FindThunkTargetByRVA(const ThunkDB * db,uint32_t tableEntryRva)
```

[Разбор связанной реализации](symbols-0995.md#sym-994289)

Комментарий исходника

```
finds a thunk using the table entry RVA, returns the target RVA
```

<a id="sym-994375"></a>

## symbols::FindThunkTableEntriesByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 366 · prototype

```
types::vector<uint32_t> symbols::FindThunkTableEntriesByRVA(const ThunkDB * db,uint32_t targetRva)
```

[Разбор связанной реализации](symbols-0995.md#sym-994290)

Комментарий исходника

```
finds thunks using the target RVA, returns all thunks that point to the target RVA
```

<a id="sym-994376"></a>

## symbols::UndecorateSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 370 · prototype

```
std::string symbols::UndecorateSymbolName(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994291)

Комментарий исходника

```
takes into account that symbol names might contain COFF suffixes
```

<a id="sym-994377"></a>

## symbols::FindContributionByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 374 · prototype

```
const Contribution * symbols::FindContributionByRVA(const ContributionDB * db,uint32_t rva)
```

[Разбор связанной реализации](symbols-0995.md#sym-994292)

Комментарий исходника

```
finds a contribution by RVA, binary search. RVA need not be exact, only must lie inside any of the contributions
```

<a id="sym-994378"></a>

## symbols::GetContributionCompilandName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 377 · prototype

```
ImmutableString symbols::GetContributionCompilandName(const ContributionDB * db,const Contribution * contribution)
```

[Разбор связанной реализации](symbols-0995.md#sym-994293)

Комментарий исходника

```
returns the compiland name of a given contribution
```

<a id="sym-994379"></a>

## symbols::GetContributionsForCompilandName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 380 · prototype

```
const ContributionDB::ContributionsPerCompiland * symbols::GetContributionsForCompilandName(const ContributionDB * db,const ImmutableString & compilandName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994294)

Комментарий исходника

```
returns all contributions for a certain compiland name
```

<a id="sym-994380"></a>

## symbols::GetContributionsForCompilandNameIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 383 · prototype

```
const ContributionDB::ContributionsPerCompiland * symbols::GetContributionsForCompilandNameIndex(const ContributionDB * db,uint32_t compilandNameIndex)
```

[Разбор связанной реализации](symbols-0995.md#sym-994295)

Комментарий исходника

```
returns all contributions for a certain compiland name index
```

<a id="sym-994381"></a>

## symbols::GetImageSectionName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 385 · prototype

```
const ImmutableString & symbols::GetImageSectionName(const ImageSectionDB * db,const ImageSection * imageSection)
```

[Разбор связанной реализации](symbols-0995.md#sym-994296)

<a id="sym-994382"></a>

## symbols::GetCompilandId

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 392 · prototype

```
uint32_t symbols::GetCompilandId(const Compiland * compiland,const wchar_t * const objPath,const types::vector<ModifiedObjFile> & modifiedObjFiles)
```

[Разбор связанной реализации](symbols-0995.md#sym-994297)

Комментарий исходника

```
helper function that returns or generates the unique ID of an optional compiland.
for files split off from amalgamated files, we need to use the original object path of the amalgamated file here,
otherwise names of symbols would differ, leading to constructors of global instances being called again.
```

<a id="sym-994383"></a>

## symbols::TransformAnonymousNamespacePattern

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 394 · prototype

```
ImmutableString symbols::TransformAnonymousNamespacePattern(const ImmutableString & immutableString,uint32_t uniqueId)
```

[Разбор связанной реализации](symbols-0995.md#sym-994298)

<a id="sym-994384"></a>

## symbols::TransformAnonymousNamespaceSymbols

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 396 · prototype

```
void symbols::TransformAnonymousNamespaceSymbols(SymbolDB * symbolDb,ContributionDB * contributionDb,CompilandDB * compilandDb,const types::vector<ModifiedObjFile> & modifiedObjFiles)
```

[Разбор связанной реализации](symbols-0995.md#sym-994299)

<a id="sym-994385"></a>

## symbols::IsPchSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 399 · prototype

```
bool symbols::IsPchSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994305)

<a id="sym-994386"></a>

## symbols::IsVTable

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 401 · prototype

```
bool symbols::IsVTable(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994306)

<a id="sym-994387"></a>

## symbols::IsRttiObjectLocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 402 · prototype

```
bool symbols::IsRttiObjectLocator(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994307)

<a id="sym-994388"></a>

## symbols::IsDynamicInitializer

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 404 · prototype

```
bool symbols::IsDynamicInitializer(const ImmutableString & functionSymbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994308)

<a id="sym-994389"></a>

## symbols::IsDynamicAtexitDestructor

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 405 · prototype

```
bool symbols::IsDynamicAtexitDestructor(const ImmutableString & functionSymbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994309)

<a id="sym-994390"></a>

## symbols::IsPointerToDynamicInitializer

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 406 · prototype

```
bool symbols::IsPointerToDynamicInitializer(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994310)

<a id="sym-994391"></a>

## symbols::IsStringLiteral

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 408 · prototype

```
bool symbols::IsStringLiteral(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994311)

<a id="sym-994392"></a>

## symbols::IsLineNumber

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 409 · prototype

```
bool symbols::IsLineNumber(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994312)

<a id="sym-994393"></a>

## symbols::IsFloatingPointSseAvxConstant

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 411 · prototype

```
bool symbols::IsFloatingPointSseAvxConstant(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994313)

<a id="sym-994394"></a>

## symbols::IsExceptionRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 413 · prototype

```
bool symbols::IsExceptionRelatedSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994314)

<a id="sym-994395"></a>

## symbols::IsExceptionClauseSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 414 · prototype

```
bool symbols::IsExceptionClauseSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994315)

<a id="sym-994396"></a>

## symbols::IsExceptionUnwindSymbolForDynamicInitializer

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 415 · prototype

```
bool symbols::IsExceptionUnwindSymbolForDynamicInitializer(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994316)

<a id="sym-994397"></a>

## symbols::IsRuntimeCheckRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 417 · prototype

```
bool symbols::IsRuntimeCheckRelatedSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994317)

<a id="sym-994398"></a>

## symbols::IsSdlCheckRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 418 · prototype

```
bool symbols::IsSdlCheckRelatedSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994318)

<a id="sym-994399"></a>

## symbols::IsControlFlowGuardRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 419 · prototype

```
bool symbols::IsControlFlowGuardRelatedSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994319)

<a id="sym-994400"></a>

## symbols::IsImageBaseRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 421 · prototype

```
bool symbols::IsImageBaseRelatedSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994320)

<a id="sym-994401"></a>

## symbols::IsTlsArrayRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 422 · prototype

```
bool symbols::IsTlsArrayRelatedSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994321)

<a id="sym-994402"></a>

## symbols::IsTlsIndexRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 423 · prototype

```
bool symbols::IsTlsIndexRelatedSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994322)

<a id="sym-994403"></a>

## symbols::IsTlsInitRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 424 · prototype

```
bool symbols::IsTlsInitRelatedSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994323)

<a id="sym-994404"></a>

## symbols::IsTlsStaticsRelatedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 425 · prototype

```
bool symbols::IsTlsStaticsRelatedSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994324)

<a id="sym-994405"></a>

## symbols::IsSectionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 427 · prototype

```
bool symbols::IsSectionSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994325)

<a id="sym-994406"></a>

## symbols::IsUERegisterSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 430 · prototype

```
bool symbols::IsUERegisterSymbol(const ImmutableString & symbolName,const char * & name,size_t & nameLength)
```

[Разбор связанной реализации](symbols-0995.md#sym-994326)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-994407"></a>

## symbols::IsUERegisterSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 431 · prototype

```
bool symbols::IsUERegisterSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994327)

<a id="sym-994408"></a>

## symbols::IsUENoStripSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 432 · prototype

```
bool symbols::IsUENoStripSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994328)

<a id="sym-994409"></a>

## symbols::IsUEInitializerSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 433 · prototype

```
bool symbols::IsUEInitializerSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994329)

<a id="sym-994410"></a>

## symbols::IsUEReversePatchSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 434 · prototype

```
bool symbols::IsUEReversePatchSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994330)

<a id="sym-994411"></a>

## symbols::IsUEStaticsSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Symbols.h, строка 435 · prototype

```
bool symbols::IsUEStaticsSymbol(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994331)

<a id="sym-994412"></a>

## __anon50355a740111::Print

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 21 · function

```
void __anon50355a740111::Print(const char * name,uint64_t start)
```

AST · строки 21–26

```
23 Объявляет — const uint64_t now = timeStamp::Get();
24 Объявляет — const uint64_t delta = now - start;
25 Вызывает LC_LOG_TELEMETRY("Scope \"%s\" took %.3fs (%.3fms)", name, timeStamp::ToSeconds(delta), timeStamp::ToMilliSeconds(delta))
```

<a id="sym-994413"></a>

## telemetry::Scope::Scope

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 30 · function

```
telemetry::Scope::Scope(const char * name)
```

Границы Ctags · строки 30–35

```
34 Пустое тело функции.
```

<a id="sym-994414"></a>

## telemetry::Scope::~Scope

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 38 · function

```
telemetry::Scope::~Scope(void)
```

Границы Ctags · строки 38–46

```
40 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
42 Если (m_name)
44   Вызывает Print(m_name, m_start)
```

<a id="sym-994415"></a>

## telemetry::Scope::ReadSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 49 · function

```
double telemetry::Scope::ReadSeconds(void) const
```

Границы Ctags · строки 49–53

```
51 Объявляет — const uint64_t now = timeStamp::Get();
52 Возвращает timeStamp::ToSeconds(now - m_start)
```

<a id="sym-994416"></a>

## telemetry::Scope::ReadMilliSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 56 · function

```
double telemetry::Scope::ReadMilliSeconds(void) const
```

Границы Ctags · строки 56–60

```
58 Объявляет — const uint64_t now = timeStamp::Get();
59 Возвращает timeStamp::ToMilliSeconds(now - m_start)
```

<a id="sym-994417"></a>

## telemetry::Scope::ReadMicroSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 63 · function

```
double telemetry::Scope::ReadMicroSeconds(void) const
```

Границы Ctags · строки 63–67

```
65 Объявляет — const uint64_t now = timeStamp::Get();
66 Возвращает timeStamp::ToMicroSeconds(now - m_start)
```

<a id="sym-994418"></a>

## telemetry::Scope::Restart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 70 · function

```
void telemetry::Scope::Restart(void)
```

Границы Ctags · строки 70–73

```
72 Записывает в m_start значение timeStamp::Get()
```

<a id="sym-994419"></a>

## telemetry::Scope::End

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 76 · function

```
void telemetry::Scope::End(void)
```

Границы Ctags · строки 76–84

```
78 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
80 Вызывает Print(m_name, m_start)
83 Записывает в m_name значение nullptr
```

<a id="sym-994420"></a>

## telemetry::Accumulator::Accumulator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 87 · function

```
telemetry::Accumulator::Accumulator(const char * name)
```

Границы Ctags · строки 87–92

```
91 Пустое тело функции.
```

<a id="sym-994421"></a>

## telemetry::Accumulator::Accumulate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 95 · function

```
void telemetry::Accumulator::Accumulate(uint64_t value)
```

Границы Ctags · строки 95–99

```
97 Вызывает ::InterlockedAdd64(reinterpret_cast<volatile LONG64*>(&m_current), static_cast<LONG64>(value))
98 Вызывает ::InterlockedAdd64(reinterpret_cast<volatile LONG64*>(&m_accumulated), static_cast<LONG64>(value))
```

<a id="sym-994422"></a>

## telemetry::Accumulator::ResetCurrent

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 102 · function

```
void telemetry::Accumulator::ResetCurrent(void)
```

Выполняет присваивание m_current из 0ull. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 102–105

```
104 Записывает в m_current значение 0ull
```

<a id="sym-994423"></a>

## telemetry::Accumulator::ReadCurrent

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 108 · function

```
uint64_t telemetry::Accumulator::ReadCurrent(void) const
```

Границы Ctags · строки 108–111

```
110 Возвращает m_current
```

<a id="sym-994424"></a>

## telemetry::Accumulator::ReadAccumulated

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 114 · function

```
uint64_t telemetry::Accumulator::ReadAccumulated(void) const
```

Границы Ctags · строки 114–117

```
116 Возвращает m_accumulated
```

<a id="sym-994425"></a>

## telemetry::Accumulator::Print

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.cpp, строка 120 · function

```
void telemetry::Accumulator::Print(void)
```

Границы Ctags с фрагментами · строки 120–127

```
122 Вызывает LC_LOG_TELEMETRY("Accumulator \"%s\"", m_name)
124 Операция — LC_LOG_INDENT_TELEMETRY
125 Вызывает LC_LOG_TELEMETRY("Current: %" PRId64 " (%.3f KB, %.3f MB)", m_current, static_cast<double>(m_current) / 1024.0, static_cast<double>(m_current) / 1048576.0)
126 Вызывает LC_LOG_TELEMETRY("Accumulated: %" PRId64 " (%.3f KB, %.3f MB)", m_accumulated, static_cast<double>(m_accumulated) / 1024.0, static_cast<double>(m_accumulated) / 1048576.0)
```

<a id="sym-994426"></a>

## telemetry::Scope::Scope

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 21 · prototype

```
telemetry::Scope::Scope(const char * name)
```

[Разбор связанной реализации](symbols-0995.md#sym-994413)

<a id="sym-994427"></a>

## telemetry::Scope::~Scope

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 22 · prototype

```
telemetry::Scope::~Scope(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994414)

<a id="sym-994428"></a>

## telemetry::Scope::ReadSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 24 · prototype

```
double telemetry::Scope::ReadSeconds(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994415)

<a id="sym-994429"></a>

## telemetry::Scope::ReadMilliSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 25 · prototype

```
double telemetry::Scope::ReadMilliSeconds(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994416)

<a id="sym-994430"></a>

## telemetry::Scope::ReadMicroSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 26 · prototype

```
double telemetry::Scope::ReadMicroSeconds(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994417)

<a id="sym-994431"></a>

## telemetry::Scope::Restart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 27 · prototype

```
void telemetry::Scope::Restart(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994418)

<a id="sym-994432"></a>

## telemetry::Scope::End

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 28 · prototype

```
void telemetry::Scope::End(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994419)

<a id="sym-994433"></a>

## telemetry::Accumulator::Accumulator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 40 · prototype

```
telemetry::Accumulator::Accumulator(const char * name)
```

[Разбор связанной реализации](symbols-0995.md#sym-994420)

<a id="sym-994434"></a>

## telemetry::Accumulator::Accumulate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 42 · prototype

```
void telemetry::Accumulator::Accumulate(uint64_t value)
```

[Разбор связанной реализации](symbols-0995.md#sym-994421)

<a id="sym-994435"></a>

## telemetry::Accumulator::ResetCurrent

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 43 · prototype

```
void telemetry::Accumulator::ResetCurrent(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994422)

<a id="sym-994436"></a>

## telemetry::Accumulator::ReadCurrent

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 45 · prototype

```
uint64_t telemetry::Accumulator::ReadCurrent(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994423)

<a id="sym-994437"></a>

## telemetry::Accumulator::ReadAccumulated

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 46 · prototype

```
uint64_t telemetry::Accumulator::ReadAccumulated(void) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994424)

<a id="sym-994438"></a>

## telemetry::Accumulator::Print

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Telemetry.h, строка 48 · prototype

```
void telemetry::Accumulator::Print(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994425)

<a id="sym-994439"></a>

## TimeDate::TimeDate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeDate.cpp, строка 13 · function

```
TimeDate::TimeDate(unsigned short year,unsigned char month,unsigned char day,unsigned char hour,unsigned char minute,unsigned char second,unsigned short milliSecond)
```

AST · строки 13–22

```
14 Инициализирует — : m_year(year) , m_month(month) , m_day(day) , m_hour(hour) , m_minute(minute) , m_second(second) , m_milliSecond(milliSecond)
21 Пустое тело функции.
```

<a id="sym-994440"></a>

## TimeDate::GetCurrent

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeDate.cpp, строка 25 · function

```
TimeDate TimeDate::GetCurrent(void)
```

AST · строки 25–31

```
27 Объявляет — SYSTEMTIME localTime = {};
28 Вызывает ::GetLocalTime(&localTime)
30 Возвращает TimeDate(static_cast<unsigned short>(localTime.wYear), static_cast<unsigned char>(localTime.wMonth), static_cast<unsigned char>(localTime.wDay), static_cast<unsigned char>(localTime.wHour), static_cast<unsigned char>(localTime.wMinute), static_cast<unsigned char>(localTime.wSecond), static_cast<unsigned short>(localTime.wMilliseconds))
```

<a id="sym-994441"></a>

## TimeDate::ToTimeString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeDate.cpp, строка 34 · function

```
const char * TimeDate::ToTimeString(TimeDescription & desc) const
```

AST · строки 34–38

```
36 Вызывает _snprintf_s(desc, _TRUNCATE, "%02d:%02d:%02d,%04d", m_hour, m_minute, m_second, m_milliSecond)
37 Возвращает desc
```

<a id="sym-994442"></a>

## TimeDate::ToDateString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeDate.cpp, строка 41 · function

```
const char * TimeDate::ToDateString(DateDescription & desc) const
```

AST · строки 41–45

```
43 Вызывает _snprintf_s(desc, _TRUNCATE, "%d-%02d-%02d", m_year, m_month, m_day)
44 Возвращает desc
```

<a id="sym-994443"></a>

## TimeDate::TimeDate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeDate.h, строка 17 · prototype

```
TimeDate::TimeDate(unsigned short year,unsigned char month,unsigned char day,unsigned char hour,unsigned char minute,unsigned char second,unsigned short milliSecond)
```

[Разбор связанной реализации](symbols-0995.md#sym-994439)

<a id="sym-994444"></a>

## TimeDate::GetCurrent

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeDate.h, строка 20 · prototype

```
TimeDate TimeDate::GetCurrent(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994440)

Комментарий исходника

```
Returns the current time and date in local time.
```

<a id="sym-994445"></a>

## TimeDate::ToTimeString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeDate.h, строка 23 · prototype

```
const char * TimeDate::ToTimeString(TimeDescription & desc) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994441)

Комментарий исходника

```
Converts the time into the extended ISO 8601 format, and returns a pointer to the description string.
```

<a id="sym-994446"></a>

## TimeDate::ToDateString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeDate.h, строка 26 · prototype

```
const char * TimeDate::ToDateString(DateDescription & desc) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994442)

Комментарий исходника

```
Converts the date into the standard ISO 8601 format, and returns a pointer to the description string.
```

<a id="sym-994447"></a>

## timeStamp::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.cpp, строка 20 · function

```
void timeStamp::Startup(void)
```

AST · строки 20–27

```
22 Объявляет — ::LARGE_INTEGER frequency = {};
23 Вызывает ::QueryPerformanceFrequency(&frequency)
24 Записывает в g_oneOverFrequency значение 1.0 / frequency.QuadPart
25 Записывает в g_thousandOverFrequency значение 1000.0 / frequency.QuadPart
26 Записывает в g_millionOverFrequency значение 1000000.0 / frequency.QuadPart
```

<a id="sym-994448"></a>

## timeStamp::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.cpp, строка 30 · function

```
void timeStamp::Shutdown(void)
```

AST · строки 30–35

```
32 Записывает в g_oneOverFrequency значение 0.0
33 Записывает в g_thousandOverFrequency значение 0.0
34 Записывает в g_millionOverFrequency значение 0.0
```

<a id="sym-994449"></a>

## timeStamp::Get

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.cpp, строка 38 · function

```
uint64_t timeStamp::Get(void)
```

AST · строки 38–43

```
40 Объявляет — ::LARGE_INTEGER now = {};
41 Вызывает ::QueryPerformanceCounter(&now)
42 Возвращает static_cast<uint64_t>(now.QuadPart)
```

<a id="sym-994450"></a>

## timeStamp::ToSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.cpp, строка 46 · function

```
double timeStamp::ToSeconds(uint64_t count)
```

AST · строки 46–49

```
48 Возвращает count * g_oneOverFrequency
```

<a id="sym-994451"></a>

## timeStamp::ToMilliSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.cpp, строка 52 · function

```
double timeStamp::ToMilliSeconds(uint64_t count)
```

AST · строки 52–55

```
54 Возвращает count * g_thousandOverFrequency
```

<a id="sym-994452"></a>

## timeStamp::ToMicroSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.cpp, строка 58 · function

```
double timeStamp::ToMicroSeconds(uint64_t count)
```

AST · строки 58–61

```
60 Возвращает count * g_millionOverFrequency
```

<a id="sym-994453"></a>

## timeStamp::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.h, строка 13 · prototype

```
void timeStamp::Startup(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994447)

<a id="sym-994454"></a>

## timeStamp::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.h, строка 14 · prototype

```
void timeStamp::Shutdown(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994448)

<a id="sym-994455"></a>

## timeStamp::Get

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.h, строка 19 · prototype

```
uint64_t timeStamp::Get(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994449)

Комментарий исходника

```
Returns the current value of the high-resolution performance counter.
This is not the same as actual CPU cycles.
```

<a id="sym-994456"></a>

## timeStamp::ToSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.h, строка 22 · prototype

```
double timeStamp::ToSeconds(uint64_t count)
```

[Разбор связанной реализации](symbols-0995.md#sym-994450)

Комментарий исходника

```
Converts counts returned by Get() into seconds.
```

<a id="sym-994457"></a>

## timeStamp::ToMilliSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.h, строка 25 · prototype

```
double timeStamp::ToMilliSeconds(uint64_t count)
```

[Разбор связанной реализации](symbols-0995.md#sym-994451)

Комментарий исходника

```
Converts counts returned by Get() into milliseconds.
```

<a id="sym-994458"></a>

## timeStamp::ToMicroSeconds

Source/Developer/Windows/LiveCodingServer/Private/External/LC_TimeStamp.h, строка 28 · prototype

```
double timeStamp::ToMicroSeconds(uint64_t count)
```

[Разбор связанной реализации](symbols-0995.md#sym-994452)

Комментарий исходника

```
Converts counts returned by Get() into microseconds.
```

<a id="sym-994459"></a>

## detail::UniqueId::Hasher::operator ()

Source/Developer/Windows/LiveCodingServer/Private/External/LC_UniqueId.cpp, строка 21 · function

```
size_t detail::UniqueId::Hasher::operator ()(const std::wstring & key) const
```

AST · строки 21–24

```
23 Возвращает Hashing::Hash32(key.c_str(), key.length() * sizeof(wchar_t), 0u)
```

<a id="sym-994460"></a>

## detail::UniqueId::UniqueId

Source/Developer/Windows/LiveCodingServer/Private/External/LC_UniqueId.cpp, строка 28 · function

```
detail::UniqueId::UniqueId(void)
```

AST · строки 28–34

```
29 Инициализирует — : m_data() , m_uniqueId(0u) , m_cs()
33 Вызывает m_data.reserve(1024u)
```

<a id="sym-994461"></a>

## detail::UniqueId::Generate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_UniqueId.cpp, строка 36 · function

```
uint32_t detail::UniqueId::Generate(const std::wstring & path)
```

AST · строки 36–52

```
38 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
42 Объявляет — const std::pair<Cache::iterator, bool>& optional = m_data.emplace(path, 0u);
43 Объявляет — uint32_t& data = optional.first->second;
44 Если (optional.second)
47   Записывает в data значение m_uniqueId
48   Операция — ++m_uniqueId
51 Возвращает data
```

<a id="sym-994462"></a>

## uniqueId::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_UniqueId.cpp, строка 68 · function

```
void uniqueId::Startup(void)
```

AST · строки 68–71

```
70 Записывает в g_uniqueId значение new detail::UniqueId
```

<a id="sym-994463"></a>

## uniqueId::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_UniqueId.cpp, строка 74 · function

```
void uniqueId::Shutdown(void)
```

AST · строки 74–77

```
76 Операция — delete g_uniqueId
```

<a id="sym-994464"></a>

## uniqueId::Generate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_UniqueId.cpp, строка 80 · function

```
uint32_t uniqueId::Generate(const std::wstring & path)
```

Возвращает результат g_uniqueId->Generate с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает g_uniqueId->Generate(path)
```

<a id="sym-994465"></a>

## uniqueId::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_UniqueId.h, строка 14 · prototype

```
void uniqueId::Startup(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994462)

<a id="sym-994466"></a>

## uniqueId::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_UniqueId.h, строка 15 · prototype

```
void uniqueId::Shutdown(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994463)

<a id="sym-994467"></a>

## uniqueId::Generate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_UniqueId.h, строка 17 · prototype

```
uint32_t uniqueId::Generate(const std::wstring & path)
```

[Разбор связанной реализации](symbols-0995.md#sym-994464)

<a id="sym-994468"></a>

## virtualDrive::Add

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualDrive.cpp, строка 14 · function

```
void virtualDrive::Add(const wchar_t * driveLetterPlusColon,const wchar_t * path)
```

AST · строки 14–22

```
16 Объявляет — const BOOL success = ::DefineDosDeviceW(DDD_NO_BROADCAST_SYSTEM, driveLetterPlusColon, path);
17 Если (success == 0)
19   Объявляет — const DWORD error = ::GetLastError();
20   Вызывает LC_ERROR_USER("Cannot add virtual drive %S for path %S. Error: 0x%X", driveLetterPlusColon, path, error)
```

<a id="sym-994469"></a>

## virtualDrive::Remove

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualDrive.cpp, строка 25 · function

```
void virtualDrive::Remove(const wchar_t * driveLetterPlusColon,const wchar_t * path)
```

AST · строки 25–33

```
27 Объявляет — const BOOL success = ::DefineDosDeviceW(DDD_NO_BROADCAST_SYSTEM | DDD_REMOVE_DEFINITION | DDD_EXACT_MATCH_ON_REMOVE, driveLetterPlusColon, path);
28 Если (success == 0)
30   Объявляет — const DWORD error = ::GetLastError();
31   Вызывает LC_ERROR_USER("Cannot remove virtual drive %S for path %S. Error: 0x%X", driveLetterPlusColon, path, error)
```

<a id="sym-994470"></a>

## virtualDrive::Add

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualDrive.h, строка 13 · prototype

```
void virtualDrive::Add(const wchar_t * driveLetterPlusColon,const wchar_t * path)
```

[Разбор связанной реализации](symbols-0995.md#sym-994468)

<a id="sym-994471"></a>

## virtualDrive::Remove

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualDrive.h, строка 14 · prototype

```
void virtualDrive::Remove(const wchar_t * driveLetterPlusColon,const wchar_t * path)
```

[Разбор связанной реализации](symbols-0995.md#sym-994469)

<a id="sym-994472"></a>

## VirtualMemoryRange::VirtualMemoryRange

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.cpp, строка 15 · function

```
VirtualMemoryRange::VirtualMemoryRange(Process::Handle processHandle)
```

AST · строки 15–21

```
16 Инициализирует — : m_processHandle(processHandle) , m_pageData() , m_cs()
20 Вызывает m_pageData.reserve(256u)
```

<a id="sym-994473"></a>

## VirtualMemoryRange::~VirtualMemoryRange

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.cpp, строка 24 · function

```
VirtualMemoryRange::~VirtualMemoryRange(void)
```

AST · строки 24–36

```
26 Перебор — for (const auto& it : m_pageData)
28   Объявляет — const bool success = ::VirtualFreeEx(+m_processHandle, it.address, 0u, MEM_RELEASE);
29   Если (!success)
31     Вызывает LC_WARNING_DEV("Cannot free virtual memory region at 0x%p", it.address)
35 Вызывает m_pageData.clear()
```

<a id="sym-994474"></a>

## VirtualMemoryRange::ReservePages

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.cpp, строка 39 · function

```
void VirtualMemoryRange::ReservePages(const void * addressStart,const void * addressEnd,size_t alignment)
```

AST с фрагментами · строки 39–87

```
41 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
43 Вызывает LC_LOG_DEV("Reserving pages in the range 0x%p to 0x%p", addressStart, addressEnd)
44 Операция — LC_LOG_INDENT_DEV
48 Цикл — for (const void* address = addressStart; address < addressEnd; /* nothing */)
51   Записывает в address значение pointer::AlignTop<const void*>(address, alignment)
53   Если (address < addressStart)
56     Выходит из ближайшего цикла или switch — break;
59   Объявляет — ::MEMORY_BASIC_INFORMATION memoryInfo = {};
60   Объявляет — const size_t bytesReturned = ::VirtualQueryEx(+m_processHandle, address, &memoryInfo, sizeof(::MEMORY_BASIC_INFORMATION));
62   Если (bytesReturned == 0)
63     Выходит из ближайшего цикла или switch — break;
67   Если ((bytesReturned > 0u) && (memoryInfo.State == MEM_FREE))
71     Объявляет — const size_t bytesLeft = pointer::Displacement<size_t>(memoryInfo.BaseAddress, addressEnd);
72     Объявляет — const size_t size = std::min<size_t>(memoryInfo.RegionSize, bytesLeft);
76     Объявляет — void* baseAddress = ::VirtualAllocEx(+m_processHandle, memoryInfo.BaseAddress, size, MEM_RESERVE, PAGE_NOACCESS);
77     Если (baseAddress)
79       Вызывает LC_LOG_DEV("Reserving virtual memory region at 0x%p with size 0x%" PRIX64, baseAddress, size)
80       Вызывает m_pageData.emplace_back(PageData { baseAddress })
85   Записывает в address значение pointer::Offset<const void*>(memoryInfo.BaseAddress, memoryInfo.RegionSize)
```

<a id="sym-994475"></a>

## VirtualMemoryRange::FreePages

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.cpp, строка 90 · function

```
void VirtualMemoryRange::FreePages(const void * addressStart,const void * addressEnd)
```

AST · строки 90–119

```
92 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
94 Вызывает LC_LOG_DEV("Freeing pages in the range 0x%p to 0x%p", addressStart, addressEnd)
95 Операция — LC_LOG_INDENT_DEV
97 Цикл — for (auto it = m_pageData.begin(); it != m_pageData.end(); /* nothing */)
99   Объявляет — const PageData& data = *it;
100   Если ((data.address >= addressStart) && (data.address < addressEnd))
102     Объявляет — const bool success = ::VirtualFreeEx(+m_processHandle, data.address, 0u, MEM_RELEASE);
103     Если (success)
105       Вызывает LC_LOG_DEV("Freeing virtual memory region at 0x%p", data.address)
107     Иначе
109       Вызывает LC_WARNING_DEV("Cannot free virtual memory region at 0x%p", data.address)
112     Записывает в it значение m_pageData.erase(it)
114   Иначе
116     Операция — ++it
```

<a id="sym-994476"></a>

## VirtualMemoryRange::AddPage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.cpp, строка 123 · function

```
void VirtualMemoryRange::AddPage(void * page)
```

Передаёт управление m_pageData.emplace_back с аргументами PageData{ page }. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает m_pageData.emplace_back(PageData{ page })
```

<a id="sym-994477"></a>

## VirtualMemoryRange::VirtualMemoryRange

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.h, строка 20 · prototype

```
VirtualMemoryRange::VirtualMemoryRange(Process::Handle processHandle)
```

[Разбор связанной реализации](symbols-0995.md#sym-994472)

<a id="sym-994478"></a>

## VirtualMemoryRange::~VirtualMemoryRange

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.h, строка 21 · prototype

```
VirtualMemoryRange::~VirtualMemoryRange(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994473)

<a id="sym-994479"></a>

## VirtualMemoryRange::ReservePages

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.h, строка 23 · prototype

```
void VirtualMemoryRange::ReservePages(const void * addressStart,const void * addressEnd,size_t alignment)
```

[Разбор связанной реализации](symbols-0995.md#sym-994474)

<a id="sym-994480"></a>

## VirtualMemoryRange::FreePages

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.h, строка 24 · prototype

```
void VirtualMemoryRange::FreePages(const void * addressStart,const void * addressEnd)
```

[Разбор связанной реализации](symbols-0995.md#sym-994475)

<a id="sym-994481"></a>

## VirtualMemoryRange::AddPage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VirtualMemoryRange.h, строка 27 · prototype

```
void VirtualMemoryRange::AddPage(void * page)
```

[Разбор связанной реализации](symbols-0995.md#sym-994476)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-994482"></a>

## __anona3a215660111::IsHeldForDebugging

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 27 · function

```
bool __anona3a215660111::IsHeldForDebugging(const EnvDTE::DebuggerPtr & debugger)
```

AST · строки 27–33

```
29 Объявляет — EnvDTE::dbgDebugMode mode = EnvDTE::dbgDesignMode;
30 Вызывает debugger->get_CurrentMode(&mode)
32 Возвращает (mode == EnvDTE::dbgBreakMode)
```

<a id="sym-994483"></a>

## __anona3a215660111::WaitUntilBreakMode

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 37 · function

```
bool __anona3a215660111::WaitUntilBreakMode(const EnvDTE::DebuggerPtr & debugger)
```

AST · строки 37–61

```
39 Объявляет — const unsigned int RETRY_WAIT_TIME = 5u;
40 Объявляет — const unsigned int RETRY_TIMEOUT = 500u;
42 Объявляет — EnvDTE::dbgDebugMode mode = EnvDTE::dbgDesignMode;
43 Вызывает debugger->get_CurrentMode(&mode)
45 Объявляет — unsigned int msWaited = 0u;
46 Цикл с условием — while (mode != EnvDTE::dbgBreakMode)
48   Вызывает Thread::Current::SleepMilliSeconds(RETRY_WAIT_TIME)
49   Обновляет msWaited операцией += с RETRY_WAIT_TIME
51   Вызывает debugger->get_CurrentMode(&mode)
53   Если (msWaited >= RETRY_TIMEOUT)
56     Возвращает false
60 Возвращает true
```

<a id="sym-994484"></a>

## visualStudio::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 65 · function

```
void visualStudio::Startup(void)
```

AST · строки 65–69

```
68 Записывает в g_comThread значение new COMThread
```

<a id="sym-994485"></a>

## visualStudio::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 72 · function

```
void visualStudio::Shutdown(void)
```

Передаёт управление memory::DeleteAndNull с аргументами g_comThread. Сам вызов записан как отдельная инструкция.

AST · строки 72–76

```
75 Вызывает memory::DeleteAndNull(g_comThread)
```

<a id="sym-994486"></a>

## FindDebuggerAttachedToProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 79 · function

```
EnvDTE::DebuggerPtr FindDebuggerAttachedToProcess(Process::Id processId)
```

AST · строки 79–222

```
83 Объявляет — TComPtr<IRunningObjectTable> rot = nullptr;
85 Объявляет — HRESULT result = ::GetRunningObjectTable(0u, &rot);
86 Если (FAILED(result) || (!rot))
88   Вызывает LC_ERROR_DEV("Could not initialize running object table. Error: 0x%X", result)
89   Возвращает nullptr
93 Объявляет — TComPtr<IEnumMoniker> enumMoniker = nullptr;
95 Записывает в result значение rot->EnumRunning(&enumMoniker)
96 Если (FAILED(result) || (!enumMoniker))
98   Вызывает LC_ERROR_DEV("Could not enumerate running objects. Error: 0x%X", result)
99   Возвращает nullptr
102 Вызывает enumMoniker->Reset()
103 Тело цикла — do
106   Объявляет — TComPtr<IMoniker> next = nullptr;
108   Записывает в result значение enumMoniker->Next(1u, &next, NULL)
110   Если (SUCCEEDED(result) && next)
113     Объявляет — TComPtr<IBindCtx> context = nullptr;
115     Записывает в result значение ::CreateBindCtx(0, &context)
117     Если (FAILED(result) || (!context))
119       Вызывает LC_ERROR_DEV("Could not create COM binding context. Error: 0x%X", result)
120       Переходит к следующей итерации — continue;
123     Объявляет — wchar_t* displayName = nullptr;
124     Записывает в result значение next->GetDisplayName(context, NULL, &displayName)
125     Если (FAILED(result) || (!displayName))
127       Вызывает LC_ERROR_DEV("Could not retrieve display name. Error: 0x%X", result)
128       Переходит к следующей итерации — continue;
132     Если (string::Contains(displayName, L"VisualStudio.DTE."))
136       Объявляет — TComPtr<IMalloc> comMalloc = nullptr;
138       Записывает в result значение ::CoGetMalloc(1u, &comMalloc)
139       Если (SUCCEEDED(result) && comMalloc)
141         Вызывает comMalloc->Free(displayName)
145       Объявляет — TComPtr<IUnknown> unknown = nullptr;
146       Записывает в result значение rot->GetObject(next, &unknown)
148       Если (FAILED(result) || (!unknown))
150         Вызывает LC_ERROR_DEV("Could not retrieve COM object from running object table. Error: 0x%X", result)
151         Переходит к следующей итерации — continue;
154       Объявляет — EnvDTE::_DTEPtr dte = nullptr;
155       Записывает в result значение unknown->QueryInterface(&dte)
156       Если (FAILED(result) || (!dte))
159         Вызывает LC_ERROR_DEV("Could not convert IUnknown to DTE interface. Error: 0x%X", result)
160         Переходит к следующей итерации — continue;
163       Объявляет — EnvDTE::DebuggerPtr debugger = nullptr;
164       Записывает в result значение dte->get_Debugger(&debugger)
165       Если (FAILED(result) || (!debugger))
168         Вызывает LC_LOG_DEV("Could not access debugger interface. Error: 0x%X", result)
169         Переходит к следующей итерации — continue;
173       Объявляет — EnvDTE::ProcessesPtr allProcesses = nullptr;
174       Записывает в result значение debugger->get_DebuggedProcesses(&allProcesses)
175       Если (FAILED(result) || (!allProcesses))
177         Вызывает LC_ERROR_DEV("Could not retrieve processes from debugger. Error: 0x%X", result)
178         Переходит к следующей итерации — continue;
181       Объявляет — long processCount = 0;
182       Записывает в result значение allProcesses->get_Count(&processCount)
183       Если (FAILED(result) || (processCount <= 0))
185         Вызывает LC_ERROR_DEV("Could not retrieve process count from debugger. Error: 0x%X", result)
186         Переходит к следующей итерации — continue;
190       Цикл — for (long i = 0u; i < processCount; ++i)
192         Объявляет — EnvDTE::ProcessPtr singleProcess = nullptr;
193         Записывает в result значение allProcesses->Item(variant_t(i + 1), &singleProcess)
195         Если (FAILED(result) || (!singleProcess))
197           Вызывает LC_ERROR_DEV("Could not retrieve process from debugger. Error: 0x%X", result)
198           Переходит к следующей итерации — continue;
201         Объявляет — long debuggerProcessId = 0;
202         Записывает в result значение singleProcess->get_ProcessID(&debuggerProcessId)
203         Если (FAILED(result) || (debuggerProcessId <= 0))
205           Вызывает LC_ERROR_DEV("Could not retrieve process ID from debugger. Error: 0x%X", result)
206           Переходит к следующей итерации — continue;
210         Если (static_cast<unsigned int>(debuggerProcessId) == +processId)
213           Возвращает debugger
103 Условие продолжения — (result != S_FALSE)
221 Возвращает nullptr
```

<a id="sym-994487"></a>

## visualStudio::FindDebuggerAttachedToProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 225 · function

```
EnvDTE::DebuggerPtr visualStudio::FindDebuggerAttachedToProcess(Process::Id processId)
```

Возвращает результат g_comThread->CallInThread с аргументами &::FindDebuggerAttachedToProcess, processId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает g_comThread->CallInThread(&::FindDebuggerAttachedToProcess, processId)
```

<a id="sym-994488"></a>

## FindDebuggerForProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 231 · function

```
EnvDTE::DebuggerPtr FindDebuggerForProcess(Process::Id processId)
```

AST · строки 231–353

```
235 Объявляет — TComPtr<IRunningObjectTable> rot = nullptr;
237 Объявляет — HRESULT result = ::GetRunningObjectTable(0u, &rot);
238 Если (FAILED(result) || (!rot))
240   Вызывает LC_ERROR_DEV("Could not initialize running object table. Error: 0x%X", result)
241   Возвращает nullptr
245 Объявляет — TComPtr<IEnumMoniker> enumMoniker = nullptr;
247 Записывает в result значение rot->EnumRunning(&enumMoniker)
248 Если (FAILED(result) || (!enumMoniker))
250   Вызывает LC_ERROR_DEV("Could not enumerate running objects. Error: 0x%X", result)
251   Возвращает nullptr
254 Вызывает enumMoniker->Reset()
255 Тело цикла — do
258   Объявляет — TComPtr<IMoniker> next = nullptr;
260   Записывает в result значение enumMoniker->Next(1u, &next, NULL)
262   Если (SUCCEEDED(result) && next)
265     Объявляет — TComPtr<IBindCtx> context = nullptr;
267     Записывает в result значение ::CreateBindCtx(0, &context)
269     Если (FAILED(result) || (!context))
271       Вызывает LC_ERROR_DEV("Could not create COM binding context. Error: 0x%X", result)
272       Переходит к следующей итерации — continue;
275     Объявляет — wchar_t* displayName = nullptr;
276     Записывает в result значение next->GetDisplayName(context, NULL, &displayName)
277     Если (FAILED(result) || (!displayName))
279       Вызывает LC_ERROR_DEV("Could not retrieve display name. Error: 0x%X", result)
280       Переходит к следующей итерации — continue;
284     Если (string::Contains(displayName, L"VisualStudio.DTE."))
288       Объявляет — TComPtr<IMalloc> comMalloc = nullptr;
290       Записывает в result значение ::CoGetMalloc(1u, &comMalloc)
291       Если (SUCCEEDED(result) && comMalloc)
293         Вызывает comMalloc->Free(displayName)
297       Объявляет — TComPtr<IUnknown> unknown = nullptr;
298       Записывает в result значение rot->GetObject(next, &unknown)
300       Если (FAILED(result) || (!unknown))
302         Вызывает LC_ERROR_DEV("Could not retrieve COM object from running object table. Error: 0x%X", result)
303         Переходит к следующей итерации — continue;
306       Объявляет — EnvDTE::_DTEPtr dte = nullptr;
307       Записывает в result значение unknown->QueryInterface(&dte)
308       Если (FAILED(result) || (!dte))
311         Вызывает LC_ERROR_DEV("Could not convert IUnknown to DTE interface. Error: 0x%X", result)
312         Переходит к следующей итерации — continue;
315       Объявляет — EnvDTE::DebuggerPtr debugger = nullptr;
316       Записывает в result значение dte->get_Debugger(&debugger)
317       Если (FAILED(result) || (!debugger))
320         Вызывает LC_LOG_DEV("Could not access debugger interface. Error: 0x%X", result)
321         Переходит к следующей итерации — continue;
324       Объявляет — EnvDTE::ProcessPtr process = nullptr;
325       Записывает в result значение debugger->get_CurrentProcess(&process)
326       Если (FAILED(result) || (!process))
329         Вызывает LC_ERROR_DEV("Could not access current process in debugger. Error: 0x%X", result)
330         Переходит к следующей итерации — continue;
333       Объявляет — long debuggerProcessId = 0;
334       Записывает в result значение process->get_ProcessID(&debuggerProcessId)
335       Если (FAILED(result) || (debuggerProcessId <= 0))
337         Вызывает LC_ERROR_DEV("Could not retrieve process ID from debugger. Error: 0x%X", result)
338         Переходит к следующей итерации — continue;
342       Если (static_cast<unsigned int>(debuggerProcessId) == +processId)
345         Возвращает debugger
255 Условие продолжения — (result != S_FALSE)
352 Возвращает nullptr
```

<a id="sym-994489"></a>

## visualStudio::FindDebuggerForProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 356 · function

```
EnvDTE::DebuggerPtr visualStudio::FindDebuggerForProcess(Process::Id processId)
```

Возвращает результат g_comThread->CallInThread с аргументами &::FindDebuggerForProcess, processId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает g_comThread->CallInThread(&::FindDebuggerForProcess, processId)
```

<a id="sym-994490"></a>

## AttachToProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 362 · function

```
bool AttachToProcess(const EnvDTE::DebuggerPtr & debugger,Process::Id processId)
```

AST · строки 362–417

```
365 Объявляет — EnvDTE::ProcessesPtr allProcesses = nullptr;
366 Объявляет — HRESULT result = debugger->get_LocalProcesses(&allProcesses);
367 Если (FAILED(result) || (!allProcesses))
369   Вызывает LC_ERROR_DEV("Could not retrieve local processes from debugger. Error: 0x%X", result)
370   Возвращает false
373 Объявляет — long processCount = 0;
374 Записывает в result значение allProcesses->get_Count(&processCount)
375 Если (FAILED(result) || (processCount <= 0))
377   Вызывает LC_ERROR_DEV("Could not retrieve local process count from debugger. Error: 0x%X", result)
378   Возвращает false
382 Цикл — for (long i = 0u; i < processCount; ++i)
384   Объявляет — EnvDTE::ProcessPtr singleProcess = nullptr;
385   Записывает в result значение allProcesses->Item(variant_t(i + 1), &singleProcess)
387   Если (FAILED(result) || (!singleProcess))
389     Вызывает LC_ERROR_DEV("Could not retrieve local process from debugger. Error: 0x%X", result)
390     Переходит к следующей итерации — continue;
393   Объявляет — long localProcessId = 0;
394   Записывает в result значение singleProcess->get_ProcessID(&localProcessId)
395   Если (FAILED(result) || (localProcessId <= 0))
397     Вызывает LC_ERROR_DEV("Could not retrieve local process ID from debugger. Error: 0x%X", result)
398     Переходит к следующей итерации — continue;
402   Если (static_cast<unsigned int>(localProcessId) == +processId)
405     Записывает в result значение singleProcess->Attach()
406     Если (FAILED(result))
408       Вызывает LC_ERROR_USER("Could not attach debugger to process. Error: 0x%X", result)
409       Возвращает false
412     Возвращает true
416 Возвращает false
```

<a id="sym-994491"></a>

## visualStudio::AttachToProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 420 · function

```
bool visualStudio::AttachToProcess(const EnvDTE::DebuggerPtr & debugger,Process::Id processId)
```

Возвращает результат g_comThread->CallInThread с аргументами &::AttachToProcess, debugger, processId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает g_comThread->CallInThread(&::AttachToProcess, debugger, processId)
```

<a id="sym-994492"></a>

## EnumerateThreads

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 426 · function

```
types::vector<EnvDTE::ThreadPtr> EnumerateThreads(const EnvDTE::DebuggerPtr & debugger)
```

AST · строки 426–470

```
428 Объявляет — types::vector<EnvDTE::ThreadPtr> threads;
430 Объявляет — EnvDTE::ProgramPtr program = nullptr;
431 Объявляет — HRESULT result = debugger->get_CurrentProgram(&program);
432 Если (FAILED(result) || (!program))
434   Вызывает LC_ERROR_DEV("Could not retrieve current program from debugger. Error: 0x%X", result)
435   Возвращает threads
438 Объявляет — EnvDTE::ThreadsPtr allThreads = nullptr;
439 Записывает в result значение program->get_Threads(&allThreads)
440 Если (FAILED(result) || (!allThreads))
442   Вызывает LC_ERROR_DEV("Could not retrieve running threads from debugger. Error: 0x%X", result)
443   Возвращает threads
446 Объявляет — long threadCount = 0;
447 Записывает в result значение allThreads->get_Count(&threadCount)
448 Если (FAILED(result) || (threadCount <= 0))
450   Вызывает LC_ERROR_DEV("Could not retrieve thread count from debugger. Error: 0x%X", result)
451   Возвращает threads
454 Вызывает threads.reserve(static_cast<size_t>(threadCount))
456 Цикл — for (long i = 0u; i < threadCount; ++i)
458   Объявляет — EnvDTE::ThreadPtr singleThread = nullptr;
459   Записывает в result значение allThreads->Item(variant_t(i + 1), &singleThread)
460   Если (FAILED(result) || (!singleThread))
462     Вызывает LC_ERROR_DEV("Could not retrieve thread from debugger. Error: 0x%X", result)
463     Переходит к следующей итерации — continue;
466   Вызывает threads.push_back(singleThread)
469 Возвращает threads
```

<a id="sym-994493"></a>

## visualStudio::EnumerateThreads

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 473 · function

```
types::vector<EnvDTE::ThreadPtr> visualStudio::EnumerateThreads(const EnvDTE::DebuggerPtr & debugger)
```

Возвращает результат g_comThread->CallInThread с аргументами &::EnumerateThreads, debugger. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает g_comThread->CallInThread(&::EnumerateThreads, debugger)
```

<a id="sym-994494"></a>

## FreezeThreads

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 479 · function

```
bool FreezeThreads(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads)
```

AST · строки 479–510

```
481 Если (!IsHeldForDebugging(debugger))
483   Вызывает LC_WARNING_USER("FreezeThreads: Debugger is no longer held for debugging")
484   Возвращает false
487 Объявляет — bool success = true;
489 Объявляет — const size_t count = threads.size();
490 Цикл — for (size_t i = 0u; i < count; ++i)
492   Объявляет — EnvDTE::ThreadPtr singleThread = threads[i];
493   Объявляет — const HRESULT result = singleThread->Freeze();
494   Если (FAILED(result))
496     Вызывает LC_ERROR_USER("FreezeThreads: Failed to freeze thread")
497     Возвращает false
500   Если (!WaitUntilBreakMode(debugger))
502     Вызывает LC_WARNING_USER("FreezeThreads: Cannot wait for debugger break mode")
503     Возвращает false
506   Обновляет success операцией &= с SUCCEEDED(result)
509 Возвращает success
```

<a id="sym-994495"></a>

## visualStudio::FreezeThreads

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 513 · function

```
bool visualStudio::FreezeThreads(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads)
```

Возвращает результат g_comThread->CallInThread с аргументами &::FreezeThreads, debugger, threads. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает g_comThread->CallInThread(&::FreezeThreads, debugger, threads)
```

<a id="sym-994496"></a>

## FreezeThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 519 · function

```
bool FreezeThread(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads,Thread::Id threadId)
```

AST · строки 519–560

```
521 Если (!IsHeldForDebugging(debugger))
523   Вызывает LC_WARNING_USER("FreezeThread: Debugger is no longer held for debugging")
524   Возвращает false
527 Объявляет — const size_t count = threads.size();
528 Цикл — for (size_t i = 0u; i < count; ++i)
530   Объявляет — EnvDTE::ThreadPtr singleThread = threads[i];
532   Объявляет — long id = 0;
533   Объявляет — HRESULT result = singleThread->get_ID(&id);
534   Если (FAILED(result) || (id <= 0))
536     Переходит к следующей итерации — continue;
539   Если (static_cast<unsigned int>(id) == +threadId)
542     Записывает в result значение singleThread->Freeze()
543     Если (FAILED(result))
545       Вызывает LC_ERROR_USER("FreezeThread: Failed to freeze thread")
546       Возвращает false
549     Если (!WaitUntilBreakMode(debugger))
551       Вызывает LC_WARNING_USER("FreezeThread: Cannot wait for debugger break mode")
552       Возвращает false
555     Возвращает SUCCEEDED(result)
559 Возвращает false
```

<a id="sym-994497"></a>

## visualStudio::FreezeThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 563 · function

```
bool visualStudio::FreezeThread(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads,Thread::Id threadId)
```

Возвращает результат g_comThread->CallInThread с аргументами &::FreezeThread, debugger, threads, threadId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает g_comThread->CallInThread(&::FreezeThread, debugger, threads, threadId)
```

<a id="sym-994498"></a>

## ThawThreads

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 569 · function

```
bool ThawThreads(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads)
```

AST · строки 569–600

```
571 Если (!IsHeldForDebugging(debugger))
573   Вызывает LC_WARNING_USER("ThawThreads: Debugger is no longer held for debugging")
574   Возвращает false
577 Объявляет — bool success = true;
579 Объявляет — const size_t count = threads.size();
580 Цикл — for (size_t i = 0u; i < count; ++i)
582   Объявляет — EnvDTE::ThreadPtr singleThread = threads[i];
583   Объявляет — const HRESULT result = singleThread->Thaw();
584   Если (FAILED(result))
586     Вызывает LC_ERROR_USER("ThawThreads: Failed to thaw thread")
587     Возвращает false
590   Если (!WaitUntilBreakMode(debugger))
592     Вызывает LC_WARNING_USER("ThawThreads: Cannot wait for debugger break mode")
593     Возвращает false
596   Обновляет success операцией &= с SUCCEEDED(result)
599 Возвращает success
```

<a id="sym-994499"></a>

## visualStudio::ThawThreads

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 603 · function

```
bool visualStudio::ThawThreads(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads)
```

Возвращает результат g_comThread->CallInThread с аргументами &::ThawThreads, debugger, threads. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает g_comThread->CallInThread(&::ThawThreads, debugger, threads)
```

<a id="sym-994500"></a>

## ThawThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 609 · function

```
bool ThawThread(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads,Thread::Id threadId)
```

AST · строки 609–650

```
611 Если (!IsHeldForDebugging(debugger))
613   Вызывает LC_WARNING_USER("ThawThread: Debugger is no longer held for debugging")
614   Возвращает false
617 Объявляет — const size_t count = threads.size();
618 Цикл — for (size_t i = 0u; i < count; ++i)
620   Объявляет — EnvDTE::ThreadPtr singleThread = threads[i];
622   Объявляет — long id = 0;
623   Объявляет — HRESULT result = singleThread->get_ID(&id);
624   Если (FAILED(result) || (id <= 0))
626     Переходит к следующей итерации — continue;
629   Если (static_cast<unsigned int>(id) == +threadId)
632     Записывает в result значение singleThread->Thaw()
633     Если (FAILED(result))
635       Вызывает LC_ERROR_USER("ThawThread: Failed to thaw thread")
636       Возвращает false
639     Если (!WaitUntilBreakMode(debugger))
641       Вызывает LC_WARNING_USER("ThawThread: Cannot wait for debugger break mode")
642       Возвращает false
645     Возвращает SUCCEEDED(result)
649 Возвращает false
```

<a id="sym-994501"></a>

## visualStudio::ThawThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 653 · function

```
bool visualStudio::ThawThread(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads,Thread::Id threadId)
```

Возвращает результат g_comThread->CallInThread с аргументами &::ThawThread, debugger, threads, threadId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает g_comThread->CallInThread(&::ThawThread, debugger, threads, threadId)
```

<a id="sym-994502"></a>

## Resume

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 659 · function

```
bool Resume(const EnvDTE::DebuggerPtr & debugger)
```

AST · строки 659–665

```
662 Объявляет — const HRESULT result = debugger->Go(variant_t(Windows::FALSE));
664 Возвращает SUCCEEDED(result)
```

<a id="sym-994503"></a>

## visualStudio::Resume

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 668 · function

```
bool visualStudio::Resume(const EnvDTE::DebuggerPtr & debugger)
```

Возвращает результат g_comThread->CallInThread с аргументами &::Resume, debugger. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает g_comThread->CallInThread(&::Resume, debugger)
```

<a id="sym-994504"></a>

## Break

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 674 · function

```
bool Break(const EnvDTE::DebuggerPtr & debugger)
```

AST · строки 674–681

```
678 Объявляет — const HRESULT result = debugger->Break(variant_t(Windows::TRUE));
680 Возвращает SUCCEEDED(result)
```

<a id="sym-994505"></a>

## visualStudio::Break

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.cpp, строка 684 · function

```
bool visualStudio::Break(const EnvDTE::DebuggerPtr & debugger)
```

Возвращает результат g_comThread->CallInThread с аргументами &::Break, debugger. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–687

```
686 Возвращает g_comThread->CallInThread(&::Break, debugger)
```

<a id="sym-994506"></a>

## visualStudio::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 18 · prototype

```
void visualStudio::Startup(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994484)

<a id="sym-994507"></a>

## visualStudio::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 19 · prototype

```
void visualStudio::Shutdown(void)
```

[Разбор связанной реализации](symbols-0995.md#sym-994485)

<a id="sym-994508"></a>

## visualStudio::FindDebuggerAttachedToProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 23 · prototype

```
EnvDTE::DebuggerPtr visualStudio::FindDebuggerAttachedToProcess(Process::Id processId)
```

[Разбор связанной реализации](symbols-0995.md#sym-994487)

Комментарий исходника

```
Finds a Visual Studio debugger instance currently attached to the process with the given ID
```

<a id="sym-994509"></a>

## visualStudio::FindDebuggerForProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 26 · prototype

```
EnvDTE::DebuggerPtr visualStudio::FindDebuggerForProcess(Process::Id processId)
```

[Разбор связанной реализации](symbols-0995.md#sym-994489)

Комментарий исходника

```
Finds a Visual Studio debugger instance currently debugging the process with the given ID
```

<a id="sym-994510"></a>

## visualStudio::AttachToProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 29 · prototype

```
bool visualStudio::AttachToProcess(const EnvDTE::DebuggerPtr & debugger,Process::Id processId)
```

[Разбор связанной реализации](symbols-0995.md#sym-994491)

Комментарий исходника

```
Attaches a Visual Studio debugger instance to the process with the given ID
```

<a id="sym-994511"></a>

## visualStudio::EnumerateThreads

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 32 · prototype

```
types::vector<EnvDTE::ThreadPtr> visualStudio::EnumerateThreads(const EnvDTE::DebuggerPtr & debugger)
```

[Разбор связанной реализации](symbols-0995.md#sym-994493)

Комментарий исходника

```
Enumerates all threads of a debugger instance
```

<a id="sym-994512"></a>

## visualStudio::FreezeThreads

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 35 · prototype

```
bool visualStudio::FreezeThreads(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads)
```

[Разбор связанной реализации](symbols-0995.md#sym-994495)

Комментарий исходника

```
Freezes all given threads
```

<a id="sym-994513"></a>

## visualStudio::FreezeThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 38 · prototype

```
bool visualStudio::FreezeThread(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads,Thread::Id threadId)
```

[Разбор связанной реализации](symbols-0995.md#sym-994497)

Комментарий исходника

```
Freezes a single thread with the given thread ID
```

<a id="sym-994514"></a>

## visualStudio::ThawThreads

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 41 · prototype

```
bool visualStudio::ThawThreads(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads)
```

[Разбор связанной реализации](symbols-0995.md#sym-994499)

Комментарий исходника

```
Thaws all given threads
```

<a id="sym-994515"></a>

## visualStudio::ThawThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 44 · prototype

```
bool visualStudio::ThawThread(const EnvDTE::DebuggerPtr & debugger,const types::vector<EnvDTE::ThreadPtr> & threads,Thread::Id threadId)
```

[Разбор связанной реализации](symbols-0995.md#sym-994501)

Комментарий исходника

```
Thaws a single thread with the given thread ID
```

<a id="sym-994516"></a>

## visualStudio::Resume

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 47 · prototype

```
bool visualStudio::Resume(const EnvDTE::DebuggerPtr & debugger)
```

[Разбор связанной реализации](symbols-0995.md#sym-994503)

Комментарий исходника

```
Resumes the process in the debugger
```

<a id="sym-994517"></a>

## visualStudio::Break

Source/Developer/Windows/LiveCodingServer/Private/External/LC_VisualStudioAutomation.h, строка 50 · prototype

```
bool visualStudio::Break(const EnvDTE::DebuggerPtr & debugger)
```

[Разбор связанной реализации](symbols-0995.md#sym-994505)

Комментарий исходника

```
Breaks the process in the debugger
```

<a id="sym-994518"></a>

## FLiveCodingServer::FLiveCodingServer

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 17 · function

```
FLiveCodingServer::FLiveCodingServer()
```

Выполняет присваивание CommandThread из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в CommandThread значение nullptr
```

<a id="sym-994519"></a>

## FLiveCodingServer::~FLiveCodingServer

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 22 · function

```
FLiveCodingServer::~FLiveCodingServer()
```

Передаёт управление check с аргументами CommandThread == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает check(CommandThread == nullptr)
```

<a id="sym-994520"></a>

## FLiveCodingServer::Start

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 27 · function

```
void FLiveCodingServer::Start(const wchar_t * InProcessGroupName)
```

AST · строки 27–38

```
29 Записывает в ProcessGroupName значение InProcessGroupName
31 Вызывает scheduler::Startup()
32 Вызывает Filesystem::Startup()
33 Вызывает uniqueId::Startup()
34 Вызывает appSettings::Startup(ProcessGroupName.c_str())
36 Вызывает check(CommandThread == nullptr)
37 Записывает в CommandThread значение new ServerCommandThread(nullptr, ProcessGroupName.c_str(), RunMode::EXTERNAL_BUILD_SYSTEM)
```

<a id="sym-994521"></a>

## FLiveCodingServer::Stop

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 40 · function

```
void FLiveCodingServer::Stop()
```

AST · строки 40–51

```
42 Операция — delete CommandThread
43 Записывает в CommandThread значение nullptr
45 Вызывает appSettings::Shutdown()
46 Вызывает uniqueId::Shutdown()
47 Вызывает Filesystem::Shutdown()
48 Вызывает scheduler::Shutdown()
50 Вызывает ProcessGroupName.clear()
```

<a id="sym-994522"></a>

## FLiveCodingServer::RestartTargets

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 53 · function

```
void FLiveCodingServer::RestartTargets()
```

AST · строки 53–59

```
55 Если (CommandThread != nullptr)
57   Вызывает CommandThread->RestartTargets()
```

<a id="sym-994523"></a>

## FLiveCodingServer::SetLinkerPath

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 61 · function

```
void FLiveCodingServer::SetLinkerPath(const wchar_t * LinkerPath,const TMap<FString,FString> & LinkerEnvironment)
```

AST · строки 61–71

```
63 Вызывает appSettings::g_linkerPath->SetValueWithoutSaving(LinkerPath)
64 Вызывает appSettings::UpdateLinkerPathCache()
66 Если (LinkerEnvironment.Num() > 0)
68   Объявляет — Process::Environment* environment = Process::CreateEnvironmentFromMap(LinkerEnvironment);
69   Вызывает compiler::AddEnvironmentToCache(LinkerPath, environment)
```

<a id="sym-994524"></a>

## FLiveCodingServer::GetBringToFrontDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 73 · function

```
ILiveCodingServer::FBringToFrontDelegate & FLiveCodingServer::GetBringToFrontDelegate()
```

Границы Ctags · строки 73–76

```
75 Возвращает BringToFrontDelegate
```

<a id="sym-994525"></a>

## FLiveCodingServer::GetClearOutputDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 78 · function

```
ILiveCodingServer::FClearOutputDelegate & FLiveCodingServer::GetClearOutputDelegate()
```

Границы Ctags · строки 78–81

```
80 Возвращает ClearOutputDelegate
```

<a id="sym-994526"></a>

## FLiveCodingServer::GetStatusChangeDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 83 · function

```
ILiveCodingServer::FStatusChangeDelegate & FLiveCodingServer::GetStatusChangeDelegate()
```

Границы Ctags · строки 83–86

```
85 Возвращает StatusChangeDelegate
```

<a id="sym-994527"></a>

## FLiveCodingServer::GetLogOutputDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 88 · function

```
ILiveCodingServer::FLogOutputDelegate & FLiveCodingServer::GetLogOutputDelegate()
```

Границы Ctags · строки 88–91

```
90 Возвращает LogOutputDelegate
```

<a id="sym-994528"></a>

## FLiveCodingServer::GetCompileDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 93 · function

```
ILiveCodingServer::FCompileDelegate & FLiveCodingServer::GetCompileDelegate()
```

Границы Ctags · строки 93–96

```
95 Возвращает CompileDelegate
```

<a id="sym-994529"></a>

## FLiveCodingServer::GetCompileStartedDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 98 · function

```
ILiveCodingServer::FCompileStartedDelegate & FLiveCodingServer::GetCompileStartedDelegate()
```

Границы Ctags · строки 98–101

```
100 Возвращает CompileStartedDelegate
```

<a id="sym-994530"></a>

## FLiveCodingServer::GetCompileFinishedDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 103 · function

```
ILiveCodingServer::FCompileFinishedDelegate & FLiveCodingServer::GetCompileFinishedDelegate()
```

Границы Ctags · строки 103–106

```
105 Возвращает CompileFinishedDelegate
```

<a id="sym-994531"></a>

## FLiveCodingServer::GetShowConsoleDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 108 · function

```
ILiveCodingServer::FShowConsoleDelegate & FLiveCodingServer::GetShowConsoleDelegate()
```

Границы Ctags · строки 108–111

```
110 Возвращает ShowConsoleDelegate
```

<a id="sym-994532"></a>

## FLiveCodingServer::GetSetVisibleDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 113 · function

```
ILiveCodingServer::FSetVisibleDelegate & FLiveCodingServer::GetSetVisibleDelegate()
```

Границы Ctags · строки 113–116

```
115 Возвращает SetVisibleDelegate
```

<a id="sym-994533"></a>

## FLiveCodingServer::HasReinstancingProcess

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 118 · function

```
bool FLiveCodingServer::HasReinstancingProcess()
```

AST · строки 118–121

```
120 Возвращает CommandThread != nullptr ? CommandThread->HasReinstancingProcess() : false
```

<a id="sym-994534"></a>

## FLiveCodingServer::ShowCompileFinishNotification

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.cpp, строка 123 · function

```
bool FLiveCodingServer::ShowCompileFinishNotification()
```

AST · строки 123–126

```
125 Возвращает CommandThread != nullptr ? CommandThread->ShowCompileFinishNotification() : false
```

<a id="sym-994535"></a>

## FLiveCodingServer::FLiveCodingServer

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 15 · prototype

```
FLiveCodingServer::FLiveCodingServer()
```

[Разбор связанной реализации](symbols-0995.md#sym-994518)

<a id="sym-994536"></a>

## FLiveCodingServer::~FLiveCodingServer

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 16 · prototype

```
FLiveCodingServer::~FLiveCodingServer()
```

[Разбор связанной реализации](symbols-0995.md#sym-994519)

<a id="sym-994537"></a>

## FLiveCodingServer::Start

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 18 · prototype

```
void FLiveCodingServer::Start(const wchar_t * ProcessGroupName)
```

[Разбор связанной реализации](symbols-0995.md#sym-994520)

<a id="sym-994538"></a>

## FLiveCodingServer::Stop

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 19 · prototype

```
void FLiveCodingServer::Stop()
```

[Разбор связанной реализации](symbols-0995.md#sym-994521)

<a id="sym-994539"></a>

## FLiveCodingServer::RestartTargets

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 21 · prototype

```
void FLiveCodingServer::RestartTargets()
```

[Разбор связанной реализации](symbols-0995.md#sym-994522)

<a id="sym-994540"></a>

## FLiveCodingServer::SetLinkerPath

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 23 · prototype

```
void FLiveCodingServer::SetLinkerPath(const wchar_t * LinkerPath,const TMap<FString,FString> & LinkerEnvironment)
```

[Разбор связанной реализации](symbols-0995.md#sym-994523)

<a id="sym-994541"></a>

## FLiveCodingServer::GetBringToFrontDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 26 · prototype

```
FBringToFrontDelegate & FLiveCodingServer::GetBringToFrontDelegate()
```

[Разбор связанной реализации](symbols-0995.md#sym-994524)

Комментарий исходника

```
ILiveCodingServer implementation
```

<a id="sym-994542"></a>

## FLiveCodingServer::GetClearOutputDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 27 · prototype

```
FClearOutputDelegate & FLiveCodingServer::GetClearOutputDelegate()
```

[Разбор связанной реализации](symbols-0995.md#sym-994525)

<a id="sym-994543"></a>

## FLiveCodingServer::GetStatusChangeDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 28 · prototype

```
FStatusChangeDelegate & FLiveCodingServer::GetStatusChangeDelegate()
```

[Разбор связанной реализации](symbols-0995.md#sym-994526)

<a id="sym-994544"></a>

## FLiveCodingServer::GetLogOutputDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 29 · prototype

```
FLogOutputDelegate & FLiveCodingServer::GetLogOutputDelegate()
```

[Разбор связанной реализации](symbols-0995.md#sym-994527)

<a id="sym-994545"></a>

## FLiveCodingServer::GetCompileDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 30 · prototype

```
FCompileDelegate & FLiveCodingServer::GetCompileDelegate()
```

[Разбор связанной реализации](symbols-0995.md#sym-994528)

<a id="sym-994546"></a>

## FLiveCodingServer::GetCompileStartedDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 31 · prototype

```
FCompileStartedDelegate & FLiveCodingServer::GetCompileStartedDelegate()
```

[Разбор связанной реализации](symbols-0995.md#sym-994529)

<a id="sym-994547"></a>

## FLiveCodingServer::GetCompileFinishedDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 32 · prototype

```
FCompileFinishedDelegate & FLiveCodingServer::GetCompileFinishedDelegate()
```

[Разбор связанной реализации](symbols-0995.md#sym-994530)

<a id="sym-994548"></a>

## FLiveCodingServer::GetShowConsoleDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 33 · prototype

```
FShowConsoleDelegate & FLiveCodingServer::GetShowConsoleDelegate()
```

[Разбор связанной реализации](symbols-0995.md#sym-994531)

<a id="sym-994549"></a>

## FLiveCodingServer::GetSetVisibleDelegate

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 34 · prototype

```
FSetVisibleDelegate & FLiveCodingServer::GetSetVisibleDelegate()
```

[Разбор связанной реализации](symbols-0995.md#sym-994532)

<a id="sym-994550"></a>

## FLiveCodingServer::HasReinstancingProcess

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 35 · prototype

```
bool FLiveCodingServer::HasReinstancingProcess()
```

[Разбор связанной реализации](symbols-0995.md#sym-994533)

<a id="sym-994551"></a>

## FLiveCodingServer::ShowCompileFinishNotification

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServer.h, строка 36 · prototype

```
bool FLiveCodingServer::ShowCompileFinishNotification()
```

[Разбор связанной реализации](symbols-0995.md#sym-994534)

<a id="sym-994552"></a>

## IMPLEMENT_MODULE

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServerModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FLiveCodingServerModule,LiveCodingServer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-994553"></a>

## ServerLogOutput

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServerModule.cpp, строка 14 · function

```
void ServerLogOutput(Logging::Channel::Enum Channel,Logging::Type::Enum Type,const wchar_t * const Text,int Count)
```

AST · строки 14–49

```
16 Ветка препроцессора — #if !NO_LOGGING
17   Объявляет — ELogVerbosity::Type Verbosity = ELogVerbosity::Error;
19   Выбор ветви — switch (Type)
21     Ветка Logging::Type::LOG_ERROR
22       Записывает в Verbosity значение ELogVerbosity::Error
23       Выходит из ближайшего цикла или switch — break;
24     Ветка Logging::Type::LOG_WARNING
28       Записывает в Verbosity значение Channel == Logging::Channel::DEV ? ELogVerbosity::Verbose : ELogVerbosity::Warning
29       Выходит из ближайшего цикла или switch — break;
30     Ветка default
31       Записывает в Verbosity значение ELogVerbosity::Display
32       Выходит из ближайшего цикла или switch — break;
35   Если (LogLiveCodingServer.GetVerbosity() < Verbosity)
37     Завершает вызов без значения
40   Если (Count == 1)
42     Вызывает FMsg::Logf(__FILE__, __LINE__, LogLiveCodingServer.GetCategoryName(), Verbosity, TEXT("%s"), Text)
44   Иначе
46     Вызывает FMsg::Logf(__FILE__, __LINE__, LogLiveCodingServer.GetCategoryName(), Verbosity, TEXT("%s (repeated %d more times)"), Text, Count)
```

<a id="sym-994554"></a>

## ServerOutputHandler

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServerModule.cpp, строка 51 · function

```
void ServerOutputHandler(Logging::Channel::Enum Channel,Logging::Type::Enum Type,const wchar_t * const Text)
```

AST · строки 51–100

```
53 Объявляет — static FCriticalSection CriticalSection;
54 Объявляет — static Logging::Channel::Enum LastChannel = Logging::Channel::DEV;
55 Объявляет — static Logging::Type::Enum LastType = Logging::Type::LOG_ERROR;
56 Объявляет — static int LastCount = 0;
57 Объявляет — static FString LastText;
59 Объявляет — FString TrimText = FString(Text).TrimEnd();
61 Объявляет — FScopeLock Lock(&CriticalSection);
62 Если (LastCount != 0 && LastType == Type && LastText.Equals(TrimText, ESearchCase::CaseSensitive))
64   Операция — ++LastCount
66 Иначе
68   Если (LastCount > 1)
70     Вызывает ServerLogOutput(LastChannel, LastType, *LastText, LastCount)
72   Записывает в LastCount значение 1
73   Записывает в LastChannel значение Channel
74   Записывает в LastType значение Type
75   Записывает в LastText значение TrimText
76   Вызывает ServerLogOutput(LastChannel, LastType, *LastText, LastCount)
80 Если (Channel == Logging::Channel::USER)
82   Объявляет — ELiveCodingLogVerbosity Verbosity;
83   Выбор ветви — switch (Type)
85     Ветка Logging::Type::LOG_SUCCESS
86       Записывает в Verbosity значение ELiveCodingLogVerbosity::Success
87       Выходит из ближайшего цикла или switch — break;
88     Ветка Logging::Type::LOG_ERROR
89       Записывает в Verbosity значение ELiveCodingLogVerbosity::Failure
90       Выходит из ближайшего цикла или switch — break;
91     Ветка Logging::Type::LOG_WARNING
92       Записывает в Verbosity значение ELiveCodingLogVerbosity::Warning
93       Выходит из ближайшего цикла или switch — break;
94     Ветка default
95       Записывает в Verbosity значение ELiveCodingLogVerbosity::Info
96       Выходит из ближайшего цикла или switch — break;
98   Вызывает GLiveCodingServer->GetLogOutputDelegate().ExecuteIfBound(Verbosity, Text)
```

<a id="sym-994555"></a>

## FLiveCodingServerModule::StartupModule

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServerModule.cpp, строка 102 · function

```
void FLiveCodingServerModule::StartupModule()
```

AST · строки 102–109

```
104 Вызывает Logging::SetOutputHandler(&ServerOutputHandler)
106 Записывает в GLiveCodingServer значение new FLiveCodingServer()
108 Вызывает IModularFeatures::Get().RegisterModularFeature(LIVE_CODING_SERVER_FEATURE_NAME, GLiveCodingServer)
```

<a id="sym-994556"></a>

## FLiveCodingServerModule::ShutdownModule

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServerModule.cpp, строка 111 · function

```
void FLiveCodingServerModule::ShutdownModule()
```

AST · строки 111–122

```
113 Вызывает IModularFeatures::Get().UnregisterModularFeature(LIVE_CODING_SERVER_FEATURE_NAME, GLiveCodingServer)
115 Если (GLiveCodingServer != nullptr)
117   Операция — delete GLiveCodingServer
118   Записывает в GLiveCodingServer значение nullptr
121 Вызывает Logging::SetOutputHandler(nullptr)
```

<a id="sym-994557"></a>

## FLiveCodingServerModule::StartupModule

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServerModule.h, строка 12 · prototype

```
void FLiveCodingServerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0995.md#sym-994555)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-994558"></a>

## FLiveCodingServerModule::ShutdownModule

Source/Developer/Windows/LiveCodingServer/Private/LiveCodingServerModule.h, строка 13 · prototype

```
void FLiveCodingServerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0995.md#sym-994556)

<a id="sym-994559"></a>

## ILiveCodingServerModule::StartupModule

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 45 · prototype

```
void ILiveCodingServerModule::StartupModule()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994560"></a>

## ILiveCodingServerModule::ShutdownModule

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 46 · prototype

```
void ILiveCodingServerModule::ShutdownModule()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994561"></a>

## ILiveCodingServer::Start

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 59 · prototype

```
void ILiveCodingServer::Start(const wchar_t * ProcessGroupName)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994562"></a>

## ILiveCodingServer::Stop

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 60 · prototype

```
void ILiveCodingServer::Stop()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994563"></a>

## ILiveCodingServer::RestartTargets

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 62 · prototype

```
void ILiveCodingServer::RestartTargets()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994564"></a>

## ILiveCodingServer::SetLinkerPath

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 64 · prototype

```
void ILiveCodingServer::SetLinkerPath(const wchar_t * LinkerPath,const TMap<FString,FString> & LinkerEnvironment)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994565"></a>

## ILiveCodingServer::DECLARE_DELEGATE

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 66 · prototype

```
ILiveCodingServer::DECLARE_DELEGATE(FBringToFrontDelegate)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FBringToFrontDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-994566"></a>

## ILiveCodingServer::GetBringToFrontDelegate

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 67 · prototype

```
FBringToFrontDelegate & ILiveCodingServer::GetBringToFrontDelegate()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994567"></a>

## ILiveCodingServer::DECLARE_DELEGATE

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 69 · prototype

```
ILiveCodingServer::DECLARE_DELEGATE(FClearOutputDelegate)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FClearOutputDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-994568"></a>

## ILiveCodingServer::GetClearOutputDelegate

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 70 · prototype

```
FClearOutputDelegate & ILiveCodingServer::GetClearOutputDelegate()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994569"></a>

## ILiveCodingServer::DECLARE_DELEGATE_OneParam

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 72 · prototype

```
ILiveCodingServer::DECLARE_DELEGATE_OneParam(FStatusChangeDelegate,const wchar_t *)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (FStatusChangeDelegate,const wchar_t *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-994570"></a>

## ILiveCodingServer::GetStatusChangeDelegate

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 73 · prototype

```
FStatusChangeDelegate & ILiveCodingServer::GetStatusChangeDelegate()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994571"></a>

## ILiveCodingServer::DECLARE_DELEGATE_TwoParams

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 75 · prototype

```
ILiveCodingServer::DECLARE_DELEGATE_TwoParams(FLogOutputDelegate,ELiveCodingLogVerbosity,const wchar_t *)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (FLogOutputDelegate,ELiveCodingLogVerbosity,const wchar_t *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-994572"></a>

## ILiveCodingServer::GetLogOutputDelegate

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 76 · prototype

```
FLogOutputDelegate & ILiveCodingServer::GetLogOutputDelegate()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994573"></a>

## ILiveCodingServer::DECLARE_DELEGATE_RetVal_SixParams

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 78 · prototype

```
ILiveCodingServer::DECLARE_DELEGATE_RetVal_SixParams(ELiveCodingCompileResult,FCompileDelegate,const TArray<FString> &,const TArray<FString> &,const TSet<FString> &,TArray<FString> &,FModuleToModuleFiles &,ELiveCodingCompileReason)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (ELiveCodingCompileResult,FCompileDelegate,const TArray<FString> &,const TArray<FString> &,const TSet<FString> &,TArray<FString> &,FModuleToModuleFiles &,ELiveCodingCompileReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:99  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-994574"></a>

## ILiveCodingServer::GetCompileDelegate

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 79 · prototype

```
FCompileDelegate & ILiveCodingServer::GetCompileDelegate()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994575"></a>

## ILiveCodingServer::DECLARE_DELEGATE

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 81 · prototype

```
ILiveCodingServer::DECLARE_DELEGATE(FCompileStartedDelegate)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (FCompileStartedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-994576"></a>

## ILiveCodingServer::GetCompileStartedDelegate

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 82 · prototype

```
FCompileStartedDelegate & ILiveCodingServer::GetCompileStartedDelegate()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994577"></a>

## ILiveCodingServer::DECLARE_DELEGATE_TwoParams

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 84 · prototype

```
ILiveCodingServer::DECLARE_DELEGATE_TwoParams(FCompileFinishedDelegate,ELiveCodingResult,const wchar_t *)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FCompileFinishedDelegate,ELiveCodingResult,const wchar_t *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-994578"></a>

## ILiveCodingServer::GetCompileFinishedDelegate

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 85 · prototype

```
FCompileFinishedDelegate & ILiveCodingServer::GetCompileFinishedDelegate()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994579"></a>

## ILiveCodingServer::DECLARE_DELEGATE

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 87 · prototype

```
ILiveCodingServer::DECLARE_DELEGATE(FShowConsoleDelegate)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FShowConsoleDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-994580"></a>

## ILiveCodingServer::GetShowConsoleDelegate

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 88 · prototype

```
FShowConsoleDelegate & ILiveCodingServer::GetShowConsoleDelegate()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994581"></a>

## ILiveCodingServer::DECLARE_DELEGATE_OneParam

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 90 · prototype

```
ILiveCodingServer::DECLARE_DELEGATE_OneParam(FSetVisibleDelegate,bool)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetVisibleDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-994582"></a>

## ILiveCodingServer::GetSetVisibleDelegate

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 91 · prototype

```
FSetVisibleDelegate & ILiveCodingServer::GetSetVisibleDelegate()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994583"></a>

## ILiveCodingServer::HasReinstancingProcess

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 93 · prototype

```
bool ILiveCodingServer::HasReinstancingProcess()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994584"></a>

## ILiveCodingServer::ShowCompileFinishNotification

Source/Developer/Windows/LiveCodingServer/Public/ILiveCodingServer.h, строка 95 · prototype

```
bool ILiveCodingServer::ShowCompileFinishNotification()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994585"></a>

## TranslateCompilerFlagD3D11

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 52 · function

```
uint32 TranslateCompilerFlagD3D11(ECompilerFlags CompilerFlag)
```

AST · строки 52–61

```
54 Выбор ветви — switch(CompilerFlag)
56   Ветка CFLAG_PreferFlowControl
56     Возвращает D3DCOMPILE_PREFER_FLOW_CONTROL
57   Ветка CFLAG_AvoidFlowControl
57     Возвращает D3DCOMPILE_AVOID_FLOW_CONTROL
58   Ветка CFLAG_WarningsAsErrors
58     Возвращает D3DCOMPILE_WARNINGS_ARE_ERRORS
59   Ветка default
59     Возвращает 0
60 Операция — ;
```

<a id="sym-994586"></a>

## D3D11SanitizeErrorVirtualFilePath

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 67 · function

```
void D3D11SanitizeErrorVirtualFilePath(FString & ErrorLine)
```

AST · строки 67–84

```
69 Если (ErrorLine.Len() > 3 && ErrorLine[1] == TEXT(':') && ErrorLine[2] == TEXT('\\'))
71   Объявляет — const int32 EndOfFilePath = ErrorLine.Find(TEXT(":"), ESearchCase::CaseSensitive, ESearchDir::FromStart, 3);
72   Если (EndOfFilePath != INDEX_NONE)
74     Цикл — for (int32 ErrorLineStringPosition = 2; ErrorLineStringPosition < EndOfFilePath; ++ErrorLineStringPosition)
76       Если (ErrorLine[ErrorLineStringPosition] == TEXT('\\'))
78         Записывает в ErrorLine[ErrorLineStringPosition] значение TEXT('/')
81     Вызывает ErrorLine.RightChopInline(2)
```

<a id="sym-994587"></a>

## D3D11FilterShaderCompileWarnings

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 89 · function

```
void D3D11FilterShaderCompileWarnings(const FString & CompileWarnings,TArray<FString> & FilteredWarnings)
```

AST · строки 89–108

```
91 Объявляет — TArray<FString> WarningArray;
92 Объявляет — FString OutWarningString = TEXT("");
93 Вызывает CompileWarnings.ParseIntoArray(WarningArray, TEXT("\n"), true)
96 Цикл — for (int32 WarningIndex = 0; WarningIndex < WarningArray.Num(); WarningIndex++)
99   Если (!WarningArray[WarningIndex].Contains(TEXT("X3557")) // "warning X3205: conversion from larger type to smaller, possible loss of data" // Gets spammed when converting from float to half && !WarningArray[WarningIndex].Contains(TEXT("X3205")))
104     Вызывает D3D11SanitizeErrorVirtualFilePath(WarningArray[WarningIndex])
105     Вызывает FilteredWarnings.AddUnique(WarningArray[WarningIndex])
```

<a id="sym-994588"></a>

## GetShaderProfileName

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 111 · function

```
const TCHAR * GetShaderProfileName(const FShaderCompilerInput & Input,ED3DShaderModel ShaderModel)
```

AST · строки 111–172

```
113 Если (ShaderModel == ED3DShaderModel::SM6_8)
115   Выбор ветви — switch (Input.Target.GetFrequency())
117     Ветка SF_Pixel
117       Возвращает TEXT("ps_6_8")
118     Ветка SF_Vertex
118       Возвращает TEXT("vs_6_8")
119     Ветка SF_Mesh
119       Возвращает TEXT("ms_6_8")
120     Ветка SF_Amplification
120       Возвращает TEXT("as_6_8")
121     Ветка SF_Geometry
121       Возвращает TEXT("gs_6_8")
122     Ветка SF_Compute
122       Возвращает TEXT("cs_6_8")
123     Ветка SF_RayGen
124     Ветка SF_RayMiss
125     Ветка SF_RayHitGroup
126     Ветка SF_RayCallable
127     Ветка SF_WorkGraphRoot
128     Ветка SF_WorkGraphComputeNode
128       Возвращает TEXT("lib_6_8")
131 Иначе
131   Если (ShaderModel == ED3DShaderModel::SM6_6)
133     Выбор ветви — switch (Input.Target.GetFrequency())
135       Ветка SF_Pixel
135         Возвращает TEXT("ps_6_6")
136       Ветка SF_Vertex
136         Возвращает TEXT("vs_6_6")
137       Ветка SF_Mesh
137         Возвращает TEXT("ms_6_6")
138       Ветка SF_Amplification
138         Возвращает TEXT("as_6_6")
139       Ветка SF_Geometry
139         Возвращает TEXT("gs_6_6")
140       Ветка SF_Compute
140         Возвращает TEXT("cs_6_6")
141       Ветка SF_RayGen
142       Ветка SF_RayMiss
143       Ветка SF_RayHitGroup
144       Ветка SF_RayCallable
144         Возвращает TEXT("lib_6_6")
147   Иначе
147     Если (ShaderModel == ED3DShaderModel::SM6_0)
150       Выбор ветви — switch (Input.Target.GetFrequency())
152         Ветка SF_Pixel
152           Возвращает TEXT("ps_6_0")
153         Ветка SF_Vertex
153           Возвращает TEXT("vs_6_0")
154         Ветка SF_Geometry
154           Возвращает TEXT("gs_6_0")
155         Ветка SF_Compute
155           Возвращает TEXT("cs_6_0")
158     Иначе
161       Выбор ветви — switch (Input.Target.GetFrequency())
163         Ветка SF_Pixel
163           Возвращает TEXT("ps_5_0")
164         Ветка SF_Vertex
164           Возвращает TEXT("vs_5_0")
165         Ветка SF_Geometry
165           Возвращает TEXT("gs_5_0")
166         Ветка SF_Compute
166           Возвращает TEXT("cs_5_0")
170 Вызывает checkfSlow(false, TEXT("Unexpected shader frequency"))
171 Возвращает nullptr
```

<a id="sym-994589"></a>

## D3D11CreateShaderCompileCommandLine

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 178 · function

```
FString D3D11CreateShaderCompileCommandLine(const FString & ShaderPath,const TCHAR * EntryFunction,const TCHAR * ShaderProfile,uint32 CompileFlags,FShaderCompilerOutput & Output)
```

AST · строки 178–325

```
187 Объявляет — FString FXCCommandline = FString(TEXT("\"%FXC%\" ")) + ShaderPath;
190 Обновляет FXCCommandline операцией += с FString(TEXT(" /E ")) + EntryFunction
193 Если (CompileFlags & D3DCOMPILE_PREFER_FLOW_CONTROL)
195   Обновляет CompileFlags операцией &= с ~D3DCOMPILE_PREFER_FLOW_CONTROL
196   Обновляет FXCCommandline операцией += с FString(TEXT(" /Gfp"))
199 Если (CompileFlags & D3DCOMPILE_DEBUG)
201   Обновляет CompileFlags операцией &= с ~D3DCOMPILE_DEBUG
202   Обновляет FXCCommandline операцией += с FString(TEXT(" /Zi"))
205 Если (CompileFlags & D3DCOMPILE_SKIP_OPTIMIZATION)
207   Обновляет CompileFlags операцией &= с ~D3DCOMPILE_SKIP_OPTIMIZATION
208   Обновляет FXCCommandline операцией += с FString(TEXT(" /Od"))
211 Если (CompileFlags & D3DCOMPILE_SKIP_VALIDATION)
213   Обновляет CompileFlags операцией &= с ~D3DCOMPILE_SKIP_VALIDATION
214   Обновляет FXCCommandline операцией += с FString(TEXT(" /Vd"))
217 Если (CompileFlags & D3DCOMPILE_AVOID_FLOW_CONTROL)
219   Обновляет CompileFlags операцией &= с ~D3DCOMPILE_AVOID_FLOW_CONTROL
220   Обновляет FXCCommandline операцией += с FString(TEXT(" /Gfa"))
223 Если (CompileFlags & D3DCOMPILE_PACK_MATRIX_ROW_MAJOR)
225   Обновляет CompileFlags операцией &= с ~D3DCOMPILE_PACK_MATRIX_ROW_MAJOR
226   Обновляет FXCCommandline операцией += с FString(TEXT(" /Zpr"))
229 Если (CompileFlags & D3DCOMPILE_ENABLE_BACKWARDS_COMPATIBILITY)
231   Обновляет CompileFlags операцией &= с ~D3DCOMPILE_ENABLE_BACKWARDS_COMPATIBILITY
232   Обновляет FXCCommandline операцией += с FString(TEXT(" /Gec"))
235 Если (CompileFlags & D3DCOMPILE_WARNINGS_ARE_ERRORS)
237   Обновляет CompileFlags операцией &= с ~D3DCOMPILE_WARNINGS_ARE_ERRORS
238   Обновляет FXCCommandline операцией += с FString(TEXT(" /WX"))
241 Если (CompileFlags & D3DCOMPILE_DEBUG_NAME_FOR_BINARY)
243   Обновляет CompileFlags операцией &= с ~D3DCOMPILE_DEBUG_NAME_FOR_BINARY
244   Обновляет FXCCommandline операцией += с FString(TEXT(" /Zsb"))
246 Иначе
246   Если (CompileFlags & D3DCOMPILE_DEBUG_NAME_FOR_SOURCE)
248     Обновляет CompileFlags операцией &= с ~D3DCOMPILE_DEBUG_NAME_FOR_SOURCE
249     Обновляет FXCCommandline операцией += с FString(TEXT(" /Zss"))
252 Выбор ветви — switch (CompileFlags & SHADER_OPTIMIZATION_LEVEL_MASK)
254   Ветка D3DCOMPILE_OPTIMIZATION_LEVEL2
255     Обновляет CompileFlags операцией &= с ~D3DCOMPILE_OPTIMIZATION_LEVEL2
256     Обновляет FXCCommandline операцией += с FString(TEXT(" /O2"))
257     Выходит из ближайшего цикла или switch — break;
259   Ветка D3DCOMPILE_OPTIMIZATION_LEVEL3
260     Обновляет CompileFlags операцией &= с ~D3DCOMPILE_OPTIMIZATION_LEVEL3
261     Обновляет FXCCommandline операцией += с FString(TEXT(" /O3"))
262     Выходит из ближайшего цикла или switch — break;
264   Ветка D3DCOMPILE_OPTIMIZATION_LEVEL1
265     Обновляет CompileFlags операцией &= с ~D3DCOMPILE_OPTIMIZATION_LEVEL1
266     Обновляет FXCCommandline операцией += с FString(TEXT(" /O1"))
267     Выходит из ближайшего цикла или switch — break;
269   Ветка D3DCOMPILE_OPTIMIZATION_LEVEL0
270     Обновляет CompileFlags операцией &= с ~D3DCOMPILE_OPTIMIZATION_LEVEL0
271     Выходит из ближайшего цикла или switch — break;
273   Ветка default
274     Вызывает Output.AddErrorf(TEXT("Unknown D3DCOMPILE optimization level"))
275     Выходит из ближайшего цикла или switch — break;
278 Вызывает checkf(CompileFlags == 0, TEXT("Unhandled d3d11 shader compiler flag!"))
281 Обновляет FXCCommandline операцией += с FString(TEXT(" /T ")) + ShaderProfile
284 Обновляет FXCCommandline операцией += с TEXT(" /Ni")
287 Если (FPaths::GetExtension(ShaderPath) == TEXT("usf"))
289   Обновляет FXCCommandline операцией += с FString::Printf(TEXT(" /Fc%sd3dasm"), *ShaderPath.LeftChop(3))
293 Обновляет FXCCommandline операцией += с FString(TEXT(" \r\n pause"))
312 Объявляет — const FString BatchFileHeader = TEXT( "@ECHO OFF\n"\ "IF \"%FXC%\" == \"\" SET \"FXC=C:\\Program Files (x86)\\Windows Kits\\10\\bin\\x64\\fxc.exe\"\n"\ "IF NOT EXIST \"%FXC%\" (\n"\ "\t" "ECHO Couldn't find Windows 10 SDK, falling back to DXSDK...\n"\ "\t" "SET \"FXC=%DXSDK_DIR%\\Utilities\\bin\\x86\\fxc.exe\"\n"\ "\t" "IF NOT EXIST \"%FXC%\" (\n"\ "\t" "\t" "ECHO Couldn't find DXSDK! Exiting...\n"\ "\t" "\t" "GOTO END\n"\ "\t)\n"\ ")\n" );
324 Возвращает BatchFileHeader + FXCCommandline + TEXT("\n:END\nREM\n")
```

<a id="sym-994590"></a>

## CreateAMDCodeXLCommandLine

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 329 · function

```
FString CreateAMDCodeXLCommandLine(const FString & ShaderPath,const TCHAR * EntryFunction,const TCHAR * ShaderProfile,uint32 DXFlags)
```

AST · строки 329–349

```
337 Объявляет — FString Commandline = FString(TEXT("\"C:\\Program Files (x86)\\AMD\\CodeXL\\CodeXLAnalyzer.exe\" -c Pitcairn")) + TEXT(" -f ") + EntryFunction + TEXT(" -s HLSL") + TEXT(" -p ") + ShaderProfile + TEXT(" -a AnalyzerStats.csv") + TEXT(" --isa ISA.txt") + *FString::Printf(TEXT(" --DXFlags %u "), DXFlags) + ShaderPath;
347 Обновляет Commandline операцией += с FString(TEXT(" \r\n pause"))
348 Возвращает Commandline
```

<a id="sym-994591"></a>

## FxcCompilerFunctions::GetCompile

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 389 · function

```
pD3DCompile FxcCompilerFunctions::GetCompile()
```

AST · строки 389–389

```
389 Возвращает Instance().Compile
```

<a id="sym-994592"></a>

## FxcCompilerFunctions::GetReflect

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 390 · function

```
pD3DReflect FxcCompilerFunctions::GetReflect()
```

AST · строки 390–390

```
390 Возвращает Instance().Reflect
```

<a id="sym-994593"></a>

## FxcCompilerFunctions::GetDisassemble

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 391 · function

```
pD3DDisassemble FxcCompilerFunctions::GetDisassemble()
```

AST · строки 391–391

```
391 Возвращает Instance().Disassemble
```

<a id="sym-994594"></a>

## FxcCompilerFunctions::GetStripShader

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 392 · function

```
pD3DStripShader FxcCompilerFunctions::GetStripShader()
```

AST · строки 392–392

```
392 Возвращает Instance().StripShader
```

<a id="sym-994595"></a>

## FxcCompilerFunctions::GetGetBlobPart

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 393 · function

```
pD3DGetBlobPart FxcCompilerFunctions::GetGetBlobPart()
```

AST · строки 393–393

```
393 Возвращает Instance().GetBlobPart
```

<a id="sym-994596"></a>

## FxcCompilerFunctions::GetGetDebugInfo

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 394 · function

```
pD3DGetDebugInfo FxcCompilerFunctions::GetGetDebugInfo()
```

AST · строки 394–394

```
394 Возвращает Instance().GetDebugInfo
```

<a id="sym-994597"></a>

## FxcCompilerFunctions::FxcCompilerFunctions

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 397 · function

```
FxcCompilerFunctions::FxcCompilerFunctions()
```

AST · строки 397–415

```
399 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
400   Объявляет — FString CompilerPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Windows/DirectX/arm64/d3dcompiler_47.dll");
401   Ветка препроцессора — #else
402     Объявляет — FString CompilerPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Windows/DirectX/x64/d3dcompiler_47.dll");
404 Записывает в CompilerDLL значение LoadLibrary(*CompilerPath)
405 Если (!CompilerDLL)
407   Вызывает UE_LOGF(LogD3DShaderCompiler, Fatal, "Cannot find the compiler DLL '%ls'", *CompilerPath)
409 Записывает в Compile значение (pD3DCompile)(void*)GetProcAddress(CompilerDLL, "D3DCompile")
410 Записывает в Reflect значение (pD3DReflect)(void*)GetProcAddress(CompilerDLL, "D3DReflect")
411 Записывает в Disassemble значение (pD3DDisassemble)(void*)GetProcAddress(CompilerDLL, "D3DDisassemble")
412 Записывает в StripShader значение (pD3DStripShader)(void*)GetProcAddress(CompilerDLL, "D3DStripShader")
413 Записывает в GetBlobPart значение (pD3DGetBlobPart)(void*)GetProcAddress(CompilerDLL, "D3DGetBlobPart")
414 Записывает в GetDebugInfo значение (pD3DGetDebugInfo)(void*)GetProcAddress(CompilerDLL, "D3DGetDebugInfo")
```

<a id="sym-994598"></a>

## FxcCompilerFunctions::Instance

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 417 · function

```
FxcCompilerFunctions & FxcCompilerFunctions::Instance()
```

Границы Ctags · строки 417–421

```
419 Объявляет — static FxcCompilerFunctions Instance;
420 Возвращает Instance
```

<a id="sym-994599"></a>

## D3DExceptionFilter

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 432 · function

```
int D3DExceptionFilter(bool bCatchException)
```

Выбирает возвращаемое выражение по условию bCatchException. При истинном условии вычисляется EXCEPTION_EXECUTE_HANDLER, при ложном — EXCEPTION_CONTINUE_SEARCH.

AST · строки 432–435

```
434 Возвращает bCatchException ? EXCEPTION_EXECUTE_HANDLER : EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-994600"></a>

## D3DCompileWrapper

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 437 · function

```
HRESULT D3DCompileWrapper(pD3DCompile D3DCompileFunc,LPCVOID pSrcData,SIZE_T SrcDataSize,LPCSTR pFileName,CONST D3D_SHADER_MACRO * pDefines,ID3DInclude * pInclude,LPCSTR pEntrypoint,LPCSTR pTarget,uint32 Flags1,uint32 Flags2,ID3DBlob ** ppCode,ID3DBlob ** ppErrorMsgs,bool bCatchException=false)
```

AST с фрагментами · строки 437–478

```
453 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
454   Фрагмент с неоднозначным синтаксисом — __try
457 Возвращает D3DCompileFunc( pSrcData, SrcDataSize, pFileName, pDefines, pInclude, pEntrypoint, pTarget, Flags1, Flags2, ppCode, ppErrorMsgs )
471 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
472   Вложенное определение — __except(D3DExceptionFilter(bCatchException))
```

<a id="sym-994601"></a>

## IsCompatibleBinding

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 480 · function

```
bool IsCompatibleBinding(const D3D11_SHADER_INPUT_BIND_DESC & BindDesc,uint32 BindingSpace)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 480–483

```
482 Возвращает true
```

<a id="sym-994602"></a>

## PatchSpirvForPrecompilation

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 485 · function

```
void PatchSpirvForPrecompilation(FSpirv & Spirv)
```

AST · строки 485–495

```
488 Перебор — for (FSpirvIterator SpirvInstruction : Spirv)
490   Если (SpirvInstruction.Opcode() == SpvOpLoopMerge && SpirvInstruction.Operand(3) == SpvLoopControlUnrollMask)
492     Записывает в (*SpirvInstruction)[3] значение SpvLoopControlMaskNone
```

<a id="sym-994603"></a>

## PatchHlslWithReorderedIOVariables

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 499 · function

```
bool PatchHlslWithReorderedIOVariables(FString & HlslSourceString,const FString & OriginalShaderSource,const FString & OriginalEntryPoint,UE::HlslParser::EShaderParameterStorageClass StageVariablesStorageClass,TArray<FShaderCompilerError> & OutErrors)
```

AST · строки 499–651

```
507 Объявляет — const FStringView StageVariableDeclarationName = (StageVariablesStorageClass == UE::HlslParser::EShaderParameterStorageClass::Input ? TEXTVIEW("SPIRV_Cross_Input") : TEXTVIEW("SPIRV_Cross_Output"));
508 Объявляет — const int32 StageVariableDeclarationBegin = HlslSourceString.Find(StageVariableDeclarationName, ESearchCase::CaseSensitive);
509 Если (StageVariableDeclarationBegin == INDEX_NONE)
511   Возвращает false
514 Объявляет — const int32 StageVariableDelcarationBlockBegin = HlslSourceString.Find(TEXT("{"), ESearchCase::CaseSensitive, ESearchDir::FromStart, StageVariableDeclarationBegin + StageVariableDeclarationName.Len());
515 Если (StageVariableDelcarationBlockBegin == INDEX_NONE)
517   Возвращает false
520 Объявляет — const int32 StageVariableDelcarationBlockEnd = HlslSourceString.Find(TEXT("}"), ESearchCase::CaseSensitive, ESearchDir::FromStart, StageVariableDelcarationBlockBegin + 1);
521 Если (StageVariableDelcarationBlockEnd == INDEX_NONE)
523   Возвращает false
527 Объявляет — TArray<FString> Variables, ParsingErrors;
528 Если (!UE::HlslParser::FindEntryPointParameters(OriginalShaderSource, OriginalEntryPoint, StageVariablesStorageClass, {}, Variables, ParsingErrors))
530   Перебор — for (FString& Error : ParsingErrors)
532     Вызывает OutErrors.Emplace(MoveTemp(Error))
534   Возвращает false
538 Объявляет — const FString StageVariableDeclSource = HlslSourceString.Mid(StageVariableDelcarationBlockBegin + 1, StageVariableDelcarationBlockEnd - (StageVariableDelcarationBlockBegin + 1));
540 Объявляет — TArray<FString> StageVariableDeclSourceLines;
541 Вызывает StageVariableDeclSource.ParseIntoArrayLines(StageVariableDeclSourceLines)
543 Если (Variables.Num() != StageVariableDeclSourceLines.Num())
546   Возвращает false
557 Объявляет — auto FindSemanticDeclarationInSourceLine = [](const FString& SourceLine, const FString& SemanticToSearch) -> bool { // Exit early if source line is not long enough for semantic if (SemanticToSearch.Len() > SourceLine.Len()) { return false; } // Scan souce line for semantic range starting with first ':' character int32 StartPosition = 0; if (!SourceLine.FindChar(TEXT(':'), StartPosition)) { return false; } // Progress until we have no more whitespaces, then we found the final start position of the semantic do { ++StartPosition; } while (StartPosition < SourceLine.Len() && FChar::IsWhitespace(SourceLine[StartPosition])); // Exit early if remainder of source line is not long enough for semantic if (SemanticToSearch.Len() + StartPosition > SourceLine.Len()) { return false; } // Now find the first whitespace character or the statement terminator ';' int32 EndPosition = StartPosition; while (EndPosition < SourceLine.Len() && !(FChar::IsWhitespace(SourceLine[EndPosition]) || SourceLine[EndPosition] == TEXT(';'))) { ++EndPosition; } // Now compare the semantic to search for with the source line range const int32 SemanticLen = EndPosition - StartPosition; if (SemanticToSearch.Len() == SemanticLen && FCString::Strnicmp(*SemanticToSearch, &SourceLine[StartPosition], SemanticLen) == 0) { return true; } // Check for special case if semantic contains default index in source line, e.g. "SV_ClipDinstance0" if (SemanticToSearch.Len() == SemanticLen - 1 && SourceLine[StartPosition + SemanticLen - 1] == TEXT('0') && FCString::Strnicmp(*SemanticToSearch, &SourceLine[StartPosition], SemanticLen - 1) == 0) { return true; } // Check for special case if semantic contains default index as subscript in source line, e.g. "SV_ClipDinstance[0]" if (SemanticToSearch.Len() == SemanticLen - 3 && FCString::Strncmp(TEXT("[0]"), &SourceLine[StartPosition + SemanticLen - 3], 3) == 0 && FCString::Strnicmp(*SemanticToSearch, &SourceLine[StartPosition], SemanticLen - 3) == 0) { return true; } return false; };
615 Объявляет — auto IsSemanticSystemValue = [](const FString& SemanticName) -> bool { return SemanticName.StartsWith(TEXT("SV_"), 3, ESearchCase::IgnoreCase); };
620 Объявляет — auto BuildSortedStageVariableDeclSource = [&IsSemanticSystemValue, &FindSemanticDeclarationInSourceLine]( FString& OutStageVariableDeclSource, TArray<FString>& StageVariableDeclLines, const TArray<FString>& InVariables) { for (const FString& Variable : InVariables) { for (FString& SourceLine : StageVariableDeclLines) { // Search for semantic name (always case insensitive) in current stage variable source line if (FindSemanticDeclarationInSourceLine(SourceLine, Variable)) { // Append source line for current variable at the end of sorted declaration string. // Then empty this source line to avoid unnecessary string comparisons for next variables. OutStageVariableDeclSource += SourceLine; OutStageVariableDeclSource += TEXT('\n'); SourceLine.Empty(); break; } } } };
642 Объявляет — FString SortedStageVariableDeclSource = TEXT("\n");
644 Вызывает BuildSortedStageVariableDeclSource(SortedStageVariableDeclSource, StageVariableDeclSourceLines, Variables)
647 Вызывает HlslSourceString.RemoveAt(StageVariableDelcarationBlockBegin + 1, StageVariableDelcarationBlockEnd - (StageVariableDelcarationBlockBegin + 1))
648 Вызывает HlslSourceString.InsertAt(StageVariableDelcarationBlockBegin + 1, SortedStageVariableDeclSource)
650 Возвращает true
```

<a id="sym-994604"></a>

## PatchHlslWithReorderedIOVariables::__anon4721d1a60102

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 558 · function

```
bool PatchHlslWithReorderedIOVariables::__anon4721d1a60102(const FString& SourceLine, const FString& SemanticToSearch)
```

Лямбда AST · строки 558–612

```
557 Захват лямбды — []
560 Если (SemanticToSearch.Len() > SourceLine.Len())
562   Возвращает false
566 Объявляет — int32 StartPosition = 0;
567 Если (!SourceLine.FindChar(TEXT(':'), StartPosition))
569   Возвращает false
573 Тело цикла — do
575   Операция — ++StartPosition
573 Условие продолжения — (StartPosition < SourceLine.Len() && FChar::IsWhitespace(SourceLine[StartPosition]))
580 Если (SemanticToSearch.Len() + StartPosition > SourceLine.Len())
582   Возвращает false
586 Объявляет — int32 EndPosition = StartPosition;
587 Цикл с условием — while (EndPosition < SourceLine.Len() && !(FChar::IsWhitespace(SourceLine[EndPosition]) || SourceLine[EndPosition] == TEXT(';')))
589   Операция — ++EndPosition
593 Объявляет — const int32 SemanticLen = EndPosition - StartPosition;
594 Если (SemanticToSearch.Len() == SemanticLen && FCString::Strnicmp(*SemanticToSearch, &SourceLine[StartPosition], SemanticLen) == 0)
596   Возвращает true
600 Если (SemanticToSearch.Len() == SemanticLen - 1 && SourceLine[StartPosition + SemanticLen - 1] == TEXT('0') && FCString::Strnicmp(*SemanticToSearch, &SourceLine[StartPosition], SemanticLen - 1) == 0)
602   Возвращает true
606 Если (SemanticToSearch.Len() == SemanticLen - 3 && FCString::Strncmp(TEXT("[0]"), &SourceLine[StartPosition + SemanticLen - 3], 3) == 0 && FCString::Strnicmp(*SemanticToSearch, &SourceLine[StartPosition], SemanticLen - 3) == 0)
608   Возвращает true
611 Возвращает false
```

<a id="sym-994605"></a>

## PatchHlslWithReorderedIOVariables::__anon4721d1a60202

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 616 · function

```
bool PatchHlslWithReorderedIOVariables::__anon4721d1a60202(const FString& SemanticName)
```

Лямбда AST · строки 616–618

```
615 Захват лямбды — []
617 Возвращает SemanticName.StartsWith(TEXT("SV_"), 3, ESearchCase::IgnoreCase)
```

<a id="sym-994606"></a>

## PatchHlslWithReorderedIOVariables::__anon4721d1a60302

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 622 · function

```
PatchHlslWithReorderedIOVariables::__anon4721d1a60302( FString& OutStageVariableDeclSource, TArray<FString>& StageVariableDeclLines, const TArray<FString>& InVariables)
```

Лямбда AST · строки 622–639

```
620 Захват лямбды — [&IsSemanticSystemValue, &FindSemanticDeclarationInSourceLine]
623 Перебор — for (const FString& Variable : InVariables)
625   Перебор — for (FString& SourceLine : StageVariableDeclLines)
628     Если (FindSemanticDeclarationInSourceLine(SourceLine, Variable))
632       Обновляет OutStageVariableDeclSource операцией += с SourceLine
633       Обновляет OutStageVariableDeclSource операцией += с TEXT('\n')
634       Вызывает SourceLine.Empty()
635       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-994607"></a>

## PatchHlslForPrecompilation

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 654 · function

```
void PatchHlslForPrecompilation(TArray<ANSICHAR> & HlslSource,const EShaderFrequency Frequency,const FString & OriginalShaderSource,const FString & OriginalEntryPoint,TArray<FShaderCompilerError> & OutErrors)
```

AST · строки 654–731

```
661 Объявляет — FString HlslSourceString;
664 Обновляет HlslSourceString операцией += с TEXT("#pragma warning(disable : 3571) // pow() intrinsic suggested to be used with abs()\n")
667 Обновляет HlslSourceString операцией += с ANSI_TO_TCHAR(HlslSource.GetData())
670 Объявляет — const int32 RootShaderParameterSourceLocation = HlslSourceString.Find("cbuffer RootShaderParameters");
671 Если (RootShaderParameterSourceLocation != INDEX_NONE)
673   Вызывает HlslSourceString.ReplaceInline(TEXT("cbuffer RootShaderParameters"), TEXT("cbuffer _RootShaderParameters"), ESearchCase::CaseSensitive)
674   Вызывает HlslSourceString.ReplaceInline(TEXT("_RootShaderParameters_"), TEXT(""), ESearchCase::CaseSensitive)
678 Объявляет — const FString CounterPrefix = TEXT("counter_var_");
679 Объявляет — const FString CounterDeclPrefix = TEXT("RWByteAddressBuffer ") + CounterPrefix;
681 Цикл — for (int32 ReadPos = 0, NextReadPos = 0; (NextReadPos = HlslSourceString.Find(CounterDeclPrefix, ESearchCase::CaseSensitive, ESearchDir::FromStart, ReadPos)) != INDEX_NONE; ReadPos = NextReadPos)
686   Объявляет — const int32 ResourceNameStartPos = NextReadPos + CounterDeclPrefix.Len();
687   Объявляет — const int32 ResourceNameEndPos = HlslSourceString.Find(TEXT(";"), ESearchCase::CaseSensitive, ESearchDir::FromStart, ResourceNameStartPos);
688   Если (ResourceNameEndPos != INDEX_NONE)
690     Объявляет — const FString ResourceName = HlslSourceString.Mid(NextReadPos + CounterDeclPrefix.Len(), ResourceNameEndPos - ResourceNameStartPos);
691     Объявляет — const FString ResourceCounterName = HlslSourceString.Mid(NextReadPos + CounterDeclPrefix.Len() - CounterPrefix.Len(), ResourceNameEndPos - ResourceNameStartPos + CounterPrefix.Len());
694     Вызывает HlslSourceString.RemoveAt(NextReadPos, ResourceNameEndPos - NextReadPos + 1)
697     Вызывает HlslSourceString.ReplaceInline(*ResourceCounterName, *ResourceName, ESearchCase::CaseSensitive)
701 Если (Frequency == SF_Vertex)
704   Вызывает PatchHlslWithReorderedIOVariables(HlslSourceString, OriginalShaderSource, OriginalEntryPoint, UE::HlslParser::EShaderParameterStorageClass::Output, OutErrors)
706 Иначе
706   Если (Frequency == SF_Pixel)
712     Если (HlslSourceString.Find(TEXT("SV_DepthLessEqual"), ESearchCase::CaseSensitive) != INDEX_NONE || HlslSourceString.Find(TEXT("SV_DepthGreaterEqual"), ESearchCase::CaseSensitive) != INDEX_NONE)
716       Объявляет — const int32 FragCoordStringPosition = HlslSourceString.Find(TEXT("float4 gl_FragCoord : SV_Position"), ESearchCase::CaseSensitive);
717       Если (FragCoordStringPosition != INDEX_NONE)
719         Вызывает HlslSourceString.InsertAt(FragCoordStringPosition, TEXT("sample "))
724     Вызывает PatchHlslWithReorderedIOVariables(HlslSourceString, OriginalShaderSource, OriginalEntryPoint, UE::HlslParser::EShaderParameterStorageClass::Input, OutErrors)
728 Вызывает HlslSource.SetNum(HlslSourceString.Len() + 1)
729 Вызывает FMemory::Memcpy(HlslSource.GetData(), TCHAR_TO_ANSI(*HlslSourceString), HlslSourceString.Len())
730 Записывает в HlslSource[HlslSourceString.Len()] значение '\0'
```

<a id="sym-994608"></a>

## CompileErrorsContainInternalError

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 734 · function

```
bool CompileErrorsContainInternalError(ID3DBlob * Errors)
```

AST · строки 734–747

```
736 Если (Errors)
738   Если (void* ErrorBuffer = Errors->GetBufferPointer())
740     Объявляет — const ANSICHAR* ErrorString = reinterpret_cast<const ANSICHAR*>(ErrorBuffer);
741     Возвращает FCStringAnsi::Strstr(ErrorString, "internal error:") != nullptr || FCStringAnsi::Strstr(ErrorString, "Internal Compiler Error:") != nullptr
746 Возвращает false
```

<a id="sym-994609"></a>

## D3DCompileErrorContainsValidationErrors

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 749 · function

```
bool D3DCompileErrorContainsValidationErrors(ID3DBlob * ErrorBlob)
```

AST · строки 749–757

```
751 Если (ErrorBlob != nullptr)
753   Объявляет — const FAnsiStringView ErrorString((const ANSICHAR*)ErrorBlob->GetBufferPointer(), (int32)ErrorBlob->GetBufferSize());
754   Возвращает (ErrorString.Find(ANSITEXTVIEW("error X8000: Validation Error:")) != INDEX_NONE)
756 Возвращает false
```

<a id="sym-994610"></a>

## CompileAndProcessD3DShaderFXCExt

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 760 · function

```
bool CompileAndProcessD3DShaderFXCExt(uint32 CompileFlags,const FShaderCompilerInput & Input,const FString & PreprocessedShaderSource,const FString & EntryPointName,const FShaderParameterParser & ShaderParameterParser,const TCHAR * ShaderProfile,const ED3DShaderModel ShaderModel,const bool bSecondPassAferUnusedInputRemoval,FShaderCompilerOutput & Output)
```

AST · строки 760–1324

```
771 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileAndProcessD3DShaderFXCExt)
773 Объявляет — auto AnsiSourceFile = StringCast<ANSICHAR>(*PreprocessedShaderSource);
775 Объявляет — bool bDumpDebugInfo = Input.DumpDebugInfoEnabled();
776 Если (bDumpDebugInfo)
778   Объявляет — FString BatchFileContents;
779   Объявляет — FString Filename = Input.GetSourceFilename();
780   Записывает в BatchFileContents значение D3D11CreateShaderCompileCommandLine(Filename, *EntryPointName, ShaderProfile, CompileFlags, Output)
782   Если (GD3DDumpAMDCodeXLFile)
784     Объявляет — const FString BatchFileContents2 = CreateAMDCodeXLCommandLine(Filename, *EntryPointName, ShaderProfile, CompileFlags);
785     Вызывает FFileHelper::SaveStringToFile(BatchFileContents2, *(Input.DumpDebugInfoPath / TEXT("CompileAMD.bat")))
788   Вызывает FFileHelper::SaveStringToFile(BatchFileContents, *(Input.DumpDebugInfoPath / TEXT("CompileFXC.bat")))
791 Объявляет — TRefCountPtr<ID3DBlob> Shader;
793 Объявляет — HRESULT Result = S_OK;
794 Объявляет — pD3DCompile D3DCompileFunc = FxcCompilerFunctions::GetCompile();
795 Объявляет — pD3DReflect D3DReflectFunc = FxcCompilerFunctions::GetReflect();
796 Объявляет — pD3DDisassemble D3DDisassembleFunc = FxcCompilerFunctions::GetDisassemble();
797 Объявляет — pD3DStripShader D3DStripShaderFunc = FxcCompilerFunctions::GetStripShader();
798 Объявляет — pD3DGetBlobPart D3DGetBlobPartFunc = FxcCompilerFunctions::GetGetBlobPart();
799 Объявляет — pD3DGetDebugInfo D3DGetDebugInfoFunc = FxcCompilerFunctions::GetGetDebugInfo();
801 Объявляет — TRefCountPtr<ID3DBlob> Errors;
803 Если (D3DCompileFunc)
805   Объявляет — TArray<FString> InitialFXCRunFilteredErrors;
806   Объявляет — const bool bHlslVersion2021 = Input.Environment.CompilerFlags.Contains(CFLAG_HLSL2021);
807   Объявляет — const bool bPrecompileWithDXC = bHlslVersion2021 || Input.Environment.CompilerFlags.Contains(CFLAG_PrecompileWithDXC);
808   Если (!bPrecompileWithDXC)
810     Записывает в Result значение D3DCompileWrapper( D3DCompileFunc, AnsiSourceFile.Get(), AnsiSourceFile.Length(), TCHAR_TO_ANSI(*Input.VirtualSourceFilePath), /*pDefines=*/ NULL, /*pInclude=*/ NULL, TCHAR_TO_ANSI(*EntryPointName), TCHAR_TO_ANSI(ShaderProfile), CompileFlags, 0, Shader.GetInitReference(), Errors.GetInitReference(), // We only want to catch the exception on initial FXC compiles so we can retry with a // DXC precompilation step. If it fails again on the second attempt then we let // ShaderCompileWorker handle the exception and log an error. /* bCatchException */ true )
829     Если (Result == E_FAIL)
832       Если (void* ErrorBuffer = Errors ? Errors->GetBufferPointer() : nullptr)
834         Вызывает D3D11FilterShaderCompileWarnings(ANSI_TO_TCHAR(ErrorBuffer), InitialFXCRunFilteredErrors)
840   Объявляет — const bool bFxcCompilerFailed = Result == HRESULT_FROM_WIN32(ERROR_ARITHMETIC_OVERFLOW) || Result == E_OUTOFMEMORY || Result == E_FAIL || (Result != S_OK && CompileErrorsContainInternalError(Errors.GetReference()));
841   Если (bPrecompileWithDXC || bFxcCompilerFailed)
845     Если (bFxcCompilerFailed)
847       Записывает в Output.bForceDumpDebugInfo значение true
848       Записывает в Output.bForceLogDiagnosticMessages значение true
853     Если (Result == E_OUTOFMEMORY)
855       Вызывает FSCWErrorCode::Report(FSCWErrorCode::OutOfMemory)
858     Объявляет — CrossCompiler::FShaderConductorContext CompilerContext;
860     Объявляет — auto FlushInitialFxcAndNewDxcErrors = [&CompilerContext, &InitialFXCRunFilteredErrors, &Output]() -> void { // Flush new errors from DXC CompilerContext.FlushErrors(Output.Errors); // Also flush initial errors from FXC Algo::Transform(InitialFXCRunFilteredErrors, Output.Errors, [](const FString& InInitialError) { return FShaderCompilerError(*InInitialError); }); };
870     Объявляет — const EShaderFrequency Frequency = (EShaderFrequency)Input.Target.Frequency;
871     Вызывает CompilerContext.LoadSource(PreprocessedShaderSource, Input.VirtualSourceFilePath, EntryPointName, Frequency)
874     Объявляет — CrossCompiler::FShaderConductorOptions Options;
875     Записывает в Options.bWarningsAsErrors значение Input.Environment.CompilerFlags.Contains(CFLAG_WarningsAsErrors)
876     Записывает в Options.bPreserveStorageInput значение true
877     Если (bHlslVersion2021)
879       Записывает в Options.HlslVersion значение 2021
882     Объявляет — FSpirv Spirv;
883     Если (!CompilerContext.CompileHlslToSpirv(Options, Spirv.Data))
885       Вызывает FlushInitialFxcAndNewDxcErrors()
886       Возвращает false
890     Объявляет — CrossCompiler::FShaderConductorTarget TargetDesc;
891     Записывает в TargetDesc.Language значение CrossCompiler::EShaderConductorLanguage::Hlsl
892     Записывает в TargetDesc.Version значение 50
894     Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("implicit_resource_binding"), 1)
895     Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("reconstruct_global_uniforms"), 1)
896     Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("reconstruct_cbuffer_names"), 1)
897     Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("reconstruct_semantics"), 1)
898     Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("force_zero_initialized_variables"), 1)
899     Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("relax_nan_checks"), 1)
900     Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("preserve_structured_buffers"), 1)
903     Вызывает PatchSpirvForPrecompilation(Spirv)
905     Объявляет — TArray<ANSICHAR> CrossCompiledSource;
906     Если (!CompilerContext.CompileSpirvToSourceAnsi(Options, TargetDesc, Spirv.GetByteData(), Spirv.GetByteSize(), CrossCompiledSource))
908       Вызывает FlushInitialFxcAndNewDxcErrors()
909       Возвращает false
913     Вызывает PatchHlslForPrecompilation(CrossCompiledSource, Frequency, PreprocessedShaderSource, EntryPointName, Output.Errors)
915     Если (bDumpDebugInfo && CrossCompiledSource.Num() > 1)
917       Вызывает DumpDebugShaderDisassembledSpirv(Input, Spirv.GetByteData(), Spirv.GetByteSize(), TEXT("intermediate.spvasm"))
918       Вызывает DumpDebugShaderText(Input, CrossCompiledSource.GetData(), CrossCompiledSource.Num() - 1, TEXT("intermediate.hlsl"))
922     Объявляет — auto MakeIntermediateVirtualSourceFilePath = [](const FString& InVirtualSourceFilePath) -> FString { FString PathPart, FilenamePart, ExtensionPart; FPaths::Split(InVirtualSourceFilePath, PathPart, FilenamePart, ExtensionPart); return FPaths::Combine(PathPart, FilenamePart) + TEXT(".intermediate.") + ExtensionPart; };
929     Объявляет — const FString CrossCompiledSourceFilename = MakeIntermediateVirtualSourceFilePath(Input.VirtualSourceFilePath);
930     Объявляет — auto ShaderProfileAnsi = StringCast<ANSICHAR>(ShaderProfile);
931     Объявляет — auto CrossCompiledSourceFilenameAnsi = StringCast<ANSICHAR>(*CrossCompiledSourceFilename);
934     Объявляет — auto CompileCrossCompiledHlsl = [&D3DCompileFunc, &CrossCompiledSourceFilenameAnsi, &Shader, &Errors, &ShaderProfileAnsi](const TArray<ANSICHAR>& Source, uint32 CompileFlags, const ANSICHAR* EntryPoint = "main") -> HRESULT { checkf(Source.Num() > 0, TEXT("TArray<ANSICHAR> of cross-compiled HLSL source must have at least one element including the NUL-terminator")); return D3DCompileWrapper( D3DCompileFunc, Source.GetData(), static_cast<SIZE_T>(Source.Num() - 1), CrossCompiledSourceFilenameAnsi.Get(), /*pDefines=*/ NULL, /*pInclude=*/ NULL, EntryPoint, ShaderProfileAnsi.Get(), CompileFlags, 0, Shader.GetInitReference(), Errors.GetInitReference() ); };
953     Если (Input.Environment.CompilerFlags.Contains(CFLAG_OutputAnalysisArtifacts) && !bSecondPassAferUnusedInputRemoval)
956       Вызывает Output.AddStatistic<FString>(TEXT("Optimized HLSL-2018"), ANSI_TO_TCHAR(CrossCompiledSource.GetData()), FGenericShaderStat::EFlags::Hidden, FShaderStatTagNames::AnalysisArtifactsName)
960     Объявляет — const uint32 CompileFlagsNoWarningsAsErrors = CompileFlags & (~D3DCOMPILE_WARNINGS_ARE_ERRORS);
961     Записывает в Result значение CompileCrossCompiledHlsl(CrossCompiledSource, CompileFlagsNoWarningsAsErrors)
965     Если (Result == E_FAIL && D3DCompileErrorContainsValidationErrors(Errors.GetReference()))
967       Вызывает Output.AddErrorf(TEXT("Validation error in FXC encountered: Compiling intermediate HLSL a second time with simplified control flow"))
970       Объявляет — const FAnsiStringView PragmaDirectiveCode = "#pragma ruledisable 0x08024065\n";
971       Вызывает CrossCompiledSource.Insert(PragmaDirectiveCode.GetData(), PragmaDirectiveCode.Len(), 0)
973       Записывает в Result значение CompileCrossCompiledHlsl(CrossCompiledSource, CompileFlagsNoWarningsAsErrors)
976       Если (Result == E_FAIL && D3DCompileErrorContainsValidationErrors(Errors.GetReference()))
978         Вызывает Output.AddErrorf(TEXT("Validation error in FXC encountered: Compiling intermediate HLSL a third time without optimization (D3DCOMPILE_SKIP_OPTIMIZATION)"))
980         Объявляет — const uint32 CompileFlagsSkipOptimizations = CompileFlagsNoWarningsAsErrors | D3DCOMPILE_SKIP_OPTIMIZATION;
981         Записывает в Result значение CompileCrossCompiledHlsl(CrossCompiledSource, CompileFlagsSkipOptimizations)
985     Если (bFxcCompilerFailed && SUCCEEDED(Result))
988       Вызывает FSCWErrorCode::Reset()
991       Вызывает Output.AddErrorf(TEXT("Cross-compiled shader to intermediate HLSL after first attempt crashed FXC"))
994       Вызывает Algo::Transform(InitialFXCRunFilteredErrors, Output.Errors, [](const FString& InInitialError) { return FShaderCompilerError(*InInitialError); })
998 Иначе
1000   Вызывает Output.AddErrorf(TEXT("Couldn't find D3D shader compiler DLL"))
1001   Записывает в Result значение E_FAIL
1005 Объявляет — TArray<FString> FilteredErrors;
1006 Объявляет — void* ErrorBuffer = Errors ? Errors->GetBufferPointer() : NULL;
1007 Если (ErrorBuffer)
1009   Вызывает D3D11FilterShaderCompileWarnings(ANSI_TO_TCHAR(ErrorBuffer), FilteredErrors)
1012   Цикл — for (int32 ErrorIndex = 0; ErrorIndex < FilteredErrors.Num(); ErrorIndex++)
1014     Объявляет — const FString& CurrentError = FilteredErrors[ErrorIndex];
1015     Объявляет — FShaderCompilerError NewError;
1019     Объявляет — int32 FirstParenIndex = CurrentError.Find(TEXT("("));
1020     Объявляет — int32 LastParenIndex = CurrentError.Find(TEXT("):"));
1021     Если (FirstParenIndex != INDEX_NONE && LastParenIndex != INDEX_NONE && LastParenIndex > FirstParenIndex)
1026       Записывает в NewError.ErrorVirtualFilePath значение CurrentError.Left(FirstParenIndex)
1027       Записывает в NewError.ErrorLineString значение CurrentError.Mid(FirstParenIndex + 1, LastParenIndex - FirstParenIndex - FCString::Strlen(TEXT("(")))
1028       Записывает в NewError.StrippedErrorMessage значение CurrentError.Right(CurrentError.Len() - LastParenIndex - FCString::Strlen(TEXT("):")))
1030     Иначе
1032       Записывает в NewError.StrippedErrorMessage значение CurrentError
1034     Вызывает Output.Errors.Emplace(MoveTemp(NewError))
1039 Если (SUCCEEDED(Result) && D3DDisassembleFunc)
1041   Объявляет — const bool bCheckForTypedUAVs = !Input.Environment.CompilerFlags.Contains(CFLAG_AllowTypedUAVLoads);
1042   Если (GD3DCheckForDoubles || bCheckForTypedUAVs || bDumpDebugInfo)
1044     Объявляет — TRefCountPtr<ID3DBlob> Disassembly;
1045     Если (SUCCEEDED(D3DDisassembleFunc(Shader->GetBufferPointer(), Shader->GetBufferSize(), 0, "", Disassembly.GetInitReference())))
1047       Объявляет — ANSICHAR* DisassemblyString = new ANSICHAR[Disassembly->GetBufferSize() + 1];
1048       Вызывает FMemory::Memcpy(DisassemblyString, Disassembly->GetBufferPointer(), Disassembly->GetBufferSize())
1049       Записывает в DisassemblyString[Disassembly->GetBufferSize()] значение 0
1050       Объявляет — FString DisassemblyStringW(DisassemblyString);
1051       Операция — delete[] DisassemblyString
1053       Если (bDumpDebugInfo)
1055         Вызывает FFileHelper::SaveStringToFile(DisassemblyStringW, *(Input.DumpDebugInfoPath / TEXT("Output.d3dasm")))
1058       Если (GD3DCheckForDoubles)
1061         Если (DisassemblyStringW.Contains(TEXT("enableDoublePrecisionFloatOps")))
1063           Вызывает Output.AddErrorf(TEXT("Shader uses double precision floats, which are not supported on all D3D11 hardware!"))
1064           Возвращает false
1068       Если (bCheckForTypedUAVs)
1075         Если (DisassemblyStringW.Contains(TEXT("Typed UAV Load Additional Formats")))
1077           Вызывает Output.AddErrorf(TEXT("Shader uses UAV loads from additional typed formats, which are not supported on all D3D11 hardware! Set r.D3D.CheckedForTypedUAVs=0 if you want to allow typed UAV loads for your project, or individual shaders can opt-in by specifying CFLAG_AllowTypedUAVLoads."))
1078           Возвращает false
1086 Объявляет — TArray<FString> ShaderInputs;
1088 Если (SUCCEEDED(Result))
1090   Объявляет — FD3DShaderCompileData CompileData;
1092   Записывает в CompileData.MaxSamplers значение FMath::Min(D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT, MAX_SAMPLERS)
1093   Записывает в CompileData.MaxSRVs значение FMath::Min(D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, MAX_SRVS)
1094   Записывает в CompileData.MaxCBs значение FMath::Min(D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, MAX_CBS)
1095   Записывает в CompileData.MaxUAVs значение FMath::Min(D3D11_PS_CS_UAV_REGISTER_COUNT, MAX_UAVS)
1097   Если (D3DReflectFunc)
1099     Записывает в Output.bSucceeded значение true
1100     Объявляет — TRefCountPtr<ID3D11ShaderReflection> Reflector;
1102     Записывает в Result значение D3DReflectFunc(Shader->GetBufferPointer(), Shader->GetBufferSize(), IID_ID3D11ShaderReflectionForCurrentCompiler, (void**)Reflector.GetInitReference())
1103     Если (FAILED(Result))
1105       Вызывает UE_LOGF(LogD3DShaderCompiler, Fatal, "D3DReflect failed: Result=%08x", Result)
1109     Объявляет — D3D11_SHADER_DESC ShaderDesc;
1110     Вызывает Reflector->GetDesc(&ShaderDesc)
1115     Объявляет — ShaderCompileLambdaType ShaderCompileLambda = [CompileFlags]( const FShaderCompilerInput& Input, const FString& PreprocessedShaderSource, const FString& EntryPointName, const FShaderParameterParser& ShaderParameterParser, const TCHAR* ShaderProfile, const ED3DShaderModel ShaderModel, const bool bProcessingSecondTime, FShaderCompilerOutput& Output) { return CompileAndProcessD3DShaderFXCExt( CompileFlags, Input, PreprocessedShaderSource, EntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, bProcessingSecondTime, Output); };
1137     Объявляет — bool CompileResult = false;
1138     Объявляет — const bool RemovedUnusedInterpolatorsApplied = RemoveUnusedInterpolators<ShaderCompilerType::FXC, ShaderCompileLambdaType, ID3D11ShaderReflection, D3D11_SHADER_DESC, D3D11_SIGNATURE_PARAMETER_DESC>( Input, PreprocessedShaderSource, EntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, bSecondPassAferUnusedInputRemoval, CompileData, Reflector, ShaderCompileLambda, Output, CompileResult);
1153     Если (RemovedUnusedInterpolatorsApplied)
1155       Возвращает CompileResult
1159     Объявляет — const uint32 BindingSpace = 0;
1160     Вызывает ExtractParameterMapFromD3DShader< ID3D11ShaderReflection, D3D11_SHADER_DESC, D3D11_SHADER_INPUT_BIND_DESC, ID3D11ShaderReflectionConstantBuffer, D3D11_SHADER_BUFFER_DESC, ID3D11ShaderReflectionVariable, D3D11_SHADER_VARIABLE_DESC>( Input, ShaderParameterParser, BindingSpace, Reflector, ShaderDesc, CompileData, Output )
1173   Иначе
1175     Вызывает Output.AddErrorf(TEXT("Couldn't find shader reflection function in D3D Compiler DLL"))
1176     Записывает в Result значение E_FAIL
1177     Записывает в Output.bSucceeded значение false
1180   Если (!ValidateResourceCounts(CompileData, Output.Errors))
1182     Записывает в Result значение E_FAIL
1183     Записывает в Output.bSucceeded значение false
1187   Если (CompileData.NumUAVs > GD3DMaximumNumUAVs)
1189     Вызывает Output.AddErrorf(TEXT("Number of UAVs exceeded limit: %d slots used, but limit is %d due to maximum feature level 11.0"), CompileData.NumUAVs, GD3DMaximumNumUAVs)
1190     Записывает в Result значение E_FAIL
1191     Записывает в Output.bSucceeded значение false
1195   Если (Output.bSucceeded)
1197     Если (Input.Environment.CompilerFlags.Contains(CFLAG_OutputAnalysisArtifacts) && !bSecondPassAferUnusedInputRemoval)
1199       Объявляет — TRefCountPtr<ID3DBlob> Disassembly;
1200       Если (SUCCEEDED(D3DDisassembleFunc(Shader->GetBufferPointer(), Shader->GetBufferSize(), 0, "", Disassembly.GetInitReference())))
1203         Объявляет — TArray<ANSICHAR> DisassemblyAnsiString;
1204         Вызывает DisassemblyAnsiString.SetNumUninitialized(Disassembly->GetBufferSize() + 1)
1205         Вызывает FMemory::Memcpy(DisassemblyAnsiString.GetData(), Disassembly->GetBufferPointer(), Disassembly->GetBufferSize())
1206         Записывает в DisassemblyAnsiString[Disassembly->GetBufferSize()] значение '\0'
1207         Объявляет — FString DisassemblyString(DisassemblyAnsiString);
1210         Вызывает Output.AddStatistic<FString>(TEXT("DXBC"), MoveTemp(DisassemblyString), FGenericShaderStat::EFlags::Hidden, FShaderStatTagNames::AnalysisArtifactsName)
1214     Объявляет — TRefCountPtr<ID3DBlob> CompressedData;
1215     Объявляет — TRefCountPtr<ID3DBlob> DebugDataBlob;
1216     Объявляет — TRefCountPtr<ID3DBlob> DebugNameBlob;
1218     Объявляет — bool bGenerateSymbolsInfo = Input.Environment.CompilerFlags.Contains(CFLAG_GenerateSymbolsInfo);
1219     Объявляет — bool bGenerateSymbols = Input.Environment.CompilerFlags.Contains(CFLAG_GenerateSymbols);
1220     Если ((bGenerateSymbols || bGenerateSymbolsInfo) && D3DGetBlobPartFunc && D3DGetDebugInfoFunc)
1222       Записывает в Result значение D3DGetBlobPartFunc(Shader->GetBufferPointer(), Shader->GetBufferSize(), D3D_BLOB_DEBUG_NAME, 0u, DebugNameBlob.GetInitReference())
1224       Если (SUCCEEDED(Result))
1227         Операция — struct ShaderDebugName { uint16_t Flags; // Reserved, must be set to zero. uint16_t NameLength; // Length of the debug name, without null terminator. // Followed by NameLength bytes of the UTF-8-encoded name. // Followed by a null terminator. // Followed by [0-3] zero bytes to align to a 4-byte boundary. }
1236         Объявляет — const ShaderDebugName* DebugNameData = reinterpret_cast<const ShaderDebugName*>(DebugNameBlob->GetBufferPointer());
1237         Объявляет — const char* Name = reinterpret_cast<const char*>(DebugNameData + 1);
1239         Объявляет — FD3DShaderDebugData DebugData;
1240         Объявляет — FD3DShaderDebugData::FFile& PdbFile = DebugData.Files.AddDefaulted_GetRef();
1241         Записывает в PdbFile.Name значение Name
1243         Если (bGenerateSymbols)
1245           Записывает в Result значение D3DGetBlobPartFunc(Shader->GetBufferPointer(), Shader->GetBufferSize(), D3D_BLOB_PDB, 0u, DebugDataBlob.GetInitReference())
1246           Если (SUCCEEDED(Result) && DebugDataBlob->GetBufferSize() > 0)
1248             Записывает в PdbFile.Contents значение MakeArrayViewFromBlob(DebugDataBlob)
1250           Иначе
1252             Вызывает Output.AddErrorf(TEXT("Symbol generation was requested, but no PDB blob exists in the compiler output."))
1253             Записывает в Result значение E_FAIL
1254             Записывает в Output.bSucceeded значение false
1258         Объявляет — FMemoryWriter Ar(Output.ShaderCode.GetSymbolWriteAccess());
1259         Операция — Ar << DebugData
1261       Иначе
1263         Вызывает Output.AddErrorf(TEXT("Symbol or symbols info generation was requested, but no debug name blob exists in the compiler output."))
1264         Записывает в Output.bSucceeded значение false
1268     Если (D3DStripShaderFunc)
1271       Объявляет — D3D_SHADER_DATA ShaderData;
1272       Записывает в ShaderData.pBytecode значение Shader->GetBufferPointer()
1273       Записывает в ShaderData.BytecodeLength значение Shader->GetBufferSize()
1274       Записывает в Result значение D3DStripShaderFunc(Shader->GetBufferPointer(), Shader->GetBufferSize(), D3DCOMPILER_STRIP_REFLECTION_DATA | D3DCOMPILER_STRIP_DEBUG_INFO | D3DCOMPILER_STRIP_TEST_BLOBS, CompressedData.GetInitReference())
1279       Если (FAILED(Result))
1281         Вызывает UE_LOGF(LogD3DShaderCompiler, Fatal, "D3DStripShader failed: Result=%08x", Result)
1284     Иначе
1288       Записывает в CompressedData значение Shader
1292     Объявляет — FShaderCodeResourceMasks ResourceMasks{};
1293     Перебор — for (const auto& Param : Output.ParameterMap.GetParameterMap())
1295       Объявляет — const FParameterAllocation& ParamAlloc = Param.Value;
1296       Если (ParamAlloc.Type == EShaderParameterType::UAV)
1298         Обновляет ResourceMasks.UAVMask операцией |= с 1u << ParamAlloc.BaseIndex
1302     Объявляет — auto AddOptionalDataCallback = [&](FShaderCode& ShaderCode) { Output.ShaderCode.AddOptionalData(ResourceMasks); };
1307     Объявляет — FShaderCodePackedResourceCounts PackedResourceCounts = InitPackedResourceCounts(CompileData);
1309     Вызывает GenerateFinalOutput( CompressedData, Input, ED3DShaderModel::SM5_0, bSecondPassAferUnusedInputRemoval, CompileData, PackedResourceCounts, Output, [](FMemoryWriter&){}, AddOptionalDataCallback )
1323 Возвращает SUCCEEDED(Result)
```

<a id="sym-994611"></a>

## CompileAndProcessD3DShaderFXCExt::__anon4721d1a60402

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 861 · function

```
void CompileAndProcessD3DShaderFXCExt::__anon4721d1a60402()
```

Лямбда AST · строки 861–867

```
860 Захват лямбды — [&CompilerContext, &InitialFXCRunFilteredErrors, &Output]
863 Вызывает CompilerContext.FlushErrors(Output.Errors)
866 Вызывает Algo::Transform(InitialFXCRunFilteredErrors, Output.Errors, [](const FString& InInitialError) { return FShaderCompilerError(*InInitialError); })
```

<a id="sym-994612"></a>

## CompileAndProcessD3DShaderFXCExt::__anon4721d1a60402::__anon4721d1a60502

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 866 · function

```
CompileAndProcessD3DShaderFXCExt::__anon4721d1a60402::__anon4721d1a60502(const FString& InInitialError)
```

Лямбда AST · строки 866–866

```
866 Захват лямбды — []
866 Возвращает FShaderCompilerError(*InInitialError)
```

<a id="sym-994613"></a>

## CompileAndProcessD3DShaderFXCExt::__anon4721d1a60602

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 923 · function

```
FString CompileAndProcessD3DShaderFXCExt::__anon4721d1a60602(const FString& InVirtualSourceFilePath)
```

Лямбда AST · строки 923–927

```
922 Захват лямбды — []
924 Объявляет — FString PathPart, FilenamePart, ExtensionPart;
925 Вызывает FPaths::Split(InVirtualSourceFilePath, PathPart, FilenamePart, ExtensionPart)
926 Возвращает FPaths::Combine(PathPart, FilenamePart) + TEXT(".intermediate.") + ExtensionPart
```

<a id="sym-994614"></a>

## CompileAndProcessD3DShaderFXCExt::__anon4721d1a60702

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 935 · function

```
HRESULT CompileAndProcessD3DShaderFXCExt::__anon4721d1a60702(const TArray<ANSICHAR>& Source, uint32 CompileFlags, const ANSICHAR* EntryPoint = "main")
```

Лямбда AST · строки 935–951

```
934 Захват лямбды — [&D3DCompileFunc, &CrossCompiledSourceFilenameAnsi, &Shader, &Errors, &ShaderProfileAnsi]
936 Вызывает checkf(Source.Num() > 0, TEXT("TArray<ANSICHAR> of cross-compiled HLSL source must have at least one element including the NUL-terminator"))
937 Возвращает D3DCompileWrapper( D3DCompileFunc, Source.GetData(), static_cast<SIZE_T>(Source.Num() - 1), CrossCompiledSourceFilenameAnsi.Get(), /*pDefines=*/ NULL, /*pInclude=*/ NULL, EntryPoint, ShaderProfileAnsi.Get(), CompileFlags, 0, Shader.GetInitReference(), Errors.GetInitReference() )
```

<a id="sym-994615"></a>

## CompileAndProcessD3DShaderFXCExt::__anon4721d1a60802

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 994 · function

```
CompileAndProcessD3DShaderFXCExt::__anon4721d1a60802(const FString& InInitialError)
```

Лямбда AST · строки 994–994

```
994 Захват лямбды — []
994 Возвращает FShaderCompilerError(*InInitialError)
```

<a id="sym-994616"></a>

## CompileAndProcessD3DShaderFXCExt::__anon4721d1a60902

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 1124 · function

```
CompileAndProcessD3DShaderFXCExt::__anon4721d1a60902( const FShaderCompilerInput& Input, const FString& PreprocessedShaderSource, const FString& EntryPointName, const FShaderParameterParser& ShaderParameterParser, const TCHAR* ShaderProfile, const ED3DShaderModel ShaderModel, const bool bProcessingSecondTime, FShaderCompilerOutput& Output)
```

Лямбда AST · строки 1124–1135

```
1115 Захват лямбды — [CompileFlags]
1125 Возвращает CompileAndProcessD3DShaderFXCExt( CompileFlags, Input, PreprocessedShaderSource, EntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, bProcessingSecondTime, Output)
```

<a id="sym-994617"></a>

## CompileAndProcessD3DShaderFXCExt::__anon4721d1a60a02

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 1303 · function

```
CompileAndProcessD3DShaderFXCExt::__anon4721d1a60a02(FShaderCode& ShaderCode)
```

Лямбда AST · строки 1303–1305

```
1302 Захват лямбды — [&]
1304 Вызывает Output.ShaderCode.AddOptionalData(ResourceMasks)
```

<a id="sym-994618"></a>

## CompileAndProcessD3DShaderFXCExt::__anon4721d1a60b02

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 1317 · function

```
CompileAndProcessD3DShaderFXCExt::__anon4721d1a60b02(FMemoryWriter&)
```

Лямбда AST · строки 1317–1317

```
1317 Захват лямбды — []
1317 Пустое тело функции.
```

<a id="sym-994619"></a>

## CompileAndProcessD3DShaderFXC

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 1326 · function

```
bool CompileAndProcessD3DShaderFXC(const FShaderCompilerInput & Input,const FString & InPreprocessedSource,const FString & InEntryPointName,const FShaderParameterParser & ShaderParameterParser,const TCHAR * ShaderProfile,const ED3DShaderModel ShaderModel,const bool bSecondPassAferUnusedInputRemoval,FShaderCompilerOutput & Output)
```

AST · строки 1326–1379

```
1337 Объявляет — uint32 CompileFlags = D3DCOMPILE_ENABLE_BACKWARDS_COMPATIBILITY // Unpack uniform matrices as row-major to match the CPU layout. | D3DCOMPILE_PACK_MATRIX_ROW_MAJOR;
1341 Объявляет — bool bGenerateSymbols = Input.Environment.CompilerFlags.Contains(CFLAG_GenerateSymbols);
1342 Объявляет — bool bGenerateSymbolsInfo = Input.Environment.CompilerFlags.Contains(CFLAG_GenerateSymbolsInfo);
1344 Если (bGenerateSymbols || bGenerateSymbolsInfo)
1346   Обновляет CompileFlags операцией |= с D3DCOMPILE_DEBUG
1348   Если (Input.Environment.CompilerFlags.Contains(CFLAG_AllowUniqueSymbols))
1350     Обновляет CompileFlags операцией |= с D3DCOMPILE_DEBUG_NAME_FOR_SOURCE
1352   Иначе
1354     Обновляет CompileFlags операцией |= с D3DCOMPILE_DEBUG_NAME_FOR_BINARY
1358 Если (Input.Environment.CompilerFlags.Contains(CFLAG_Debug))
1360   Обновляет CompileFlags операцией |= с D3DCOMPILE_SKIP_OPTIMIZATION
1362 Иначе
1362   Если (Input.Environment.CompilerFlags.Contains(CFLAG_StandardOptimization))
1364     Обновляет CompileFlags операцией |= с D3DCOMPILE_OPTIMIZATION_LEVEL1
1366   Иначе
1368     Обновляет CompileFlags операцией |= с D3DCOMPILE_OPTIMIZATION_LEVEL3
1371 Вызывает Input.Environment.CompilerFlags.Iterate([&CompileFlags](uint32 Flag) { CompileFlags |= TranslateCompilerFlagD3D11((ECompilerFlags)Flag); })
1376 Объявляет — const bool bSuccess = CompileAndProcessD3DShaderFXCExt(CompileFlags, Input, InPreprocessedSource, InEntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, false, Output);
1378 Возвращает bSuccess
```

<a id="sym-994620"></a>

## CompileAndProcessD3DShaderFXC::__anon4721d1a60c02

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 1372 · function

```
CompileAndProcessD3DShaderFXC::__anon4721d1a60c02(uint32 Flag)
```

Лямбда AST · строки 1372–1374

```
1371 Захват лямбды — [&CompileFlags]
1373 Обновляет CompileFlags операцией |= с TranslateCompilerFlagD3D11((ECompilerFlags)Flag)
```

<a id="sym-994621"></a>

## FD3DShaderParameterParserPlatformConfiguration::FD3DShaderParameterParserPlatformConfiguration

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 1383 · function

```
FD3DShaderParameterParserPlatformConfiguration::FD3DShaderParameterParserPlatformConfiguration(const FShaderCompilerInput & Input)
```

AST · строки 1383–1389

```
1384 Инициализирует — : FShaderParameterParser::FPlatformConfiguration(TEXTVIEW("cbuffer"), EShaderParameterParserConfigurationFlags::UseStableConstantBuffer|EShaderParameterParserConfigurationFlags::SupportsBindless) , bIsRayTracingShader(Input.IsRayTracingShader()) , HitGroupSystemIndexBufferName(FShaderParameterParser::kBindlessSRVPrefix + FString(TEXT("HitGroupSystemIndexBuffer"))) , HitGroupSystemVertexBufferName(FShaderParameterParser::kBindlessSRVPrefix + FString(TEXT("HitGroupSystemVertexBuffer")))
1388 Пустое тело функции.
```

<a id="sym-994622"></a>

## FD3DShaderParameterParserPlatformConfiguration::GenerateBindlessAccess

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 1391 · function

```
FString FD3DShaderParameterParserPlatformConfiguration::GenerateBindlessAccess(EBindlessConversionType BindlessType,FStringView FullTypeString,FStringView ArrayNameOverride,FStringView IndexString) const
```

AST · строки 1391–1425

```
1397 Объявляет — const TCHAR* HeapString = BindlessType == EBindlessConversionType::Sampler ? TEXT("SamplerDescriptorHeap") : TEXT("ResourceDescriptorHeap");
1399 Если (bIsRayTracingShader)
1401   Если (BindlessType == EBindlessConversionType::SRV)
1404     Если (IndexString == HitGroupSystemIndexBufferName)
1406       Записывает в IndexString значение TEXTVIEW("D3DHitGroupSystemParameters.BindlessHitGroupSystemIndexBuffer")
1408     Иначе
1408       Если (IndexString == HitGroupSystemVertexBufferName)
1410         Записывает в IndexString значение TEXTVIEW("D3DHitGroupSystemParameters.BindlessHitGroupSystemVertexBuffer")
1415   Возвращает FString::Printf(TEXT("%s[NonUniformResourceIndex(%.*s)]"), HeapString, IndexString.Len(), IndexString.GetData() )
1421 Возвращает FString::Printf(TEXT("%s[%.*s]"), HeapString, IndexString.Len(), IndexString.GetData() )
```

<a id="sym-994623"></a>

## FD3DShaderParameterParserPlatformConfiguration::GetStableConstantBufferRegisterString

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 1427 · function

```
FString FD3DShaderParameterParserPlatformConfiguration::GetStableConstantBufferRegisterString(EShaderFrequency ShaderFrequency) const
```

AST · строки 1427–1436

```
1429 Объявляет — const uint32 Space = GetAutoBindingSpace(ShaderFrequency);
1430 Если (Space != 0)
1432   Возвращает FString::Printf(TEXT(" : register(b0, space%d)"), Space)
1435 Возвращает TEXT(" : register(b0)")
```

<a id="sym-994624"></a>

## CompileD3DShader

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.cpp, строка 1443 · function

```
void CompileD3DShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & InPreprocessOutput,FShaderCompilerOutput & Output,ED3DShaderModel ShaderModel)
```

AST · строки 1443–1538

```
1445 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileD3DShader)
1447 Объявляет — const TCHAR* ShaderProfile = GetShaderProfileName(Input, ShaderModel);
1449 Если (!ShaderProfile)
1451   Вызывает Output.AddErrorf(TEXT("Unrecognized shader frequency %s"), GetShaderFrequencyString(Input.Target.GetFrequency()))
1452   Завершает вызов без значения
1455 Объявляет — FString EntryPointName = Input.EntryPointName;
1456 Объявляет — FString PreprocessedSource(InPreprocessOutput.GetSourceViewWide());
1458 Объявляет — FD3DShaderParameterParserPlatformConfiguration PlatformConfiguration(Input);
1459 Объявляет — FShaderParameterParser ShaderParameterParser(PlatformConfiguration);
1460 Если (!ShaderParameterParser.ParseAndModify(Input, Output.Errors, PreprocessedSource))
1463   Завершает вызов без значения
1467 Объявляет — bool bSDCEMinified = UE::ShaderMinifier::SDCE::MinifyInPlace(Input, InPreprocessOutput, PreprocessedSource);
1469 Если (ShaderParameterParser.DidModifyShader() || bSDCEMinified)
1471   Записывает в Output.ModifiedShaderSource значение PreprocessedSource
1474 Если (Input.Environment.CompilerFlags.Contains(CFLAG_ForceRemoveUnusedInterpolators) && Input.Target.Frequency == SF_Vertex && Input.bCompilingForShaderPipeline)
1477   Объявляет — TArray<FStringView> UsedOutputs;
1478   Перебор — for (const FString& UsedOutput : Input.UsedOutputs)
1480     Вызывает UsedOutputs.Emplace(UsedOutput)
1482   Вызывает UsedOutputs.Emplace(TEXTVIEW("SV_POSITION"))
1483   Вызывает UsedOutputs.Emplace(TEXTVIEW("SV_ViewPortArrayIndex"))
1487   Объявляет — const FStringView Exceptions[] = { TEXTVIEW("SV_ClipDistance"), TEXTVIEW("SV_ClipDistance0"), TEXTVIEW("SV_ClipDistance1"), TEXTVIEW("SV_ClipDistance2"), TEXTVIEW("SV_ClipDistance3"), TEXTVIEW("SV_ClipDistance4"), TEXTVIEW("SV_ClipDistance5"), TEXTVIEW("SV_ClipDistance6"), TEXTVIEW("SV_ClipDistance7"), TEXTVIEW("SV_CullDistance"), TEXTVIEW("SV_CullDistance0"), TEXTVIEW("SV_CullDistance1"), TEXTVIEW("SV_CullDistance2"), TEXTVIEW("SV_CullDistance3"), TEXTVIEW("SV_CullDistance4"), TEXTVIEW("SV_CullDistance5"), TEXTVIEW("SV_CullDistance6"), TEXTVIEW("SV_CullDistance7"), };
1510   Объявляет — TArray<UE::HlslParser::FScopedDeclarations> ScopedDeclarations;
1511   Объявляет — const FStringView GlobalSymbols[] = { TEXTVIEW("RayDesc"), };
1515   Вызывает ScopedDeclarations.Emplace(TConstArrayView<FStringView>(), GlobalSymbols)
1517   Операция — (void)UE::ShaderCompilerCommon::RemoveUnusedOutputs(Input, Output, PreprocessedSource, EntryPointName, UsedOutputs, Exceptions, ScopedDeclarations)
1520 Объявляет — const bool bSuccess = DoesShaderModelRequireDXC(ShaderModel) ? CompileAndProcessD3DShaderDXC(Input, PreprocessedSource, EntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, false, Output) : CompileAndProcessD3DShaderFXC(Input, PreprocessedSource, EntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, false, Output);
1524 Если (!bSuccess && !Output.Errors.Num())
1526   Вызывает Output.AddErrorf(TEXT("Compile failed without errors!"))
1529 Вызывает ShaderParameterParser.ValidateShaderParameterTypes(Input, Output)
1531 Если (EnumHasAnyFlags(Input.DebugInfoFlags, EShaderDebugInfoFlags::CompileFromDebugUSF))
1533   Перебор — for (const FShaderCompilerError& Error : Output.Errors)
1535     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%s\n"), *Error.GetErrorStringWithLineMarker())
```

<a id="sym-994625"></a>

## FD3DShaderCompileData::FD3DShaderCompileData

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.inl, строка 11 · function

```
FD3DShaderCompileData::FD3DShaderCompileData()
```

AST · строки 11–14

```
12 Инициализирует — : UsedUniformBufferSlots(false, 32)
13 Пустое тело функции.
```

<a id="sym-994626"></a>

## D3DBindDescToShaderCodeResourceBinding

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.inl, строка 38 · function

```
EShaderCodeResourceBindingType D3DBindDescToShaderCodeResourceBinding(const D3D1x_SHADER_INPUT_BIND_DESC & Binding)
```

AST · строки 38–77

```
40 Выбор ветви — switch (Binding.Type)
42   Ветка D3D_SIT_SAMPLER
43     Возвращает EShaderCodeResourceBindingType::SamplerState
44   Ветка D3D_SIT_TBUFFER
45   Ветка D3D_SIT_CBUFFER
46     Возвращает EShaderCodeResourceBindingType::Buffer
47   Ветка D3D_SIT_TEXTURE
48     Выбор ветви — switch (Binding.Dimension)
50       Ветка D3D_SRV_DIMENSION_BUFFER
50         Возвращает EShaderCodeResourceBindingType::Buffer
51       Ветка D3D_SRV_DIMENSION_TEXTURE2D
51         Возвращает EShaderCodeResourceBindingType::Texture2D
52       Ветка D3D_SRV_DIMENSION_TEXTURE2DARRAY
52         Возвращает EShaderCodeResourceBindingType::Texture2DArray
53       Ветка D3D_SRV_DIMENSION_TEXTURE2DMS
53         Возвращает EShaderCodeResourceBindingType::Texture2DMS
54       Ветка D3D_SRV_DIMENSION_TEXTURE3D
54         Возвращает EShaderCodeResourceBindingType::Texture3D
55       Ветка D3D_SRV_DIMENSION_TEXTURECUBE
55         Возвращает EShaderCodeResourceBindingType::TextureCube
56       Ветка default
57         Возвращает EShaderCodeResourceBindingType::Invalid
59   Ветка D3D_SIT_UAV_RWTYPED
60     Выбор ветви — switch (Binding.Dimension)
62       Ветка D3D_SRV_DIMENSION_BUFFER
62         Возвращает EShaderCodeResourceBindingType::RWBuffer
63       Ветка D3D_SRV_DIMENSION_TEXTURE2D
63         Возвращает EShaderCodeResourceBindingType::RWTexture2D
64       Ветка D3D_SRV_DIMENSION_TEXTURE2DARRAY
64         Возвращает EShaderCodeResourceBindingType::RWTexture2DArray
65       Ветка D3D_SRV_DIMENSION_TEXTURE3D
65         Возвращает EShaderCodeResourceBindingType::RWTexture3D
66       Ветка D3D_SRV_DIMENSION_TEXTURECUBE
66         Возвращает EShaderCodeResourceBindingType::RWTextureCube
67       Ветка default
68         Возвращает EShaderCodeResourceBindingType::Invalid
70   Ветка D3D_SIT_STRUCTURED
70     Возвращает EShaderCodeResourceBindingType::StructuredBuffer
71   Ветка D3D_SIT_UAV_RWSTRUCTURED
71     Возвращает EShaderCodeResourceBindingType::RWStructuredBuffer
72   Ветка D3D_SIT_BYTEADDRESS
72     Возвращает EShaderCodeResourceBindingType::ByteAddressBuffer
73   Ветка D3D_SIT_UAV_RWBYTEADDRESS
73     Возвращает EShaderCodeResourceBindingType::RWByteAddressBuffer
74   Ветка default
75     Возвращает EShaderCodeResourceBindingType::Invalid
```

<a id="sym-994627"></a>

## ExtractParameterMapFromD3DShader

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.inl, строка 82 · function

```
void ExtractParameterMapFromD3DShader(const FShaderCompilerInput & Input,const FShaderParameterParser & ShaderParameterParser,uint32 BindingSpace,ID3D1xShaderReflection * Reflector,const D3D1x_SHADER_DESC & ShaderDesc,FD3DShaderCompileData & CompileData,FShaderCompilerOutput & Output)
```

AST · строки 82–387

```
92 Цикл — for (uint32 ResourceIndex = 0; ResourceIndex < ShaderDesc.BoundResources; ResourceIndex++)
94   Объявляет — D3D1x_SHADER_INPUT_BIND_DESC BindDesc{};
95   Вызывает Reflector->GetResourceBindingDesc(ResourceIndex, &BindDesc)
97   Если (!IsCompatibleBinding(BindDesc, BindingSpace))
99     Переходит к следующей итерации — continue;
102   Объявляет — const FString BindDescName(BindDesc.Name);
104   Если (BindDesc.Type == D3D_SIT_CBUFFER || BindDesc.Type == D3D_SIT_TBUFFER)
106     Объявляет — const uint32 CBIndex = BindDesc.BindPoint;
107     Объявляет — ID3D1xShaderReflectionConstantBuffer* ConstantBuffer = Reflector->GetConstantBufferByName(BindDesc.Name);
109     Объявляет — D3D1x_SHADER_BUFFER_DESC CBDesc{};
110     Вызывает ConstantBuffer->GetDesc(&CBDesc)
112     Объявляет — const FString ConstantBufferName(CBDesc.Name);
114     Объявляет — const bool bGlobalCB = (ConstantBufferName == TEXT("$Globals"));
115     Объявляет — const bool bRootConstantsCB = (ConstantBufferName == TEXT("UERootConstants"));
116     Объявляет — const bool bIsRootCB = (ConstantBufferName == FShaderParametersMetadata::kRootUniformBufferBindingName);
118     Если (bGlobalCB)
120       Если (Input.ShouldUseStableConstantBuffer())
124         Цикл — for (uint32 ConstantIndex = 0; ConstantIndex < CBDesc.Variables; ConstantIndex++)
126           Объявляет — ID3D1xShaderReflectionVariable* Variable = ConstantBuffer->GetVariableByIndex(ConstantIndex);
128           Объявляет — D3D1x_SHADER_VARIABLE_DESC VariableDesc{};
129           Вызывает Variable->GetDesc(&VariableDesc)
131           Если (VariableDesc.uFlags & D3D_SVF_USED)
133             Объявляет — const FString VariableName(VariableDesc.Name);
135             Вызывает AddUnboundShaderParameterError( Input, ShaderParameterParser, VariableName, Output)
143       Иначе
146         Цикл — for (uint32 ConstantIndex = 0; ConstantIndex < CBDesc.Variables; ConstantIndex++)
148           Объявляет — ID3D1xShaderReflectionVariable* Variable = ConstantBuffer->GetVariableByIndex(ConstantIndex);
150           Объявляет — D3D1x_SHADER_VARIABLE_DESC VariableDesc{};
151           Вызывает Variable->GetDesc(&VariableDesc)
153           Если (VariableDesc.uFlags & D3D_SVF_USED)
155             Объявляет — const FString VariableName(VariableDesc.Name);
157             Вызывает HandleReflectedGlobalConstantBufferMember( Input, ShaderParameterParser, VariableName, CBIndex, VariableDesc.StartOffset, VariableDesc.Size, Output )
167             Записывает в CompileData.bGlobalUniformBufferUsed значение true
168             Записывает в CompileData.UsedUniformBufferSlots[CBIndex] значение true
173     Иначе
173       Если (bRootConstantsCB)
178       Иначе
178         Если (bIsRootCB && Input.ShouldUseStableConstantBuffer())
180           Если (CBIndex == FShaderParametersMetadata::kRootCBufferBindingIndex)
182             Объявляет — int32 ConstantBufferSize = 0;
185             Цикл — for (uint32 ConstantIndex = 0; ConstantIndex < CBDesc.Variables; ConstantIndex++)
187               Объявляет — ID3D1xShaderReflectionVariable* Variable = ConstantBuffer->GetVariableByIndex(ConstantIndex);
189               Объявляет — D3D1x_SHADER_VARIABLE_DESC VariableDesc{};
190               Вызывает Variable->GetDesc(&VariableDesc)
192               Если (VariableDesc.uFlags & D3D_SVF_USED)
194                 Объявляет — const FString VariableName(VariableDesc.Name);
196                 Вызывает HandleReflectedRootConstantBufferMember( Input, ShaderParameterParser, VariableName, VariableDesc.StartOffset, VariableDesc.Size, Output )
205                 Записывает в ConstantBufferSize значение FMath::Max<int32>(ConstantBufferSize, VariableDesc.StartOffset + VariableDesc.Size)
209             Если (ConstantBufferSize > 0)
211               Вызывает HandleReflectedRootConstantBuffer(ConstantBufferSize, Output)
213               Записывает в CompileData.bGlobalUniformBufferUsed значение true
214               Записывает в CompileData.UsedUniformBufferSlots[CBIndex] значение true
217           Иначе
219             Вызывает Output.AddErrorf( TEXT("Error: %s is expected to always be in the API slot %d, but is actually in slot %d."), FShaderParametersMetadata::kRootUniformBufferBindingName, FShaderParametersMetadata::kRootCBufferBindingIndex, CBIndex )
225             Записывает в Output.bSucceeded значение false
228         Иначе
231           Вызывает AddShaderValidationUBSize(CBIndex, CBDesc.Size, Output)
232           Вызывает HandleReflectedUniformBuffer(Input, ConstantBufferName, CBIndex, Output)
234           Записывает в CompileData.UsedUniformBufferSlots[CBIndex] значение true
236           Объявляет — const EUniformBufferMemberReflectionReason Reason = ShouldReflectUniformBufferMembers(Input, ConstantBufferName);
237           Если (Reason != EUniformBufferMemberReflectionReason::None)
239             Цикл — for (uint32 ConstantIndex = 0; ConstantIndex < CBDesc.Variables; ConstantIndex++)
241               Объявляет — ID3D1xShaderReflectionVariable* Variable = ConstantBuffer->GetVariableByIndex(ConstantIndex);
243               Объявляет — D3D1x_SHADER_VARIABLE_DESC VariableDesc{};
244               Вызывает Variable->GetDesc(&VariableDesc)
246               Если (VariableDesc.uFlags & D3D_SVF_USED)
248                 Объявляет — const FString VariableName(VariableDesc.Name);
250                 Вызывает HandleReflectedUniformBufferConstantBufferMember( Input, Reason, ConstantBufferName, CBIndex, VariableName, VariableDesc.StartOffset, VariableDesc.Size, Output )
265     Если (CompileData.UniformBufferNames.Num() <= (int32)CBIndex)
267       Вызывает CompileData.UniformBufferNames.AddDefaulted(CBIndex - CompileData.UniformBufferNames.Num() + 1)
269     Записывает в CompileData.UniformBufferNames[CBIndex] значение UE::ShaderCompilerCommon::RemoveConstantBufferPrefix(ConstantBufferName)
271     Записывает в CompileData.NumCBs значение FMath::Max(CompileData.NumCBs, BindDesc.BindPoint + BindDesc.BindCount)
273   Иначе
273     Если (BindDesc.Type == D3D_SIT_TEXTURE || BindDesc.Type == D3D_SIT_SAMPLER)
275       Вызывает check(BindDesc.BindCount == 1)
278       Объявляет — const bool bIsAMDTexExtension = (FCStringAnsi::Strcmp(BindDesc.Name, "AmdDxExtShaderIntrinsicsResource") == 0);
279       Объявляет — const bool bIsAMDSmpExtension = (FCStringAnsi::Strcmp(BindDesc.Name, "AmdDxExtShaderIntrinsicsSamplerState") == 0);
280       Объявляет — const bool bIsVendorParameter = bIsAMDTexExtension || bIsAMDSmpExtension;
282       Объявляет — const uint32 BindCount = 1;
283       Объявляет — const EShaderParameterType ParameterType = (BindDesc.Type == D3D_SIT_SAMPLER) ? EShaderParameterType::Sampler : EShaderParameterType::SRV;
285       Если (bIsVendorParameter)
287         Вызывает CompileData.VendorExtensions.Emplace(EGpuVendorId::Amd, 0, BindDesc.BindPoint, BindCount, ParameterType)
289       Иначе
289         Если (ParameterType == EShaderParameterType::Sampler)
291           Вызывает HandleReflectedShaderSampler(BindDescName, BindDesc.BindPoint, Output)
292           Записывает в CompileData.NumSamplers значение FMath::Max(CompileData.NumSamplers, BindDesc.BindPoint + BindCount)
294         Иначе
296           Объявляет — EShaderCodeResourceBindingType ResourceBindingType = D3DBindDescToShaderCodeResourceBinding(BindDesc);
297           Вызывает AddShaderValidationSRVType(BindDesc.BindPoint, ResourceBindingType, Output)
299           Вызывает HandleReflectedShaderResource(BindDescName, BindDesc.BindPoint, Output)
300           Записывает в CompileData.NumSRVs значение FMath::Max(CompileData.NumSRVs, BindDesc.BindPoint + BindCount)
303     Иначе
303       Если (BindDesc.Type == D3D_SIT_UAV_RWTYPED || BindDesc.Type == D3D_SIT_UAV_RWSTRUCTURED || BindDesc.Type == D3D_SIT_UAV_RWBYTEADDRESS || BindDesc.Type == D3D_SIT_UAV_RWSTRUCTURED_WITH_COUNTER || BindDesc.Type == D3D_SIT_UAV_APPEND_STRUCTURED)
307         Вызывает check(BindDesc.BindCount == 1)
310         Объявляет — const bool bIsNVExtension = (FCStringAnsi::Strcmp(BindDesc.Name, "g_NvidiaExt") == 0);
313         Объявляет — const bool bIsIntelExtension = (FCStringAnsi::Strcmp(BindDesc.Name, "g_IntelExt") == 0);
316         Объявляет — const bool bIsAMDExtensionDX11 = (FCStringAnsi::Strcmp(BindDesc.Name, "AmdDxExtShaderIntrinsicsUAV") == 0);
319         Объявляет — const bool bIsAMDExtensionDX12 = (FCStringAnsi::Strcmp(BindDesc.Name, "AmdExtD3DShaderIntrinsicsUAV") == 0);
321         Объявляет — const bool bIsVendorParameter = bIsNVExtension || bIsIntelExtension || bIsAMDExtensionDX11 || bIsAMDExtensionDX12;
324         Объявляет — const bool bIsDiagnosticBufferParameter = (FCStringAnsi::Strcmp(BindDesc.Name, "UEDiagnosticBuffer") == 0);
326         Объявляет — const uint32 BindCount = 1;
327         Если (bIsVendorParameter)
329           Объявляет — const EGpuVendorId VendorId = bIsNVExtension ? EGpuVendorId::Nvidia : (bIsAMDExtensionDX11 || bIsAMDExtensionDX12) ? EGpuVendorId::Amd : bIsIntelExtension ? EGpuVendorId::Intel : EGpuVendorId::Unknown;
338           Объявляет — const bool bIsOptional = bIsNVExtension;
340           Вызывает CompileData.VendorExtensions.Emplace(VendorId, 0, BindDesc.BindPoint, BindCount, EShaderParameterType::UAV, bIsOptional)
342         Иначе
342           Если (bIsDiagnosticBufferParameter)
344             Записывает в CompileData.bDiagnosticBufferUsed значение true
346           Иначе
348             Объявляет — EShaderCodeResourceBindingType ResourceBindingType = D3DBindDescToShaderCodeResourceBinding(BindDesc);
349             Вызывает AddShaderValidationUAVType(BindDesc.BindPoint, ResourceBindingType, Output)
351             Вызывает HandleReflectedShaderUAV(BindDescName, BindDesc.BindPoint, Output)
352             Записывает в CompileData.NumUAVs значение FMath::Max(CompileData.NumUAVs, BindDesc.BindPoint + BindCount)
355       Иначе
355         Если (BindDesc.Type == D3D_SIT_STRUCTURED || BindDesc.Type == D3D_SIT_BYTEADDRESS)
357           Вызывает check(BindDesc.BindCount == 1)
359           Объявляет — EShaderCodeResourceBindingType ResourceBindingType = D3DBindDescToShaderCodeResourceBinding(BindDesc);
360           Вызывает AddShaderValidationSRVType(BindDesc.BindPoint, ResourceBindingType, Output)
362           Вызывает HandleReflectedShaderResource(BindDescName, BindDesc.BindPoint, Output)
366           Если (BindDesc.Type == D3D_SIT_STRUCTURED)
368             Вызывает UpdateStructuredBufferStride(Input, BindDescName, BindDesc.BindPoint, BindDesc.NumSamples, Output)
371           Записывает в CompileData.NumSRVs значение FMath::Max(CompileData.NumSRVs, BindDesc.BindPoint + 1)
373         Иначе
373           Если (BindDesc.Type == D3D_SIT_RTACCELERATIONSTRUCTURE)
376             Вызывает check(BindDesc.BindCount == 1)
378             Объявляет — EShaderCodeResourceBindingType ResourceBindingType = D3DBindDescToShaderCodeResourceBinding(BindDesc);
379             Вызывает AddShaderValidationSRVType(BindDesc.BindPoint, ResourceBindingType, Output)
381             Вызывает HandleReflectedShaderResource(BindDescName, BindDesc.BindPoint, Output)
382             Записывает в CompileData.NumSRVs значение FMath::Max(CompileData.NumSRVs, BindDesc.BindPoint + 1)
386 Записывает в CompileData.NumInstructions значение ShaderDesc.InstructionCount
```

<a id="sym-994628"></a>

## ValidateResourceCounts

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.inl, строка 393 · function

```
bool ValidateResourceCounts(const FD3DShaderCompileData & CompileData,TArray<FShaderCompilerError> & OutErrors)
```

AST · строки 393–426

```
395 Объявляет — const bool bTooManySRVs = !CompileData.bBindlessEnabled && CompileData.NumSRVs > CompileData.MaxSRVs;
396 Объявляет — const bool bTooManyUAVs = !CompileData.bBindlessEnabled && CompileData.NumUAVs > CompileData.MaxUAVs;
397 Объявляет — const bool bTooManySamplers = !CompileData.bBindlessEnabled && CompileData.NumSamplers > CompileData.MaxSamplers;
398 Объявляет — const bool bTooManyCBs = CompileData.NumCBs > CompileData.MaxCBs;
400 Если (bTooManySRVs || bTooManySamplers || bTooManyUAVs || bTooManyCBs)
402   Если (bTooManySRVs)
404     Вызывает OutErrors.Add(FString::Printf(TEXT("Shader is using too many SRVs: %d (only %d supported)"), CompileData.NumSRVs, CompileData.MaxSRVs))
407   Если (bTooManySamplers)
409     Вызывает OutErrors.Add(FString::Printf(TEXT("Shader is using too many Samplers: %d (only %d supported)"), CompileData.NumSamplers, CompileData.MaxSamplers))
412   Если (bTooManyUAVs)
414     Вызывает OutErrors.Add(FString::Printf(TEXT("Shader is using too many UAVs: %d (only %d supported)"), CompileData.NumUAVs, CompileData.MaxUAVs))
417   Если (bTooManyCBs)
419     Вызывает OutErrors.Add(FString::Printf(TEXT("Shader is using too many Constant Buffers: %d (only %d supported)"), CompileData.NumCBs, CompileData.MaxCBs))
422   Возвращает false
425 Возвращает true
```

<a id="sym-994629"></a>

## InitPackedResourceCounts

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.inl, строка 428 · function

```
FShaderCodePackedResourceCounts InitPackedResourceCounts(const FD3DShaderCompileData & CompileData)
```

AST · строки 428–454

```
430 Объявляет — FShaderCodePackedResourceCounts PackedResourceCounts{};
432 Если (CompileData.bGlobalUniformBufferUsed)
434   Вызывает EnumAddFlags(PackedResourceCounts.UsageFlags, EShaderResourceUsageFlags::GlobalUniformBuffer)
437 Если (CompileData.bBindlessEnabled)
439   Вызывает EnumAddFlags(PackedResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessResources)
440   Вызывает EnumAddFlags(PackedResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessSamplers)
443 Если (CompileData.bDiagnosticBufferUsed)
445   Вызывает EnumAddFlags(PackedResourceCounts.UsageFlags, EShaderResourceUsageFlags::DiagnosticBuffer)
448 Записывает в PackedResourceCounts.NumSamplers значение static_cast<uint8>(CompileData.NumSamplers)
449 Записывает в PackedResourceCounts.NumSRVs значение static_cast<uint8>(CompileData.NumSRVs)
450 Записывает в PackedResourceCounts.NumCBs значение static_cast<uint8>(CompileData.NumCBs)
451 Записывает в PackedResourceCounts.NumUAVs значение static_cast<uint8>(CompileData.NumUAVs)
453 Возвращает PackedResourceCounts
```

<a id="sym-994630"></a>

## GenerateFinalOutput

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.inl, строка 457 · function

```
void GenerateFinalOutput(TRefCountPtr<TBlob> & CompressedData,const FShaderCompilerInput & Input,ED3DShaderModel ShaderModel,bool bProcessingSecondTime,FD3DShaderCompileData & CompileData,const FShaderCodePackedResourceCounts & PackedResourceCounts,FShaderCompilerOutput & Output,TFunction<void (FMemoryWriter &)> PostSRTWriterCallback,TFunction<void (FShaderCode &)> AddOptionalDataCallback)
```

AST · строки 457–596

```
468 Объявляет — const uint32 NumBindlessResources = CompileData.bBindlessEnabled ? Output.ParameterMap.CountParametersOfType(EShaderParameterType::BindlessSRV) : 0;
469 Объявляет — const uint32 NumBindlessSamplers = CompileData.bBindlessEnabled ? Output.ParameterMap.CountParametersOfType(EShaderParameterType::BindlessSampler) : 0;
472 Объявляет — FShaderResourceTable SRT;
474 Объявляет — TArray<uint8> UniformBufferNameBytes;
478 Объявляет — FShaderCompilerResourceTable GenericSRT;
479 Вызывает BuildResourceTableMapping(Input.Environment.ResourceTableMap, Input.Environment.UniformBufferMap, CompileData.UsedUniformBufferSlots, Output.ParameterMap, GenericSRT)
482 Если (Input.Target.Frequency != SF_RayGen)
484   Вызывает CullGlobalUniformBuffers(Input.Environment.UniformBufferMap, Output.ParameterMap)
487 Если (CompileData.UniformBufferNames.Num() < GenericSRT.ResourceTableLayoutHashes.Num())
489   Вызывает CompileData.UniformBufferNames.AddDefaulted(GenericSRT.ResourceTableLayoutHashes.Num() - CompileData.UniformBufferNames.Num())
492 Цикл — for (int32 Index = 0; Index < GenericSRT.ResourceTableLayoutHashes.Num(); ++Index)
494   Если (GenericSRT.ResourceTableLayoutHashes[Index] != 0 && CompileData.UniformBufferNames[Index].Len() == 0)
496     Перебор — for (const auto& KeyValue : Input.Environment.UniformBufferMap)
498       Объявляет — const FUniformBufferEntry& UniformBufferEntry = KeyValue.Value;
500       Если (UniformBufferEntry.LayoutHash == GenericSRT.ResourceTableLayoutHashes[Index])
502         Записывает в CompileData.UniformBufferNames[Index] значение KeyValue.Key
503         Выходит из ближайшего цикла или switch — break;
509 Объявляет — FMemoryWriter UniformBufferNameWriter(UniformBufferNameBytes);
510 Операция — UniformBufferNameWriter << CompileData.UniformBufferNames
512 Вызывает UE::ShaderCompilerCommon::BuildShaderResourceTable(GenericSRT, SRT)
515 Если (Input.Environment.CompilerFlags.Contains(CFLAG_ForceRemoveUnusedInterpolators) && Input.Target.Frequency == SF_Pixel && Input.bCompilingForShaderPipeline && bProcessingSecondTime)
517   Записывает в Output.bSupportsQueryingUsedAttributes значение true
518   Записывает в Output.UsedAttributes значение CompileData.ShaderInputs
522 Объявляет — FMemoryWriter Ar(Output.ShaderCode.GetWriteAccess(), true);
523 Операция — Ar << SRT
525 Вызывает PostSRTWriterCallback(Ar)
527 Вызывает Ar.Serialize(CompressedData->GetBufferPointer(), CompressedData->GetBufferSize())
531 Вызывает Output.ShaderCode.AddOptionalData(PackedResourceCounts)
532 Вызывает Output.ShaderCode.AddOptionalData(FShaderCodeUniformBuffers::Key, UniformBufferNameBytes.GetData(), UniformBufferNameBytes.Num())
533 Вызывает AddOptionalDataCallback(Output.ShaderCode)
538 Объявляет — uint32 ShaderBindingLayoutHash = Input.Environment.RHIShaderBindingLayout.GetHash();
540 Объявляет — TArray<uint8> WriterBytes;
541 Объявляет — FMemoryWriter Writer(WriterBytes);
542 Операция — Writer << ShaderBindingLayoutHash
543 Если (WriterBytes.Num() > 0)
545   Вызывает Output.ShaderCode.AddOptionalData(FShaderCodeShaderResourceTableDataDesc::Key, WriterBytes.GetData(), WriterBytes.Num())
550 Если (CompileData.VendorExtensions.Num() > 0)
552   Объявляет — TArray<uint8> WriterBytes;
553   Объявляет — FMemoryWriter Writer(WriterBytes);
554   Операция — Writer << CompileData.VendorExtensions
555   Если (WriterBytes.Num() > 0)
557     Вызывает Output.ShaderCode.AddOptionalData(FShaderCodeVendorExtension::Key, WriterBytes.GetData(), WriterBytes.Num())
561 Если (Input.Environment.CompilerFlags.Contains(CFLAG_ExtraShaderData))
563   Вызывает Output.ShaderCode.AddOptionalData(FShaderCodeName::Key, TCHAR_TO_UTF8(*Input.GenerateShaderName()))
566 Вызывает Output.SerializeShaderCodeValidation()
567 Вызывает Output.SerializeShaderDiagnosticData()
570 Записывает в Output.NumInstructions значение CompileData.NumInstructions
572 Записывает в Output.NumTextureSamplers значение PackedResourceCounts.NumSamplers
575 Записывает в Output.Target значение Input.Target
579 Если (CompileData.bBindlessEnabled)
581   Вызывает Output.AddStatistic<uint32>(TEXT("Bindless Resources"), NumBindlessResources)
582   Вызывает Output.AddStatistic<uint32>(TEXT("Bindless Samplers"), NumBindlessSamplers)
584 Иначе
586   Вызывает Output.AddStatistic<uint32>(TEXT("Resources Used"), CompileData.NumSRVs)
587   Вызывает Output.AddStatistic<uint32>(TEXT("Resource Limit"), CompileData.MaxSRVs)
589   Вызывает Output.AddStatistic<uint32>(TEXT("RW Resources Used"), CompileData.NumUAVs)
590   Вызывает Output.AddStatistic<uint32>(TEXT("RW Resource Limit"), CompileData.MaxUAVs)
592   Вызывает Output.AddStatistic<uint32>(TEXT("Samplers Used"), CompileData.NumSamplers)
593   Вызывает Output.AddStatistic<uint32>(TEXT("Sampler Limit"), CompileData.MaxSamplers)
```

<a id="sym-994631"></a>

## RemoveUnusedInterpolators

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompiler.inl, строка 616 · function

```
bool RemoveUnusedInterpolators(const FShaderCompilerInput & Input,const FString & PreprocessedShaderSource,const FString & EntryPointName,const FShaderParameterParser & ShaderParameterParser,const TCHAR * ShaderProfile,const ED3DShaderModel ShaderModel,const bool bProcessingSecondTime,FD3DShaderCompileData & CompileData,TRefCountPtr<ID3D1xShaderReflection> Reflector,TShaderCompileLambdaType ShaderCompileLambda,FShaderCompilerOutput & Output,bool & CompileResult)
```

AST · строки 616–751

```
630 Если (Input.Target.Frequency == SF_Pixel)
632   Если (Reflector)
635     Объявляет — D3D1x_SHADER_DESC ShaderDesc;
636     Вызывает Reflector->GetDesc(&ShaderDesc)
638     Объявляет — bool bFoundUnused = false;
639     Цикл — for (uint32 Index = 0; Index < ShaderDesc.InputParameters; ++Index)
643       Объявляет — D3D1x_SIGNATURE_PARAMETER_DESC ParamDescs[3];
644       Объявляет — D3D1x_SIGNATURE_PARAMETER_DESC& ParamDesc = ParamDescs[1];
645       Вызывает Reflector->GetInputParameterDesc(Index, &ParamDesc)
646       Если (ParamDesc.SystemValueType == D3D_NAME_UNDEFINED)
648         Если (ParamDesc.ReadWriteMask != 0)
650           Объявляет — FString SemanticName(ParamDesc.SemanticName);
652           Вызывает CompileData.ShaderInputs.AddUnique(SemanticName)
655           Объявляет — FString SemanticIndexName = FString::Printf(TEXT("%s%d"), *SemanticName, ParamDesc.SemanticIndex);
656           Вызывает CompileData.ShaderInputs.AddUnique(SemanticIndexName)
659           Вызывает CompileData.ShaderInputs.AddUnique(SemanticName + TEXT("_centroid"))
660           Вызывает CompileData.ShaderInputs.AddUnique(SemanticIndexName + TEXT("_centroid"))
662         Иначе
664           Записывает в bFoundUnused значение true
667       Иначе
672         Вызывает CompileData.ShaderInputs.AddUnique(FString(ParamDesc.SemanticName))
677     Если (LambdaPlatform == ShaderCompilerType::DXC)
684       Вызывает CompileData.ShaderInputs.AddUnique(TEXT("SV_Coverage"))
687     Если (Input.Environment.CompilerFlags.Contains(CFLAG_ForceRemoveUnusedInterpolators) && Input.bCompilingForShaderPipeline && bFoundUnused && !bProcessingSecondTime)
696       Объявляет — const FShaderCompilerOutput OriginalOutput = Output;
697       Объявляет — const int kMaxReasonableAttempts = 64;
698       Цикл — for (int32 Attempt = 0; Attempt < kMaxReasonableAttempts; ++Attempt)
700         Если (UE::ShaderCompilerCommon::RemoveUnusedInputs(Input, Output, PreprocessedShaderSource, Input.EntryPointName, CompileData.ShaderInputs))
702           Записывает в CompileResult значение ShaderCompileLambda(Input, Output.ModifiedShaderSource, Output.ModifiedEntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, true, Output)
703           Если (!CompileResult)
706             Возвращает true
710           Если (Output.UsedAttributes.Num() == CompileData.ShaderInputs.Num())
712             Возвращает true
716           Если (Output.UsedAttributes.Num() > CompileData.ShaderInputs.Num())
718             Вызывает UE_LOGF(LogD3DShaderCompiler, Warning, "Second pass had more used attributes (%d) than first pass (%d)", Output.UsedAttributes.Num(), CompileData.ShaderInputs.Num())
719             Объявляет — FShaderCompilerError NewError(FString::Printf(TEXT("Second pass had more used attributes (%d) than first pass (%d)"), Output.UsedAttributes.Num(), CompileData.ShaderInputs.Num()));
720             Записывает в Output значение OriginalOutput
721             Вызывает Output.Errors.Emplace(MoveTemp(NewError))
722             Выходит из ближайшего цикла или switch — break;
726           Если (Attempt >= kMaxReasonableAttempts - 1)
728             Вызывает UE_LOGF(LogD3DShaderCompiler, Warning, "Unable to determine unused inputs after %d attempts (last number of used attributes: %d, previous step:%d)!", Attempt + 1, Output.UsedAttributes.Num(), CompileData.ShaderInputs.Num())
732             Объявляет — FShaderCompilerError NewError(FString::Printf(TEXT("Unable to determine unused inputs after %d attempts (last number of used attributes: %d, previous step:%d)!"), Attempt + 1, Output.UsedAttributes.Num(), CompileData.ShaderInputs.Num()));
736             Записывает в Output значение OriginalOutput
737             Вызывает Output.Errors.Emplace(MoveTemp(NewError))
738             Выходит из ближайшего цикла или switch — break;
741           Записывает в CompileData.ShaderInputs значение Output.UsedAttributes
742           Записывает в Output значение OriginalOutput
750 Возвращает false
```

<a id="sym-994632"></a>

## IsGlobalConstantBufferSupported

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 50 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END bool IsGlobalConstantBufferSupported(const FShaderTarget & Target)
```

AST · строки 50–62

```
52 Выбор ветви — switch (Target.Frequency)
54   Ветка SF_RayGen
55   Ветка SF_RayMiss
56   Ветка SF_RayCallable
58     Возвращает false
59   Ветка default
60     Возвращает true
```

<a id="sym-994633"></a>

## DxcErrorCodeToString

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 66 · function

```
const TCHAR * DxcErrorCodeToString(HRESULT Code)
```

AST · строки 66–103

```
68 Операция — #define SWITCHCASE_TO_STRING(VALUE) case VALUE: return TEXT(#VALUE)
69 Выбор ветви — switch (Code)
71   Вызывает SWITCHCASE_TO_STRING( DXC_E_OVERLAPPING_SEMANTICS )
72   Вызывает SWITCHCASE_TO_STRING( DXC_E_MULTIPLE_DEPTH_SEMANTICS )
73   Вызывает SWITCHCASE_TO_STRING( DXC_E_INPUT_FILE_TOO_LARGE )
74   Вызывает SWITCHCASE_TO_STRING( DXC_E_INCORRECT_DXBC )
75   Вызывает SWITCHCASE_TO_STRING( DXC_E_ERROR_PARSING_DXBC_BYTECODE )
76   Вызывает SWITCHCASE_TO_STRING( DXC_E_DATA_TOO_LARGE )
77   Вызывает SWITCHCASE_TO_STRING( DXC_E_INCOMPATIBLE_CONVERTER_OPTIONS)
78   Вызывает SWITCHCASE_TO_STRING( DXC_E_IRREDUCIBLE_CFG )
79   Вызывает SWITCHCASE_TO_STRING( DXC_E_IR_VERIFICATION_FAILED )
80   Вызывает SWITCHCASE_TO_STRING( DXC_E_SCOPE_NESTED_FAILED )
81   Вызывает SWITCHCASE_TO_STRING( DXC_E_NOT_SUPPORTED )
82   Вызывает SWITCHCASE_TO_STRING( DXC_E_STRING_ENCODING_FAILED )
83   Вызывает SWITCHCASE_TO_STRING( DXC_E_CONTAINER_INVALID )
84   Вызывает SWITCHCASE_TO_STRING( DXC_E_CONTAINER_MISSING_DXIL )
85   Вызывает SWITCHCASE_TO_STRING( DXC_E_INCORRECT_DXIL_METADATA )
86   Вызывает SWITCHCASE_TO_STRING( DXC_E_INCORRECT_DDI_SIGNATURE )
87   Вызывает SWITCHCASE_TO_STRING( DXC_E_DUPLICATE_PART )
88   Вызывает SWITCHCASE_TO_STRING( DXC_E_MISSING_PART )
89   Вызывает SWITCHCASE_TO_STRING( DXC_E_MALFORMED_CONTAINER )
90   Вызывает SWITCHCASE_TO_STRING( DXC_E_INCORRECT_ROOT_SIGNATURE )
91   Вызывает SWITCHCASE_TO_STRING( DXC_E_CONTAINER_MISSING_DEBUG )
92   Вызывает SWITCHCASE_TO_STRING( DXC_E_MACRO_EXPANSION_FAILURE )
93   Вызывает SWITCHCASE_TO_STRING( DXC_E_OPTIMIZATION_FAILED )
94   Вызывает SWITCHCASE_TO_STRING( DXC_E_GENERAL_INTERNAL_ERROR )
95   Вызывает SWITCHCASE_TO_STRING( DXC_E_ABORT_COMPILATION_ERROR )
96   Вызывает SWITCHCASE_TO_STRING( DXC_E_EXTENSION_ERROR )
97   Вызывает SWITCHCASE_TO_STRING( DXC_E_LLVM_FATAL_ERROR )
98   Вызывает SWITCHCASE_TO_STRING( DXC_E_LLVM_UNREACHABLE )
99   Вызывает SWITCHCASE_TO_STRING( DXC_E_LLVM_CAST_ERROR )
101 Возвращает nullptr
102 Операция — #undef SWITCHCASE_TO_STRING
```

<a id="sym-994634"></a>

## LogFailedHRESULT

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 105 · function

```
void LogFailedHRESULT(const TCHAR * FailedExpressionStr,HRESULT Result)
```

AST · строки 105–124

```
107 Если (Result == E_OUTOFMEMORY)
109   Объявляет — const FString ErrorReport = FString::Printf(TEXT("%s failed: Result=0x%08x (E_OUTOFMEMORY)"), FailedExpressionStr, (uint32)Result);
110   Вызывает FSCWErrorCode::Report(FSCWErrorCode::OutOfMemory, ErrorReport)
111   Вызывает UE_LOGF(LogD3DShaderCompiler, Fatal, "%ls", *ErrorReport)
113 Иначе
113   Если (const TCHAR* ErrorCodeStr = DxcErrorCodeToString(Result))
115     Вызывает UE_LOGF(LogD3DShaderCompiler, Fatal, "%ls failed: Result=0x%08x (%ls)", FailedExpressionStr, Result, ErrorCodeStr)
117   Иначе
120     Объявляет — TCHAR ResultStr[4096] = {};
121     Вызывает FPlatformMisc::GetSystemErrorMessage(ResultStr, UE_ARRAY_COUNT(ResultStr), Result)
122     Вызывает UE_LOGF(LogD3DShaderCompiler, Fatal, "%ls failed: Result=0x%08x (%ls)", FailedExpressionStr, Result, ResultStr)
```

<a id="sym-994635"></a>

## FDxcArguments::FDxcArguments

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 151 · function

```
FDxcArguments::FDxcArguments(const FShaderCompilerInput & Input,const FString & InEntryPoint,const TCHAR * InShaderProfile,ED3DShaderModel ShaderModel,const FString & InExports)
```

AST · строки 151–280

```
158 Инициализирует — : ShaderProfile(InShaderProfile) , EntryPoint(InEntryPoint) , Exports(InExports) , BatchBaseFilename(FPaths::GetBaseFilename(Input.GetSourceFilename())) , DumpDebugInfoPath(Input.DumpDebugInfoPath) , bDump(Input.DumpDebugInfoEnabled())
165 Если (bDump)
167   Записывает в DumpDisasmFilename значение Input.DumpDebugInfoPath / TEXT("Output.d3dasm")
170 Объявляет — const bool bEnable16BitTypes = // 16bit types are SM6.2, so their support at runtime is guaranteed in SM6.6. (ShaderModel >= ED3DShaderModel::SM6_6 && Input.Environment.CompilerFlags.Contains(CFLAG_AllowRealTypes)) // Enable 16bit_types to reduce DXIL size (compiler bug - will be fixed) || Input.IsRayTracingShader();
177 Объявляет — const bool bHlslVersion2021 = Input.Environment.CompilerFlags.Contains(CFLAG_HLSL2021);
178 Если (bHlslVersion2021)
180   Вызывает ExtraArguments.Add(TEXT("-HV"))
181   Вызывает ExtraArguments.Add(TEXT("2021"))
183 Иначе
185   Вызывает ExtraArguments.Add(TEXT("-HV"))
186   Вызывает ExtraArguments.Add(TEXT("2018"))
190 Вызывает ExtraArguments.Add(TEXT("-Zpr"))
192 Если (Input.Environment.CompilerFlags.Contains(CFLAG_SkipValidation))
194   Вызывает ExtraArguments.Add(TEXT("-Vd"))
197 Если (Input.Environment.CompilerFlags.Contains(CFLAG_Debug) || Input.Environment.CompilerFlags.Contains(CFLAG_SkipOptimizationsDXC))
199   Вызывает ExtraArguments.Add(TEXT("-Od"))
201 Иначе
201   Если (Input.Environment.CompilerFlags.Contains(CFLAG_StandardOptimization))
203     Вызывает ExtraArguments.Add(TEXT("-O1"))
205   Иначе
207     Вызывает ExtraArguments.Add(TEXT("-O3"))
210 Если (Input.Environment.CompilerFlags.Contains(CFLAG_PreferFlowControl))
212   Вызывает ExtraArguments.Add(TEXT("-Gfp"))
215 Если (Input.Environment.CompilerFlags.Contains(CFLAG_AvoidFlowControl))
217   Вызывает ExtraArguments.Add(TEXT("-Gfa"))
220 Если (Input.Environment.CompilerFlags.Contains(CFLAG_WarningsAsErrors))
222   Вызывает ExtraArguments.Add(TEXT("-WX"))
225 Объявляет — const uint32 AutoBindingSpace = GetAutoBindingSpace(Input.Target);
227 Вызывает ExtraArguments.Add(TEXT("-auto-binding-space"))
228 Вызывает ExtraArguments.Add(FString::Printf(TEXT("%d"), AutoBindingSpace))
231 Если (Exports.Len() > 0)
235   Вызывает ExtraArguments.Add(TEXT("-exports"))
236   Вызывает ExtraArguments.Add(Exports)
239 Если (bEnable16BitTypes)
241   Вызывает ExtraArguments.Add(TEXT("-enable-16bit-types"))
244 Если (Input.Environment.CompilerFlags.Contains(CFLAG_GenerateSymbols))
246   Если (Input.Environment.CompilerFlags.Contains(CFLAG_AllowUniqueSymbols))
249     Вызывает ExtraArguments.Add(TEXT("-Zss"))
251   Иначе
254     Вызывает ExtraArguments.Add(TEXT("-Zsb"))
258   Вызывает ExtraArguments.Add(TEXT("-Zi"))
261   Вызывает ExtraArguments.Add("-Qstrip_debug")
265 Вызывает ExtraArguments.Add(TEXT("-Wno-parentheses-equality"))
266 Вызывает ExtraArguments.Add(TEXT("-Wno-for-redefinition"))
270 Если (Input.IsBindlessEnabled())
272   Вызывает ExtraArguments.Add(TEXT("-Wno-ignored-attributes"))
276 Вызывает ExtraArguments.Add(TEXT("-disable-lifetime-markers"))
279 Записывает в bStripReflection значение !Input.Environment.CompilerFlags.Contains(CFLAG_ExtraShaderData)
```

<a id="sym-994636"></a>

## FDxcArguments::GetDumpDebugInfoPath

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 282 · function

```
FString FDxcArguments::GetDumpDebugInfoPath() const
```

AST · строки 282–285

```
284 Возвращает DumpDebugInfoPath
```

<a id="sym-994637"></a>

## FDxcArguments::ShouldDump

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 287 · function

```
bool FDxcArguments::ShouldDump() const
```

AST · строки 287–290

```
289 Возвращает bDump
```

<a id="sym-994638"></a>

## FDxcArguments::ShouldStripReflectionData

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 292 · function

```
bool FDxcArguments::ShouldStripReflectionData() const
```

AST · строки 292–295

```
294 Возвращает bStripReflection
```

<a id="sym-994639"></a>

## FDxcArguments::GetEntryPointName

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 297 · function

```
FString FDxcArguments::GetEntryPointName() const
```

AST · строки 297–300

```
299 Возвращает Exports.Len() > 0 ? FString(TEXT("")) : EntryPoint
```

<a id="sym-994640"></a>

## FDxcArguments::GetShaderProfile

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 302 · function

```
const FString & FDxcArguments::GetShaderProfile() const
```

Границы Ctags · строки 302–305

```
304 Возвращает ShaderProfile
```

<a id="sym-994641"></a>

## FDxcArguments::GetDumpDisassemblyFilename

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 307 · function

```
const FString & FDxcArguments::GetDumpDisassemblyFilename() const
```

Границы Ctags · строки 307–310

```
309 Возвращает DumpDisasmFilename
```

<a id="sym-994642"></a>

## FDxcArguments::GetCompilerArgsNoEntryNoProfileNoDisasm

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 312 · function

```
void FDxcArguments::GetCompilerArgsNoEntryNoProfileNoDisasm(TArray<const WCHAR * > & Out) const
```

AST · строки 312–318

```
314 Перебор — for (const FString& Entry : ExtraArguments)
316   Вызывает Out.Add(*Entry)
```

<a id="sym-994643"></a>

## FDxcArguments::GetCompilerArgs

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 320 · function

```
void FDxcArguments::GetCompilerArgs(TArray<const WCHAR * > & Out) const
```

AST · строки 320–331

```
322 Вызывает GetCompilerArgsNoEntryNoProfileNoDisasm(Out)
323 Если (Exports.Len() == 0)
325   Вызывает Out.Add(TEXT("-E"))
326   Вызывает Out.Add(*EntryPoint)
329 Вызывает Out.Add(TEXT("-T"))
330 Вызывает Out.Add(*ShaderProfile)
```

<a id="sym-994644"></a>

## FDxcArguments::GetBatchBaseFilename

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 333 · function

```
const FString & FDxcArguments::GetBatchBaseFilename() const
```

Границы Ctags · строки 333–336

```
335 Возвращает BatchBaseFilename
```

<a id="sym-994645"></a>

## FDxcArguments::GetBatchCommandLineString

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 338 · function

```
FString FDxcArguments::GetBatchCommandLineString() const
```

AST · строки 338–363

```
340 Объявляет — FString DXCCommandline;
341 Перебор — for (const FString& Entry : ExtraArguments)
343   Обновляет DXCCommandline операцией += с TEXT(" ")
344   Обновляет DXCCommandline операцией += с Entry
347 Обновляет DXCCommandline операцией += с TEXT(" -T ")
348 Обновляет DXCCommandline операцией += с ShaderProfile
350 Если (Exports.Len() == 0)
352   Обновляет DXCCommandline операцией += с TEXT(" -E ")
353   Обновляет DXCCommandline операцией += с EntryPoint
356 Обновляет DXCCommandline операцией += с TEXT(" -Fc ")
357 Обновляет DXCCommandline операцией += с BatchBaseFilename + TEXT(".d3dasm")
359 Обновляет DXCCommandline операцией += с TEXT(" -Fo ")
360 Обновляет DXCCommandline операцией += с BatchBaseFilename + TEXT(".dxil")
362 Возвращает DXCCommandline
```

<a id="sym-994646"></a>

## GetDxcDllHelper

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 367 · function

```
dxc::DxcDllSupport & GetDxcDllHelper()
```

Границы Ctags · строки 367–380

```
369 Операция — struct DxcDllHelper { DxcDllHelper() { VERIFYHRESULT(DxcDllSupport.Initialize()); } dxc::DxcDllSupport DxcDllSupport; }
378 Объявляет — static DxcDllHelper DllHelper;
379 Возвращает DllHelper.DxcDllSupport
```

<a id="sym-994647"></a>

## GetDxcDllHelper::DxcDllHelper::DxcDllHelper

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 371 · function

```
GetDxcDllHelper::DxcDllHelper::DxcDllHelper()
```

AST · строки 371–374

```
373 Вызывает VERIFYHRESULT(DxcDllSupport.Initialize())
```

<a id="sym-994648"></a>

## DxcBlobEncodingToFString

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 382 · function

```
FString DxcBlobEncodingToFString(TRefCountPtr<IDxcBlobEncoding> DxcBlob)
```

AST · строки 382–395

```
384 Объявляет — FString OutString;
385 Если (DxcBlob && DxcBlob->GetBufferSize())
387   Объявляет — ANSICHAR* Chars = new ANSICHAR[DxcBlob->GetBufferSize() + 1];
388   Вызывает FMemory::Memcpy(Chars, DxcBlob->GetBufferPointer(), DxcBlob->GetBufferSize())
389   Записывает в Chars[DxcBlob->GetBufferSize()] значение 0
390   Записывает в OutString значение Chars
391   Операция — delete[] Chars
394 Возвращает OutString
```

<a id="sym-994649"></a>

## HandleException

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 401 · function

```
int32 HandleException(LPEXCEPTION_POINTERS ExceptionInfo)
```

AST · строки 401–407

```
403 Объявляет — constexpr int32 NumStackFramesToIgnore = 1;
404 Записывает в GDxcStackTrace[0] значение 0
405 Вызывает FPlatformStackWalk::StackWalkAndDump(GDxcStackTrace, UE_ARRAY_COUNT(GDxcStackTrace), NumStackFramesToIgnore, nullptr)
406 Возвращает EXCEPTION_EXECUTE_HANDLER
```

<a id="sym-994650"></a>

## InnerDXCCompileWrapper

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 412 · function

```
HRESULT InnerDXCCompileWrapper(TRefCountPtr<IDxcCompiler3> & Compiler,TRefCountPtr<IDxcBlobEncoding> & TextBlob,LPCWSTR * Arguments,uint32 NumArguments,bool & bOutExceptionError,TRefCountPtr<IDxcResult> & OutCompileResult)
```

AST с фрагментами · строки 412–452

```
420 Записывает в bOutExceptionError значение false
421 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED && PLATFORM_WINDOWS
422   Фрагмент с неоднозначным синтаксисом — __try
425 Объявляет — DxcBuffer SourceBuffer = { 0 };
426 Записывает в SourceBuffer.Ptr значение TextBlob->GetBufferPointer()
427 Записывает в SourceBuffer.Size значение TextBlob->GetBufferSize()
428 Объявляет — BOOL bKnown = 0;
429 Объявляет — uint32 Encoding = 0;
430 Если (SUCCEEDED(TextBlob->GetEncoding(&bKnown, (uint32*)&Encoding)))
432   Если (bKnown)
434     Записывает в SourceBuffer.Encoding значение Encoding
437 Возвращает Compiler->Compile( &SourceBuffer, // source text to compile Arguments, // array of pointers to arguments NumArguments, // number of arguments nullptr, // user-provided interface to handle #include directives (optional) IID_PPV_ARGS(OutCompileResult.GetInitReference()) // compiler output status, buffer, and errors )
445 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED && PLATFORM_WINDOWS
446   Вложенное определение — __except (HandleException(GetExceptionInformation()))
```

<a id="sym-994651"></a>

## DXCCompileWrapper

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 454 · function

```
HRESULT DXCCompileWrapper(TRefCountPtr<IDxcCompiler3> & Compiler,TRefCountPtr<IDxcBlobEncoding> & TextBlob,const FDxcArguments & Arguments,TRefCountPtr<IDxcResult> & OutCompileResult)
```

AST · строки 454–492

```
460 Объявляет — bool bExceptionError = false;
462 Объявляет — TArray<const WCHAR*> CompilerArgs;
463 Вызывает Arguments.GetCompilerArgs(CompilerArgs)
466 Объявляет — FString AsmFilename = Arguments.GetBatchBaseFilename() + TEXT(".d3dasm");
467 Объявляет — FString DXILFilename = Arguments.GetBatchBaseFilename() + TEXT(".dxil");
468 Вызывает CompilerArgs.Add(TEXT(" -Fc "))
469 Вызывает CompilerArgs.Add(*AsmFilename)
470 Вызывает CompilerArgs.Add(TEXT(" -Fo "))
471 Вызывает CompilerArgs.Add(*DXILFilename)
473 Объявляет — HRESULT Result = InnerDXCCompileWrapper(Compiler, TextBlob, CompilerArgs.GetData(), CompilerArgs.Num(), bExceptionError, OutCompileResult);
476 Если (bExceptionError)
478   Вызывает FSCWErrorCode::Report(FSCWErrorCode::CrashInsidePlatformCompiler)
480   Объявляет — FString ErrorMsg = TEXT("Internal error or exception inside dxcompiler.dll\n");
481   Обновляет ErrorMsg операцией += с GDxcStackTrace
483   Вызывает FCString::Strcpy(GErrorExceptionDescription, *ErrorMsg)
485   Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED && PLATFORM_WINDOWS
487     Вызывает FPlatformMisc::RaiseException(EXCEPTION_EXECUTE_HANDLER)
491 Возвращает Result
```

<a id="sym-994652"></a>

## SaveDxcBlobToFile

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 494 · function

```
void SaveDxcBlobToFile(IDxcBlob * Blob,const FString & Filename)
```

AST · строки 494–500

```
496 Объявляет — const uint8* DxilData = (const uint8*)Blob->GetBufferPointer();
497 Объявляет — uint32 DxilSize = Blob->GetBufferSize();
498 Объявляет — TArrayView<const uint8> Contents(DxilData, DxilSize);
499 Вызывает FFileHelper::SaveArrayToFile(Contents, *Filename)
```

<a id="sym-994653"></a>

## DisassembleAndSave

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 502 · function

```
void DisassembleAndSave(TRefCountPtr<IDxcCompiler3> & Compiler,IDxcBlob * Dxil,const FString & DisasmFilename)
```

AST · строки 502–522

```
504 Объявляет — TRefCountPtr<IDxcResult> DisasmResult;
505 Объявляет — DxcBuffer DisasmBuffer = { 0 };
506 Записывает в DisasmBuffer.Size значение Dxil->GetBufferSize()
507 Записывает в DisasmBuffer.Ptr значение Dxil->GetBufferPointer()
508 Если (SUCCEEDED(Compiler->Disassemble(&DisasmBuffer, IID_PPV_ARGS(DisasmResult.GetInitReference()))))
510   Объявляет — HRESULT DisasmCodeResult;
511   Вызывает DisasmResult->GetStatus(&DisasmCodeResult)
512   Если (SUCCEEDED(DisasmCodeResult))
514     Вызывает checkf(DisasmResult->HasOutput(DXC_OUT_DISASSEMBLY), TEXT("Disasm part missing but container said it has one!"))
515     Объявляет — TRefCountPtr<IDxcBlobEncoding> DisasmBlob;
516     Объявляет — TRefCountPtr<IDxcBlobUtf16> Dummy;
517     Вызывает VERIFYHRESULT(DisasmResult->GetOutput(DXC_OUT_DISASSEMBLY, IID_PPV_ARGS(DisasmBlob.GetInitReference()), Dummy.GetInitReference()))
518     Объявляет — FString String = DxcBlobEncodingToFString(DisasmBlob);
519     Вызывает FFileHelper::SaveStringToFile(String, *DisasmFilename)
```

<a id="sym-994654"></a>

## RemoveReflectionData

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 524 · function

```
HRESULT RemoveReflectionData(dxc::DxcDllSupport & DxcDllHelper,TRefCountPtr<IDxcBlob> & Dxil)
```

AST · строки 524–552

```
526 Объявляет — TRefCountPtr<IDxcOperationResult> Result;
527 Объявляет — TRefCountPtr<IDxcContainerBuilder> Builder;
528 Объявляет — TRefCountPtr<IDxcBlob> StrippedDxil;
530 Вызывает VERIFYHRESULT(DxcDllHelper.CreateInstance2(UE::ShaderCompilerCommon::GetDxcMalloc(), CLSID_DxcContainerBuilder, Builder.GetInitReference()))
531 Вызывает VERIFYHRESULT(Builder->Load(Dxil))
533 Объявляет — HRESULT Res = Builder->RemovePart(DXC_PART_REFLECTION_DATA);
534 Если (FAILED(Res))
536   Возвращает Res
539 Записывает в Res значение Builder->SerializeContainer(Result.GetInitReference())
540 Если (FAILED(Res))
542   Возвращает Res
545 Записывает в Res значение Result->GetResult(StrippedDxil.GetInitReference())
546 Если (SUCCEEDED(Res))
548   Вызывает Dxil.SafeRelease()
549   Записывает в Dxil значение StrippedDxil
551 Возвращает Res
```

<a id="sym-994655"></a>

## D3DCompileToDxil

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 554 · function

```
HRESULT D3DCompileToDxil(const char * SourceText,const FDxcArguments & Arguments,TRefCountPtr<IDxcBlob> & OutDxilBlob,TRefCountPtr<IDxcBlob> & OutReflectionBlob,TRefCountPtr<IDxcBlobEncoding> & OutErrorBlob,TRefCountPtr<IDxcBlob> & OutPdbBlob,FString & OutPdbName,DxcShaderHash & OutHash)
```

AST · строки 554–637

```
557 Объявляет — dxc::DxcDllSupport& DxcDllHelper = GetDxcDllHelper();
559 Объявляет — TRefCountPtr<IDxcCompiler3> Compiler;
560 Вызывает VERIFYHRESULT(DxcDllHelper.CreateInstance2(UE::ShaderCompilerCommon::GetDxcMalloc(), CLSID_DxcCompiler, Compiler.GetInitReference()))
562 Объявляет — TRefCountPtr<IDxcLibrary> Library;
563 Вызывает VERIFYHRESULT(DxcDllHelper.CreateInstance2(UE::ShaderCompilerCommon::GetDxcMalloc(), CLSID_DxcLibrary, Library.GetInitReference()))
565 Объявляет — TRefCountPtr<IDxcBlobEncoding> TextBlob;
566 Вызывает VERIFYHRESULT(Library->CreateBlobWithEncodingFromPinned((LPBYTE)SourceText, FCStringAnsi::Strlen(SourceText), CP_UTF8, TextBlob.GetInitReference()))
568 Объявляет — TRefCountPtr<IDxcResult> CompileResult;
569 Вызывает VERIFYHRESULT(DXCCompileWrapper(Compiler, TextBlob, Arguments, CompileResult))
571 Если (!CompileResult.IsValid())
573   Возвращает E_FAIL
576 Объявляет — HRESULT CompileResultCode;
577 Вызывает CompileResult->GetStatus(&CompileResultCode)
578 Если (SUCCEEDED(CompileResultCode))
580   Объявляет — TRefCountPtr<IDxcBlobUtf16> ObjectCodeNameBlob;
581   Вызывает checkf(CompileResult->HasOutput(DXC_OUT_OBJECT), TEXT("No object code found!"))
582   Вызывает VERIFYHRESULT(CompileResult->GetOutput(DXC_OUT_OBJECT, IID_PPV_ARGS(OutDxilBlob.GetInitReference()), ObjectCodeNameBlob.GetInitReference()))
584   Объявляет — const bool bPostCompileSign = false;
585   Если (bPostCompileSign)
588     Объявляет — TRefCountPtr<IDxcValidator> Validator;
589     Вызывает VERIFYHRESULT(DxcDllHelper.CreateInstance2(UE::ShaderCompilerCommon::GetDxcMalloc(), CLSID_DxcValidator, Validator.GetInitReference()))
591     Ветка препроцессора — #if 0
592       Операция — struct FDxilMinimalHeader { uint32 FourCC; uint32 HashDigest[4]; }
598       Объявляет — FDxilMinimalHeader BeforeSignHeader = *reinterpret_cast<FDxilMinimalHeader*>(OutDxilBlob->GetBufferPointer());
599       Операция — (void)BeforeSignHeader
602     Объявляет — TRefCountPtr<IDxcOperationResult> ValidateResult;
603     Вызывает VERIFYHRESULT(Validator->Validate(OutDxilBlob.GetReference(), DxcValidatorFlags_InPlaceEdit, ValidateResult.GetInitReference()))
605     Ветка препроцессора — #if 0
606       Объявляет — FDxilMinimalHeader AfterSignHeader = *reinterpret_cast<FDxilMinimalHeader*>(OutDxilBlob->GetBufferPointer());
607       Операция — (void)AfterSignHeader
611   Объявляет — TRefCountPtr<IDxcBlobUtf16> ReflectionNameBlob;
612   Вызывает checkf(CompileResult->HasOutput(DXC_OUT_REFLECTION), TEXT("No reflection found!"))
613   Вызывает VERIFYHRESULT(CompileResult->GetOutput(DXC_OUT_REFLECTION, IID_PPV_ARGS(OutReflectionBlob.GetInitReference()), ReflectionNameBlob.GetInitReference()))
614   Вызывает RetrieveDebugNameAndBlob(CompileResult, OutPdbName, OutPdbBlob.GetInitReference(), OutHash)
616   Если (Arguments.ShouldDump())
619     Объявляет — const FString& DisasmFilename = Arguments.GetDumpDisassemblyFilename();
620     Вызывает check(DisasmFilename.Len() > 0)
621     Вызывает DisassembleAndSave(Compiler, OutDxilBlob, DisasmFilename)
624   Если (Arguments.ShouldStripReflectionData())
626     Объявляет — HRESULT ReflectionStripResult = RemoveReflectionData(DxcDllHelper, OutDxilBlob);
627     Если (FAILED(ReflectionStripResult))
629       Возвращает ReflectionStripResult
634 Вызывает CompileResult->GetErrorBuffer(OutErrorBlob.GetInitReference())
636 Возвращает CompileResultCode
```

<a id="sym-994656"></a>

## D3DCreateDXCCompileBatchFile

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 639 · function

```
FString D3DCreateDXCCompileBatchFile(const FDxcArguments & Args)
```

AST · строки 639–669

```
641 Объявляет — FString DxcPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir());
643 Записывает в DxcPath значение FPaths::Combine(DxcPath, TEXT("Binaries/ThirdParty/ShaderConductor/Win64"))
644 Вызывает FPaths::MakePlatformFilename(DxcPath)
646 Объявляет — FString DxcFilename = FPaths::Combine(DxcPath, TEXT("dxc.exe"));
647 Вызывает FPaths::MakePlatformFilename(DxcFilename)
649 Объявляет — const FString& BatchBaseFilename = Args.GetBatchBaseFilename();
650 Объявляет — const FString BatchCmdLineArgs = Args.GetBatchCommandLineString();
652 Возвращает FString::Printf( TEXT( "@ECHO OFF\n" "SET DXC=\"%s\"\n" "IF NOT EXIST %%DXC%% (\n" "\tECHO Couldn't find dxc.exe under \"%s\"\n" "\tGOTO :END\n" ")\n" "%%DXC%%%s %s.usf\n" ":END\n" "PAUSE\n" ), *DxcFilename, *DxcPath, *BatchCmdLineArgs, *BatchBaseFilename )
```

<a id="sym-994657"></a>

## IsCompatibleBinding

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 671 · function

```
bool IsCompatibleBinding(const D3D12_SHADER_INPUT_BIND_DESC & BindDesc,uint32 BindingSpace)
```

AST · строки 671–696

```
673 Объявляет — bool bIsCompatibleBinding = (BindDesc.Space == BindingSpace);
674 Если (!bIsCompatibleBinding)
676   Объявляет — const bool bIsAMDExtensionDX12 = (FCStringAnsi::Strcmp(BindDesc.Name, "AmdExtD3DShaderIntrinsicsUAV") == 0);
677   Записывает в bIsCompatibleBinding значение bIsAMDExtensionDX12 && (BindDesc.Space == AGS_DX12_SHADER_INSTRINSICS_SPACE_ID)
679 Если (!bIsCompatibleBinding)
681   Объявляет — const bool bIsNVExtension = (FCStringAnsi::Strcmp(BindDesc.Name, "g_NvidiaExt") == 0);
682   Записывает в bIsCompatibleBinding значение bIsNVExtension && (BindDesc.Space == UE_HLSL_SPACE_NV_SHADER_EXTN)
684 Если (!bIsCompatibleBinding)
686   Объявляет — const bool bIsUEDebugBuffer = (FCStringAnsi::Strcmp(BindDesc.Name, "UEDiagnosticBuffer") == 0);
687   Записывает в bIsCompatibleBinding значение bIsUEDebugBuffer && (BindDesc.Space == UE_HLSL_SPACE_DIAGNOSTIC)
689 Если (!bIsCompatibleBinding)
691   Объявляет — const bool bIsUERootConstants = (FCStringAnsi::Strcmp(BindDesc.Name, "UERootConstants") == 0);
692   Записывает в bIsCompatibleBinding значение bIsUERootConstants && (BindDesc.Space == UE_HLSL_SPACE_SHADER_ROOT_CONSTANTS)
695 Возвращает bIsCompatibleBinding
```

<a id="sym-994658"></a>

## CompileAndProcessD3DShaderDXC

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 699 · function

```
bool CompileAndProcessD3DShaderDXC(const FShaderCompilerInput & Input,const FString & PreprocessedShaderSource,const FString & EntryPointName,const FShaderParameterParser & ShaderParameterParser,const TCHAR * ShaderProfile,const ED3DShaderModel ShaderModel,const bool bProcessingSecondTime,FShaderCompilerOutput & Output)
```

AST · строки 699–1248

```
709 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileAndProcessD3DShaderDXC)
711 Объявляет — auto AnsiSourceFile = StringCast<ANSICHAR>(*PreprocessedShaderSource);
713 Объявляет — const bool bIsRayTracingShader = Input.IsRayTracingShader();
714 Объявляет — const bool bIsWorkGraphShader = Input.IsWorkGraphShader();
716 Объявляет — const uint32 AutoBindingSpace = GetAutoBindingSpace(Input.Target);
718 Объявляет — FString RayEntryPoint;
719 Объявляет — FString RayAnyHitEntryPoint;
720 Объявляет — FString RayIntersectionEntryPoint;
721 Объявляет — FString RayTracingExports;
723 Если (bIsRayTracingShader)
725   Вызывает UE::ShaderCompilerCommon::ParseRayTracingEntryPoint(Input.EntryPointName, RayEntryPoint, RayAnyHitEntryPoint, RayIntersectionEntryPoint)
727   Записывает в RayTracingExports значение RayEntryPoint
729   Если (!RayAnyHitEntryPoint.IsEmpty())
731     Обновляет RayTracingExports операцией += с TEXT(";")
732     Обновляет RayTracingExports операцией += с RayAnyHitEntryPoint
735   Если (!RayIntersectionEntryPoint.IsEmpty())
737     Обновляет RayTracingExports операцией += с TEXT(";")
738     Обновляет RayTracingExports операцией += с RayIntersectionEntryPoint
742 Объявляет — FDxcArguments Args ( Input, EntryPointName, ShaderProfile, ShaderModel, RayTracingExports );
751 Если (Args.ShouldDump())
753   Объявляет — const FString BatchFileContents = D3DCreateDXCCompileBatchFile(Args);
754   Вызывает FFileHelper::SaveStringToFile(BatchFileContents, *(Args.GetDumpDebugInfoPath() / TEXT("CompileDXC.bat")))
757 Объявляет — TRefCountPtr<IDxcBlob> ShaderBlob;
758 Объявляет — TRefCountPtr<IDxcBlob> ReflectionBlob;
759 Объявляет — TRefCountPtr<IDxcBlobEncoding> DxcErrorBlob;
760 Объявляет — TRefCountPtr<IDxcBlob> PdbBlob;
761 Объявляет — FString PdbName;
762 Объявляет — DxcShaderHash ShaderHash;
763 Объявляет — const HRESULT D3DCompileToDxilResult = D3DCompileToDxil(AnsiSourceFile.Get(), Args, ShaderBlob, ReflectionBlob, DxcErrorBlob, PdbBlob, PdbName, ShaderHash);
765 Вызывает Output.AddStatistic(UE::ShaderCompilerCommon::kPlatformHashStatName, BytesToHex(ShaderHash.HashDigest, sizeof(ShaderHash.HashDigest)), FGenericShaderStat::EFlags::Hidden)
768 Объявляет — bool bWriteSymbolsInfo = Input.Environment.CompilerFlags.Contains(CFLAG_GenerateSymbolsInfo);
769 Объявляет — bool bWriteSymbols = Input.Environment.CompilerFlags.Contains(CFLAG_GenerateSymbols);
770 Если ((bWriteSymbols || bWriteSymbolsInfo) && !PdbName.IsEmpty())
772   Вызывает check(!bWriteSymbols || (PdbBlob.IsValid() && (PdbBlob->GetBufferSize() > 0)))
773   Объявляет — FD3DShaderDebugData DebugData;
774   Объявляет — FD3DShaderDebugData::FFile& PdbFile = DebugData.Files.AddDefaulted_GetRef();
775   Записывает в PdbFile.Name значение PdbName
777   Если (bWriteSymbols)
779     Записывает в PdbFile.Contents значение MakeArrayViewFromBlob(PdbBlob)
782     Объявляет — FD3DShaderDebugData::FFile& DxilFile = DebugData.Files.AddDefaulted_GetRef();
783     Записывает в DxilFile.Name значение FPaths::ChangeExtension(PdbName, TEXT(".dxil"))
784     Записывает в DxilFile.Contents значение MakeArrayViewFromBlob(ShaderBlob)
787   Объявляет — FMemoryWriter Ar(Output.ShaderCode.GetSymbolWriteAccess());
788   Операция — Ar << DebugData
791 Если (DxcErrorBlob && DxcErrorBlob->GetBufferSize())
793   Объявляет — FAnsiStringView ErrorsString(static_cast<ANSICHAR*>(DxcErrorBlob->GetBufferPointer()), DxcErrorBlob->GetBufferSize());
794   Вызывает CrossCompiler::FShaderConductorContext::ConvertCompileErrors(ErrorsString, Output.Errors)
797 Если (SUCCEEDED(D3DCompileToDxilResult))
800   Объявляет — FD3DShaderCompileData CompileData;
801   Записывает в CompileData.bBindlessEnabled значение Input.IsBindlessEnabled()
803   Если (Input.IsBindlessEnabled())
805     Записывает в CompileData.MaxSamplers значение D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE
807   Иначе
807     Если (ShaderModel == ED3DShaderModel::SM6_6)
809       Записывает в CompileData.MaxSamplers значение 32
811     Иначе
813       Записывает в CompileData.MaxSamplers значение D3D12_COMMONSHADER_SAMPLER_REGISTER_COUNT
816   Если (Input.IsBindlessEnabled())
818     Записывает в CompileData.MaxSRVs значение D3D12_MAX_SHADER_VISIBLE_DESCRIPTOR_HEAP_SIZE_TIER_2
820   Иначе
822     Операция — static_assert(MAX_SRVS <= D3D12_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT);
823     Записывает в CompileData.MaxSRVs значение MAX_SRVS
825   Записывает в CompileData.MaxCBs значение MAX_CBS
826   Записывает в CompileData.MaxUAVs значение MAX_UAVS
828   Объявляет — uint64 ShaderRequiresFlags{};
830   Объявляет — dxc::DxcDllSupport& DxcDllHelper = GetDxcDllHelper();
831   Объявляет — TRefCountPtr<IDxcUtils> Utils;
832   Вызывает VERIFYHRESULT(DxcDllHelper.CreateInstance2(UE::ShaderCompilerCommon::GetDxcMalloc(), CLSID_DxcUtils, Utils.GetInitReference()))
833   Объявляет — DxcBuffer ReflBuffer = { 0 };
834   Записывает в ReflBuffer.Ptr значение ReflectionBlob->GetBufferPointer()
835   Записывает в ReflBuffer.Size значение ReflectionBlob->GetBufferSize()
837   Объявляет — bool bHasNoDerivativeOps = false;
839   Если ((Input.Target.GetFrequency() == SF_Compute || Input.Target.GetFrequency() == SF_WorkGraphComputeNode) && Input.Environment.CompilerFlags.Contains(CFLAG_CheckForDerivativeOps))
841     Объявляет — TRefCountPtr<IDxcContainerReflection> ContainerRefl;
842     Вызывает VERIFYHRESULT(DxcDllHelper.CreateInstance2(UE::ShaderCompilerCommon::GetDxcMalloc(), CLSID_DxcContainerReflection, ContainerRefl.GetInitReference()))
843     Вызывает VERIFYHRESULT(ContainerRefl->Load(ShaderBlob))
845     Объявляет — uint32 PartCount = 0;
846     Вызывает VERIFYHRESULT(ContainerRefl->GetPartCount(&PartCount))
848     Цикл — for (uint32 PartIndex = 0; PartIndex < PartCount; ++PartIndex)
850       Объявляет — uint32 PartKind;
851       Вызывает VERIFYHRESULT(ContainerRefl->GetPartKind(PartIndex, &PartKind))
853       Если (PartKind == DXC_PART_PRIVATE_DATA)
855         Операция — struct UE5CustomData { uint32_t FourCC; uint64_t Data; }
861         Объявляет — TRefCountPtr<IDxcBlob> UserPartBlob;
862         Вызывает ContainerRefl->GetPartContent(PartIndex, UserPartBlob.GetInitReference())
863         Если (UserPartBlob->GetBufferSize() == sizeof(UE5CustomData))
865           Объявляет — const UE5CustomData& CustomData = *(UE5CustomData*)UserPartBlob->GetBufferPointer();
866           Если (CustomData.FourCC == DXC_PART_FEATURE_INFO)
868             Записывает в bHasNoDerivativeOps значение (CustomData.Data & hlsl::DXIL::OptFeatureInfo_UsesDerivatives) == 0
871         Выходит из ближайшего цикла или switch — break;
879   Объявляет — TRefCountPtr<ID3D12ShaderReflection> Reflector;
880   Вызывает Utils->CreateReflection(&ReflBuffer, IID_PPV_ARGS(Reflector.GetInitReference()))
882   Объявляет — ShaderCompileLambdaType ShaderCompileLambda = []( const FShaderCompilerInput& Input, const FString& PreprocessedShaderSource, const FString& EntryPointName, const FShaderParameterParser& ShaderParameterParser, const TCHAR* ShaderProfile, const ED3DShaderModel ShaderModel, const bool bProcessingSecondTime, FShaderCompilerOutput& Output) { return CompileAndProcessD3DShaderDXC( Input, PreprocessedShaderSource, EntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, bProcessingSecondTime, Output); };
903   Объявляет — bool CompileResult = false;
904   Объявляет — const bool RemovedUnusedInterpolatorsApplied = RemoveUnusedInterpolators<ShaderCompilerType::DXC, ShaderCompileLambdaType, ID3D12ShaderReflection, D3D12_SHADER_DESC, D3D12_SIGNATURE_PARAMETER_DESC>( Input, PreprocessedShaderSource, EntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, bProcessingSecondTime, CompileData, Reflector, ShaderCompileLambda, Output, CompileResult);
919   Если (RemovedUnusedInterpolatorsApplied)
921     Возвращает CompileResult
925   Если (bIsWorkGraphShader || bIsRayTracingShader)
927     Объявляет — TRefCountPtr<ID3D12LibraryReflection> LibraryReflection;
928     Вызывает VERIFYHRESULT(Utils->CreateReflection(&ReflBuffer, IID_PPV_ARGS(LibraryReflection.GetInitReference())))
930     Объявляет — D3D12_LIBRARY_DESC LibraryDesc = {};
931     Вызывает LibraryReflection->GetDesc(&LibraryDesc)
933     Объявляет — ID3D12FunctionReflection* FunctionReflection = nullptr;
934     Объявляет — D3D12_FUNCTION_DESC FunctionDesc = {};
936     Объявляет — bool bEntryPointsAreMangled = false;
937     Объявляет — TArray<FString, TInlineAllocator<3>> EntryPoints;
938     Если (bIsRayTracingShader)
943       Записывает в bEntryPointsAreMangled значение true
945       Если (!RayEntryPoint.IsEmpty())
947         Вызывает EntryPoints.Add(FString::Printf(TEXT("?%s@"), *RayEntryPoint))
949       Если (!RayAnyHitEntryPoint.IsEmpty())
951         Вызывает EntryPoints.Add(FString::Printf(TEXT("?%s@"), *RayAnyHitEntryPoint))
953       Если (!RayIntersectionEntryPoint.IsEmpty())
955         Вызывает EntryPoints.Add(FString::Printf(TEXT("?%s@"), *RayIntersectionEntryPoint))
958     Иначе
960       Вызывает EntryPoints.Add(Input.EntryPointName)
963     Объявляет — uint32 NumFoundEntryPoints = 0;
965     Цикл — for (uint32 FunctionIndex = 0; FunctionIndex < LibraryDesc.FunctionCount; ++FunctionIndex)
967       Записывает в FunctionReflection значение LibraryReflection->GetFunctionByIndex(FunctionIndex)
968       Вызывает FunctionReflection->GetDesc(&FunctionDesc)
970       Обновляет ShaderRequiresFlags операцией |= с FunctionDesc.RequiredFeatureFlags
972       Объявляет — bool bAddFunctionEntryPoint = false;
973       Перебор — for (const FString& EntryPoint : EntryPoints)
976         Если (bEntryPointsAreMangled && FCStringAnsi::Strstr(FunctionDesc.Name, TCHAR_TO_ANSI(*EntryPoint)))
978           Записывает в bAddFunctionEntryPoint значение true
979           Выходит из ближайшего цикла или switch — break;
981         Иначе
981           Если (!bEntryPointsAreMangled && FunctionDesc.Name == EntryPoint)
983             Записывает в bAddFunctionEntryPoint значение true
984             Выходит из ближайшего цикла или switch — break;
988       Если (bAddFunctionEntryPoint)
991         Вызывает ExtractParameterMapFromD3DShader<ID3D12FunctionReflection, D3D12_FUNCTION_DESC, D3D12_SHADER_INPUT_BIND_DESC, ID3D12ShaderReflectionConstantBuffer, D3D12_SHADER_BUFFER_DESC, ID3D12ShaderReflectionVariable, D3D12_SHADER_VARIABLE_DESC>( Input, ShaderParameterParser, AutoBindingSpace, FunctionReflection, FunctionDesc, CompileData, Output)
1002         Операция — NumFoundEntryPoints++
1007     Если (LibraryDesc.FunctionCount > 0)
1009       Если (CompileData.bBindlessEnabled)
1011         Обновляет ShaderRequiresFlags операцией |= с D3D_SHADER_REQUIRES_RESOURCE_DESCRIPTOR_HEAP_INDEXING
1012         Обновляет ShaderRequiresFlags операцией |= с D3D_SHADER_REQUIRES_SAMPLER_DESCRIPTOR_HEAP_INDEXING
1016     Если (NumFoundEntryPoints == EntryPoints.Num())
1018       Записывает в Output.bSucceeded значение true
1020       Объявляет — bool bGlobalUniformBufferAllowed = false;
1022       Если (CompileData.bGlobalUniformBufferUsed && !IsGlobalConstantBufferSupported(Input.Target))
1024         Объявляет — const TCHAR* ShaderFrequencyString = GetShaderFrequencyString(Input.Target.GetFrequency(), false);
1025         Объявляет — FString ErrorString = FString::Printf(TEXT("Global uniform buffer cannot be used in a %s shader."), ShaderFrequencyString);
1027         Объявляет — uint32 NumLooseParameters = 0;
1028         Перебор — for (const auto& It : Output.ParameterMap.ParameterMap)
1030           Если (It.Value.Type == EShaderParameterType::LooseData)
1032             Операция — NumLooseParameters++
1036         Если (NumLooseParameters)
1038           Обновляет ErrorString операцией += с TEXT(" Global parameters: ")
1039           Объявляет — uint32 ParameterIndex = 0;
1040           Перебор — for (const auto& It : Output.ParameterMap.ParameterMap)
1042             Если (It.Value.Type == EShaderParameterType::LooseData)
1044               Операция — --NumLooseParameters
1045               Обновляет ErrorString операцией += с FString::Printf(TEXT("%s%s"), *It.Key, NumLooseParameters ? TEXT(", ") : TEXT("."))
1050         Вызывает Output.Errors.Emplace(MoveTemp(ErrorString))
1051         Записывает в Output.bSucceeded значение false
1054     Иначе
1056       Вызывает UE_LOGF(LogD3DShaderCompiler, Fatal, "Failed to find required points in the shader library.")
1057       Записывает в Output.bSucceeded значение false
1060   Иначе
1062     Записывает в Output.bSucceeded значение true
1064     Объявляет — TRefCountPtr<ID3D12ShaderReflection> ShaderReflection;
1065     Вызывает VERIFYHRESULT(Utils->CreateReflection(&ReflBuffer, IID_PPV_ARGS(ShaderReflection.GetInitReference())))
1067     Объявляет — D3D12_SHADER_DESC ShaderDesc = {};
1068     Вызывает ShaderReflection->GetDesc(&ShaderDesc)
1070     Записывает в ShaderRequiresFlags значение ShaderReflection->GetRequiresFlags()
1072     Вызывает ExtractParameterMapFromD3DShader<ID3D12ShaderReflection, D3D12_SHADER_DESC, D3D12_SHADER_INPUT_BIND_DESC, ID3D12ShaderReflectionConstantBuffer, D3D12_SHADER_BUFFER_DESC, ID3D12ShaderReflectionVariable, D3D12_SHADER_VARIABLE_DESC>( Input, ShaderParameterParser, AutoBindingSpace, ShaderReflection, ShaderDesc, CompileData, Output )
1085   Если (!ValidateResourceCounts(CompileData, Output.Errors))
1087     Записывает в Output.bSucceeded значение false
1090   Объявляет — FShaderCodePackedResourceCounts PackedResourceCounts{};
1092   Если (Output.bSucceeded)
1094     Записывает в PackedResourceCounts значение InitPackedResourceCounts(CompileData)
1096     Если (Input.Environment.CompilerFlags.Contains(CFLAG_RootConstants))
1098       Обновляет PackedResourceCounts.UsageFlags операцией |= с EShaderResourceUsageFlags::RootConstants
1101     Если (bHasNoDerivativeOps)
1103       Обновляет PackedResourceCounts.UsageFlags операцией |= с EShaderResourceUsageFlags::NoDerivativeOps
1106     Если (Input.Environment.CompilerFlags.Contains(CFLAG_ShaderBundle))
1108       Обновляет PackedResourceCounts.UsageFlags операцией |= с EShaderResourceUsageFlags::ShaderBundle
1111     Записывает в Output.bSucceeded значение UE::ShaderCompilerCommon::ValidatePackedResourceCounts(Output, PackedResourceCounts)
1114     Если (Input.Environment.CompilerFlags.Contains(CFLAG_OutputAnalysisArtifacts))
1116       Объявляет — FGenericShaderStat ShaderCodeReflection;
1117       Если (CrossCompiler::FShaderConductorContext::Disassemble(CrossCompiler::EShaderConductorIR::Dxil, ShaderBlob->GetBufferPointer(), ShaderBlob->GetBufferSize(), ShaderCodeReflection))
1119         Вызывает Output.ShaderStatistics.Add(MoveTemp(ShaderCodeReflection))
1125   Если (Output.bSucceeded)
1127     Объявляет — uint32 RayTracingPayloadType = 0;
1128     Объявляет — uint32 RayTracingPayloadSize = 0;
1129     Если (bIsRayTracingShader)
1131       Объявляет — bool bArgFound = Input.Environment.GetCompileArgument(TEXT("RT_PAYLOAD_TYPE"), RayTracingPayloadType);
1132       Вызывает checkf(bArgFound, TEXT("Ray tracing shaders must provide a payload type as this information is required for offline RTPSO compilation. Check that FShaderType::ModifyCompilationEnvironment correctly set this value."))
1133       Записывает в bArgFound значение Input.Environment.GetCompileArgument(TEXT("RT_PAYLOAD_MAX_SIZE"), RayTracingPayloadSize)
1134       Вызывает checkf(bArgFound, TEXT("Ray tracing shaders must provide a payload size as this information is required for offline RTPSO compilation. Check that FShaderType::ModifyCompilationEnvironment correctly set this value."))
1136     Объявляет — auto PostSRTWriterCallback = [&](FMemoryWriter& Ar) { if (bIsRayTracingShader) { Ar << RayEntryPoint; Ar << RayAnyHitEntryPoint; Ar << RayIntersectionEntryPoint; Ar << RayTracingPayloadType; Ar << RayTracingPayloadSize; } };
1148     Объявляет — auto AddOptionalDataCallback = [&](FShaderCode& ShaderCode) { FShaderCodeFeatures CodeFeatures; if ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_WAVE_OPS) != 0) { EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::WaveOps); } if ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_NATIVE_16BIT_OPS) != 0) { EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::SixteenBitTypes); } if ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_TYPED_UAV_LOAD_ADDITIONAL_FORMATS) != 0) { EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::TypedUAVLoadsExtended); } if ((ShaderRequiresFlags & (D3D_SHADER_REQUIRES_ATOMIC_INT64_ON_TYPED_RESOURCE| D3D_SHADER_REQUIRES_ATOMIC_INT64_ON_GROUP_SHARED)) != 0) { EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::Atomic64); } if ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_RESOURCE_DESCRIPTOR_HEAP_INDEXING) != 0) { EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::BindlessResources); } if ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_SAMPLER_DESCRIPTOR_HEAP_INDEXING) != 0) { EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::BindlessSamplers); } if ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_STENCIL_REF) != 0) { EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::StencilRef); } if ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_BARYCENTRICS) != 0) { EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::BarycentricsSemantic); } // We only need this to appear when using a DXC shader ShaderCode.AddOptionalData<FShaderCodeFeatures>(CodeFeatures); if (ShaderModel >= ED3DShaderModel::SM6_0) { uint8 IsSM6 = 1; ShaderCode.AddOptionalData(EShaderOptionalDataKey::ShaderModel6, &IsSM6, 1); } // Store EntryPointName for possible use in work graph state object creation. if (bIsWorkGraphShader || Input.Target.GetFrequency() == SF_Pixel) { TArray<uint8> NameData; FMemoryWriter NameWriter(NameData); FString Name = Input.EntryPointName; NameWriter << Name; ShaderCode.AddOptionalData(EShaderOptionalDataKey::EntryPoint, NameData.GetData(), NameData.Num()); } };
1214     Объявляет — constexpr uint32 DxbcToDxilInstructionRatio[2] = { 119, 307 };
1215     Записывает в CompileData.NumInstructions значение CompileData.NumInstructions * DxbcToDxilInstructionRatio[0] / DxbcToDxilInstructionRatio[1]
1219     Вызывает GenerateFinalOutput( ShaderBlob, Input, ShaderModel, bProcessingSecondTime, CompileData, PackedResourceCounts, Output, PostSRTWriterCallback, AddOptionalDataCallback )
1232 Иначе
1235   Если (Output.Errors.Num() == 0)
1237     Объявляет — TCHAR ErrorMsg[1024];
1238     Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorMsg, UE_ARRAY_COUNT(ErrorMsg), (int)D3DCompileToDxilResult)
1239     Объявляет — const bool bKnownError = ErrorMsg[0] != TEXT('\0');
1241     Объявляет — FString ErrorString = FString::Printf(TEXT("D3DCompileToDxil failed. Error code: %s (0x%08X)."), bKnownError ? ErrorMsg : TEXT("Unknown error"), (int)D3DCompileToDxilResult);
1242     Вызывает Output.Errors.Emplace(MoveTemp(ErrorString))
1247 Возвращает Output.bSucceeded
```

<a id="sym-994659"></a>

## CompileAndProcessD3DShaderDXC::__anonf2fee5e50102

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 891 · function

```
CompileAndProcessD3DShaderDXC::__anonf2fee5e50102( const FShaderCompilerInput& Input, const FString& PreprocessedShaderSource, const FString& EntryPointName, const FShaderParameterParser& ShaderParameterParser, const TCHAR* ShaderProfile, const ED3DShaderModel ShaderModel, const bool bProcessingSecondTime, FShaderCompilerOutput& Output)
```

Лямбда AST · строки 891–901

```
882 Захват лямбды — []
892 Возвращает CompileAndProcessD3DShaderDXC( Input, PreprocessedShaderSource, EntryPointName, ShaderParameterParser, ShaderProfile, ShaderModel, bProcessingSecondTime, Output)
```

<a id="sym-994660"></a>

## CompileAndProcessD3DShaderDXC::__anonf2fee5e50202

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 1137 · function

```
CompileAndProcessD3DShaderDXC::__anonf2fee5e50202(FMemoryWriter& Ar)
```

Лямбда AST · строки 1137–1146

```
1136 Захват лямбды — [&]
1138 Если (bIsRayTracingShader)
1140   Операция — Ar << RayEntryPoint
1141   Операция — Ar << RayAnyHitEntryPoint
1142   Операция — Ar << RayIntersectionEntryPoint
1143   Операция — Ar << RayTracingPayloadType
1144   Операция — Ar << RayTracingPayloadSize
```

<a id="sym-994661"></a>

## CompileAndProcessD3DShaderDXC::__anonf2fee5e50302

Source/Developer/Windows/ShaderFormatD3D/Private/D3DShaderCompilerDXC.cpp, строка 1149 · function

```
CompileAndProcessD3DShaderDXC::__anonf2fee5e50302(FShaderCode& ShaderCode)
```

Лямбда AST · строки 1149–1210

```
1148 Захват лямбды — [&]
1150 Объявляет — FShaderCodeFeatures CodeFeatures;
1152 Если ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_WAVE_OPS) != 0)
1154   Вызывает EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::WaveOps)
1157 Если ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_NATIVE_16BIT_OPS) != 0)
1159   Вызывает EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::SixteenBitTypes)
1162 Если ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_TYPED_UAV_LOAD_ADDITIONAL_FORMATS) != 0)
1164   Вызывает EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::TypedUAVLoadsExtended)
1167 Если ((ShaderRequiresFlags & (D3D_SHADER_REQUIRES_ATOMIC_INT64_ON_TYPED_RESOURCE| D3D_SHADER_REQUIRES_ATOMIC_INT64_ON_GROUP_SHARED)) != 0)
1169   Вызывает EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::Atomic64)
1172 Если ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_RESOURCE_DESCRIPTOR_HEAP_INDEXING) != 0)
1174   Вызывает EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::BindlessResources)
1177 Если ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_SAMPLER_DESCRIPTOR_HEAP_INDEXING) != 0)
1179   Вызывает EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::BindlessSamplers)
1182 Если ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_STENCIL_REF) != 0)
1184   Вызывает EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::StencilRef)
1187 Если ((ShaderRequiresFlags & D3D_SHADER_REQUIRES_BARYCENTRICS) != 0)
1189   Вызывает EnumAddFlags(CodeFeatures.CodeFeatures, EShaderCodeFeatures::BarycentricsSemantic)
1193 Вызывает ShaderCode.AddOptionalData<FShaderCodeFeatures>(CodeFeatures)
1195 Если (ShaderModel >= ED3DShaderModel::SM6_0)
1197   Объявляет — uint8 IsSM6 = 1;
1198   Вызывает ShaderCode.AddOptionalData(EShaderOptionalDataKey::ShaderModel6, &IsSM6, 1)
1202 Если (bIsWorkGraphShader || Input.Target.GetFrequency() == SF_Pixel)
1204   Объявляет — TArray<uint8> NameData;
1205   Объявляет — FMemoryWriter NameWriter(NameData);
1206   Объявляет — FString Name = Input.EntryPointName;
1207   Операция — NameWriter << Name
1208   Вызывает ShaderCode.AddOptionalData(EShaderOptionalDataKey::EntryPoint, NameData.GetData(), NameData.Num())
```

<a id="sym-994662"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogD3DShaderCompiler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-994663"></a>

## FShaderFormatD3D::FShaderFormatD3D

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 41 · function

```
FShaderFormatD3D::FShaderFormatD3D(uint32 InDxcVersionHash)
```

AST · строки 41–44

```
42 Инициализирует — : DxcVersionHash(InDxcVersionHash)
43 Пустое тело функции.
```

<a id="sym-994664"></a>

## FShaderFormatD3D::GetVersionHash

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 46 · function

```
uint32 FShaderFormatD3D::GetVersionHash(const FGuid & InVersion) const
```

AST · строки 46–52

```
48 Объявляет — const uint32 BaseHash = GetTypeHash(UE_SHADER_PCD3D_SHARED_VER);
49 Объявляет — uint32 VersionHash = GetTypeHash(InVersion);
51 Возвращает HashCombine(BaseHash, VersionHash)
```

<a id="sym-994665"></a>

## FShaderFormatD3D::GetVersion

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 54 · function

```
uint32 FShaderFormatD3D::GetVersion(FName Format) const
```

AST · строки 54–83

```
56 Если (Format == NAME_PCD3D_SM6)
58   Объявляет — uint32 ShaderModelHash = GetVersionHash(UE_SHADER_PCD3D_SM6_VER);
61   Записывает в ShaderModelHash значение HashCombine(ShaderModelHash, GetTypeHash(sizeof(EShaderCodeFeatures)))
63   Возвращает HashCombine(DxcVersionHash, ShaderModelHash)
65 Иначе
65   Если (Format == NAME_PCD3D_SM5)
67     Объявляет — uint32 ShaderModelHash = GetVersionHash(UE_SHADER_PCD3D_SM6_VER);
70     Записывает в ShaderModelHash значение HashCombine(ShaderModelHash, GetTypeHash(sizeof(EShaderCodeFeatures)))
74     Возвращает HashCombine(DxcVersionHash, ShaderModelHash)
76   Иначе
76     Если (Format == NAME_PCD3D_ES3_1)
79       Возвращает GetVersionHash(UE_SHADER_PCD3D_ES3_1_VER)
81 Вызывает checkf(0, TEXT("Unknown Format %s"), *Format.ToString())
82 Возвращает 0
```

<a id="sym-994666"></a>

## FShaderFormatD3D::GetSupportedFormats

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 85 · function

```
void FShaderFormatD3D::GetSupportedFormats(TArray<FName> & OutFormats) const
```

AST · строки 85–90

```
87 Вызывает OutFormats.Add(NAME_PCD3D_SM6)
88 Вызывает OutFormats.Add(NAME_PCD3D_SM5)
89 Вызывает OutFormats.Add(NAME_PCD3D_ES3_1)
```

<a id="sym-994667"></a>

## FShaderFormatD3D::IsValidD3DShaderFormat

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 92 · function

```
bool FShaderFormatD3D::IsValidD3DShaderFormat(FName Format)
```

AST · строки 92–100

```
94 Возвращает ( Format == NAME_PCD3D_SM6 || Format == NAME_PCD3D_SM5 || Format == NAME_PCD3D_ES3_1 )
```

<a id="sym-994668"></a>

## FShaderFormatD3D::IsSM68

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 102 · function

```
bool FShaderFormatD3D::IsSM68(const FShaderCompilerInput & Input)
```

AST · строки 102–105

```
104 Возвращает IsWorkGraphShaderFrequency(Input.Target.GetFrequency())
```

<a id="sym-994669"></a>

## FShaderFormatD3D::IsSM66

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 107 · function

```
bool FShaderFormatD3D::IsSM66(const FShaderCompilerInput & Input)
```

AST · строки 107–110

```
109 Возвращает Input.ShaderFormat == NAME_PCD3D_SM6 || IsRayTracingShaderFrequency(Input.Target.GetFrequency())
```

<a id="sym-994670"></a>

## FShaderFormatD3D::RequiresSM6Features

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 113 · function

```
bool FShaderFormatD3D::RequiresSM6Features(const FShaderCompilerInput & Input)
```

AST · строки 113–122

```
115 Возвращает IsSM68(Input) || IsSM66(Input) || Input.Environment.CompilerFlags.Contains(CFLAG_WaveOperations) // TODO: Forcing DXC should not change platform flags, this needs to be moved to IsSM60 once existing uses are accounted for. || Input.Environment.CompilerFlags.Contains(CFLAG_ForceDXC) || Input.PreferredShaderCodeFormat == NAME_DXIL
```

<a id="sym-994671"></a>

## FShaderFormatD3D::IsSM60

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 125 · function

```
bool FShaderFormatD3D::IsSM60(const FShaderCompilerInput & Input)
```

AST · строки 125–130

```
127 Возвращает RequiresSM6Features(Input) || Input.Environment.GetCompileArgument(TEXT("PLATFORM_MAX_SAMPLERS"), 0) > 16
```

<a id="sym-994672"></a>

## FShaderFormatD3D::DetermineShaderModel

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 132 · function

```
ED3DShaderModel FShaderFormatD3D::DetermineShaderModel(const FShaderCompilerInput & Input)
```

AST · строки 132–150

```
134 Если (IsSM68(Input))
136   Возвращает ED3DShaderModel::SM6_8
139 Если (IsSM66(Input))
141   Возвращает ED3DShaderModel::SM6_6
144 Если (IsSM60(Input))
146   Возвращает ED3DShaderModel::SM6_0
149 Возвращает ED3DShaderModel::SM5_0
```

<a id="sym-994673"></a>

## FShaderFormatD3D::NotifyShaderCompiled

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 153 · function

```
void FShaderFormatD3D::NotifyShaderCompiled(const FCompressedBuffer & SymbolData,FName Format,const FString & DebugInfo) const
```

AST · строки 153–167

```
155 Если (Format == NAME_PCD3D_SM6)
157   Вызывает ShaderSymbolExportSM6.NotifyShaderCompiled<FD3DShaderDebugData>(SymbolData, DebugInfo)
159 Иначе
159   Если (Format == NAME_PCD3D_SM5)
161     Вызывает ShaderSymbolExportSM5.NotifyShaderCompiled<FD3DShaderDebugData>(SymbolData, DebugInfo)
163   Иначе
163     Если (Format == NAME_PCD3D_ES3_1)
165       Вызывает ShaderSymbolExportES31.NotifyShaderCompiled<FD3DShaderDebugData>(SymbolData, DebugInfo)
```

<a id="sym-994674"></a>

## FShaderFormatD3D::NotifyShaderCompilersShutdown

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 169 · function

```
void FShaderFormatD3D::NotifyShaderCompilersShutdown(FName Format) const
```

AST · строки 169–183

```
171 Если (Format == NAME_PCD3D_SM6)
173   Вызывает ShaderSymbolExportSM6.NotifyShaderCompilersShutdown()
175 Иначе
175   Если (Format == NAME_PCD3D_SM5)
177     Вызывает ShaderSymbolExportSM5.NotifyShaderCompilersShutdown()
179   Иначе
179     Если (Format == NAME_PCD3D_ES3_1)
181       Вызывает ShaderSymbolExportES31.NotifyShaderCompilersShutdown()
```

<a id="sym-994675"></a>

## FShaderFormatD3D::CompilePreprocessedShader

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 186 · function

```
void FShaderFormatD3D::CompilePreprocessedShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FShaderCompilerOutput & Output) const
```

AST · строки 186–195

```
192 Записывает в Output.ShaderDiagnosticDatas значение PreprocessOutput.GetDiagnosticDatas()
194 Вызывает CompileD3DShader(Input, PreprocessOutput, Output, DetermineShaderModel(Input))
```

<a id="sym-994676"></a>

## FShaderFormatD3D::AddShaderTargetDefines

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 197 · function

```
void FShaderFormatD3D::AddShaderTargetDefines(FShaderCompilerInput & Input,uint32 ShaderTargetMajor,uint32 ShaderTargetMinor)
```

AST · строки 197–202

```
200 Вызывает Input.Environment.SetDefine(TEXT("__SHADER_TARGET_MAJOR"), ShaderTargetMajor)
201 Вызывает Input.Environment.SetDefine(TEXT("__SHADER_TARGET_MINOR"), ShaderTargetMinor)
```

<a id="sym-994677"></a>

## FShaderFormatD3D::ModifyShaderCompilerInput

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 204 · function

```
void FShaderFormatD3D::ModifyShaderCompilerInput(FShaderCompilerInput & Input) const
```

AST · строки 204–274

```
206 Вызывает checkf(IsValidD3DShaderFormat(Input.ShaderFormat), TEXT("Unknown D3D shader format %s"), *Input.ShaderFormat.ToString())
207 Объявляет — const ED3DShaderModel ShaderModel = DetermineShaderModel(Input);
210 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_HLSL"), true)
213 Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_ROV"), true)
215 Объявляет — const bool bSM6Features = RequiresSM6Features(Input);
216 Объявляет — const bool bDXC = DoesShaderModelRequireDXC(ShaderModel);
219 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_FXC"), !bDXC)
220 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_DXC"), bDXC)
223 Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_CONSTANTBUFFER_OBJECT"), bSM6Features)
224 Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_SM6_0_WAVE_OPERATIONS"), bSM6Features)
225 Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_DIAGNOSTIC_BUFFER"), bSM6Features)
227 Объявляет — const bool bSM6Profile = ShaderModel >= ED3DShaderModel::SM6_6;
228 Объявляет — const bool bSM5Profile = Input.ShaderFormat == NAME_PCD3D_SM5;
231 Вызывает Input.Environment.SetDefine(TEXT("SM6_PROFILE"), bSM6Profile)
232 Вызывает Input.Environment.SetDefine(TEXT("SM5_PROFILE"), bSM5Profile)
233 Вызывает Input.Environment.SetDefine(TEXT("ES3_1_PROFILE"), (Input.ShaderFormat == NAME_PCD3D_ES3_1))
235 Если (!bSM6Profile && !bSM5Profile)
237   Вызывает Input.Environment.SetDefine(TEXT("COMPILER_SUPPORTS_ATTRIBUTES"), true)
238   Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_PREFER_SRGB_BRANCH"), true)
242 Если (ShaderModel >= ED3DShaderModel::SM6_6)
244   Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_REAL_TYPES"), Input.Environment.CompilerFlags.Contains(CFLAG_AllowRealTypes))
245   Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_INLINE_RAY_TRACING"), Input.Environment.CompilerFlags.Contains(CFLAG_InlineRayTracing))
247   Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_STATIC_SAMPLERS"), true)
248   Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_CALLABLE_SHADERS"), true)
249   Вызывает Input.Environment.SetDefine(TEXT("COMPILER_SUPPORTS_NOINLINE"), true)
253 Выбор ветви — switch (ShaderModel)
255   Ветка ED3DShaderModel::SM5_0
256     Вызывает AddShaderTargetDefines(Input, 5, 0)
257     Выходит из ближайшего цикла или switch — break;
258   Ветка ED3DShaderModel::SM6_0
259     Вызывает AddShaderTargetDefines(Input, 6, 0)
260     Выходит из ближайшего цикла или switch — break;
261   Ветка ED3DShaderModel::SM6_6
262     Вызывает AddShaderTargetDefines(Input, 6, 6)
263     Выходит из ближайшего цикла или switch — break;
264   Ветка ED3DShaderModel::SM6_8
265     Вызывает AddShaderTargetDefines(Input, 6, 8)
266     Выходит из ближайшего цикла или switch — break;
270 Если (Input.Environment.FullPrecisionInPS || (Input.SharedEnvironment.IsValid() && Input.SharedEnvironment->FullPrecisionInPS))
272   Вызывает Input.Environment.SetDefine(TEXT("FORCE_FLOATS"), (uint32)1)
```

<a id="sym-994678"></a>

## FShaderFormatD3D::GetPlatformIncludeDirectory

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 276 · function

```
const TCHAR * FShaderFormatD3D::GetPlatformIncludeDirectory() const
```

Возвращает результат TEXT с аргументами "D3D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает TEXT("D3D")
```

<a id="sym-994679"></a>

## FShaderFormatD3DModule::~FShaderFormatD3DModule

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 292 · function

```
FShaderFormatD3DModule::~FShaderFormatD3DModule()
```

AST · строки 292–296

```
294 Операция — delete Singleton
295 Записывает в Singleton значение nullptr
```

<a id="sym-994680"></a>

## FShaderFormatD3DModule::GetShaderFormat

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 298 · function

```
IShaderFormat * FShaderFormatD3DModule::GetShaderFormat()
```

AST · строки 298–305

```
300 Если (!Singleton)
302   Записывает в Singleton значение new FShaderFormatD3D(FDxcModuleWrapper::GetModuleVersionHash())
304 Возвращает Singleton
```

<a id="sym-994681"></a>

## IMPLEMENT_MODULE

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.cpp, строка 308 · prototype

```
IMPLEMENT_MODULE(FShaderFormatD3DModule,ShaderFormatD3D)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-994682"></a>

## DoesShaderModelRequireDXC

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 22 · function

```
bool DoesShaderModelRequireDXC(ED3DShaderModel ShaderModel)
```

Результат определяет оператор >= для левого операнда ShaderModel и правого операнда ED3DShaderModel::SM6_0.

AST · строки 22–25

```
24 Возвращает ShaderModel >= ED3DShaderModel::SM6_0
```

<a id="sym-994683"></a>

## GetAutoBindingSpace

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 27 · function

```
uint32 GetAutoBindingSpace(EShaderFrequency ShaderFrequency)
```

AST · строки 27–44

```
29 Выбор ветви — switch (ShaderFrequency)
31   Ветка SF_RayGen
32     Возвращает UE_HLSL_SPACE_RAY_TRACING_GLOBAL
33   Ветка SF_RayMiss
34   Ветка SF_RayHitGroup
35   Ветка SF_RayCallable
36     Возвращает UE_HLSL_SPACE_RAY_TRACING_LOCAL
37   Ветка SF_WorkGraphRoot
38     Возвращает UE_HLSL_SPACE_WORK_GRAPH_GLOBAL
39   Ветка SF_WorkGraphComputeNode
40     Возвращает UE_HLSL_SPACE_WORK_GRAPH_LOCAL
41   Ветка default
42     Возвращает UE_HLSL_SPACE_DEFAULT
```

<a id="sym-994684"></a>

## GetAutoBindingSpace

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 46 · function

```
uint32 GetAutoBindingSpace(const FShaderTarget & Target)
```

AST · строки 46–49

```
48 Возвращает GetAutoBindingSpace(Target.GetFrequency())
```

<a id="sym-994685"></a>

## PreprocessD3DShader

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 51 · prototype

```
bool PreprocessD3DShader(const FShaderCompilerInput & Input,const FShaderCompilerEnvironment & MergedEnvironment,FShaderPreprocessOutput & PreprocessOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-994686"></a>

## CompileD3DShader

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 56 · prototype

```
void CompileD3DShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & InPreprocessOutput,FShaderCompilerOutput & Output,ED3DShaderModel ShaderModel)
```

[Разбор связанной реализации](symbols-0995.md#sym-994624)

<a id="sym-994687"></a>

## CompileAndProcessD3DShaderFXC

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 65 · prototype

```
bool CompileAndProcessD3DShaderFXC(const FShaderCompilerInput & Input,const FString & InPreprocessedSource,const FString & InEntryPointName,const FShaderParameterParser & ShaderParameterParser,const TCHAR * ShaderProfile,bool bSecondPassAferUnusedInputRemoval,FShaderCompilerOutput & Output)
```

Комментарий исходника

```
@param bSecondPassAferUnusedInputRemoval whether we're compiling the shader second time, after having removed the unused inputs discovered in the first pass
```

<a id="sym-994688"></a>

## CompileAndProcessD3DShaderDXC

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 74 · prototype

```
bool CompileAndProcessD3DShaderDXC(const FShaderCompilerInput & Input,const FString & InPreprocessedSource,const FString & InEntryPointName,const FShaderParameterParser & ShaderParameterParser,const TCHAR * ShaderProfile,ED3DShaderModel ShaderModel,bool bProcessingSecondTime,FShaderCompilerOutput & Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-994689"></a>

## ValidateResourceCounts

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 85 · prototype

```
bool ValidateResourceCounts(const FD3DShaderCompileData & CompiledData,TArray<FShaderCompilerError> & OutFilteredErrors)
```

Реализация для этой записи пока не установлена.

<a id="sym-994690"></a>

## MakeArrayViewFromBlob

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 88 · function

```
TConstArrayView<uint8> MakeArrayViewFromBlob(const TRefCountPtr<TBlobType> Blob)
```

AST · строки 88–91

```
90 Возвращает MakeArrayView<const uint8>(reinterpret_cast<const uint8*>(Blob->GetBufferPointer()), Blob->GetBufferSize())
```

<a id="sym-994691"></a>

## FD3DShaderDebugData::operator <<

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 100 · function

```
FArchive & FD3DShaderDebugData::operator <<(FArchive & Ar,FFile & DebugData)
```

Границы Ctags · строки 100–105

```
102 Операция — Ar << DebugData.Name
103 Операция — Ar << DebugData.Contents
104 Возвращает Ar
```

<a id="sym-994692"></a>

## FD3DShaderDebugData::FFile::GetFilename

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 107 · function

```
FString FD3DShaderDebugData::FFile::GetFilename() const
```

AST · строки 107–110

```
109 Возвращает Name
```

<a id="sym-994693"></a>

## FD3DShaderDebugData::FFile::GetContents

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 112 · function

```
TConstArrayView<uint8> FD3DShaderDebugData::FFile::GetContents() const
```

AST · строки 112–115

```
114 Возвращает TConstArrayView<uint8>(Contents)
```

<a id="sym-994694"></a>

## operator <<

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 120 · function

```
FArchive & operator <<(FArchive & Ar,FD3DShaderDebugData & DebugData)
```

Границы Ctags · строки 120–124

```
122 Операция — Ar << DebugData.Files
123 Возвращает Ar
```

<a id="sym-994695"></a>

## FD3DShaderDebugData::GetAllSymbolData

Source/Developer/Windows/ShaderFormatD3D/Private/ShaderFormatD3D.h, строка 126 · function

```
TConstArrayView<FFile> FD3DShaderDebugData::GetAllSymbolData() const
```

AST · строки 126–129

```
128 Возвращает TConstArrayView<FFile>(Files)
```

<a id="sym-994696"></a>

## FWindowsPlatformEditorModule::StartupModule

Source/Developer/Windows/WindowsPlatformEditor/Private/WindowsPlatformEditorModule.cpp, строка 22 · function

```
void FWindowsPlatformEditorModule::StartupModule()
```

AST · строки 22–35

```
25 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
27 Если (SettingsModule != nullptr)
29   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "Windows", LOCTEXT("TargetSettingsName", "Windows"), LOCTEXT("TargetSettingsDescription", "Settings for Windows target platform"), GetMutableDefault<UWindowsTargetSettings>() )
```

<a id="sym-994697"></a>

## FWindowsPlatformEditorModule::ShutdownModule

Source/Developer/Windows/WindowsPlatformEditor/Private/WindowsPlatformEditorModule.cpp, строка 37 · function

```
void FWindowsPlatformEditorModule::ShutdownModule()
```

AST · строки 37–45

```
39 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
41 Если (SettingsModule != nullptr)
43   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "Windows")
```

<a id="sym-994698"></a>

## IMPLEMENT_MODULE

Source/Developer/Windows/WindowsPlatformEditor/Private/WindowsPlatformEditorModule.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FWindowsPlatformEditorModule,WindowsPlatformEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-994699"></a>

## FWindowsTargetPlatformControlsModule::~FWindowsTargetPlatformControlsModule

Source/Developer/Windows/WindowsTargetPlatfomControls/Private/WindowsTargetPlatformControlsModule.cpp, строка 27 · function

```
FWindowsTargetPlatformControlsModule::~FWindowsTargetPlatformControlsModule()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-994700"></a>

## FWindowsTargetPlatformControlsModule::GetTargetPlatformControls

Source/Developer/Windows/WindowsTargetPlatfomControls/Private/WindowsTargetPlatformControlsModule.cpp, строка 33 · function

```
void FWindowsTargetPlatformControlsModule::GetTargetPlatformControls(TArray<ITargetPlatformControls * > & TargetPlatforms,FName & PlatformSettingsModuleName)
```

AST · строки 33–61

```
35 Объявляет — TMap<FString, ITargetPlatformSettings*> PlatformNameToPlatformSettings;
36 Объявляет — IWindowsTargetPlatformSettingsModule* ModuleSettings = FModuleManager::GetModulePtr<IWindowsTargetPlatformSettingsModule>(PlatformSettingsModuleName);
37 Если (ModuleSettings != nullptr)
39   Объявляет — TMap<FString, ITargetPlatformSettings*> OutMap;
40   Вызывает ModuleSettings->GetPlatformSettingsMaps(OutMap)
41   Объявляет — ITargetPlatformControls* GameTP = new TGenericWindowsTargetPlatformControls<FWindowsPlatformProperties<false, false, false>>(OutMap[FWindowsPlatformProperties<false, false, false>::PlatformName()]);
42   Объявляет — ITargetPlatformControls* EditorTP = new TGenericWindowsTargetPlatformControls<FWindowsPlatformProperties<true, false, false>>(OutMap[FWindowsPlatformProperties<true, false, false>::PlatformName()]);
43   Объявляет — ITargetPlatformControls* ServerTP = new TGenericWindowsTargetPlatformControls<FWindowsPlatformProperties<false, true, false>>(OutMap[FWindowsPlatformProperties<false, true, false>::PlatformName()]);
44   Объявляет — ITargetPlatformControls* ClientTP = new TGenericWindowsTargetPlatformControls<FWindowsPlatformProperties<false, false, true>>(OutMap[FWindowsPlatformProperties<false, false, true>::PlatformName()]);
45   Вызывает TargetPlatforms.Add(GameTP)
46   Вызывает TargetPlatforms.Add(EditorTP)
47   Вызывает TargetPlatforms.Add(ServerTP)
48   Вызывает TargetPlatforms.Add(ClientTP)
49   Ветка препроцессора — #if WITH_ENGINE
51     Объявляет — bool bSupportCookedEditor;
52     Если (GConfig->GetBool(TEXT("CookedEditorSettings"), TEXT("bSupportCookedEditor"), bSupportCookedEditor, GGameIni) && bSupportCookedEditor)
54       Объявляет — ITargetPlatformControls* CookedEditorTP = new TCookedEditorTargetPlatformControls<FWindowsEditorTargetPlatformControlsParent>(ModuleSettings->GetCookedEditorPlatformSettings());
55       Объявляет — ITargetPlatformControls* CookedCookerTP = new TCookedCookerTargetPlatformControls<FWindowsEditorTargetPlatformControlsParent>(ModuleSettings->GetCookedCookerPlatformSettings());
56       Вызывает TargetPlatforms.Add(CookedEditorTP)
57       Вызывает TargetPlatforms.Add(CookedCookerTP)
```

<a id="sym-994701"></a>

## IMPLEMENT_MODULE

Source/Developer/Windows/WindowsTargetPlatfomControls/Private/WindowsTargetPlatformControlsModule.cpp, строка 70 · prototype

```
IMPLEMENT_MODULE(FWindowsTargetPlatformControlsModule,WindowsTargetPlatformControls)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-994702"></a>

## TGenericWindowsTargetPlatformControls::TGenericWindowsTargetPlatformControls

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 42 · function

```
TGenericWindowsTargetPlatformControls::TGenericWindowsTargetPlatformControls(ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 42–58

```
43 Инициализирует — : TSuper(TargetPlatformSettings)
45 Ветка препроцессора — #if PLATFORM_WINDOWS
47   Записывает в LocalDevice значение MakeShareable(new TTargetDevice(*this))
50   Если (this->PlatformName().StartsWith(TEXT("Windows")))
53     Записывает в SteamDevices значение TSteamDeckDevice<FLocalPcTargetDevice>::DiscoverDevices(*this, TEXT("Proton"))
54     Записывает в RemoteDevices значение FRemoteWindowsDevice::DiscoverDevices(*this)
57 Записывает в GenericWindowsTargetPlatformSettings значение (TSuperSettings*)TargetPlatformSettings
```

<a id="sym-994703"></a>

## TGenericWindowsTargetPlatformControls::EnableDeviceCheck

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 64 · function

```
void TGenericWindowsTargetPlatformControls::EnableDeviceCheck(bool OnOff)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-994704"></a>

## TGenericWindowsTargetPlatformControls::GetAllDevices

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 66 · function

```
void TGenericWindowsTargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

AST · строки 66–89

```
68 Вызывает OutDevices.Reset()
69 Если (LocalDevice.IsValid())
71   Вызывает OutDevices.Add(LocalDevice)
74 Перебор — for (const ITargetDevicePtr& SteamDeck : SteamDevices)
76   Если (SteamDeck.IsValid())
78     Вызывает OutDevices.Add(SteamDeck)
82 Перебор — for (const ITargetDevicePtr& RemoteDevice : RemoteDevices)
84   Если (RemoteDevice.IsValid())
86     Вызывает OutDevices.Add(RemoteDevice)
```

<a id="sym-994705"></a>

## TGenericWindowsTargetPlatformControls::GenerateStreamingInstallManifest

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 91 · function

```
bool TGenericWindowsTargetPlatformControls::GenerateStreamingInstallManifest(const TMultiMap<FString,int32> & PakchunkMap,const TSet<int32> & PakchunkIndicesInUse) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-994706"></a>

## TGenericWindowsTargetPlatformControls::GetDefaultDevice

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 96 · function

```
ITargetDevicePtr TGenericWindowsTargetPlatformControls::GetDefaultDevice() const
```

AST · строки 96–104

```
98 Если (LocalDevice.IsValid())
100   Возвращает LocalDevice
103 Возвращает nullptr
```

<a id="sym-994707"></a>

## TGenericWindowsTargetPlatformControls::GetDevice

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 106 · function

```
ITargetDevicePtr TGenericWindowsTargetPlatformControls::GetDevice(const FTargetDeviceId & DeviceId)
```

AST · строки 106–130

```
108 Если (LocalDevice.IsValid() && (DeviceId == LocalDevice->GetId()))
110   Возвращает LocalDevice
113 Перебор — for (const ITargetDevicePtr& SteamDeck : SteamDevices)
115   Если (SteamDeck.IsValid() && DeviceId == SteamDeck->GetId())
117     Возвращает SteamDeck
121 Перебор — for (const ITargetDevicePtr& RemoteDevice : RemoteDevices)
123   Если (RemoteDevice.IsValid() && DeviceId == RemoteDevice->GetId())
125     Возвращает RemoteDevice
129 Возвращает nullptr
```

<a id="sym-994708"></a>

## TGenericWindowsTargetPlatformControls::GetShaderCompilerDependencies

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 132 · function

```
void TGenericWindowsTargetPlatformControls::GetShaderCompilerDependencies(TArray<FString> & OutDependencies) const
```

AST · строки 132–145

```
134 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
135   Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/Windows/DirectX/arm64/d3dcompiler_47.dll"))
136   Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/ShaderConductor/WinArm64/ShaderConductor.dll"))
137   Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/ShaderConductor/WinArm64/dxcompiler.dll"))
138   Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/ShaderConductor/WinArm64/dxil.dll"))
139   Ветка препроцессора — #else
140     Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/Windows/DirectX/x64/d3dcompiler_47.dll"))
141     Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/ShaderConductor/Win64/ShaderConductor.dll"))
142     Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/ShaderConductor/Win64/dxcompiler.dll"))
143     Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/ShaderConductor/Win64/dxil.dll"))
```

<a id="sym-994709"></a>

## TGenericWindowsTargetPlatformControls::GetBuildProjectSettingKeys

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 147 · function

```
void TGenericWindowsTargetPlatformControls::GetBuildProjectSettingKeys(FString & OutSection,TArray<FString> & InBoolKeys,TArray<FString> & InIntKeys,TArray<FString> & InStringKeys) const
```

AST · строки 147–151

```
149 Записывает в OutSection значение TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings")
150 Вызывает InStringKeys.Add(TEXT("MinimumOSVersion"))
```

<a id="sym-994710"></a>

## TGenericWindowsTargetPlatformControls::GetPlatformSpecificProjectAnalytics

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 154 · function

```
void TGenericWindowsTargetPlatformControls::GetPlatformSpecificProjectAnalytics(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

AST · строки 154–168

```
156 Вызывает TSuper::GetPlatformSpecificProjectAnalytics(AnalyticsParamArray)
158 Вызывает AppendAnalyticsEventAttributeArray(AnalyticsParamArray, TEXT("UsesRayTracing"), GenericWindowsTargetPlatformSettings->UsesRayTracing() )
162 Вызывает TSuper::AppendAnalyticsEventConfigString(AnalyticsParamArray, TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("DefaultGraphicsRHI"), GEngineIni)
164 Вызывает TSuper::AppendAnalyticsEventConfigArray(AnalyticsParamArray, TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("D3D12TargetedShaderFormats"), GEngineIni)
165 Вызывает TSuper::AppendAnalyticsEventConfigArray(AnalyticsParamArray, TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("D3D11TargetedShaderFormats"), GEngineIni)
166 Вызывает TSuper::AppendAnalyticsEventConfigArray(AnalyticsParamArray, TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("VulkanTargetedShaderFormats"), GEngineIni)
167 Вызывает TSuper::AppendAnalyticsEventConfigArray(AnalyticsParamArray, TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("TargetedRHIs"), GEngineIni, TEXT("TargetedRHIs_Deprecated") )
```

<a id="sym-994711"></a>

## TGenericWindowsTargetPlatformControls::GetTextureFormats

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 172 · function

```
void TGenericWindowsTargetPlatformControls::GetTextureFormats(const UTexture * InTexture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 172–178

```
174 Если (!TProperties::IsServerOnly())
176   Вызывает GetDefaultTextureFormatNamePerLayer(OutFormats.AddDefaulted_GetRef(), GenericWindowsTargetPlatformSettings, this, InTexture, true, 4, true)
```

<a id="sym-994712"></a>

## TGenericWindowsTargetPlatformControls::SupportsVariants

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 182 · function

```
bool TGenericWindowsTargetPlatformControls::SupportsVariants() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 182–185

```
184 Возвращает true
```

<a id="sym-994713"></a>

## TGenericWindowsTargetPlatformControls::GetVariantPriority

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/GenericWindowsTargetPlatformControls.h, строка 187 · function

```
float TGenericWindowsTargetPlatformControls::GetVariantPriority() const
```

Возвращает результат TProperties::GetVariantPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает TProperties::GetVariantPriority()
```

<a id="sym-994714"></a>

## FLocalPcTargetDevice::FLocalPcTargetDevice

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 29 · function

```
FLocalPcTargetDevice::FLocalPcTargetDevice(const ITargetPlatformControls & InTargetPlatform)
```

AST · строки 29–31

```
30 Инициализирует — : TargetPlatformControls(InTargetPlatform)
31 Пустое тело функции.
```

<a id="sym-994715"></a>

## FLocalPcTargetDevice::Connect

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 37 · function

```
bool FLocalPcTargetDevice::Connect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-994716"></a>

## FLocalPcTargetDevice::Disconnect

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 42 · function

```
void FLocalPcTargetDevice::Disconnect()
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-994717"></a>

## FLocalPcTargetDevice::GetDeviceType

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 45 · function

```
ETargetDeviceTypes FLocalPcTargetDevice::GetDeviceType() const
```

AST · строки 45–53

```
47 Если (::GetSystemMetrics(SM_TABLETPC) != 0)
49   Возвращает ETargetDeviceTypes::Tablet
52 Возвращает ETargetDeviceTypes::Desktop
```

<a id="sym-994718"></a>

## FLocalPcTargetDevice::GetId

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 55 · function

```
FTargetDeviceId FLocalPcTargetDevice::GetId() const
```

AST · строки 55–58

```
57 Возвращает FTargetDeviceId(TargetPlatformControls.PlatformName(), GetName())
```

<a id="sym-994719"></a>

## FLocalPcTargetDevice::GetName

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 60 · function

```
FString FLocalPcTargetDevice::GetName() const
```

Возвращает результат FPlatformProcess::ComputerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FPlatformProcess::ComputerName()
```

<a id="sym-994720"></a>

## FLocalPcTargetDevice::GetOperatingSystemName

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 65 · function

```
FString FLocalPcTargetDevice::GetOperatingSystemName()
```

AST · строки 65–68

```
67 Возвращает TEXT("Windows (64-bit)")
```

<a id="sym-994721"></a>

## FLocalPcTargetDevice::GetProcessSnapshot

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 70 · function

```
int32 FLocalPcTargetDevice::GetProcessSnapshot(TArray<FTargetDeviceProcessInfo> & OutProcessInfos)
```

AST · строки 70–191

```
73 Объявляет — HANDLE ProcessSnapshot = ::CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
75 Если (ProcessSnapshot != INVALID_HANDLE_VALUE)
77   Объявляет — PROCESSENTRY32 ProcessEntry;
78   Записывает в ProcessEntry.dwSize значение sizeof(PROCESSENTRY32)
80   Если (::Process32First(ProcessSnapshot, &ProcessEntry))
82     Тело цикла — do
85       Объявляет — HANDLE ProcessHandle = ::OpenProcess(PROCESS_QUERY_INFORMATION, false, ProcessEntry.th32ProcessID);
87       Если (ProcessHandle != NULL)
89         Объявляет — FTargetDeviceProcessInfo ProcessInfo;
92         Записывает в ProcessInfo.Id значение ProcessEntry.th32ProcessID
93         Записывает в ProcessInfo.Name значение ProcessEntry.szExeFile
94         Записывает в ProcessInfo.ParentId значение ProcessEntry.th32ParentProcessID
95         Записывает в ProcessInfo.UserName значение TEXT("-")
98         Объявляет — HANDLE TokenHandle;
100         Если (::OpenProcessToken(ProcessHandle, TOKEN_QUERY, &TokenHandle))
102           Объявляет — DWORD UserTokenSize;
104           Вызывает ::GetTokenInformation(TokenHandle, TokenUser, NULL, 0, &UserTokenSize)
106           Если (::GetLastError() == ERROR_INSUFFICIENT_BUFFER)
108             Объявляет — PTOKEN_USER UserToken = reinterpret_cast<PTOKEN_USER>(new BYTE[UserTokenSize]);
110             Если (UserToken != NULL)
112               Если (::GetTokenInformation(TokenHandle, TokenUser, UserToken, UserTokenSize, &UserTokenSize))
114                 Объявляет — WCHAR DomainName[256];
115                 Объявляет — DWORD DomainNameLength = 256;
117                 Объявляет — WCHAR UserName[256];
118                 Объявляет — DWORD UserNameLength = 256;
120                 Объявляет — SID_NAME_USE SidType;
122                 Если (::LookupAccountSid(NULL, UserToken->User.Sid, UserName, &UserNameLength, DomainName, &DomainNameLength, &SidType))
124                   Записывает в ProcessInfo.UserName значение UserName
126                 Иначе
128                   Записывает в ProcessInfo.UserName значение TEXT("SYSTEM")
132             Иначе
134               Объявляет — DWORD LastError = ::GetLastError();
138           Вызывает ::CloseHandle(TokenHandle)
141         Вызывает ::CloseHandle(ProcessHandle)
143         Вызывает OutProcessInfos.Add(ProcessInfo)
82     Условие продолжения — (::Process32Next(ProcessSnapshot, &ProcessEntry))
149   Вызывает ::CloseHandle(ProcessSnapshot)
153 Объявляет — HANDLE ThreadSnapshot = ::CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
155 Если (ThreadSnapshot != INVALID_HANDLE_VALUE)
157   Объявляет — THREADENTRY32 ThreadEntry;
158   Записывает в ThreadEntry.dwSize значение sizeof(THREADENTRY32)
160   Если (::Thread32First(ThreadSnapshot, &ThreadEntry))
162     Тело цикла — do
164       Цикл — for (int32 ProcessInfoIndex = 0; ProcessInfoIndex < OutProcessInfos.Num(); ++ProcessInfoIndex)
166         Объявляет — FTargetDeviceProcessInfo& ProcessInfo = OutProcessInfos[ProcessInfoIndex];
168         Если (ProcessInfo.Id == ThreadEntry.th32OwnerProcessID)
170           Объявляет — FTargetDeviceThreadInfo ThreadInfo;
172           Записывает в ThreadInfo.ExitCode значение 0
173           Записывает в ThreadInfo.Id значение ThreadEntry.th32ThreadID
174           Записывает в ThreadInfo.StackSize значение 0
175           Записывает в ThreadInfo.State значение ETargetDeviceThreadStates::Unknown
176           Записывает в ThreadInfo.WaitState значение ETargetDeviceThreadWaitStates::Unknown
178           Вызывает ProcessInfo.Threads.Add(ThreadInfo)
180           Выходит из ближайшего цикла или switch — break;
162     Условие продолжения — (::Thread32Next(ThreadSnapshot, &ThreadEntry))
186     Вызывает ::CloseHandle(ThreadSnapshot)
190 Возвращает OutProcessInfos.Num()
```

<a id="sym-994722"></a>

## FLocalPcTargetDevice::GetPlatformSettings

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 193 · function

```
const class ITargetPlatformSettings & FLocalPcTargetDevice::GetPlatformSettings() const
```

Границы Ctags · строки 193–196

```
195 Возвращает *(TargetPlatformControls.GetTargetPlatformSettings())
```

<a id="sym-994723"></a>

## FLocalPcTargetDevice::GetPlatformControls

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 197 · function

```
const class ITargetPlatformControls & FLocalPcTargetDevice::GetPlatformControls() const
```

Границы Ctags · строки 197–200

```
199 Возвращает TargetPlatformControls
```

<a id="sym-994724"></a>

## FLocalPcTargetDevice::IsConnected

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 202 · function

```
bool FLocalPcTargetDevice::IsConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 202–205

```
204 Возвращает true
```

<a id="sym-994725"></a>

## FLocalPcTargetDevice::IsDefault

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 207 · function

```
bool FLocalPcTargetDevice::IsDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–210

```
209 Возвращает true
```

<a id="sym-994726"></a>

## FLocalPcTargetDevice::PowerOff

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 212 · function

```
bool FLocalPcTargetDevice::PowerOff(bool Force)
```

AST · строки 212–221

```
214 Если (!AdjustShutdownPrivileges())
216   Возвращает false
219 Вызывает CA_SUPPRESS(28159)
220 Возвращает (::ExitWindowsEx(EWX_POWEROFF | EWX_FORCE, SHTDN_REASON_MINOR_MAINTENANCE | SHTDN_REASON_FLAG_PLANNED) != 0)
```

<a id="sym-994727"></a>

## FLocalPcTargetDevice::PowerOn

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 223 · function

```
bool FLocalPcTargetDevice::PowerOn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 223–226

```
225 Возвращает false
```

<a id="sym-994728"></a>

## FLocalPcTargetDevice::Reboot

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 228 · function

```
bool FLocalPcTargetDevice::Reboot(bool bReconnect=false)
```

AST · строки 228–237

```
230 Если (!AdjustShutdownPrivileges())
232   Возвращает false
235 Вызывает CA_SUPPRESS(28159)
236 Возвращает (::ExitWindowsEx(EWX_REBOOT | EWX_FORCE, SHTDN_REASON_MINOR_MAINTENANCE | SHTDN_REASON_FLAG_PLANNED) != 0)
```

<a id="sym-994729"></a>

## FLocalPcTargetDevice::SupportsFeature

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 239 · function

```
bool FLocalPcTargetDevice::SupportsFeature(ETargetDeviceFeatures Feature) const
```

AST · строки 239–261

```
241 Выбор ветви — switch (Feature)
243   Ветка ETargetDeviceFeatures::MultiLaunch
244     Возвращает true
246   Ветка ETargetDeviceFeatures::PowerOff
247     Возвращает true
250   Ветка ETargetDeviceFeatures::PowerOn
251     Возвращает false
253   Ветка ETargetDeviceFeatures::ProcessSnapshot
254     Возвращает true
256   Ветка ETargetDeviceFeatures::Reboot
257     Возвращает true
260 Возвращает false
```

<a id="sym-994730"></a>

## FLocalPcTargetDevice::SetUserCredentials

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 263 · function

```
void FLocalPcTargetDevice::SetUserCredentials(const FString & UserName,const FString & UserPassword)
```

AST · строки 263–265

```
264 Пустое тело функции.
```

<a id="sym-994731"></a>

## FLocalPcTargetDevice::GetUserCredentials

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 267 · function

```
bool FLocalPcTargetDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–270

```
269 Возвращает false
```

<a id="sym-994732"></a>

## FLocalPcTargetDevice::TerminateProcess

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 272 · function

```
bool FLocalPcTargetDevice::TerminateProcess(const int64 ProcessId)
```

AST · строки 272–286

```
274 Объявляет — HANDLE ProcessHandle = OpenProcess(PROCESS_TERMINATE, false, (DWORD)ProcessId );
276 Если (ProcessHandle != NULL)
278   Объявляет — bool Result = (::TerminateProcess(ProcessHandle, 0) != 0);
280   Вызывает CloseHandle(ProcessHandle)
282   Возвращает Result
285 Возвращает false
```

<a id="sym-994733"></a>

## FLocalPcTargetDevice::AdjustShutdownPrivileges

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/LocalPcTargetDevice.h, строка 295 · function

```
bool FLocalPcTargetDevice::AdjustShutdownPrivileges()
```

AST · строки 295–318

```
297 Объявляет — HANDLE TokenHandle;
298 Объявляет — TOKEN_PRIVILEGES Token;
300 Если (!::OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &TokenHandle))
302   Возвращает false
305 Вызывает ::LookupPrivilegeValue(NULL, SE_SHUTDOWN_NAME, &Token.Privileges[0].Luid)
307 Если (Token.Privileges[0].Attributes == SE_PRIVILEGE_ENABLED)
309   Возвращает true
312 Записывает в Token.PrivilegeCount значение 1
313 Записывает в Token.Privileges[0].Attributes значение SE_PRIVILEGE_ENABLED
315 Вызывает ::AdjustTokenPrivileges(TokenHandle, 0, &Token, 0, (PTOKEN_PRIVILEGES)NULL, 0)
317 Возвращает (GetLastError() == ERROR_SUCCESS)
```

<a id="sym-994734"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRemoteWindowsTargetDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-994735"></a>

## FRemoteWindowsDevice::FRemoteWindowsDevice

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 35 · function

```
FRemoteWindowsDevice::FRemoteWindowsDevice(const ITargetPlatformControls & InTargetPlatformControls,const FString & InDeviceName)
```

AST · строки 35–39

```
36 Инициализирует — : TargetPlatformControls(InTargetPlatformControls) , DeviceName(InDeviceName)
38 Пустое тело функции.
```

<a id="sym-994736"></a>

## FRemoteWindowsDevice::Connect

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 41 · function

```
bool FRemoteWindowsDevice::Connect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-994737"></a>

## FRemoteWindowsDevice::Disconnect

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 46 · function

```
void FRemoteWindowsDevice::Disconnect()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-994738"></a>

## FRemoteWindowsDevice::GetDeviceType

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 50 · function

```
ETargetDeviceTypes FRemoteWindowsDevice::GetDeviceType() const
```

AST · строки 50–53

```
52 Возвращает ETargetDeviceTypes::Desktop
```

<a id="sym-994739"></a>

## FRemoteWindowsDevice::GetId

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 55 · function

```
FTargetDeviceId FRemoteWindowsDevice::GetId() const
```

AST · строки 55–58

```
57 Возвращает FTargetDeviceId(TargetPlatformControls.PlatformName(), GetName())
```

<a id="sym-994740"></a>

## FRemoteWindowsDevice::GetName

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 60 · function

```
FString FRemoteWindowsDevice::GetName() const
```

AST · строки 60–63

```
62 Возвращает DeviceName
```

<a id="sym-994741"></a>

## FRemoteWindowsDevice::GetOperatingSystemName

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 65 · function

```
FString FRemoteWindowsDevice::GetOperatingSystemName()
```

AST · строки 65–69

```
68 Возвращает TEXT("Windows (64-bit)")
```

<a id="sym-994742"></a>

## FRemoteWindowsDevice::GetProcessSnapshot

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 71 · function

```
int32 FRemoteWindowsDevice::GetProcessSnapshot(TArray<FTargetDeviceProcessInfo> & OutProcessInfos)
```

AST · строки 71–74

```
73 Возвращает 0
```

<a id="sym-994743"></a>

## FRemoteWindowsDevice::GetPlatformSettings

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 76 · function

```
const class ITargetPlatformSettings & FRemoteWindowsDevice::GetPlatformSettings() const
```

Границы Ctags · строки 76–79

```
78 Возвращает *(TargetPlatformControls.GetTargetPlatformSettings())
```

<a id="sym-994744"></a>

## FRemoteWindowsDevice::GetPlatformControls

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 81 · function

```
const class ITargetPlatformControls & FRemoteWindowsDevice::GetPlatformControls() const
```

Границы Ctags · строки 81–84

```
83 Возвращает TargetPlatformControls
```

<a id="sym-994745"></a>

## FRemoteWindowsDevice::IsConnected

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 86 · function

```
bool FRemoteWindowsDevice::IsConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–89

```
88 Возвращает true
```

<a id="sym-994746"></a>

## FRemoteWindowsDevice::IsDefault

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 91 · function

```
bool FRemoteWindowsDevice::IsDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-994747"></a>

## FRemoteWindowsDevice::PowerOff

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 96 · function

```
bool FRemoteWindowsDevice::PowerOff(bool Force)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-994748"></a>

## FRemoteWindowsDevice::PowerOn

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 101 · function

```
bool FRemoteWindowsDevice::PowerOn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–104

```
103 Возвращает false
```

<a id="sym-994749"></a>

## FRemoteWindowsDevice::Reboot

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 106 · function

```
bool FRemoteWindowsDevice::Reboot(bool bReconnect=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–109

```
108 Возвращает false
```

<a id="sym-994750"></a>

## FRemoteWindowsDevice::SupportsFeature

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 111 · function

```
bool FRemoteWindowsDevice::SupportsFeature(ETargetDeviceFeatures Feature) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-994751"></a>

## FRemoteWindowsDevice::TerminateProcess

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 116 · function

```
bool FRemoteWindowsDevice::TerminateProcess(const int64 ProcessId)
```

AST · строки 116–119

```
118 Возвращает RunWdRemote( FString::Printf(TEXT("/action:terminate /processid:%lld"), ProcessId))
```

<a id="sym-994752"></a>

## FRemoteWindowsDevice::TerminateLaunchedProcess

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 121 · function

```
bool FRemoteWindowsDevice::TerminateLaunchedProcess(const FString & ProcessIdentifier)
```

AST · строки 121–125

```
123 Объявляет — int64 ProcessId = FCString::Atoi64(*ProcessIdentifier);
124 Возвращает (ProcessId > 0) && TerminateProcess(ProcessId)
```

<a id="sym-994753"></a>

## FRemoteWindowsDevice::SetUserCredentials

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 127 · function

```
void FRemoteWindowsDevice::SetUserCredentials(const FString & UserName,const FString & UserPassword)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-994754"></a>

## FRemoteWindowsDevice::GetUserCredentials

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 129 · function

```
bool FRemoteWindowsDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-994755"></a>

## FRemoteWindowsDevice::GetAllRemoteDeviceNames

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 134 · function

```
TArray<FString> FRemoteWindowsDevice::GetAllRemoteDeviceNames()
```

AST · строки 134–145

```
136 Объявляет — TArray<FString> Result;
140 Объявляет — TArray<FString> DeviceNames;
141 Вызывает GConfig->GetArray(TEXT("RemoteWin"), TEXT("DeviceNames"), DeviceNames, GEngineIni)
142 Вызывает Result.Append(DeviceNames)
144 Возвращает MoveTemp(Result)
```

<a id="sym-994756"></a>

## FRemoteWindowsDevice::DiscoverDevices

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 147 · function

```
TArray<ITargetDevicePtr> FRemoteWindowsDevice::DiscoverDevices(const ITargetPlatformControls & TargetPlatformControls)
```

AST · строки 147–156

```
149 Объявляет — TArray<ITargetDevicePtr> Devices;
150 Перебор — for (const FString& DeviceName : GetAllRemoteDeviceNames())
152   Вызывает Devices.Add(MakeShared<FRemoteWindowsDevice>(TargetPlatformControls, DeviceName))
155 Возвращает Devices
```

<a id="sym-994757"></a>

## FRemoteWindowsDevice::RunWdRemote

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 159 · function

```
bool FRemoteWindowsDevice::RunWdRemote(const FString & Parameters) const
```

Возвращает результат RunWdRemote с аргументами  Parameters, DeviceName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает RunWdRemote( Parameters, DeviceName )
```

<a id="sym-994758"></a>

## FRemoteWindowsDevice::RunWdRemote

Source/Developer/Windows/WindowsTargetPlatfomControls/Public/RemoteWindowsDevice.h, строка 164 · function

```
bool FRemoteWindowsDevice::RunWdRemote(const FString & Parameters,const FString & DeviceName)
```

AST · строки 164–187

```
166 Объявляет — FString CommandLineArgs = Parameters;
167 Если (!DeviceName.IsEmpty())
169   Обновляет CommandLineArgs операцией += с FString::Printf(TEXT(" /device:%s"), *DeviceName)
172 Объявляет — FString LocalAppData = FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"));
173 Объявляет — FString WdRemotePath = FPaths::Combine(LocalAppData, TEXT("Microsoft\\WinGet\\Links\\wdRemote.exe") );
174 Если (!FPaths::FileExists(WdRemotePath))
176   Вызывает UE_LOGF( LogRemoteWindowsTargetDevice, Error, "%ls not found!", *WdRemotePath)
177   Возвращает false
180 Объявляет — int32 ReturnCode = 0;
181 Объявляет — FString StdOut;
182 Объявляет — FString StdErr;
183 Вызывает FPlatformProcess::ExecProcess(*WdRemotePath, *CommandLineArgs, &ReturnCode, &StdOut, &StdErr)
185 Вызывает UE_CLOGF( (ReturnCode != 0), LogRemoteWindowsTargetDevice, Error, "wdremote %ls  - failed (0x%X)\n%ls\n%ls", *CommandLineArgs, ReturnCode, *StdOut, *StdErr)
186 Возвращает (ReturnCode == 0)
```

<a id="sym-994759"></a>

## FWindowsTargetPlatformModule::~FWindowsTargetPlatformModule

Source/Developer/Windows/WindowsTargetPlatform/Private/WindowsTargetPlatformModule.cpp, строка 20 · function

```
FWindowsTargetPlatformModule::~FWindowsTargetPlatformModule()
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-994760"></a>

## FWindowsTargetPlatformModule::GetTargetPlatforms

Source/Developer/Windows/WindowsTargetPlatform/Private/WindowsTargetPlatformModule.cpp, строка 27 · function

```
void FWindowsTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-994761"></a>

## FWindowsTargetPlatformModule::GetTargetPlatforms

Source/Developer/Windows/WindowsTargetPlatform/Private/WindowsTargetPlatformModule.cpp, строка 31 · function

```
void FWindowsTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms,TArray<ITargetPlatformSettings * > TargetPlatformSettings,TArray<ITargetPlatformControls * > TargetPlatformControls)
```

AST · строки 31–37

```
33 Перебор — for (ITargetPlatformControls* TargetPlatformControlsIt : TargetPlatformControls)
35   Вызывает TargetPlatforms.Add(new FTargetPlatformMerged(TargetPlatformControlsIt->GetTargetPlatformSettings(), TargetPlatformControlsIt))
```

<a id="sym-994762"></a>

## IMPLEMENT_MODULE

Source/Developer/Windows/WindowsTargetPlatform/Private/WindowsTargetPlatformModule.cpp, строка 42 · prototype

```
IMPLEMENT_MODULE(FWindowsTargetPlatformModule,WindowsTargetPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-994763"></a>

## UWindowsTargetSettings::PostInitProperties

Source/Developer/Windows/WindowsTargetPlatformSettings/Classes/WindowsTargetSettings.h, строка 51 · prototype

```
UE_API void UWindowsTargetSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0995.md#sym-994770)

<a id="sym-994764"></a>

## UWindowsTargetSettings::OverrideConfigSection

Source/Developer/Windows/WindowsTargetPlatformSettings/Classes/WindowsTargetSettings.h, строка 167 · function

```
void UWindowsTargetSettings::OverrideConfigSection(FString & InOutSectionName)
```

AST · строки 167–170

```
169 Записывает в InOutSectionName значение TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings")
```

<a id="sym-994765"></a>

## UWindowsTargetSettings::UWindowsTargetSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformClasses.cpp, строка 9 · function

```
UWindowsTargetSettings::UWindowsTargetSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-994766"></a>

## FilterShaderPlatform_D3D12

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformClasses.cpp, строка 15 · function

```
bool FilterShaderPlatform_D3D12(const FString & InShaderPlatform)
```

AST · строки 15–18

```
17 Возвращает InShaderPlatform == TEXT("PCD3D_SM6") || InShaderPlatform == TEXT("PCD3D_SM5") || InShaderPlatform == TEXT("PCD3D_ES31")
```

<a id="sym-994767"></a>

## FilterShaderPlatform_D3D11

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformClasses.cpp, строка 20 · function

```
bool FilterShaderPlatform_D3D11(const FString & InShaderPlatform)
```

AST · строки 20–23

```
22 Возвращает InShaderPlatform == TEXT("PCD3D_SM5") || InShaderPlatform == TEXT("PCD3D_ES31")
```

<a id="sym-994768"></a>

## FilterShaderPlatform_Vulkan

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformClasses.cpp, строка 25 · function

```
bool FilterShaderPlatform_Vulkan(const FString & InShaderPlatform)
```

AST · строки 25–28

```
27 Возвращает InShaderPlatform == TEXT("SF_VULKAN_SM5") || InShaderPlatform == TEXT("SF_VULKAN_SM6")
```

<a id="sym-994769"></a>

## AddToShaderFormatList

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformClasses.cpp, строка 31 · function

```
void AddToShaderFormatList(TArray<FString> & Dest,const TArray<FString> & Source,TFilterFunc FilterFunc)
```

AST · строки 31–40

```
33 Перебор — for (const FString& ShaderFormat : Source)
35   Если (FilterFunc(ShaderFormat))
37     Вызывает Dest.AddUnique(ShaderFormat)
```

<a id="sym-994770"></a>

## UWindowsTargetSettings::PostInitProperties

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformClasses.cpp, строка 42 · function

```
void UWindowsTargetSettings::PostInitProperties()
```

AST · строки 42–67

```
44 Вызывает Super::PostInitProperties()
46 Объявляет — FConfigFile LocalEngineIni;
47 Объявляет — FConfigFile* EngineIni = FConfigCacheIni::FindOrLoadPlatformConfig(LocalEngineIni, TEXT("Engine"), TEXT("Win64"));
51 Объявляет — bool bOldEnableRayTracing = false;
52 Если (EngineIni->GetBool(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("bEnableRayTracing"), bOldEnableRayTracing))
54   Записывает в RayTracingMode значение bOldEnableRayTracing ? ETargetSettingsRayTracingRuntimeMode::Full : ETargetSettingsRayTracingRuntimeMode::Disabled
55   Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UWindowsTargetSettings, RayTracingMode)), GetDefaultConfigFilename())
56   Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(FName(TEXT("bEnableRayTracing"))), GetDefaultConfigFilename())
57 Операция — ;
59 Если (!TargetedRHIs_DEPRECATED.IsEmpty())
61   Вызывает AddToShaderFormatList(D3D12TargetedShaderFormats, TargetedRHIs_DEPRECATED, &FilterShaderPlatform_D3D12)
62   Вызывает AddToShaderFormatList(D3D11TargetedShaderFormats, TargetedRHIs_DEPRECATED, &FilterShaderPlatform_D3D11)
63   Вызывает AddToShaderFormatList(VulkanTargetedShaderFormats, TargetedRHIs_DEPRECATED, &FilterShaderPlatform_Vulkan)
65   Вызывает TargetedRHIs_DEPRECATED.Empty()
```

<a id="sym-994771"></a>

## FWindowsTargetPlatformSettingsModule::~FWindowsTargetPlatformSettingsModule

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformSettingsModule.cpp, строка 27 · function

```
FWindowsTargetPlatformSettingsModule::~FWindowsTargetPlatformSettingsModule()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-994772"></a>

## FWindowsTargetPlatformSettingsModule::GetPlatformSettingsMaps

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformSettingsModule.cpp, строка 32 · function

```
void FWindowsTargetPlatformSettingsModule::GetPlatformSettingsMaps(TMap<FString,ITargetPlatformSettings * > & OutMap)
```

Выполняет присваивание OutMap из PlatformNameToPlatformSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в OutMap значение PlatformNameToPlatformSettings
```

<a id="sym-994773"></a>

## FWindowsTargetPlatformSettingsModule::GetCookedEditorPlatformSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformSettingsModule.cpp, строка 37 · function

```
ITargetPlatformSettings * FWindowsTargetPlatformSettingsModule::GetCookedEditorPlatformSettings()
```

AST · строки 37–40

```
39 Возвращает PlatformSettingsCookedEditor
```

<a id="sym-994774"></a>

## FWindowsTargetPlatformSettingsModule::GetCookedCookerPlatformSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformSettingsModule.cpp, строка 42 · function

```
ITargetPlatformSettings * FWindowsTargetPlatformSettingsModule::GetCookedCookerPlatformSettings()
```

AST · строки 42–45

```
44 Возвращает PlatformSettingsCookedCooker
```

<a id="sym-994775"></a>

## FWindowsTargetPlatformSettingsModule::GetTargetPlatformSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformSettingsModule.cpp, строка 63 · function

```
void FWindowsTargetPlatformSettingsModule::GetTargetPlatformSettings(TArray<ITargetPlatformSettings * > & TargetPlatforms)
```

AST · строки 63–95

```
66 Объявляет — ITargetPlatformSettings* GameTP = new TGenericWindowsTargetPlatformSettings<FWindowsPlatformProperties<false, false, false>>();
67 Вызывает TargetPlatforms.Add(GameTP)
68 Вызывает PlatformNameToPlatformSettings.Add(FWindowsPlatformProperties<false, false, false>::PlatformName(), GameTP)
70 Объявляет — ITargetPlatformSettings* EditorTP = new TGenericWindowsTargetPlatformSettings<FWindowsPlatformProperties<true, false, false>>();
71 Вызывает TargetPlatforms.Add(new TGenericWindowsTargetPlatformSettings<FWindowsPlatformProperties<true, false, false>>())
72 Вызывает PlatformNameToPlatformSettings.Add(FWindowsPlatformProperties<true, false, false>::PlatformName(), EditorTP)
74 Объявляет — ITargetPlatformSettings* ServerTP = new TGenericWindowsTargetPlatformSettings<FWindowsPlatformProperties<false, true, false>>();
75 Вызывает TargetPlatforms.Add(new TGenericWindowsTargetPlatformSettings<FWindowsPlatformProperties<false, true, false>>())
76 Вызывает PlatformNameToPlatformSettings.Add(FWindowsPlatformProperties<false, true, false>::PlatformName(), ServerTP)
78 Объявляет — ITargetPlatformSettings* ClientTP = new TGenericWindowsTargetPlatformSettings<FWindowsPlatformProperties<false, false, true>>();
79 Вызывает TargetPlatforms.Add(new TGenericWindowsTargetPlatformSettings<FWindowsPlatformProperties<false, false, true>>())
80 Вызывает PlatformNameToPlatformSettings.Add(FWindowsPlatformProperties<false, false, true>::PlatformName(), ClientTP)
82 Ветка препроцессора — #if WITH_ENGINE
84   Объявляет — bool bSupportCookedEditor;
85   Если (GConfig->GetBool(TEXT("CookedEditorSettings"), TEXT("bSupportCookedEditor"), bSupportCookedEditor, GGameIni) && bSupportCookedEditor)
87     Объявляет — ITargetPlatformSettings* CookedEditorTP = new TCookedEditorTargetPlatformSettings<FWindowsEditorTargetPlatformSettingsParent>();
88     Объявляет — ITargetPlatformSettings* CookedCookerTP = new TCookedCookerTargetPlatformSettings<FWindowsEditorTargetPlatformSettingsParent>();
89     Записывает в PlatformSettingsCookedEditor значение CookedEditorTP
90     Записывает в PlatformSettingsCookedCooker значение CookedCookerTP
91     Вызывает TargetPlatforms.Add(CookedEditorTP)
92     Вызывает TargetPlatforms.Add(CookedCookerTP)
```

<a id="sym-994776"></a>

## FWindowsTargetPlatformSettingsModule::StartupModule

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformSettingsModule.cpp, строка 101 · function

```
void FWindowsTargetPlatformSettingsModule::StartupModule()
```

AST · строки 101–107

```
104 Ветка препроцессора — #if 0
105   Вызывает FCoreDelegates::GetHotfixDelegate(EHotfixDelegates::Test).BindRaw(this, &FWindowsTargetPlatformSettingsModule::HotfixTest)
```

<a id="sym-994777"></a>

## FWindowsTargetPlatformSettingsModule::ShutdownModule

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformSettingsModule.cpp, строка 109 · function

```
void FWindowsTargetPlatformSettingsModule::ShutdownModule()
```

AST · строки 109–117

```
112 Ветка препроцессора — #if 0
113   Вызывает FCoreDelegates::GetHotfixDelegate(EHotfixDelegates::Test).Unbind()
116 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
```

<a id="sym-994778"></a>

## IMPLEMENT_MODULE

Source/Developer/Windows/WindowsTargetPlatformSettings/Private/WindowsTargetPlatformSettingsModule.cpp, строка 129 · prototype

```
IMPLEMENT_MODULE(FWindowsTargetPlatformSettingsModule,WindowsTargetPlatformSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-994779"></a>

## TGenericWindowsTargetPlatformSettings::TGenericWindowsTargetPlatformSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 32 · function

```
TGenericWindowsTargetPlatformSettings::TGenericWindowsTargetPlatformSettings()
```

AST · строки 32–58

```
35 Ветка препроцессора — #if WITH_ENGINE
36   Записывает в TextureLODSettings значение nullptr
37   Вызывает StaticMeshLODSettings.Initialize(this)
41   Объявляет — TArray<FName> TargetedShaderFormats;
42   Вызывает TGenericWindowsTargetPlatformSettings::GetAllTargetedShaderFormats(TargetedShaderFormats)
44   Объявляет — static FName NAME_PCD3D_SM6(TEXT("PCD3D_SM6"));
45   Объявляет — static FName NAME_PCD3D_SM5(TEXT("PCD3D_SM5"));
46   Объявляет — static FName NAME_VULKAN_SM5(TEXT("SF_VULKAN_SM5"));
47   Объявляет — static FName NAME_VULKAN_SM6(TEXT("SF_VULKAN_SM6"));
48   Объявляет — static FName NAME_PCD3D_ES3_1(TEXT("PCD3D_ES31"));
49   Объявляет — static FName NAME_SF_VULKAN_ES31(TEXT("SF_VULKAN_ES31"));
50   Объявляет — static FName NAME_OPENGL_150_ES3_1(TEXT("GLSL_150_ES31"));
53   Записывает в bRequiresEncodedHDRReflectionCaptures значение TargetedShaderFormats.Contains(NAME_SF_VULKAN_ES31) || TargetedShaderFormats.Contains(NAME_OPENGL_150_ES3_1) || TargetedShaderFormats.Contains(NAME_PCD3D_ES3_1)
```

<a id="sym-994780"></a>

## TGenericWindowsTargetPlatformSettings::SupportsFeature

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 64 · function

```
bool TGenericWindowsTargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

AST · строки 64–108

```
67 Если (Feature == ETargetPlatformFeatures::Packaging)
69   Возвращает (TProperties::HasEditorOnlyData() || !TProperties::IsServerOnly())
72 Если ( Feature == ETargetPlatformFeatures::ShouldSplitPaksIntoSmallerSizes )
74   Возвращает TProperties::IsClientOnly()
77 Если (Feature == ETargetPlatformFeatures::CanCookPackages)
79   Возвращает TProperties::HasEditorOnlyData()
82 Если (Feature == ETargetPlatformFeatures::MobileRendering)
84   Объявляет — static bool bCachedSupportsMobileRendering = false;
85   Ветка препроцессора — #if WITH_ENGINE
86     Объявляет — static bool bHasCachedValue = false;
87     Если (!bHasCachedValue)
89       Объявляет — TArray<FName> TargetedShaderFormats;
90       Вызывает GetAllTargetedShaderFormats(TargetedShaderFormats)
92       Перебор — for (const FName& Format : TargetedShaderFormats)
94         Если (IsMobilePlatform(ShaderFormatToLegacyShaderPlatform(Format)))
96           Записывает в bCachedSupportsMobileRendering значение true
97           Выходит из ближайшего цикла или switch — break;
100       Записывает в bHasCachedValue значение true
104   Возвращает bCachedSupportsMobileRendering
107 Возвращает TSuper::SupportsFeature(Feature)
```

<a id="sym-994781"></a>

## TGenericWindowsTargetPlatformSettings::IsRunningPlatform

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 110 · function

```
bool TGenericWindowsTargetPlatformSettings::IsRunningPlatform() const
```

AST · строки 110–114

```
113 Возвращает PLATFORM_WINDOWS && !UE_SERVER && !UE_GAME && WITH_EDITOR && TProperties::HasEditorOnlyData()
```

<a id="sym-994782"></a>

## TGenericWindowsTargetPlatformSettings::GetAllPossibleShaderFormats

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 116 · function

```
void TGenericWindowsTargetPlatformSettings::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 116–137

```
119 Если (!TProperties::IsServerOnly())
121   Объявляет — static FName NAME_PCD3D_SM6(TEXT("PCD3D_SM6"));
122   Объявляет — static FName NAME_PCD3D_SM5(TEXT("PCD3D_SM5"));
123   Объявляет — static FName NAME_VULKAN_ES31(TEXT("SF_VULKAN_ES31"));
124   Объявляет — static FName NAME_OPENGL_150_ES3_1(TEXT("GLSL_150_ES31"));
125   Объявляет — static FName NAME_VULKAN_SM5(TEXT("SF_VULKAN_SM5"));
126   Объявляет — static FName NAME_VULKAN_SM6(TEXT("SF_VULKAN_SM6"));
127   Объявляет — static FName NAME_PCD3D_ES3_1(TEXT("PCD3D_ES31"));
129   Вызывает OutFormats.AddUnique(NAME_PCD3D_SM5)
130   Вызывает OutFormats.AddUnique(NAME_PCD3D_SM6)
131   Вызывает OutFormats.AddUnique(NAME_VULKAN_ES31)
132   Вызывает OutFormats.AddUnique(NAME_OPENGL_150_ES3_1)
133   Вызывает OutFormats.AddUnique(NAME_VULKAN_SM5)
134   Вызывает OutFormats.AddUnique(NAME_VULKAN_SM6)
135   Вызывает OutFormats.AddUnique(NAME_PCD3D_ES3_1)
```

<a id="sym-994783"></a>

## TGenericWindowsTargetPlatformSettings::GetAllTargetedShaderFormatsInternal

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 139 · function

```
TArray<FName> TGenericWindowsTargetPlatformSettings::GetAllTargetedShaderFormatsInternal(TConstArrayView<const TCHAR * > RelevantSettings) const
```

AST · строки 139–178

```
142 Если (TProperties::IsServerOnly())
144   Возвращает TArray<FName>()
147 Объявляет — FConfigCacheIni* ConfigSystem = this->GetConfigSystem();
149 Объявляет — TArray<FString> TargetedShaderFormats;
151 Перебор — for (const TCHAR* Name : RelevantSettings)
153   Объявляет — TArray<FString> NewTargetedShaderFormats;
154   Вызывает ConfigSystem->GetArray(WIN_SECTION_TEXT, Name, NewTargetedShaderFormats, GEngineIni)
156   Перебор — for (const FString& NewShaderFormat : NewTargetedShaderFormats)
158     Вызывает TargetedShaderFormats.AddUnique(NewShaderFormat)
163 Объявляет — TArray<FName> PossibleShaderFormats;
164 Вызывает GetAllPossibleShaderFormats(PossibleShaderFormats)
166 Объявляет — TArray<FName> OutFormats;
167 Перебор — for (const FString& ShaderFormat : TargetedShaderFormats)
169   Объявляет — const FName ShaderFormatName(*ShaderFormat, FNAME_Find);
171   Если (!ShaderFormatName.IsNone() && PossibleShaderFormats.Contains(ShaderFormatName))
173     Вызывает OutFormats.Emplace(ShaderFormatName)
177 Возвращает OutFormats
```

<a id="sym-994784"></a>

## TGenericWindowsTargetPlatformSettings::GetAllTargetedShaderFormats

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 180 · function

```
void TGenericWindowsTargetPlatformSettings::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 180–194

```
184 Объявляет — const TCHAR* const RelevantSettings[] = { TEXT("TargetedRHIs"), TEXT("D3D12TargetedShaderFormats"), TEXT("D3D11TargetedShaderFormats"), TEXT("VulkanTargetedShaderFormats") };
192 Объявляет — static const TArray<FName> CachedFormats = GetAllTargetedShaderFormatsInternal(RelevantSettings);
193 Записывает в OutFormats значение CachedFormats
```

<a id="sym-994785"></a>

## TGenericWindowsTargetPlatformSettings::GetRayTracingShaderFormats

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 196 · function

```
void TGenericWindowsTargetPlatformSettings::GetRayTracingShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 196–212

```
198 Если (UsesRayTracing())
200   Объявляет — const TCHAR* const RelevantSettings[] = { TEXT("VulkanTargetedShaderFormats") };
205   Объявляет — static const TArray<FName> CachedFormats = GetAllTargetedShaderFormatsInternal(RelevantSettings);
206   Записывает в OutFormats значение CachedFormats
209   Объявляет — static FName NAME_PCD3D_SM6(TEXT("PCD3D_SM6"));
210   Вызывает OutFormats.Emplace(NAME_PCD3D_SM6)
```

<a id="sym-994786"></a>

## TGenericWindowsTargetPlatformSettings::GetPossibleArchitectures

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 214 · function

```
void TGenericWindowsTargetPlatformSettings::GetPossibleArchitectures(TArray<FString> & OutArchitectures) const
```

AST · строки 214–220

```
217 Вызывает OutArchitectures.Add(TEXT("x64"))
218 Вызывает OutArchitectures.Add(TEXT("arm64"))
219 Вызывает OutArchitectures.Add(TEXT("arm64ec"))
```

<a id="sym-994787"></a>

## TGenericWindowsTargetPlatformSettings::GetHostArchitecture

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 222 · function

```
FString TGenericWindowsTargetPlatformSettings::GetHostArchitecture() const
```

Возвращает результат FPlatformMisc::GetHostArchitecture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает FPlatformMisc::GetHostArchitecture()
```

<a id="sym-994788"></a>

## TGenericWindowsTargetPlatformSettings::GetReflectionCaptureFormats

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 229 · function

```
void TGenericWindowsTargetPlatformSettings::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

AST · строки 229–237

```
231 Если (bRequiresEncodedHDRReflectionCaptures)
233   Вызывает OutFormats.Add(FName(TEXT("EncodedHDR")))
236 Вызывает OutFormats.Add(FName(TEXT("FullHDR")))
```

<a id="sym-994789"></a>

## TGenericWindowsTargetPlatformSettings::GetShaderFormatModuleHints

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 239 · function

```
void TGenericWindowsTargetPlatformSettings::GetShaderFormatModuleHints(TArray<FName> & OutModuleNames) const
```

AST · строки 239–244

```
241 Вызывает OutModuleNames.Add(TEXT("ShaderFormatD3D"))
242 Вызывает OutModuleNames.Add(TEXT("ShaderFormatOpenGL"))
243 Вызывает OutModuleNames.Add(TEXT("VulkanShaderFormat"))
```

<a id="sym-994790"></a>

## TGenericWindowsTargetPlatformSettings::GetStaticMeshLODSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 246 · function

```
const class FStaticMeshLODSettings & TGenericWindowsTargetPlatformSettings::GetStaticMeshLODSettings() const
```

Границы Ctags · строки 246–249

```
248 Возвращает StaticMeshLODSettings
```

<a id="sym-994791"></a>

## TGenericWindowsTargetPlatformSettings::GetTextureLODSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 252 · function

```
const UTextureLODSettings & TGenericWindowsTargetPlatformSettings::GetTextureLODSettings() const
```

Границы Ctags · строки 252–255

```
254 Возвращает *TextureLODSettings
```

<a id="sym-994792"></a>

## TGenericWindowsTargetPlatformSettings::RegisterTextureLODSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 257 · function

```
void TGenericWindowsTargetPlatformSettings::RegisterTextureLODSettings(const UTextureLODSettings * InTextureLODSettings)
```

Выполняет присваивание TextureLODSettings из InTextureLODSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в TextureLODSettings значение InTextureLODSettings
```

<a id="sym-994793"></a>

## TGenericWindowsTargetPlatformSettings::ShouldStripNaniteFallbackMeshes

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 264 · function

```
bool TGenericWindowsTargetPlatformSettings::ShouldStripNaniteFallbackMeshes() const
```

AST · строки 264–270

```
266 Объявляет — bool bGenerateNaniteFallbackMeshes = true;
267 Вызывает GConfig->GetBool(WIN_SECTION_TEXT, TEXT("bGenerateNaniteFallbackMeshes"), bGenerateNaniteFallbackMeshes, GEngineIni)
269 Возвращает !bGenerateNaniteFallbackMeshes
```

<a id="sym-994794"></a>

## TGenericWindowsTargetPlatformSettings::UsesDistanceFields

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 272 · function

```
bool TGenericWindowsTargetPlatformSettings::UsesDistanceFields() const
```

AST · строки 272–278

```
274 Объявляет — bool bEnableDistanceFields = false;
275 Вызывает GConfig->GetBool(WIN_SECTION_TEXT, TEXT("bEnableDistanceFields"), bEnableDistanceFields, GEngineIni)
277 Возвращает bEnableDistanceFields && TSuper::UsesDistanceFields()
```

<a id="sym-994795"></a>

## TGenericWindowsTargetPlatformSettings::UsesRayTracing

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 280 · function

```
bool TGenericWindowsTargetPlatformSettings::UsesRayTracing() const
```

AST · строки 280–283

```
282 Возвращает GetRayTracingMode() != ERayTracingRuntimeMode::Disabled
```

<a id="sym-994796"></a>

## TGenericWindowsTargetPlatformSettings::GetRayTracingMode

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/GenericWindowsTargetPlatformSettings.h, строка 285 · function

```
ERayTracingRuntimeMode TGenericWindowsTargetPlatformSettings::GetRayTracingMode() const
```

AST · строки 285–293

```
287 Если (!TTargetPlatformSettingsBase<TProperties>::UsesRayTracing())
289   Возвращает ERayTracingRuntimeMode::Disabled
292 Возвращает TTargetPlatformSettingsBase<TProperties>::ParseRuntimeRayTracingMode(WIN_SECTION_TEXT)
```

<a id="sym-994797"></a>

## IWindowsTargetPlatformSettingsModule::GetPlatformSettingsMaps

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/IWindowsTargetPlatformSettingsModule.h, строка 16 · prototype

```
void IWindowsTargetPlatformSettingsModule::GetPlatformSettingsMaps(TMap<FString,ITargetPlatformSettings * > & OutMap)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994798"></a>

## IWindowsTargetPlatformSettingsModule::GetCookedEditorPlatformSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/IWindowsTargetPlatformSettingsModule.h, строка 17 · prototype

```
ITargetPlatformSettings * IWindowsTargetPlatformSettingsModule::GetCookedEditorPlatformSettings()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994799"></a>

## IWindowsTargetPlatformSettingsModule::GetCookedCookerPlatformSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/Public/IWindowsTargetPlatformSettingsModule.h, строка 18 · prototype

```
ITargetPlatformSettings * IWindowsTargetPlatformSettingsModule::GetCookedCookerPlatformSettings()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994800"></a>

## UE::Zen::FAsyncCbPackageReceiver::FAsyncCbPackageReceiver

Source/Developer/Zen/Internal/ZenAsyncCbPackageReceiver.h, строка 20 · prototype

```
UE::Zen::FAsyncCbPackageReceiver::FAsyncCbPackageReceiver(const FAsyncCbPackageReceiver &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-994801"></a>

## UE::Zen::FAsyncCbPackageReceiver::operator =

Source/Developer/Zen/Internal/ZenAsyncCbPackageReceiver.h, строка 21 · prototype

```
FAsyncCbPackageReceiver & UE::Zen::FAsyncCbPackageReceiver::operator =(const FAsyncCbPackageReceiver &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-994802"></a>

## UE::Zen::FAsyncCbPackageReceiver::FAsyncCbPackageReceiver

Source/Developer/Zen/Internal/ZenAsyncCbPackageReceiver.h, строка 23 · prototype

```
UE::Zen::FAsyncCbPackageReceiver::FAsyncCbPackageReceiver(THttpUniquePtr<IHttpRequest> && InRequest,FZenServiceInstance & InZenServiceInstance,FOnComplete && InOnComplete,int InMaxAttempts,bool InUseSoftRecovery)
```

Реализация для этой записи пока не установлена.

<a id="sym-994803"></a>

## UE::Zen::FAsyncCbPackageReceiver::GetHttpResponse

Source/Developer/Zen/Internal/ZenAsyncCbPackageReceiver.h, строка 30 · prototype

```
const IHttpResponse & UE::Zen::FAsyncCbPackageReceiver::GetHttpResponse()
```

[Разбор связанной реализации](symbols-0995.md#sym-994982)

<a id="sym-994804"></a>

## UE::Zen::FAsyncCbPackageReceiver::GetResponsePackage

Source/Developer/Zen/Internal/ZenAsyncCbPackageReceiver.h, строка 31 · prototype

```
const FCbPackage & UE::Zen::FAsyncCbPackageReceiver::GetResponsePackage()
```

[Разбор связанной реализации](symbols-0995.md#sym-994983)

<a id="sym-994805"></a>

## UE::Zen::FAsyncCbPackageReceiver::SendAsync

Source/Developer/Zen/Internal/ZenAsyncCbPackageReceiver.h, строка 33 · prototype

```
void UE::Zen::FAsyncCbPackageReceiver::SendAsync()
```

[Разбор связанной реализации](symbols-0995.md#sym-994984)

<a id="sym-994806"></a>

## UE::Zen::FAsyncCbPackageReceiver::GetPayloadAsString

Source/Developer/Zen/Internal/ZenAsyncCbPackageReceiver.h, строка 35 · prototype

```
FString UE::Zen::FAsyncCbPackageReceiver::GetPayloadAsString() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994987)

<a id="sym-994807"></a>

## UE::Zen::FAsyncCbPackageReceiver::OnCreate

Source/Developer/Zen/Internal/ZenAsyncCbPackageReceiver.h, строка 39 · prototype

```
IHttpReceiver * UE::Zen::FAsyncCbPackageReceiver::OnCreate(IHttpResponse & LocalResponse)
```

[Разбор связанной реализации](symbols-0995.md#sym-994985)

<a id="sym-994808"></a>

## UE::Zen::FAsyncCbPackageReceiver::OnComplete

Source/Developer/Zen/Internal/ZenAsyncCbPackageReceiver.h, строка 40 · prototype

```
IHttpReceiver * UE::Zen::FAsyncCbPackageReceiver::OnComplete(IHttpResponse & LocalResponse)
```

[Разбор связанной реализации](symbols-0995.md#sym-994986)

<a id="sym-994809"></a>

## UE::Zen::Memcpy

Source/Developer/Zen/Internal/ZenBackendUtils.h, строка 15 · function

```
void UE::Zen::Memcpy(void * Dest,const FCompositeBuffer & Source,size_t SourceOffset,size_t Size)
```

AST · строки 15–51

```
17 Объявляет — uint64 Offset = 0;
18 Объявляет — uint64 EndOffset = SourceOffset + Size;
19 Перебор — for (const FSharedBuffer& Segment : Source.GetSegments())
21   Объявляет — uint64 SegmentEnd = Offset + Segment.GetSize();
22   Объявляет — bool bDone = false;
23   Если (SegmentEnd > EndOffset)
25     Записывает в bDone значение true
26     Записывает в SegmentEnd значение EndOffset
28   Если (Offset < SourceOffset)
30     Если (SegmentEnd >= SourceOffset)
32       Объявляет — const uint8* SegData = reinterpret_cast<const uint8*>(Segment.GetData()) + (SourceOffset - Offset);
33       Объявляет — uint64 CopySize = SegmentEnd - SourceOffset;
34       Вызывает FMemory::Memcpy(Dest, SegData, CopySize)
35       Записывает в Dest значение static_cast<uint8*>(Dest) + CopySize
38   Иначе
40     Объявляет — uint64 CopySize = SegmentEnd - Offset;
41     Вызывает FMemory::Memcpy(Dest, Segment.GetData(), CopySize)
42     Записывает в Dest значение static_cast<uint8*>(Dest) + CopySize
44   Записывает в Offset значение SegmentEnd
45   Если (bDone)
47     Выходит из ближайшего цикла или switch — break;
50 Вызывает check(Offset == EndOffset)
```

<a id="sym-994810"></a>

## UE::Zen::Build::TryParseBuildReferenceFromUrl

Source/Developer/Zen/Internal/ZenBuildUtils.h, строка 31 · prototype

```
UE_API bool UE::Zen::Build::TryParseBuildReferenceFromUrl(FStringView Url,FBuildReference & OutReference)
```

[Разбор связанной реализации](symbols-0995.md#sym-994988)

<a id="sym-994811"></a>

## UE::Zen::FCbPackageReceiver::FCbPackageReceiver

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 18 · prototype

```
UE::Zen::FCbPackageReceiver::FCbPackageReceiver(const FCbPackageReceiver &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-994812"></a>

## UE::Zen::FCbPackageReceiver::operator =

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 19 · prototype

```
FCbPackageReceiver & UE::Zen::FCbPackageReceiver::operator =(const FCbPackageReceiver &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-994813"></a>

## UE::Zen::FCbPackageReceiver::FCbPackageReceiver

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 21 · prototype

```
UE::Zen::FCbPackageReceiver::FCbPackageReceiver(FCbPackage & OutPackage,IHttpReceiver * InNext=nullptr)
```

[Разбор связанной реализации](symbols-0995.md#sym-994990)

<a id="sym-994814"></a>

## UE::Zen::FCbPackageReceiver::Reset

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 23 · prototype

```
void UE::Zen::FCbPackageReceiver::Reset()
```

[Разбор связанной реализации](symbols-0995.md#sym-994991)

<a id="sym-994815"></a>

## UE::Zen::FCbPackageReceiver::Body

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 24 · prototype

```
const FMemoryView UE::Zen::FCbPackageReceiver::Body() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994992)

<a id="sym-994816"></a>

## UE::Zen::FCbPackageReceiver::ShouldRetry

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 26 · prototype

```
bool UE::Zen::FCbPackageReceiver::ShouldRetry(FZenServiceInstance & ZenServiceInstance,IHttpResponse & LocalResponse,bool UseSoftRecovery) const
```

Реализация для этой записи пока не установлена.

<a id="sym-994817"></a>

## UE::Zen::FCbPackageReceiver::GetPayloadAsString

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 28 · prototype

```
FString UE::Zen::FCbPackageReceiver::GetPayloadAsString(EHttpMediaType ContentType,FMemoryView BodyView)
```

[Разбор связанной реализации](symbols-0995.md#sym-994995)

<a id="sym-994818"></a>

## UE::Zen::FCbPackageReceiver::OnCreate

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 31 · prototype

```
IHttpReceiver * UE::Zen::FCbPackageReceiver::OnCreate(IHttpResponse & Response)
```

[Разбор связанной реализации](symbols-0995.md#sym-994996)

<a id="sym-994819"></a>

## UE::Zen::FCbPackageReceiver::OnComplete

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 32 · prototype

```
IHttpReceiver * UE::Zen::FCbPackageReceiver::OnComplete(IHttpResponse & Response)
```

[Разбор связанной реализации](symbols-0995.md#sym-994997)

<a id="sym-994820"></a>

## UE::Zen::FCbPackageReceiver::TryRecover

Source/Developer/Zen/Internal/ZenCbPackageReceiver.h, строка 34 · prototype

```
bool UE::Zen::FCbPackageReceiver::TryRecover(Zen::FZenServiceInstance & ZenServiceInstance,bool UseSoftRecovery) const
```

[Разбор связанной реализации](symbols-0995.md#sym-994994)

<a id="sym-994821"></a>

## UE::Zen::IZenClient::~IZenClient

Source/Developer/Zen/Internal/ZenClient.h, строка 40 · prototype

```
UE::Zen::IZenClient::~IZenClient()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-994822"></a>

## UE::Zen::IZenClient::Connect

Source/Developer/Zen/Internal/ZenClient.h, строка 42 · prototype

```
bool UE::Zen::IZenClient::Connect(FStringView Host,int32 Port)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994823"></a>

## UE::Zen::IZenClient::Disconnect

Source/Developer/Zen/Internal/ZenClient.h, строка 43 · prototype

```
void UE::Zen::IZenClient::Disconnect()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994824"></a>

## UE::Zen::IZenClient::IsConnected

Source/Developer/Zen/Internal/ZenClient.h, строка 44 · prototype

```
bool UE::Zen::IZenClient::IsConnected() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994825"></a>

## UE::Zen::IZenClient::SendRequest

Source/Developer/Zen/Internal/ZenClient.h, строка 46 · prototype

```
bool UE::Zen::IZenClient::SendRequest(FCbPackage && Request,FOnStreamResponse && OnResponse)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994826"></a>

## UE::Zen::IZenClient::SendRequest

Source/Developer/Zen/Internal/ZenClient.h, строка 47 · prototype

```
bool UE::Zen::IZenClient::SendRequest(FCbObject && Request,FOnStreamResponse && OnResponse)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994827"></a>

## UE::Zen::IZenClient::SendStreamRequest

Source/Developer/Zen/Internal/ZenClient.h, строка 48 · prototype

```
bool UE::Zen::IZenClient::SendStreamRequest(FCbObject && Request,FOnStreamResponse && OnStreamResponse)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994828"></a>

## UE::Zen::IZenClient::Create

Source/Developer/Zen/Internal/ZenClient.h, строка 50 · prototype

```
TUniquePtr<IZenClient> UE::Zen::IZenClient::Create()
```

[Разбор связанной реализации](symbols-0996.md#sym-995058)

<a id="sym-994829"></a>

## UE::Zen::IZenClientPool::~IZenClientPool

Source/Developer/Zen/Internal/ZenClient.h, строка 59 · prototype

```
UE::Zen::IZenClientPool::~IZenClientPool()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-994830"></a>

## UE::Zen::IZenClientPool::Connect

Source/Developer/Zen/Internal/ZenClient.h, строка 61 · prototype

```
bool UE::Zen::IZenClientPool::Connect(FStringView Host,int32 Port,int32 PoolSize=8)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994831"></a>

## UE::Zen::IZenClientPool::Disconnect

Source/Developer/Zen/Internal/ZenClient.h, строка 62 · prototype

```
void UE::Zen::IZenClientPool::Disconnect()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994832"></a>

## UE::Zen::IZenClientPool::IsConnected

Source/Developer/Zen/Internal/ZenClient.h, строка 63 · prototype

```
bool UE::Zen::IZenClientPool::IsConnected() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994833"></a>

## UE::Zen::IZenClientPool::SendRequest

Source/Developer/Zen/Internal/ZenClient.h, строка 65 · prototype

```
bool UE::Zen::IZenClientPool::SendRequest(FCbPackage && Request,FOnStreamResponse && OnResponse)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994834"></a>

## UE::Zen::IZenClientPool::SendRequest

Source/Developer/Zen/Internal/ZenClient.h, строка 66 · prototype

```
bool UE::Zen::IZenClientPool::SendRequest(FCbObject && Request,FOnStreamResponse && OnResponse)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994835"></a>

## UE::Zen::IZenClientPool::SendStreamRequest

Source/Developer/Zen/Internal/ZenClient.h, строка 67 · prototype

```
bool UE::Zen::IZenClientPool::SendStreamRequest(FCbObject && Request,FOnStreamResponse && OnStreamResponse)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-994836"></a>

## UE::Zen::IZenClientPool::Create

Source/Developer/Zen/Internal/ZenClient.h, строка 69 · prototype

```
TUniquePtr<IZenClientPool> UE::Zen::IZenClientPool::Create()
```

[Разбор связанной реализации](symbols-0996.md#sym-995077)

<a id="sym-994837"></a>

## UE::Zen::OpLog::SaveCbAttachment

Source/Developer/Zen/Internal/ZenSerialization.h, строка 18 · prototype

```
void UE::Zen::OpLog::SaveCbAttachment(const FCbAttachment & Attachment,FCbWriter & Writer)
```

[Разбор связанной реализации](symbols-0996.md#sym-995084)

<a id="sym-994838"></a>

## UE::Zen::OpLog::SaveCbPackage

Source/Developer/Zen/Internal/ZenSerialization.h, строка 19 · prototype

```
void UE::Zen::OpLog::SaveCbPackage(const FCbPackage & Package,FCbWriter & Writer)
```

[Разбор связанной реализации](symbols-0996.md#sym-995085)

<a id="sym-994839"></a>

## UE::Zen::OpLog::SaveCbPackage

Source/Developer/Zen/Internal/ZenSerialization.h, строка 20 · prototype

```
void UE::Zen::OpLog::SaveCbPackage(const FCbPackage & Package,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0996.md#sym-995086)

<a id="sym-994840"></a>

## UE::Zen::OpLog::TryLoadCbPackage

Source/Developer/Zen/Internal/ZenSerialization.h, строка 21 · prototype

```
bool UE::Zen::OpLog::TryLoadCbPackage(FCbPackage & Package,FArchive & Ar,FCbBufferAllocator Allocator=FUniqueBuffer::Alloc)
```

[Разбор связанной реализации](symbols-0996.md#sym-995087)

<a id="sym-994841"></a>

## UE::Zen::Http::SaveCbPackage

Source/Developer/Zen/Internal/ZenSerialization.h, строка 35 · prototype

```
void UE::Zen::Http::SaveCbPackage(const FCbPackage & Package,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0996.md#sym-995089)

<a id="sym-994842"></a>

## UE::Zen::Http::TryLoadCbPackage

Source/Developer/Zen/Internal/ZenSerialization.h, строка 36 · prototype

```
bool UE::Zen::Http::TryLoadCbPackage(FCbPackage & Package,FArchive & Ar,FCbBufferAllocator Allocator=FUniqueBuffer::Alloc)
```

[Разбор связанной реализации](symbols-0996.md#sym-995091)

<a id="sym-994843"></a>

## UE::Zen::IsSuccessCode

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 35 · function

```
bool UE::Zen::IsSuccessCode(int ResponseCode)
```

AST · строки 35–38

```
37 Возвращает 200 <= ResponseCode && ResponseCode < 300
```

<a id="sym-994844"></a>

## UE::Zen::GetMimeType

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 54 · function

```
FStringView UE::Zen::GetMimeType(EContentType Type)
```

AST · строки 54–77

```
56 Выбор ветви — switch (Type)
58   Ветка EContentType::Binary
59     Возвращает TEXTVIEW("application/octet-stream")
60   Ветка EContentType::Text
61     Возвращает TEXTVIEW("text/plain")
62   Ветка EContentType::JSON
63     Возвращает TEXTVIEW("application/json")
64   Ветка EContentType::CbObject
65     Возвращает TEXTVIEW("application/x-ue-cb")
66   Ветка EContentType::CbPackage
67     Возвращает TEXTVIEW("application/x-ue-cbpkg")
68   Ветка EContentType::YAML
69     Возвращает TEXTVIEW("text/yaml")
70   Ветка EContentType::CbPackageOffer
71     Возвращает TEXTVIEW("application/x-ue-offer")
72   Ветка EContentType::CompressedBinary
73     Возвращает TEXTVIEW("application/x-ue-comp")
74   Ветка default
75     Возвращает TEXTVIEW("unknown")
```

<a id="sym-994845"></a>

## UE::Zen::FZenHttpRequest::FZenHttpRequest

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 89 · prototype

```
UE::Zen::FZenHttpRequest::FZenHttpRequest(const FZenServiceEndpoint & InDomain,bool bInLogErrors,uint32 InConnectTimeoutMS=0,uint32 InTimeoutMS=0)
```

[Разбор связанной реализации](symbols-0996.md#sym-995099)

<a id="sym-994846"></a>

## UE::Zen::FZenHttpRequest::~FZenHttpRequest

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 90 · prototype

```
UE::Zen::FZenHttpRequest::~FZenHttpRequest()
```

[Разбор связанной реализации](symbols-0996.md#sym-995100)

<a id="sym-994847"></a>

## UE::Zen::FZenHttpRequest::Reset

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 95 · prototype

```
void UE::Zen::FZenHttpRequest::Reset()
```

[Разбор связанной реализации](symbols-0996.md#sym-995101)

Комментарий исходника

```
Resets all options on the request except those that should always be set.
```

<a id="sym-994848"></a>

## UE::Zen::FZenHttpRequest::Initialize

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 100 · prototype

```
void UE::Zen::FZenHttpRequest::Initialize(bool bInLogErrors)
```

[Разбор связанной реализации](symbols-0996.md#sym-995102)

Комментарий исходника

```
Initializes a previously-allocated FZenHttpRequest with the options that can vary between requests
```

<a id="sym-994849"></a>

## UE::Zen::FZenHttpRequest::GetResponseCode

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 103 · function

```
const int UE::Zen::FZenHttpRequest::GetResponseCode() const
```

Возвращает результат int с аргументами ResponseCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает int(ResponseCode)
```

<a id="sym-994850"></a>

## UE::Zen::FZenHttpRequest::GetErrorCode

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 108 · function

```
const int UE::Zen::FZenHttpRequest::GetErrorCode() const
```

Возвращает результат int с аргументами CurlResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает int(CurlResult)
```

<a id="sym-994851"></a>

## UE::Zen::FZenHttpRequest::GetError

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 113 · prototype

```
FAnsiStringView UE::Zen::FZenHttpRequest::GetError() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995103)

<a id="sym-994852"></a>

## UE::Zen::FZenHttpRequest::GetDetailedResultString

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 115 · prototype

```
FString UE::Zen::FZenHttpRequest::GetDetailedResultString(FStringView Uri) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995125)

<a id="sym-994853"></a>

## UE::Zen::FZenHttpRequest::GetResponseFormatValid

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 117 · function

```
const bool UE::Zen::FZenHttpRequest::GetResponseFormatValid() const
```

AST · строки 117–120

```
119 Возвращает bResponseFormatValid
```

<a id="sym-994854"></a>

## UE::Zen::FZenHttpRequest::GetBytesSent

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 123 · function

```
const size_t UE::Zen::FZenHttpRequest::GetBytesSent() const
```

AST · строки 123–126

```
125 Возвращает BytesSent
```

<a id="sym-994855"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingPut

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 144 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformBlockingPut(const TCHAR * Uri,const FCompositeBuffer & Buffer,EContentType ContentType)
```

[Разбор связанной реализации](symbols-0996.md#sym-995105)

Комментарий исходника

```
Upload buffer using the request, using PUT verb
@param Uri Url to use.
@param Buffer Data to upload
@param ContentType The content MIME type.
@return Result of the request
```

<a id="sym-994856"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingDownload

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 154 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformBlockingDownload(FStringView Uri,TArray64<uint8> * Buffer,EContentType AcceptType)
```

[Разбор связанной реализации](symbols-0996.md#sym-995113)

Комментарий исходника

```
Download an url into a buffer using the request.
@param Uri Url to use.
@param Buffer Optional buffer where data should be downloaded to. If this is null then
downloaded data will be stored in an internal buffer and accessed via GetResponseAsString
@param ContentType The MIME type to accept.
@return Result of the request
```

<a id="sym-994857"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingDownload

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 162 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformBlockingDownload(const TCHAR * Uri,FCbPackage & OutPackage)
```

[Разбор связанной реализации](symbols-0996.md#sym-995114)

Комментарий исходника

```
Download an url into a buffer using the request.
@param Uri Url to use.
@param OutPackage Package instance which will receive the data
@result Request success/failure status
```

<a id="sym-994858"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingHead

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 170 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformBlockingHead(FStringView Uri,EContentType AcceptType)
```

[Разбор связанной реализации](symbols-0996.md#sym-995115)

Комментарий исходника

```
Query an url using the request. Queries can use either "Head" or "Delete" verbs.
@param Uri Url to use.
@param ContentType The MIME type to accept.
@return Result of the request
```

<a id="sym-994859"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingDelete

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 177 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformBlockingDelete(FStringView Uri)
```

[Разбор связанной реализации](symbols-0996.md#sym-995116)

Комментарий исходника

```
Query an url using the request. Queries can use either "Head" or "Delete" verbs.
@param Uri Url to use.
@return Result of the request
```

<a id="sym-994860"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingPostPackage

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 179 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformBlockingPostPackage(FStringView Uri,const FCbPackage & Package,EContentType AcceptType=EContentType::UnknownContentType)
```

[Разбор связанной реализации](symbols-0996.md#sym-995107)

<a id="sym-994861"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingPost

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 181 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformBlockingPost(FStringView Uri,FCbObjectView Obj,EContentType AcceptType=EContentType::UnknownContentType)
```

[Разбор связанной реализации](symbols-0996.md#sym-995106)

<a id="sym-994862"></a>

## UE::Zen::FZenHttpRequest::PerformBlockingPost

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 183 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformBlockingPost(FStringView Uri,FMemoryView Payload,EContentType ContentType=EContentType::Binary,EContentType AcceptType=EContentType::UnknownContentType)
```

[Разбор связанной реализации](symbols-0996.md#sym-995112)

<a id="sym-994863"></a>

## UE::Zen::FZenHttpRequest::PerformRpc

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 186 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformRpc(FStringView Uri,FCbObjectView Request,FCbPackage & OutResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995108)

<a id="sym-994864"></a>

## UE::Zen::FZenHttpRequest::PerformRpc

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 187 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformRpc(FStringView Uri,const FCbPackage & Request,FCbPackage & OutResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995109)

<a id="sym-994865"></a>

## UE::Zen::FZenHttpRequest::GetResponseAsString

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 192 · prototype

```
FString UE::Zen::FZenHttpRequest::GetResponseAsString() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995124)

Комментарий исходника

```
Returns the response buffer as a string. Note that if the request is performed
with an external buffer as target buffer this string will be empty.
```

<a id="sym-994866"></a>

## UE::Zen::FZenHttpRequest::GetResponseBuffer

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 197 · function

```
const TArray64<uint8> & UE::Zen::FZenHttpRequest::GetResponseBuffer() const
```

Границы Ctags · строки 197–200

```
199 Возвращает ResponseBuffer
```

<a id="sym-994867"></a>

## UE::Zen::FZenHttpRequest::GetResponseAsObject

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 202 · prototype

```
FCbObjectView UE::Zen::FZenHttpRequest::GetResponseAsObject() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995126)

<a id="sym-994868"></a>

## UE::Zen::FZenHttpRequest::GetResponseAsPackage

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 203 · prototype

```
FCbPackage UE::Zen::FZenHttpRequest::GetResponseAsPackage() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995111)

<a id="sym-994869"></a>

## UE::Zen::FZenHttpRequest::GetHeader

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 205 · prototype

```
bool UE::Zen::FZenHttpRequest::GetHeader(const ANSICHAR * Header,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995120)

<a id="sym-994870"></a>

## UE::Zen::FZenHttpRequest::LexResponseCodeToString

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 207 · prototype

```
FAnsiStringView UE::Zen::FZenHttpRequest::LexResponseCodeToString(int HttpCode)
```

[Разбор связанной реализации](symbols-0996.md#sym-995121)

<a id="sym-994871"></a>

## UE::Zen::FZenHttpRequest::AddHeader

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 235 · prototype

```
void UE::Zen::FZenHttpRequest::AddHeader(FStringView Header,FStringView Value)
```

[Разбор связанной реализации](symbols-0996.md#sym-995104)

<a id="sym-994872"></a>

## UE::Zen::FZenHttpRequest::LogResult

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 249 · prototype

```
void UE::Zen::FZenHttpRequest::LogResult(long Result,const TCHAR * Uri,RequestVerb Verb) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 382](symbols-0996.md#sym-995119)

<a id="sym-994873"></a>

## UE::Zen::FZenHttpRequest::PerformBlocking

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 258 · prototype

```
Result UE::Zen::FZenHttpRequest::PerformBlocking(FStringView Uri,RequestVerb Verb,uint64 ContentLength)
```

[Разбор связанной реализации](symbols-0996.md#sym-995119)

Комментарий исходника

```
Performs the request, blocking until finished.
@param Uri Address on the domain to query
@param Verb HTTP verb to use
@param Buffer Optional buffer to directly receive the result of the request.
If unset the response body will be stored in the request.
```

<a id="sym-994874"></a>

## UE::Zen::FZenHttpRequest::ParseRpcResponse

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 260 · prototype

```
FZenHttpRequest::Result UE::Zen::FZenHttpRequest::ParseRpcResponse(FZenHttpRequest::Result ResultFromPost,FCbPackage & OutResponse)
```

[Разбор связанной реализации](symbols-0996.md#sym-995110)

<a id="sym-994875"></a>

## UE::Zen::FZenHttpRequest::GetAnsiBufferAsString

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 262 · prototype

```
FString UE::Zen::FZenHttpRequest::GetAnsiBufferAsString(const TArray64<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-0996.md#sym-995123)

<a id="sym-994876"></a>

## UE::Zen::FZenHttpRequestPool::FZenHttpRequestPool

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 275 · prototype

```
UE::Zen::FZenHttpRequestPool::FZenHttpRequestPool(const FZenServiceEndpoint & Endpoint,uint32 PoolEntryCount=16)
```

[Разбор связанной реализации](symbols-0996.md#sym-995133)

<a id="sym-994877"></a>

## UE::Zen::FZenHttpRequestPool::~FZenHttpRequestPool

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 276 · prototype

```
UE::Zen::FZenHttpRequestPool::~FZenHttpRequestPool()
```

[Разбор связанной реализации](symbols-0996.md#sym-995134)

<a id="sym-994878"></a>

## UE::Zen::FZenHttpRequestPool::WaitForFreeRequest

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 282 · prototype

```
FZenHttpRequest * UE::Zen::FZenHttpRequestPool::WaitForFreeRequest()
```

[Разбор связанной реализации](symbols-0996.md#sym-995135)

Комментарий исходника

```
Block until a request is free. Once a request has been returned it is
"owned by the caller and need to release it to the pool when work has been completed.
@return Usable request instance.
```

<a id="sym-994879"></a>

## UE::Zen::FZenHttpRequestPool::ReleaseRequestToPool

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 287 · prototype

```
void UE::Zen::FZenHttpRequestPool::ReleaseRequestToPool(FZenHttpRequest * Request)
```

[Разбор связанной реализации](symbols-0996.md#sym-995136)

Комментарий исходника

```
Release request to the pool.
@param Request Request that should be freed. Note that any buffer owned by the request can now be reset.
```

<a id="sym-994880"></a>

## UE::Zen::FZenScopedRequestPtr::FZenScopedRequestPtr

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 305 · function

```
UE::Zen::FZenScopedRequestPtr::FZenScopedRequestPtr(FZenHttpRequestPool * InPool,bool bLogErrors=true)
```

AST · строки 305–310

```
306 Инициализирует — : Request(InPool->WaitForFreeRequest()) , Pool(InPool)
309 Вызывает Request->Initialize(bLogErrors)
```

<a id="sym-994881"></a>

## UE::Zen::FZenScopedRequestPtr::~FZenScopedRequestPtr

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 312 · function

```
UE::Zen::FZenScopedRequestPtr::~FZenScopedRequestPtr()
```

Передаёт управление Pool->ReleaseRequestToPool с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает Pool->ReleaseRequestToPool(Request)
```

<a id="sym-994882"></a>

## UE::Zen::FZenScopedRequestPtr::IsValid

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 317 · function

```
bool UE::Zen::FZenScopedRequestPtr::IsValid() const
```

Результат определяет оператор != для левого операнда Request и правого операнда nullptr.

AST · строки 317–320

```
319 Возвращает Request != nullptr
```

<a id="sym-994883"></a>

## UE::Zen::FZenScopedRequestPtr::operator bool

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 322 · function

```
UE::Zen::FZenScopedRequestPtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 322–322

```
322 Возвращает IsValid()
```

<a id="sym-994884"></a>

## UE::Zen::FZenScopedRequestPtr::operator ->

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 324 · function

```
FZenHttpRequest * UE::Zen::FZenScopedRequestPtr::operator ->()
```

AST · строки 324–328

```
326 Вызывает check(IsValid())
327 Возвращает Request
```

<a id="sym-994885"></a>

## UE::Zen::FZenScopedRequestPtr::operator *

Source/Developer/Zen/Internal/ZenServerHttp.h, строка 330 · function

```
FZenHttpRequest & UE::Zen::FZenScopedRequestPtr::operator *()
```

Границы Ctags · строки 330–334

```
332 Вызывает check(IsValid())
333 Возвращает *Request
```

<a id="sym-994886"></a>

## UE::Zen::FZenVersion::Reset

Source/Developer/Zen/Internal/ZenVersion.h, строка 18 · prototype

```
void UE::Zen::FZenVersion::Reset()
```

[Разбор связанной реализации](symbols-0996.md#sym-995375)

<a id="sym-994887"></a>

## UE::Zen::FZenVersion::TryParse

Source/Developer/Zen/Internal/ZenVersion.h, строка 19 · prototype

```
bool UE::Zen::FZenVersion::TryParse(const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0996.md#sym-995376)

<a id="sym-994888"></a>

## UE::Zen::FZenVersion::ToString

Source/Developer/Zen/Internal/ZenVersion.h, строка 20 · prototype

```
FString UE::Zen::FZenVersion::ToString(bool bDetailed=true) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995377)

<a id="sym-994889"></a>

## UE::Zen::FZenVersion::operator <

Source/Developer/Zen/Internal/ZenVersion.h, строка 21 · prototype

```
bool UE::Zen::FZenVersion::operator <(FZenVersion & Other) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995378)

<a id="sym-994890"></a>

## UE::Zen::FZenVersion::operator bool

Source/Developer/Zen/Internal/ZenVersion.h, строка 22 · prototype

```
UE::Zen::FZenVersion::operator bool() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995379)

<a id="sym-994891"></a>

## UE::Zen::Build::FBuildListRetriever::FBuildListRetriever

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 15 · function

```
UE::Zen::Build::FBuildListRetriever::FBuildListRetriever()
```

AST · строки 15–18

```
17 Записывает в ServiceInstance значение MakeShared<FBuildServiceInstance>()
```

<a id="sym-994892"></a>

## UE::Zen::Build::FBuildListRetriever::ConnectToBuildService

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 20 · function

```
void UE::Zen::Build::FBuildListRetriever::ConnectToBuildService()
```

AST · строки 20–36

```
22 Если (bConnected)
23   Завершает вызов без значения
25 Вызывает ServiceInstance->OnRefreshNamespacesAndBucketsComplete().AddSP(this, &FBuildListRetriever::OnNamespacesAndBucketsRefreshed)
26 Вызывает ServiceInstance->Connect(!FApp::IsUnattended(), [this] (UE::Zen::Build::FBuildServiceInstance::EConnectionState ConnectionState, UE::Zen::Build::FBuildServiceInstance::EConnectionFailureReason FailureReason) { if (ConnectionState == UE::Zen::Build::FBuildServiceInstance::EConnectionState::ConnectionSucceeded) { bConnected = true; ServiceInstance->RefreshNamespacesAndBuckets(); } })
```

<a id="sym-994893"></a>

## UE::Zen::Build::FBuildListRetriever::ConnectToBuildService::__anon890b6ab50102

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 29 · function

```
UE::Zen::Build::FBuildListRetriever::ConnectToBuildService::__anon890b6ab50102(UE::Zen::Build::FBuildServiceInstance::EConnectionState ConnectionState, UE::Zen::Build::FBuildServiceInstance::EConnectionFailureReason FailureReason)
```

Лямбда AST · строки 29–35

```
26 Захват лямбды — [this]
30 Если (ConnectionState == UE::Zen::Build::FBuildServiceInstance::EConnectionState::ConnectionSucceeded)
32   Записывает в bConnected значение true
33   Вызывает ServiceInstance->RefreshNamespacesAndBuckets()
```

<a id="sym-994894"></a>

## UE::Zen::Build::FBuildListRetriever::IsConnected

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 38 · function

```
bool UE::Zen::Build::FBuildListRetriever::IsConnected() const
```

AST · строки 38–41

```
40 Возвращает bConnected
```

<a id="sym-994895"></a>

## UE::Zen::Build::FBuildListRetriever::GetServiceInstance

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 43 · function

```
TSharedRef<UE::Zen::Build::FBuildServiceInstance> UE::Zen::Build::FBuildListRetriever::GetServiceInstance() const
```

Возвращает результат ServiceInstance.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ServiceInstance.ToSharedRef()
```

<a id="sym-994896"></a>

## UE::Zen::Build::FBuildListRetriever::IsReadyForQuery

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 48 · function

```
bool UE::Zen::Build::FBuildListRetriever::IsReadyForQuery() const
```

AST · строки 48–51

```
50 Возвращает ReadyToIssueBuildQuery
```

<a id="sym-994897"></a>

## UE::Zen::Build::FBuildListRetriever::SetOnReadyForQuery

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 53 · function

```
void UE::Zen::Build::FBuildListRetriever::SetOnReadyForQuery(FOnReadyForQuery && InOnReadyForQuery)
```

AST · строки 53–56

```
55 Записывает в OnReadyForQuery значение MoveTemp(InOnReadyForQuery)
```

<a id="sym-994898"></a>

## UE::Zen::Build::FBuildListRetriever::Refresh

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 58 · function

```
void UE::Zen::Build::FBuildListRetriever::Refresh()
```

AST · строки 58–65

```
60 Если (bConnected && ReadyToIssueBuildQuery)
62   Записывает в ReadyToIssueBuildQuery значение false
63   Вызывает ServiceInstance->RefreshNamespacesAndBuckets()
```

<a id="sym-994899"></a>

## UE::Zen::Build::FBuildListRetriever::OnNamespacesAndBucketsRefreshed

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 67 · function

```
void UE::Zen::Build::FBuildListRetriever::OnNamespacesAndBucketsRefreshed()
```

AST · строки 67–79

```
69 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { ReadyToIssueBuildQuery = true; if (OnReadyForQuery) { OnReadyForQuery(); } })
```

<a id="sym-994900"></a>

## UE::Zen::Build::FBuildListRetriever::OnNamespacesAndBucketsRefreshed::__anon890b6ab50202

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 71 · function

```
UE::Zen::Build::FBuildListRetriever::OnNamespacesAndBucketsRefreshed::__anon890b6ab50202
```

Лямбда AST · строки 71–78

```
70 Захват лямбды — [this]
72 Записывает в ReadyToIssueBuildQuery значение true
74 Если (OnReadyForQuery)
76   Вызывает OnReadyForQuery()
```

<a id="sym-994901"></a>

## UE::Zen::Build::FBuildListRetriever::QueryBuilds

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 81 · function

```
bool UE::Zen::Build::FBuildListRetriever::QueryBuilds(const FString & InProjectName,const FString & InBuildType,const FString & InStream,FOnQueriesComplete && InOnQueriesCompleteCallback)
```

AST · строки 81–99

```
83 Вызывает check(IsInGameThread())
84 Если (ReadyToIssueBuildQuery)
86   Записывает в ProjectName значение InProjectName
87   Записывает в BuildType значение InBuildType
88   Записывает в Stream значение InStream
89   Записывает в OnQueriesCompleteCallback значение MoveTemp(InOnQueriesCompleteCallback)
91   Вызывает IssueBuildQueries(false)
92   Возвращает true
94 Иначе
97   Возвращает false
```

<a id="sym-994902"></a>

## UE::Zen::Build::FBuildListRetriever::QueryBuildGroups

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 101 · function

```
bool UE::Zen::Build::FBuildListRetriever::QueryBuildGroups(const FString & InProjectName,const FString & InBuildType,const FString & InStream,FOnGroupQueriesComplete && InOnQueriesCompleteCallback)
```

AST · строки 101–119

```
103 Вызывает check(IsInGameThread())
104 Если (ReadyToIssueBuildQuery)
106   Записывает в ProjectName значение InProjectName
107   Записывает в BuildType значение InBuildType
108   Записывает в Stream значение InStream
109   Записывает в OnGroupQueriesCompleteCallback значение MoveTemp(InOnQueriesCompleteCallback)
111   Вызывает IssueBuildQueries(true)
112   Возвращает true
114 Иначе
117   Возвращает false
```

<a id="sym-994903"></a>

## UE::Zen::Build::FBuildListRetriever::IssueBuildQueries

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 121 · function

```
void UE::Zen::Build::FBuildListRetriever::IssueBuildQueries(bool bIsGroupQuery)
```

AST · строки 121–251

```
123 Вызывает check(IsInGameThread())
125 Объявляет — TMultiMap<FString, FString> NamespacesAndBuckets = ServiceInstance->GetNamespacesAndBuckets();
127 Объявляет — FString BucketRegex = FString::Printf(TEXT("%s\\.%s\\.%s\\..*"), *ProjectName, *BuildType, *Stream);
128 Объявляет — FString BucketPrefix = FString::Printf(TEXT("%s.%s.%s."), *ProjectName, *BuildType, *Stream);
129 Объявляет — TArray<FString> Namespaces;
130 Объявляет — TArray<FString> NamespacesToQuery;
131 Вызывает NamespacesAndBuckets.GetKeys(Namespaces)
133 Перебор — for (const FString& Namespace : Namespaces)
135   Объявляет — TArray<FString> BucketsInNamespace;
136   Вызывает NamespacesAndBuckets.MultiFind(Namespace, BucketsInNamespace)
137   Перебор — for (const FString& Bucket : BucketsInNamespace)
139     Если (Bucket.StartsWith(BucketPrefix))
141       Вызывает NamespacesToQuery.Add(Namespace)
142       Выходит из ближайшего цикла или switch — break;
147 Если (NamespacesToQuery.Num() > 0)
149   Записывает в ReadyToIssueBuildQuery значение false
151   Объявляет — TSharedPtr<FListBuildsState> PendingQueryState = MakeShared<FListBuildsState>();
152   Записывает в PendingQueryState->PendingQueries значение NamespacesToQuery.Num()
153   Вызывает PendingQueryState->QueryState.SetNum(NamespacesToQuery.Num())
154   Объявляет — uint32 QueryIndex = 0;
156   Перебор — for (const FString& Namespace : NamespacesToQuery)
158     Объявляет — FCbWriter QueryWriter;
159     Вызывает QueryWriter.BeginObject()
160     Если (!bIsGroupQuery)
162       Вызывает QueryWriter.BeginObject("isPreflight")
163       Вызывает QueryWriter.AddString("$eq", "false")
164       Вызывает QueryWriter.EndObject()
166     Вызывает QueryWriter.EndObject()
168     Вызывает ServiceInstance->ListBuildsAcrossBuckets(Namespace, BucketRegex, QueryWriter.Save().AsObject(), [this, bIsGroupQuery, QueryIndex, Namespace = FString(Namespace), PendingQueryState] (TArray<FBuildServiceInstance::FBuildRecord>&& Results) mutable { FBuildState& NewBuildState = PendingQueryState->QueryState[QueryIndex]; NewBuildState.Namespace = MoveTemp(Namespace); NewBuildState.Results = MoveTemp(Results); if (--PendingQueryState->PendingQueries == 0) { // All queries complete if (bIsGroupQuery) { TArray<TSharedRef<FBuildGroup>> BuildGroups = ExtractBuildGroupsFromQueryResult(*PendingQueryState); ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, BuildGroups = MoveTemp(BuildGroups)]() mutable { if (OnGroupQueriesCompleteCallback) { OnGroupQueriesCompleteCallback(BuildGroups); OnGroupQueriesCompleteCallback = nullptr; } ReadyToIssueBuildQuery = true; }); } else { ExtractBuildsFromQueryResult(*PendingQueryState); ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { if (OnQueriesCompleteCallback) { OnQueriesCompleteCallback(PerPlatformBuilds); OnQueriesCompleteCallback = nullptr; } ReadyToIssueBuildQuery = true; }); } } })
214     Операция — ++QueryIndex
217 Иначе
220   Если (bIsGroupQuery)
222     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() mutable { if (OnGroupQueriesCompleteCallback) { TArray<TSharedRef<FBuildGroup>> BuildGroups; OnGroupQueriesCompleteCallback(BuildGroups); OnGroupQueriesCompleteCallback = nullptr; } ReadyToIssueBuildQuery = true; })
235   Иначе
237     Вызывает PerPlatformBuilds.Reset()
239     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { if (OnQueriesCompleteCallback) { OnQueriesCompleteCallback(PerPlatformBuilds); OnQueriesCompleteCallback = nullptr; } ReadyToIssueBuildQuery = true; })
```

<a id="sym-994904"></a>

## UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50302

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 172 · function

```
UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50302(TArray<FBuildServiceInstance::FBuildRecord>&& Results)
```

Лямбда AST · строки 172–212

```
169 Захват лямбды — [this, bIsGroupQuery, QueryIndex, Namespace = FString(Namespace), PendingQueryState]
173 Объявляет — FBuildState& NewBuildState = PendingQueryState->QueryState[QueryIndex];
174 Записывает в NewBuildState.Namespace значение MoveTemp(Namespace)
175 Записывает в NewBuildState.Results значение MoveTemp(Results)
177 Если (--PendingQueryState->PendingQueries == 0)
180   Если (bIsGroupQuery)
182     Объявляет — TArray<TSharedRef<FBuildGroup>> BuildGroups = ExtractBuildGroupsFromQueryResult(*PendingQueryState);
184     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, BuildGroups = MoveTemp(BuildGroups)]() mutable { if (OnGroupQueriesCompleteCallback) { OnGroupQueriesCompleteCallback(BuildGroups); OnGroupQueriesCompleteCallback = nullptr; } ReadyToIssueBuildQuery = true; })
196   Иначе
198     Вызывает ExtractBuildsFromQueryResult(*PendingQueryState)
200     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this] { if (OnQueriesCompleteCallback) { OnQueriesCompleteCallback(PerPlatformBuilds); OnQueriesCompleteCallback = nullptr; } ReadyToIssueBuildQuery = true; })
```

<a id="sym-994905"></a>

## UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50302::__anon890b6ab50402

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 186 · function

```
UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50302::__anon890b6ab50402()
```

Лямбда AST · строки 186–193

```
185 Захват лямбды — [this, BuildGroups = MoveTemp(BuildGroups)]
187 Если (OnGroupQueriesCompleteCallback)
189   Вызывает OnGroupQueriesCompleteCallback(BuildGroups)
190   Записывает в OnGroupQueriesCompleteCallback значение nullptr
192 Записывает в ReadyToIssueBuildQuery значение true
```

<a id="sym-994906"></a>

## UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50302::__anon890b6ab50502

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 202 · function

```
UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50302::__anon890b6ab50502
```

Лямбда AST · строки 202–209

```
201 Захват лямбды — [this]
203 Если (OnQueriesCompleteCallback)
205   Вызывает OnQueriesCompleteCallback(PerPlatformBuilds)
206   Записывает в OnQueriesCompleteCallback значение nullptr
208 Записывает в ReadyToIssueBuildQuery значение true
```

<a id="sym-994907"></a>

## UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50602

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 224 · function

```
UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50602()
```

Лямбда AST · строки 224–232

```
223 Захват лямбды — [this]
225 Если (OnGroupQueriesCompleteCallback)
227   Объявляет — TArray<TSharedRef<FBuildGroup>> BuildGroups;
228   Вызывает OnGroupQueriesCompleteCallback(BuildGroups)
229   Записывает в OnGroupQueriesCompleteCallback значение nullptr
231 Записывает в ReadyToIssueBuildQuery значение true
```

<a id="sym-994908"></a>

## UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50702

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 241 · function

```
UE::Zen::Build::FBuildListRetriever::IssueBuildQueries::__anon890b6ab50702
```

Лямбда AST · строки 241–248

```
240 Захват лямбды — [this]
242 Если (OnQueriesCompleteCallback)
244   Вызывает OnQueriesCompleteCallback(PerPlatformBuilds)
245   Записывает в OnQueriesCompleteCallback значение nullptr
247 Записывает в ReadyToIssueBuildQuery значение true
```

<a id="sym-994909"></a>

## UE::Zen::Build::FBuildListRetriever::ExtractBuildsFromQueryResult

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 255 · function

```
void UE::Zen::Build::FBuildListRetriever::ExtractBuildsFromQueryResult(FListBuildsState & ListBuildsState)
```

AST · строки 255–273

```
257 Вызывает PerPlatformBuilds.Reset()
258 Перебор — for (FBuildState& BuildState : ListBuildsState.QueryState)
260   Перебор — for (FBuildServiceInstance::FBuildRecord& BuildRecord : BuildState.Results)
262     Объявляет — TArray<int32>& Builds = PerPlatformBuilds.FindOrAdd(BuildRecord.GetCookPlatform());
263     Объявляет — FString CommitIdentifier = BuildRecord.GetCommitIdentifier();
264     Вызывает Builds.Add(FCString::Atoi(*CommitIdentifier))
269 Перебор — for (auto& Pair : PerPlatformBuilds)
271   Вызывает Pair.Value.Sort(TLess<int32>())
```

<a id="sym-994910"></a>

## UE::Zen::Build::FBuildListRetriever::ExtractBuildGroupsFromQueryResult

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 276 · function

```
TArray<TSharedRef<FBuildListRetriever::FBuildGroup>> UE::Zen::Build::FBuildListRetriever::ExtractBuildGroupsFromQueryResult(FListBuildsState & ListBuildsState)
```

AST · строки 276–451

```
278 Объявляет — TArray<TSharedRef<FBuildGroup>> Result;
280 Объявляет — auto MakeGroupKey = [](const FString& Namespace, const FString& CommitIdentifier, const FBuildServiceInstance::FBuildRecord& BuildRecord) { if (FCbFieldView BuildGroupField = BuildRecord.Metadata.FindIgnoreCase("buildgroup"); BuildGroupField.HasValue() && !BuildGroupField.HasError()) { return FString(WriteToString<64>(Namespace, ".", BuildGroupField.AsString())); } if (FCbFieldView NameField = BuildRecord.Metadata.FindIgnoreCase("name"); NameField.HasValue() && !NameField.HasError()) { FString CandidateKeyName = FString(WriteToString<64>(Namespace, ".", NameField.AsString())); // TODO: This name manipulation needs to be removed when the metadata is more consistent. int32 CLIndex = CandidateKeyName.Find(TEXT("-CL-"), ESearchCase::IgnoreCase, ESearchDir::FromEnd); if (CLIndex != INDEX_NONE) { int32 DashIndex = CandidateKeyName.Find(TEXT("-"), ESearchCase::IgnoreCase, ESearchDir::FromStart, CLIndex + 4); if (DashIndex != INDEX_NONE) { CandidateKeyName.LeftInline(DashIndex); } else { int32 DotIndex = CandidateKeyName.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromStart, CLIndex + 4); if (DotIndex != INDEX_NONE) { CandidateKeyName.LeftInline(DotIndex); } } } return CandidateKeyName; } if (!CommitIdentifier.IsEmpty()) { return FString(WriteToString<64>(Namespace, ".", CommitIdentifier)); } return FString(WriteToString<64>(BuildRecord.BuildId)); };
315 Объявляет — TMap<FString, TSharedPtr<FBuildGroup>> KeyedGroups;
320 Перебор — for (FBuildState& BuildState : ListBuildsState.QueryState)
322   Перебор — for (FBuildServiceInstance::FBuildRecord& BuildRecord : BuildState.Results)
324     Объявляет — FString CommitIdentifier = BuildRecord.GetCommitIdentifier();
325     Объявляет — int32 Changelist = FCString::Atoi(*CommitIdentifier);
327     Объявляет — FString GroupKey = MakeGroupKey(BuildState.Namespace, CommitIdentifier, BuildRecord);
328     Объявляет — TSharedPtr<FBuildGroup>& BuildGroup = KeyedGroups.FindOrAdd(GroupKey);
329     Если (!BuildGroup)
331       Записывает в BuildGroup значение MakeShared<FBuildGroup>()
334     Объявляет — FString ArtifactName;
335     Если (FCbFieldView NameView = BuildRecord.Metadata.FindIgnoreCase("name"); NameView.HasValue() && !NameView.HasError())
337       Записывает в ArtifactName значение FUTF8ToTCHAR(NameView.AsString())
340       Объявляет — int32 TruncationIndex;
341       Объявляет — int32 CLIndex = ArtifactName.Find(TEXT("-CL-"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
342       Если (CLIndex != INDEX_NONE)
344         Вызывает ArtifactName.RightChopInline(CLIndex + 4)
345         Если (ArtifactName.FindChar(TCHAR('-'), TruncationIndex))
347           Вызывает ArtifactName.RightChopInline(TruncationIndex + 1)
350       Если (ArtifactName.FindLastChar(TCHAR('.'), TruncationIndex))
352         Вызывает ArtifactName.RightChopInline(TruncationIndex + 1)
356     Если (BuildGroup->DisplayName.IsEmpty())
358       Объявляет — FString Job;
359       Если (FCbFieldView JobField = BuildRecord.Metadata.FindIgnoreCase("job"); JobField.HasValue() && !JobField.HasError())
361         Записывает в Job значение FUTF8ToTCHAR(JobField.AsString())
364       Объявляет — FString Category;
365       Если (FCbFieldView TemplateIdField = BuildRecord.Metadata.FindIgnoreCase("hordeTemplateId"); TemplateIdField.HasValue() && !TemplateIdField.HasError())
367         Записывает в Category значение FUTF8ToTCHAR(TemplateIdField.AsString())
370       Объявляет — bool bIsPreflight = false;
371       Если (FCbFieldView IsPreflightField = BuildRecord.Metadata.FindIgnoreCase("ispreflight"); IsPreflightField.HasValue() && !IsPreflightField.HasError())
373         Объявляет — FString IsPreflightString;
374         Записывает в IsPreflightString значение FUTF8ToTCHAR(IsPreflightField.AsString())
375         Записывает в bIsPreflight значение IsPreflightString.ToBool()
378       Объявляет — FDateTime CreatedAt;
379       Если (FCbFieldView CreatedAtField = BuildRecord.Metadata.FindIgnoreCase("createdAt"); CreatedAtField.HasValue() && !CreatedAtField.HasError())
381         Если (CreatedAtField.IsString())
383           Вызывает FDateTime::ParseIso8601(FUTF8ToTCHAR(CreatedAtField.AsString()).Get(), CreatedAt)
385         Иначе
385           Если (CreatedAtField.IsDateTime())
387             Записывает в CreatedAt значение CreatedAtField.AsDateTime()
391       Объявляет — FString Configuration;
392       Если (FCbFieldView ConfigurationField = BuildRecord.Metadata.FindIgnoreCase("Configuration"); ConfigurationField.HasValue() && !ConfigurationField.HasError())
394         Записывает в Configuration значение FUTF8ToTCHAR(ConfigurationField.AsString())
397       Объявляет — FString BuildVersionSuffix;
398       Если (FCbFieldView BuildVersionSuffixField = BuildRecord.Metadata.FindIgnoreCase("BuildVersionSuffix"); BuildVersionSuffixField.HasValue() && !BuildVersionSuffixField.HasError())
400         Записывает в BuildVersionSuffix значение FUTF8ToTCHAR(BuildVersionSuffixField.AsString())
401         Вызывает BuildVersionSuffix.RemoveFromStart(TEXT("-"))
405       Объявляет — FString ItemName;
406       Объявляет — FCbFieldView GroupNameView = BuildRecord.Metadata.FindIgnoreCase("buildgroup");
407       Если (!GroupNameView.HasValue())
409         Записывает в GroupNameView значение BuildRecord.Metadata.FindIgnoreCase("name")
411       Если (FCbFieldView NameView = GroupNameView; NameView.HasValue() && !NameView.HasError())
414         Записывает в ItemName значение FUTF8ToTCHAR(NameView.AsString())
416       Иначе
418         Записывает в ItemName значение *WriteToString<64>(BuildRecord.BuildId)
421       Записывает в BuildGroup->Namespace значение BuildState.Namespace
422       Записывает в BuildGroup->DisplayName значение ItemName
423       Записывает в BuildGroup->CommitIdentifier значение CommitIdentifier
424       Записывает в BuildGroup->Changelist значение FCString::Atoi(*CommitIdentifier)
425       Записывает в BuildGroup->Category значение Category
426       Записывает в BuildGroup->CreatedAt значение CreatedAt
427       Записывает в BuildGroup->Job значение Job
428       Записывает в BuildGroup->Suffix значение BuildVersionSuffix
429       Записывает в BuildGroup->bIsPreflight значение bIsPreflight
432     Вызывает BuildGroup->NamedArtifacts.FindOrAdd(ArtifactName, MoveTemp(BuildRecord))
436 Объявляет — TArray<TSharedPtr<FBuildGroup>> BuildGroups;
437 Вызывает KeyedGroups.GenerateValueArray(BuildGroups)
439 Вызывает Result.Reserve(BuildGroups.Num())
440 Перебор — for (const TSharedPtr<FBuildGroup>& BuildGroup : BuildGroups)
442   Вызывает Result.Add(BuildGroup.ToSharedRef())
445 Вызывает Result.Sort( [](const TSharedRef<FBuildListRetriever::FBuildGroup>& A, const TSharedRef<FBuildListRetriever::FBuildGroup>& B) { return A->CreatedAt > B->CreatedAt; })
450 Возвращает MoveTemp(Result)
```

<a id="sym-994911"></a>

## UE::Zen::Build::FBuildListRetriever::ExtractBuildGroupsFromQueryResult::__anon890b6ab50802

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 281 · function

```
UE::Zen::Build::FBuildListRetriever::ExtractBuildGroupsFromQueryResult::__anon890b6ab50802(const FString& Namespace, const FString& CommitIdentifier, const FBuildServiceInstance::FBuildRecord& BuildRecord)
```

Лямбда AST · строки 281–314

```
280 Захват лямбды — []
282 Если (FCbFieldView BuildGroupField = BuildRecord.Metadata.FindIgnoreCase("buildgroup"); BuildGroupField.HasValue() && !BuildGroupField.HasError())
284   Возвращает FString(WriteToString<64>(Namespace, ".", BuildGroupField.AsString()))
286 Если (FCbFieldView NameField = BuildRecord.Metadata.FindIgnoreCase("name"); NameField.HasValue() && !NameField.HasError())
288   Объявляет — FString CandidateKeyName = FString(WriteToString<64>(Namespace, ".", NameField.AsString()));
290   Объявляет — int32 CLIndex = CandidateKeyName.Find(TEXT("-CL-"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
291   Если (CLIndex != INDEX_NONE)
293     Объявляет — int32 DashIndex = CandidateKeyName.Find(TEXT("-"), ESearchCase::IgnoreCase, ESearchDir::FromStart, CLIndex + 4);
294     Если (DashIndex != INDEX_NONE)
296       Вызывает CandidateKeyName.LeftInline(DashIndex)
298     Иначе
300       Объявляет — int32 DotIndex = CandidateKeyName.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromStart, CLIndex + 4);
301       Если (DotIndex != INDEX_NONE)
303         Вызывает CandidateKeyName.LeftInline(DotIndex)
307   Возвращает CandidateKeyName
309 Если (!CommitIdentifier.IsEmpty())
311   Возвращает FString(WriteToString<64>(Namespace, ".", CommitIdentifier))
313 Возвращает FString(WriteToString<64>(BuildRecord.BuildId))
```

<a id="sym-994912"></a>

## UE::Zen::Build::FBuildListRetriever::ExtractBuildGroupsFromQueryResult::__anon890b6ab50902

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 446 · function

```
UE::Zen::Build::FBuildListRetriever::ExtractBuildGroupsFromQueryResult::__anon890b6ab50902(const TSharedRef<FBuildListRetriever::FBuildGroup>& A, const TSharedRef<FBuildListRetriever::FBuildGroup>& B)
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — []
447 Возвращает A->CreatedAt > B->CreatedAt
```

<a id="sym-994913"></a>

## UE::Zen::Build::FBuildListRetriever::GetBucketInfo

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 455 · function

```
bool UE::Zen::Build::FBuildListRetriever::GetBucketInfo(const FString & BucketId,FBucketInfo & OutBucketInfo)
```

AST · строки 455–468

```
457 Объявляет — TArray<FString> BucketItems;
458 Если (BucketId.ParseIntoArray(BucketItems, TEXT(".")) != 4)
460   Возвращает false
463 Записывает в OutBucketInfo.Project значение BucketItems[0]
464 Записывает в OutBucketInfo.BuildType значение BucketItems[1]
465 Записывает в OutBucketInfo.Stream значение BucketItems[2]
466 Записывает в OutBucketInfo.Platform значение BucketItems[3]
467 Возвращает true
```

<a id="sym-994914"></a>

## UE::Zen::Build::FBuildListRetriever::GenerateBuildTypesMap

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 472 · function

```
TMap<FString,TSharedRef<FBuildListRetriever::FBuildType,ESPMode::ThreadSafe>> UE::Zen::Build::FBuildListRetriever::GenerateBuildTypesMap() const
```

AST · строки 472–509

```
475 Объявляет — TSet<FString> BuildTypeNames;
476 Перебор — for (const auto& Pair : ServiceInstance->GetNamespacesAndBuckets())
478   Объявляет — const FString& Namespace = Pair.Key;
479   Объявляет — const FString& BucketId = Pair.Value;
481   Объявляет — FBucketInfo BucketInfo;
482   Если (GetBucketInfo(BucketId, BucketInfo))
484     Если (BucketInfo.Stream == Stream && BucketInfo.Project == ProjectName)
486       Вызывает BuildTypeNames.Add(BucketInfo.BuildType)
492 Объявляет — TMap<FString,TSharedRef<FBuildType>> Result;
493 Перебор — for (const FString& BuildTypeName : BuildTypeNames)
495   Вызывает Result.Add( BuildTypeName, MakeBuildType(BuildTypeName) )
497 Вызывает Result.ValueSort( [](const TSharedRef<FBuildType>& A, const TSharedRef<FBuildType>& B) { if (A->Order != B->Order) { return A->Order >= B->Order; } return A->DisplayName.ToString() < B->DisplayName.ToString(); })
508 Возвращает Result
```

<a id="sym-994915"></a>

## UE::Zen::Build::FBuildListRetriever::GenerateBuildTypesMap::__anon890b6ab50a02

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 498 · function

```
UE::Zen::Build::FBuildListRetriever::GenerateBuildTypesMap::__anon890b6ab50a02(const TSharedRef<FBuildType>& A, const TSharedRef<FBuildType>& B)
```

Лямбда AST · строки 498–505

```
497 Захват лямбды — []
499 Если (A->Order != B->Order)
501   Возвращает A->Order >= B->Order
504 Возвращает A->DisplayName.ToString() < B->DisplayName.ToString()
```

<a id="sym-994916"></a>

## UE::Zen::Build::FBuildListRetriever::MakeBuildType

Source/Developer/Zen/Private/BuildListRetriever.cpp, строка 513 · function

```
TSharedRef<FBuildListRetriever::FBuildType,ESPMode::ThreadSafe> UE::Zen::Build::FBuildListRetriever::MakeBuildType(const FString & InBuildTypeName) const
```

AST · строки 513–560

```
515 Операция — struct FKnownBuildType { FRegexPattern Pattern; EBuildType Type; FText DisplayName; int Order; }
522 Объявляет — static const FKnownBuildType KnownBuildTypes[] = { { FRegexPattern(TEXT(".*oplog-?(.*)")), EBuildType::Oplog, LOCTEXT("BuildSelection_BuildType_Oplog", "Cook Snapshot"), 0 }, { FRegexPattern(TEXT(".*packaged-?build-?(.*)")), EBuildType::PackagedBuild, LOCTEXT("BuildSelection_BuildType_PackagedBuild", "Packaged Build"), 1}, { FRegexPattern(TEXT(".*staged-?(.*?)-?build.*")), EBuildType::StagedBuild, LOCTEXT("BuildSelection_BuildType_StagedBuild", "Staged Build"), 2}, { FRegexPattern(TEXT(".*ugs-?pcb-?(.*)")), EBuildType::EditorPreCompiledBinary, LOCTEXT("BuildSelection_BuildType_PreCompiledBinary", "Editor Pre-compiled Binary"), 0}, { FRegexPattern(TEXT(".*installed-?build-?(.*)")), EBuildType::EditorPreCompiledBinary, LOCTEXT("BuildSelection_BuildType_PreCompiledBinary", "Editor Pre-compiled Binary"), 0}, };
532 Объявляет — TSharedRef<FBuildType, ESPMode::ThreadSafe> Result = MakeShared<FBuildType, ESPMode::ThreadSafe>();
534 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(KnownBuildTypes); Index++)
536   Объявляет — const FKnownBuildType& KnownBuildType = KnownBuildTypes[Index];
537   Объявляет — FRegexMatcher Matcher(KnownBuildType.Pattern, InBuildTypeName);
538   Если (Matcher.FindNext())
540     Записывает в Result->Type значение KnownBuildType.Type
541     Записывает в Result->Order значение KnownBuildType.Order
542     Записывает в Result->DisplayName значение KnownBuildType.DisplayName
544     Объявляет — FString OptionalCaptureGroupString = Matcher.GetCaptureGroup(1);
545     Если (!OptionalCaptureGroupString.IsEmpty())
547       Записывает в Result->DisplayName значение FText::Format(LOCTEXT("BuildSelection_KnownBuildTypeWithCaptureGroupFormat", "{0} ({1})"), KnownBuildType.DisplayName, FText::FromString(OptionalCaptureGroupString))
550     Возвращает Result
555 Записывает в Result->Type значение EBuildType::Unknown
556 Записывает в Result->DisplayName значение FText::FromString(*InBuildTypeName)
557 Записывает в Result->Order значение 0
559 Возвращает Result
```

<a id="sym-994917"></a>

## UE::Zen::Build::DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 57 · prototype

```
UE::Zen::Build::DEFINE_LOG_CATEGORY_STATIC(LogBuildServiceInstance,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-994918"></a>

## UE::Zen::Build::SendSoftTerminationSignal

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 61 · function

```
bool UE::Zen::Build::SendSoftTerminationSignal(FProcHandle ProcessHandle)
```

AST · строки 61–112

```
63 Ветка препроцессора — #if PLATFORM_WINDOWS
75   Объявляет — DWORD ChildPid = ::GetProcessId(ProcessHandle.Get());
76   Если (ChildPid == 0)
78     Возвращает false
83   Объявляет — bool bDidAttach = !!::AttachConsole(ChildPid);
84   Если (!bDidAttach && ::GetLastError() != ERROR_ACCESS_DENIED)
87     Возвращает false
92   Объявляет — BOOL bResult = ::GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, ChildPid);
94   Если (bDidAttach)
96     Вызывает ::FreeConsole()
99   Возвращает bResult != 0
101   Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
102     Объявляет — pid_t Pid = ProcessHandle.Get();
103     Если (Pid <= 0)
105       Возвращает false
107     Возвращает kill(Pid, SIGINT) == 0
109     Ветка препроцессора — #else
110       Возвращает false
```

<a id="sym-994919"></a>

## UE::Zen::Build::Private::FBuildTransferState::GetRecentOutput

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 159 · prototype

```
FString UE::Zen::Build::Private::FBuildTransferState::GetRecentOutput() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994924)

<a id="sym-994920"></a>

## UE::Zen::Build::Private::FBuildTransferState::GetLogFilename

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 160 · prototype

```
FString UE::Zen::Build::Private::FBuildTransferState::GetLogFilename() const
```

[Разбор связанной реализации](symbols-0995.md#sym-994925)

<a id="sym-994921"></a>

## UE::Zen::Build::Private::FAccessToken::SetToken

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 166 · prototype

```
void UE::Zen::Build::Private::FAccessToken::SetToken(FStringView Scheme,FStringView Token)
```

[Разбор связанной реализации](symbols-0995.md#sym-994926)

<a id="sym-994922"></a>

## UE::Zen::Build::Private::FAccessToken::GetSerial

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 167 · function

```
uint32 UE::Zen::Build::Private::FAccessToken::GetSerial() const
```

Возвращает результат Serial.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает Serial.load(std::memory_order_relaxed)
```

<a id="sym-994923"></a>

## UE::Zen::Build::Private::operator <<

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 176 · function

```
FAnsiStringBuilderBase & UE::Zen::Build::Private::operator <<(FAnsiStringBuilderBase & Builder,const Private::FAccessToken & Token)
```

Границы Ctags · строки 176–180

```
178 Объявляет — FReadScopeLock ReadLock(Token.Lock);
179 Возвращает Builder.Append(Token.Header)
```

<a id="sym-994924"></a>

## UE::Zen::Build::Private::FBuildTransferState::GetRecentOutput

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 183 · function

```
FString UE::Zen::Build::Private::FBuildTransferState::GetRecentOutput() const
```

AST · строки 183–207

```
185 Объявляет — TStringBuilder<256> StringBuilder;
186 Если (NextOutputLineIndex == 0)
188   Возвращает FString()
191 Объявляет — uint32 StartIndex = 0;
192 Если (NextOutputLineIndex > RecentOutputLinesCapacity)
194   Записывает в StartIndex значение NextOutputLineIndex - RecentOutputLinesCapacity + 1
197 Цикл — for (uint32 Index = StartIndex; Index < NextOutputLineIndex; ++Index)
199   Вызывает StringBuilder.Append(RecentOutputLines[Index])
200   Если (Index < (NextOutputLineIndex - 1))
202     Вызывает StringBuilder.Append(LINE_TERMINATOR)
206 Возвращает StringBuilder.ToString()
```

<a id="sym-994925"></a>

## UE::Zen::Build::Private::FBuildTransferState::GetLogFilename

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 210 · function

```
FString UE::Zen::Build::Private::FBuildTransferState::GetLogFilename() const
```

AST · строки 210–216

```
212 Объявляет — const FString LogDirectory = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite( *FPaths::GetPath(FPlatformOutputDevices::GetAbsoluteLogFilename()) );
215 Возвращает FPaths::Combine(LogDirectory, TEXT("Transfers"), FPaths::MakeValidFileName(Name)) + TEXT(".log")
```

<a id="sym-994926"></a>

## UE::Zen::Build::Private::FAccessToken::SetToken

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 218 · function

```
void UE::Zen::Build::Private::FAccessToken::SetToken(const FStringView Scheme,const FStringView Token)
```

AST · строки 218–228

```
220 Объявляет — FWriteScopeLock WriteLock(Lock);
221 Объявляет — const int32 TokenLen = FPlatformString::ConvertedLength<ANSICHAR>(Token.GetData(), Token.Len());
223 Вызывает Header.Empty(TokenLen)
225 Объявляет — const int32 TokenIndex = Header.AddUninitialized(TokenLen);
226 Вызывает FPlatformString::Convert(Header.GetData() + TokenIndex, TokenLen, Token.GetData(), Token.Len())
227 Вызывает Serial.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-994927"></a>

## UE::Zen::Build::LoadFromCompactBinary

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 231 · function

```
bool UE::Zen::Build::LoadFromCompactBinary(FCbFieldView Field,FStringView BucketId,FBuildServiceInstance::FBuildRecord & OutBuildRecord)
```

AST · строки 231–260

```
233 Если (!Field.IsObject())
235   Возвращает false
237 Объявляет — bool bOk = true;
238 Объявляет — FString BuildIdString;
239 Объявляет — FCbObjectId::ByteArray BuildIdBytes;
240 Обновляет bOk операцией &= с LoadFromCompactBinary(Field["buildId"], BuildIdString)
241 Если (BucketId.IsEmpty())
243   Обновляет bOk операцией &= с LoadFromCompactBinary(Field["bucketId"], OutBuildRecord.BucketId)
245 Иначе
247   Записывает в OutBuildRecord.BucketId значение BucketId
249 Обновляет bOk операцией &= с UE::String::HexToBytes(BuildIdString, BuildIdBytes) == sizeof(BuildIdBytes)
250 Записывает в OutBuildRecord.BuildId значение FCbObjectId(BuildIdBytes)
252 Объявляет — FCbFieldView MetadataField = Field["metadata"];
253 Если (!MetadataField.IsObject())
255   Возвращает false
258 Записывает в OutBuildRecord.Metadata значение FCbObject::Clone(MetadataField.AsObjectView())
259 Возвращает bOk
```

<a id="sym-994928"></a>

## UE::Zen::Build::FServiceSettings::ReadFromConfig

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 263 · function

```
bool UE::Zen::Build::FServiceSettings::ReadFromConfig()
```

AST · строки 263–283

```
265 Вызывает check(GConfig && GConfig->IsReadyForUse())
266 Объявляет — FString Config;
267 Если (!GConfig->GetString(TEXT("StorageServers"), TEXT("Cloud"), Config, GEngineIni))
269   Возвращает false
271 Объявляет — bool bRetVal = false;
273 Обновляет bRetVal операцией |= с FParse::Value(*Config, TEXT("Host="), Host)
274 Обновляет bRetVal операцией |= с FParse::Value(*Config, TEXT("OAuthProviderIdentifier="), OAuthProviderIdentifier)
276 Вызывает FParse::Value(*Config, TEXT("AuthScheme="), AuthScheme)
277 Если (AuthScheme.IsEmpty())
279   Записывает в AuthScheme значение "Bearer"
282 Возвращает bRetVal
```

<a id="sym-994929"></a>

## UE::Zen::Build::FServiceSettings::ReadFromURL

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 286 · function

```
bool UE::Zen::Build::FServiceSettings::ReadFromURL(FStringView InstanceURL)
```

AST · строки 286–290

```
288 Записывает в Host значение InstanceURL
289 Возвращает true
```

<a id="sym-994930"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildServiceInstance

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 292 · function

```
UE::Zen::Build::FBuildServiceInstance::FBuildServiceInstance()
```

AST · строки 292–296

```
294 Вызывает Settings.ReadFromConfig()
295 Вызывает Initialize()
```

<a id="sym-994931"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildServiceInstance

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 298 · function

```
UE::Zen::Build::FBuildServiceInstance::FBuildServiceInstance(FStringView InstanceURL)
```

AST · строки 298–302

```
300 Вызывает Settings.ReadFromURL(InstanceURL)
301 Вызывает Initialize()
```

<a id="sym-994932"></a>

## UE::Zen::Build::FBuildServiceInstance::~FBuildServiceInstance

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 304 · function

```
UE::Zen::Build::FBuildServiceInstance::~FBuildServiceInstance()
```

AST · строки 304–311

```
306 Записывает в bBuildTransferThreadStopping значение true
307 Если (BuildTransferThread.IsJoinable())
309   Вызывает BuildTransferThread.Join()
```

<a id="sym-994933"></a>

## UE::Zen::Build::FBuildServiceInstance::Connect

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 314 · function

```
void UE::Zen::Build::FBuildServiceInstance::Connect(bool bAllowInteractive,FOnConnectionComplete && OnConnectionComplete)
```

AST · строки 314–376

```
316 Объявляет — const FString Host = Settings.GetHost();
317 Если (Host.IsEmpty() || (Host == TEXT("None")))
319   Если (OnConnectionComplete)
321     Вызывает OnConnectionComplete(EConnectionState::ConnectionFailed, EConnectionFailureReason::MissingHost)
323   Завершает вызов без значения
326 Если (ConnectionState.exchange(EConnectionState::ConnectionInProgress, std::memory_order_relaxed) == EConnectionState::ConnectionInProgress)
328   Если (OnConnectionComplete)
330     Вызывает OnConnectionComplete(EConnectionState::ConnectionFailed, EConnectionFailureReason::UnexpectedState)
332   Завершает вызов без значения
335 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, bAllowInteractive, OnConnectionComplete = MoveTemp(OnConnectionComplete)]() { TAnsiStringBuilder<256> ResolvedHost; double ResolvedLatency; FHttpHostBuilder HostBuilder; HostBuilder.AddFromString(Settings.GetHost()); bool bHostResolvingSucceeded = HostBuilder.ResolveHost(/* Warning timeout */ 1.0, 4.0 /* Max duration timeout*/, ResolvedHost, ResolvedLatency); // even if we fail to resolve a host to use the returned host will at least contain the first of the possible hosts which we can attempt to use EffectiveDomain = ResolvedHost; if (!bHostResolvingSucceeded) { FString HostCandidates = HostBuilder.GetHostCandidatesString(); const FString MessageString = FString::Printf(TEXT("Unable to resolve best host candidate to use. Most likely none of the suggested hosts was reachable. Attempted hosts were: '%s' ."), *HostBuilder.GetHostCandidatesString() ); UE_LOGF(LogBuildServiceInstance, Warning, "%ls", *MessageString); } EDesktopLoginInteractionLevel InteractionLevel = bAllowInteractive ? EDesktopLoginInteractionLevel::Interactive : EDesktopLoginInteractionLevel::None; if (AcquireAccessToken(InteractionLevel)) { RecordConnectionEvent(true); ConnectionState.store(EConnectionState::ConnectionSucceeded, std::memory_order_relaxed); if (OnConnectionComplete) { OnConnectionComplete(EConnectionState::ConnectionSucceeded, EConnectionFailureReason::None); } } else { const FString MessageString = TEXT("Unable to acquire access token."); UE_LOGF(LogBuildServiceInstance, Warning, "%ls", *MessageString); RecordConnectionEvent(false, MessageString); ConnectionState.store(EConnectionState::ConnectionFailed, std::memory_order_relaxed); if (OnConnectionComplete) { OnConnectionComplete(EConnectionState::ConnectionFailed, EConnectionFailureReason::FailedToAcquireAccessToken); } } })
```

<a id="sym-994934"></a>

## UE::Zen::Build::FBuildServiceInstance::Connect::__anond8dcb0090102

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 336 · function

```
UE::Zen::Build::FBuildServiceInstance::Connect::__anond8dcb0090102()
```

Лямбда AST · строки 336–375

```
335 Захват лямбды — [this, bAllowInteractive, OnConnectionComplete = MoveTemp(OnConnectionComplete)]
337 Объявляет — TAnsiStringBuilder<256> ResolvedHost;
338 Объявляет — double ResolvedLatency;
339 Объявляет — FHttpHostBuilder HostBuilder;
340 Вызывает HostBuilder.AddFromString(Settings.GetHost())
341 Объявляет — bool bHostResolvingSucceeded = HostBuilder.ResolveHost(/* Warning timeout */ 1.0, 4.0 /* Max duration timeout*/, ResolvedHost, ResolvedLatency);
344 Записывает в EffectiveDomain значение ResolvedHost
346 Если (!bHostResolvingSucceeded)
348   Объявляет — FString HostCandidates = HostBuilder.GetHostCandidatesString();
349   Объявляет — const FString MessageString = FString::Printf(TEXT("Unable to resolve best host candidate to use. Most likely none of the suggested hosts was reachable. Attempted hosts were: '%s' ."), *HostBuilder.GetHostCandidatesString() );
350   Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "%ls", *MessageString)
353 Объявляет — EDesktopLoginInteractionLevel InteractionLevel = bAllowInteractive ? EDesktopLoginInteractionLevel::Interactive : EDesktopLoginInteractionLevel::None;
354 Если (AcquireAccessToken(InteractionLevel))
356   Вызывает RecordConnectionEvent(true)
357   Вызывает ConnectionState.store(EConnectionState::ConnectionSucceeded, std::memory_order_relaxed)
358   Если (OnConnectionComplete)
360     Вызывает OnConnectionComplete(EConnectionState::ConnectionSucceeded, EConnectionFailureReason::None)
363 Иначе
365   Объявляет — const FString MessageString = TEXT("Unable to acquire access token.");
366   Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "%ls", *MessageString)
367   Вызывает RecordConnectionEvent(false, MessageString)
368   Вызывает ConnectionState.store(EConnectionState::ConnectionFailed, std::memory_order_relaxed)
369   Если (OnConnectionComplete)
371     Вызывает OnConnectionComplete(EConnectionState::ConnectionFailed, EConnectionFailureReason::FailedToAcquireAccessToken)
```

<a id="sym-994935"></a>

## UE::Zen::Build::FBuildServiceInstance::RefreshNamespacesAndBuckets

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 379 · function

```
void UE::Zen::Build::FBuildServiceInstance::RefreshNamespacesAndBuckets(FOnRefreshNamespacesAndBucketsComplete && InOnRefreshNamespacesAndBucketsComplete)
```

AST · строки 379–426

```
382 Объявляет — FWriteScopeLock _(NamespacesAndBucketsLock);
383 Вызывает NamespacesAndBuckets.Empty()
385 Если (ConnectionState.load(std::memory_order_relaxed) != EConnectionState::ConnectionSucceeded)
387   Вызывает CallOnRefreshNamespacesAndBucketsComplete(MoveTemp(InOnRefreshNamespacesAndBucketsComplete))
388   Завершает вызов без значения
391 Объявляет — FString OutputFilePath = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("BuildContainers"), TEXT(".cbo"));
392 Вызывает FPaths::MakePlatformFilename(OutputFilePath)
394 Объявляет — FString CommandLineArgs = FString::Printf(TEXT("builds list-namespaces --recursive \"%s\""), *OutputFilePath);
396 Записывает в CommandLineArgs значение AddZenUtilityBuildServerArguments(*CommandLineArgs)
398 Вызывает InvokeZenUtility(CommandLineArgs, nullptr, [this, OutputFilePath = MoveTemp(OutputFilePath), InOnRefreshNamespacesAndBucketsComplete = MoveTemp(InOnRefreshNamespacesAndBucketsComplete)](bool bSuccessful) mutable { if (bSuccessful) { TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*OutputFilePath)); if (!Ar) { UE_LOGF(LogBuildServiceInstance, Warning, "Missing output file from zen utility when gathering build data: '%ls'", *OutputFilePath); CallOnRefreshNamespacesAndBucketsComplete(MoveTemp(InOnRefreshNamespacesAndBucketsComplete)); return; } FCbObject OutputObject = LoadCompactBinary(*Ar).AsObject(); { FWriteScopeLock _(NamespacesAndBucketsLock); for (FCbFieldView ResultField : OutputObject["results"]) { FString Namespace = *WriteToString<64>(ResultField["name"].AsString()); for (FCbFieldView Item : ResultField["items"]) { NamespacesAndBuckets.Add(Namespace, *WriteToString<64>(Item.AsString())); } } } } CallOnRefreshNamespacesAndBucketsComplete(MoveTemp(InOnRefreshNamespacesAndBucketsComplete)); })
```

<a id="sym-994936"></a>

## UE::Zen::Build::FBuildServiceInstance::RefreshNamespacesAndBuckets::__anond8dcb0090202

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 400 · function

```
UE::Zen::Build::FBuildServiceInstance::RefreshNamespacesAndBuckets::__anond8dcb0090202(bool bSuccessful)
```

Лямбда AST · строки 400–425

```
399 Захват лямбды — [this, OutputFilePath = MoveTemp(OutputFilePath), InOnRefreshNamespacesAndBucketsComplete = MoveTemp(InOnRefreshNamespacesAndBucketsComplete)]
401 Если (bSuccessful)
403   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*OutputFilePath));
404   Если (!Ar)
406     Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Missing output file from zen utility when gathering build data: '%ls'", *OutputFilePath)
407     Вызывает CallOnRefreshNamespacesAndBucketsComplete(MoveTemp(InOnRefreshNamespacesAndBucketsComplete))
408     Завершает вызов без значения
411   Объявляет — FCbObject OutputObject = LoadCompactBinary(*Ar).AsObject();
413   Объявляет — FWriteScopeLock _(NamespacesAndBucketsLock);
414   Перебор — for (FCbFieldView ResultField : OutputObject["results"])
416     Объявляет — FString Namespace = *WriteToString<64>(ResultField["name"].AsString());
417     Перебор — for (FCbFieldView Item : ResultField["items"])
419       Вызывает NamespacesAndBuckets.Add(Namespace, *WriteToString<64>(Item.AsString()))
424 Вызывает CallOnRefreshNamespacesAndBucketsComplete(MoveTemp(InOnRefreshNamespacesAndBucketsComplete))
```

<a id="sym-994937"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuilds

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 429 · function

```
void UE::Zen::Build::FBuildServiceInstance::ListBuilds(FStringView Namespace,FStringView Bucket,FCbObject && Query,FOnListBuildsComplete && InOnListBuildsComplete)
```

AST с фрагментами · строки 429–511

```
431 Если (ConnectionState.load(std::memory_order_relaxed) != EConnectionState::ConnectionSucceeded)
433   Если (InOnListBuildsComplete)
435     Вызывает InOnListBuildsComplete({})
437   Завершает вызов без значения
440 Объявляет — FString QueryFilePath = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("BuildListQuery"), TEXT(".cbo"));
441 Вызывает FPaths::MakePlatformFilename(QueryFilePath)
443 Объявляет — FString OutputFilePath = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("BuildList"), TEXT(".cbo"));
444 Вызывает FPaths::MakePlatformFilename(OutputFilePath)
446 Объявляет — FString BucketParam;
447 Если (!Bucket.IsEmpty())
449   Записывает в BucketParam значение FString::Printf(TEXT(" --bucket \"%s\""), *WriteToString<64>(Bucket))
452 Объявляет — FString CommandLineArgs = FString::Printf(TEXT("builds list --namespace \"%s\"%s \"%s\" \"%s\""), *WriteToString<64>(Namespace), *BucketParam, *QueryFilePath, *OutputFilePath);
454 Записывает в CommandLineArgs значение AddZenUtilityBuildServerArguments(*CommandLineArgs)
456 Объявляет — auto PreInvoke = [QueryFilePath, Query = MoveTemp(Query)](FString& CommandLineArgs) { TUniquePtr<FArchive> QueryFileArchive(IFileManager::Get().CreateFileWriter(*QueryFilePath, FILEWRITE_NoFail)); FCbWriter Writer; Writer.BeginObject(); Writer.AddObject("query", Query); Writer.EndObject(); Writer.Save(*QueryFileArchive); };
466 Вызывает InvokeZenUtility(CommandLineArgs, MoveTemp(PreInvoke), [QueryFilePath = MoveTemp(QueryFilePath), OutputFilePath = MoveTemp(OutputFilePath), Bucket = FString(Bucket), InOnListBuildsComplete = MoveTemp(InOnListBuildsComplete)](bool bSuccessful) mutable { ON_SCOPE_EXIT { IFileManager & FileManager = IFileManager::Get(); FileManager.Delete(*QueryFilePath, false, false, true); FileManager.Delete(*OutputFilePath, false, false, true); }
476 Если (!bSuccessful)
478   Если (InOnListBuildsComplete)
480     Вызывает InOnListBuildsComplete({})
482   Завершает вызов без значения
485 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*OutputFilePath));
486 Если (!Ar)
488   Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Missing output file from zen utility when gathering build data: '%ls'", *OutputFilePath)
489   Если (InOnListBuildsComplete)
491     Вызывает InOnListBuildsComplete({})
493   Завершает вызов без значения
496 Если (InOnListBuildsComplete)
498   Объявляет — FCbObject OutputObject = LoadCompactBinary(*Ar).AsObject();
499   Объявляет — TArray<FBuildRecord> BuildRecords;
500   Перебор — for (FCbFieldView ResultField : OutputObject["results"].AsArrayView())
502     Объявляет — FBuildRecord BuildRecord;
503     Если (LoadFromCompactBinary(ResultField, Bucket, BuildRecord))
505       Вызывает BuildRecords.Emplace(MoveTemp(BuildRecord))
508   Вызывает InOnListBuildsComplete(MoveTemp(BuildRecords))
```

<a id="sym-994938"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuilds::__anond8dcb0090302

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 457 · function

```
UE::Zen::Build::FBuildServiceInstance::ListBuilds::__anond8dcb0090302(FString& CommandLineArgs)
```

Лямбда AST · строки 457–464

```
456 Захват лямбды — [QueryFilePath, Query = MoveTemp(Query)]
458 Объявляет — TUniquePtr<FArchive> QueryFileArchive(IFileManager::Get().CreateFileWriter(*QueryFilePath, FILEWRITE_NoFail));
459 Объявляет — FCbWriter Writer;
460 Вызывает Writer.BeginObject()
461 Вызывает Writer.AddObject("query", Query)
462 Вызывает Writer.EndObject()
463 Вызывает Writer.Save(*QueryFileArchive)
```

<a id="sym-994939"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuilds::__anond8dcb0090402

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 468 · function

```
UE::Zen::Build::FBuildServiceInstance::ListBuilds::__anond8dcb0090402(bool bSuccessful)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-994939)

<a id="sym-994940"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuildsAcrossBuckets

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 514 · function

```
void UE::Zen::Build::FBuildServiceInstance::ListBuildsAcrossBuckets(FStringView Namespace,FStringView BucketRegex,FCbObject && Query,FOnListBuildsComplete && InOnListBuildsComplete)
```

AST с фрагментами · строки 514–595

```
516 Если (ConnectionState.load(std::memory_order_relaxed) != EConnectionState::ConnectionSucceeded)
518   Если (InOnListBuildsComplete)
520     Вызывает InOnListBuildsComplete({})
522   Завершает вызов без значения
525 Объявляет — FString QueryFilePath = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("BuildListQuery"), TEXT(".cbo"));
526 Вызывает FPaths::MakePlatformFilename(QueryFilePath)
528 Объявляет — FString OutputFilePath = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("BuildList"), TEXT(".cbo"));
529 Вызывает FPaths::MakePlatformFilename(OutputFilePath)
531 Объявляет — FString CommandLineArgs = FString::Printf(TEXT("builds list --namespace \"%s\" \"%s\" \"%s\""), *WriteToString<64>(Namespace), *QueryFilePath, *OutputFilePath);
533 Записывает в CommandLineArgs значение AddZenUtilityBuildServerArguments(*CommandLineArgs)
535 Объявляет — auto PreInvoke = [QueryFilePath, BucketRegex = FString(BucketRegex), Query = MoveTemp(Query)](FString& CommandLineArgs) { TUniquePtr<FArchive> QueryFileArchive(IFileManager::Get().CreateFileWriter(*QueryFilePath, FILEWRITE_NoFail)); FCbWriter Writer; Writer.BeginObject(); Writer.AddString("bucketRegex", BucketRegex); Writer.AddObject("query", Query); Writer.BeginObject("options"); Writer.AddInteger("limit", 50000); Writer.AddInteger("max", 500000); Writer.EndObject(); Writer.EndObject(); Writer.Save(*QueryFileArchive); };
550 Вызывает InvokeZenUtility(CommandLineArgs, MoveTemp(PreInvoke), [QueryFilePath = MoveTemp(QueryFilePath), OutputFilePath = MoveTemp(OutputFilePath), InOnListBuildsComplete = MoveTemp(InOnListBuildsComplete)](bool bSuccessful) mutable { ON_SCOPE_EXIT { IFileManager & FileManager = IFileManager::Get(); FileManager.Delete(*QueryFilePath, false, false, true); FileManager.Delete(*OutputFilePath, false, false, true); }
560 Если (!bSuccessful)
562   Если (InOnListBuildsComplete)
564     Вызывает InOnListBuildsComplete({})
566   Завершает вызов без значения
569 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*OutputFilePath));
570 Если (!Ar)
572   Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Missing output file from zen utility when gathering build data: '%ls'", *OutputFilePath)
573   Если (InOnListBuildsComplete)
575     Вызывает InOnListBuildsComplete({})
577   Завершает вызов без значения
580 Если (InOnListBuildsComplete)
582   Объявляет — FCbObject OutputObject = LoadCompactBinary(*Ar).AsObject();
583   Объявляет — TArray<FBuildRecord> BuildRecords;
584   Перебор — for (FCbFieldView ResultField : OutputObject["results"].AsArrayView())
586     Объявляет — FBuildRecord BuildRecord;
587     Если (LoadFromCompactBinary(ResultField, {}, BuildRecord))
589       Вызывает BuildRecords.Emplace(MoveTemp(BuildRecord))
592   Вызывает InOnListBuildsComplete(MoveTemp(BuildRecords))
```

<a id="sym-994941"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuildsAcrossBuckets::__anond8dcb0090502

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 536 · function

```
UE::Zen::Build::FBuildServiceInstance::ListBuildsAcrossBuckets::__anond8dcb0090502(FString& CommandLineArgs)
```

Лямбда AST · строки 536–548

```
535 Захват лямбды — [QueryFilePath, BucketRegex = FString(BucketRegex), Query = MoveTemp(Query)]
537 Объявляет — TUniquePtr<FArchive> QueryFileArchive(IFileManager::Get().CreateFileWriter(*QueryFilePath, FILEWRITE_NoFail));
538 Объявляет — FCbWriter Writer;
539 Вызывает Writer.BeginObject()
540 Вызывает Writer.AddString("bucketRegex", BucketRegex)
541 Вызывает Writer.AddObject("query", Query)
542 Вызывает Writer.BeginObject("options")
543 Вызывает Writer.AddInteger("limit", 50000)
544 Вызывает Writer.AddInteger("max", 500000)
545 Вызывает Writer.EndObject()
546 Вызывает Writer.EndObject()
547 Вызывает Writer.Save(*QueryFileArchive)
```

<a id="sym-994942"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuildsAcrossBuckets::__anond8dcb0090602

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 552 · function

```
UE::Zen::Build::FBuildServiceInstance::ListBuildsAcrossBuckets::__anond8dcb0090602(bool bSuccessful)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-994942)

<a id="sym-994943"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuildContents

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 598 · function

```
void UE::Zen::Build::FBuildServiceInstance::ListBuildContents(FStringView Namespace,FStringView Bucket,FStringView BuildId,FOnListBuildContentsComplete && InOnListBuildContentsComplete)
```

AST с фрагментами · строки 598–674

```
600 Если (ConnectionState.load(std::memory_order_relaxed) != EConnectionState::ConnectionSucceeded)
602   Если (InOnListBuildContentsComplete)
604     Вызывает InOnListBuildContentsComplete({})
606   Завершает вызов без значения
609 Объявляет — FString OutputFilePath = FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("BuildContents"), TEXT(".cbo"));
610 Вызывает FPaths::MakePlatformFilename(OutputFilePath)
612 Объявляет — FString OidcTokenExecutableFilename = FPaths::ConvertRelativePathToFull(FDesktopPlatformModule::TryGet()->GetOidcTokenExecutableFilename(FPaths::RootDir()));
614 Объявляет — FString CommandLineArgs = FString::Printf(TEXT("builds ls --namespace %s --bucket %s --build-id %s --result-path \"%s\""), *WriteToString<64>(Namespace), *WriteToString<64>(Bucket), *WriteToString<24>(BuildId), *OutputFilePath);
619 Записывает в CommandLineArgs значение AddZenUtilityBuildServerArguments(*CommandLineArgs)
621 Вызывает InvokeZenUtility(CommandLineArgs, nullptr, [OutputFilePath = MoveTemp(OutputFilePath), InOnListBuildContentsComplete = MoveTemp(InOnListBuildContentsComplete)](bool bSuccessful) mutable { ON_SCOPE_EXIT { IFileManager::Get().Delete(*OutputFilePath, false, false, true); }; if (!bSuccessful) { if (InOnListBuildContentsComplete) { InOnListBuildContentsComplete({}); } return; } TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*OutputFilePath)); if (!Ar) { UE_LOGF(LogBuildServiceInstance, Warning, "Missing output file from zen utility when listing build contents: '%ls'", *OutputFilePath); if (InOnListBuildContentsComplete) { InOnListBuildContentsComplete({}); } return; } if (InOnListBuildContentsComplete) { FCbObject OutputObject = LoadCompactBinary(*Ar).AsObject(); TMap<FString, FBuildPart> BuildContents; for (FCbFieldView PartField : OutputObject["parts"]) { FString PartName = *WriteToString<64>(PartField["partName"].AsString()); FBuildPart Part; Part.Id = PartField["id"].AsObjectId(); for (FCbFieldView FileField : PartField["files"]) { FBuildFile File; File.Name = *WriteToString<64>(FileField["path"].AsString()); File.RawSize = FileField["rawSize"].AsUInt64(); File.Attributes = static_cast<uint32>(FileField["attributes"].AsUInt64()); Part.Files.Emplace(MoveTemp(File)); } BuildContents.Add(MoveTemp(PartName), MoveTemp(Part)); } InOnListBuildContentsComplete(MoveTemp(BuildContents)); } })
```

<a id="sym-994944"></a>

## UE::Zen::Build::FBuildServiceInstance::ListBuildContents::__anond8dcb0090702

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 623 · function

```
UE::Zen::Build::FBuildServiceInstance::ListBuildContents::__anond8dcb0090702(bool bSuccessful)
```

Лямбда AST с фрагментами · строки 623–673

```
622 Захват лямбды — [OutputFilePath = MoveTemp(OutputFilePath), InOnListBuildContentsComplete = MoveTemp(InOnListBuildContentsComplete)]
624 Операция — ON_SCOPE_EXIT { IFileManager::Get().Delete(*OutputFilePath, false, false, true); }
629 Если (!bSuccessful)
631   Если (InOnListBuildContentsComplete)
633     Вызывает InOnListBuildContentsComplete({})
635   Завершает вызов без значения
638 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*OutputFilePath));
639 Если (!Ar)
641   Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Missing output file from zen utility when listing build contents: '%ls'", *OutputFilePath)
642   Если (InOnListBuildContentsComplete)
644     Вызывает InOnListBuildContentsComplete({})
646   Завершает вызов без значения
649 Если (InOnListBuildContentsComplete)
651   Объявляет — FCbObject OutputObject = LoadCompactBinary(*Ar).AsObject();
652   Объявляет — TMap<FString, FBuildPart> BuildContents;
653   Перебор — for (FCbFieldView PartField : OutputObject["parts"])
655     Объявляет — FString PartName = *WriteToString<64>(PartField["partName"].AsString());
657     Объявляет — FBuildPart Part;
658     Записывает в Part.Id значение PartField["id"].AsObjectId()
660     Перебор — for (FCbFieldView FileField : PartField["files"])
662       Объявляет — FBuildFile File;
663       Записывает в File.Name значение *WriteToString<64>(FileField["path"].AsString())
664       Записывает в File.RawSize значение FileField["rawSize"].AsUInt64()
665       Записывает в File.Attributes значение static_cast<uint32>(FileField["attributes"].AsUInt64())
666       Вызывает Part.Files.Emplace(MoveTemp(File))
669     Вызывает BuildContents.Add(MoveTemp(PartName), MoveTemp(Part))
671   Вызывает InOnListBuildContentsComplete(MoveTemp(BuildContents))
```

<a id="sym-994945"></a>

## UE::Zen::Build::FBuildServiceInstance::StartBuildTransfer

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 677 · function

```
FBuildServiceInstance::FBuildTransfer UE::Zen::Build::FBuildServiceInstance::StartBuildTransfer(const FCbObjectId & BuildId,FStringView Name,FStringView DestinationFolder,FStringView Namespace,FStringView Bucket,FStringView IncludeFilter,FStringView ExcludeFilter,FString && DownloadSpecJSONContents,TArray<FString> && PartIds,TArray<FString> && PartNames,FStringView HostOverride,EBuildTransferRequestFlags RequestFlags)
```

AST · строки 677–712

```
691 Объявляет — TSharedPtr<Private::FBuildTransferState> NewState = MakeShared<Private::FBuildTransferState>();
692 Записывает в NewState->Type значение FBuildTransfer::EType::Files
693 Записывает в NewState->BuildId значение BuildId
694 Записывает в NewState->Name значение Name
695 Записывает в NewState->Namespace значение Namespace
696 Записывает в NewState->Bucket значение Bucket
697 Записывает в NewState->Destination значение DestinationFolder
698 Записывает в NewState->IncludeFilter значение IncludeFilter
699 Записывает в NewState->ExcludeFilter значение ExcludeFilter
700 Записывает в NewState->DownloadSpecJSONContents значение DownloadSpecJSONContents
701 Записывает в NewState->PartIds значение MoveTemp(PartIds)
702 Записывает в NewState->PartNames значение MoveTemp(PartNames)
703 Записывает в NewState->HostOverride значение HostOverride
704 Записывает в NewState->RequestFlags значение RequestFlags
705 Записывает в NewState->StartTime значение FPlatformTime::Seconds()
706 Вызывает BuildTransferThreadStates.Enqueue(NewState.ToSharedRef())
707 Вызывает KickBuildTransferThread()
709 Объявляет — FBuildTransfer NewTransfer;
710 Записывает в NewTransfer.State значение NewState
711 Возвращает NewTransfer
```

<a id="sym-994946"></a>

## UE::Zen::Build::FBuildServiceInstance::StartOplogBuildTransfer

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 715 · function

```
FBuildServiceInstance::FBuildTransfer UE::Zen::Build::FBuildServiceInstance::StartOplogBuildTransfer(const FCbObjectId & BuildId,FStringView Name,FStringView DestinationProjectId,FStringView DestinationOplogId,FStringView RootDir,FStringView EngineDir,FStringView ProjectFilePath,FStringView Namespace,FStringView Bucket,FName TargetPlatformName,FStringView HostOverride,EBuildTransferRequestFlags RequestFlags)
```

AST · строки 715–749

```
729 Объявляет — TSharedPtr<Private::FBuildTransferState> NewState = MakeShared<Private::FBuildTransferState>();
730 Записывает в NewState->Type значение FBuildTransfer::EType::Oplog
731 Записывает в NewState->BuildId значение BuildId
732 Записывает в NewState->Name значение Name
733 Записывает в NewState->Namespace значение Namespace
734 Записывает в NewState->Bucket значение Bucket
735 Записывает в NewState->Destination значение *WriteToString<64>(DestinationProjectId, TEXT("/"), DestinationOplogId)
736 Записывает в NewState->StartTime значение FPlatformTime::Seconds()
737 Записывает в NewState->RootDir значение RootDir
738 Записывает в NewState->EngineDir значение EngineDir
739 Записывает в NewState->ProjectFilePath значение ProjectFilePath
740 Записывает в NewState->TargetPlatformName значение TargetPlatformName
741 Записывает в NewState->HostOverride значение HostOverride
742 Записывает в NewState->RequestFlags значение RequestFlags
743 Вызывает BuildTransferThreadStates.Enqueue(NewState.ToSharedRef())
744 Вызывает KickBuildTransferThread()
746 Объявляет — FBuildTransfer NewTransfer;
747 Записывает в NewTransfer.State значение NewState
748 Возвращает NewTransfer
```

<a id="sym-994947"></a>

## UE::Zen::Build::FBuildServiceInstance::RepeatBuildTransfer

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 752 · function

```
FBuildServiceInstance::FBuildTransfer UE::Zen::Build::FBuildServiceInstance::RepeatBuildTransfer(FBuildTransfer BuildTransfer)
```

AST · строки 752–784

```
754 Объявляет — TSharedPtr<Private::FBuildTransferState> NewState = MakeShared<Private::FBuildTransferState>();
757 Объявляет — FReadScopeLock _(BuildTransfer.State->Lock);
758 Записывает в NewState->Type значение BuildTransfer.State->Type
759 Записывает в NewState->BuildId значение BuildTransfer.State->BuildId
760 Записывает в NewState->Name значение BuildTransfer.State->Name
761 Записывает в NewState->Namespace значение BuildTransfer.State->Namespace
762 Записывает в NewState->Bucket значение BuildTransfer.State->Bucket
763 Записывает в NewState->Destination значение BuildTransfer.State->Destination
764 Записывает в NewState->IncludeFilter значение BuildTransfer.State->IncludeFilter
765 Записывает в NewState->ExcludeFilter значение BuildTransfer.State->ExcludeFilter
766 Записывает в NewState->DownloadSpecJSONContents значение BuildTransfer.State->DownloadSpecJSONContents
767 Записывает в NewState->PartIds значение BuildTransfer.State->PartIds
768 Записывает в NewState->PartNames значение BuildTransfer.State->PartNames
769 Записывает в NewState->RootDir значение BuildTransfer.State->RootDir
770 Записывает в NewState->EngineDir значение BuildTransfer.State->EngineDir
771 Записывает в NewState->ProjectFilePath значение BuildTransfer.State->ProjectFilePath
772 Записывает в NewState->TargetPlatformName значение BuildTransfer.State->TargetPlatformName
773 Записывает в NewState->HostOverride значение BuildTransfer.State->HostOverride
774 Записывает в NewState->RequestFlags значение BuildTransfer.State->RequestFlags
775 Записывает в NewState->StartTime значение FPlatformTime::Seconds()
778 Вызывает BuildTransferThreadStates.Enqueue(NewState.ToSharedRef())
779 Вызывает KickBuildTransferThread()
781 Объявляет — FBuildTransfer NewTransfer;
782 Записывает в NewTransfer.State значение NewState
783 Возвращает NewTransfer
```

<a id="sym-994948"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetType

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 787 · function

```
FBuildServiceInstance::FBuildTransfer::EType UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetType() const
```

Границы Ctags · строки 787–794

```
789 Если (!State)
791   Возвращает EType::Count
793 Возвращает State->Type
```

<a id="sym-994949"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetDestination

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 796 · function

```
FString UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetDestination() const
```

Границы Ctags · строки 796–803

```
798 Если (!State)
800   Возвращает FString()
802 Возвращает State->Destination
```

<a id="sym-994950"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildRecord::GetCommitIdentifier

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 805 · function

```
FString UE::Zen::Build::FBuildServiceInstance::FBuildRecord::GetCommitIdentifier() const
```

Границы Ctags · строки 805–840

```
807 Объявляет — FString CommitIdentifier;
808 Если (FCbFieldView ChangelistField = Metadata["changelist"]; ChangelistField.HasValue() && !ChangelistField.HasError())
810   Если (ChangelistField.IsString())
812     Записывает в CommitIdentifier значение FUTF8ToTCHAR(ChangelistField.AsString())
814   Иначе
814     Если (ChangelistField.IsInteger())
816       Записывает в CommitIdentifier значение *WriteToString<64>(ChangelistField.AsUInt64())
818     Иначе
818       Если (ChangelistField.IsFloat())
820         Записывает в CommitIdentifier значение *WriteToString<64>((uint64)ChangelistField.AsDouble())
823 Иначе
823   Если (FCbFieldView CommitField = Metadata["commit"]; CommitField.HasValue() && !CommitField.HasError())
825     Если (CommitField.IsString())
827       Записывает в CommitIdentifier значение FUTF8ToTCHAR(CommitField.AsString())
829     Иначе
829       Если (CommitField.IsInteger())
831         Записывает в CommitIdentifier значение *WriteToString<64>(CommitField.AsUInt64())
833       Иначе
833         Если (CommitField.IsFloat())
835           Записывает в CommitIdentifier значение *WriteToString<64>((uint64)CommitField.AsDouble())
839 Возвращает CommitIdentifier
```

<a id="sym-994951"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildRecord::GetCookPlatform

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 842 · function

```
FString UE::Zen::Build::FBuildServiceInstance::FBuildRecord::GetCookPlatform() const
```

Границы Ctags · строки 842–851

```
844 Объявляет — FString CookPlatform;
845 Если (FCbFieldView CookPlatformField = Metadata["cookPlatform"]; CookPlatformField.HasValue() && !CookPlatformField.HasError())
847   Записывает в CookPlatform значение *WriteToString<64>(CookPlatformField.AsString())
850 Возвращает CookPlatform
```

<a id="sym-994952"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetDescription

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 854 · function

```
FString UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetDescription() const
```

Границы Ctags · строки 854–867

```
856 Если (!State)
858   Возвращает TEXT("null")
861 Объявляет — FReadScopeLock _(State->Lock);
862 Если (State->NextOutputLineIndex == 0)
864   Возвращает FString()
866 Возвращает State->RecentOutputLines[State->RecentOutputLines.GetPreviousIndex(State->NextOutputLineIndex)]
```

<a id="sym-994953"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetRecentOutput

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 870 · function

```
FString UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetRecentOutput() const
```

Границы Ctags · строки 870–879

```
872 Если (!State)
874   Возвращает TEXT("null")
877 Объявляет — FReadScopeLock _(State->Lock);
878 Возвращает State->GetRecentOutput()
```

<a id="sym-994954"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetStatus

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 882 · function

```
FBuildServiceInstance::EBuildTransferStatus UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetStatus() const
```

Границы Ctags · строки 882–891

```
884 Если (!State)
886   Возвращает EBuildTransferStatus::Invalid
889 Объявляет — FReadScopeLock _(State->Lock);
890 Возвращает State->Status
```

<a id="sym-994955"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetLogFilename

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 894 · function

```
FString UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetLogFilename() const
```

Границы Ctags · строки 894–903

```
896 Если (!State)
898   Возвращает FString()
901 Объявляет — FReadScopeLock _(State->Lock);
902 Возвращает State->GetLogFilename()
```

<a id="sym-994956"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetTransferDuration

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 906 · function

```
FMonotonicTimeSpan UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetTransferDuration() const
```

Границы Ctags · строки 906–925

```
908 Если (!State)
910   Возвращает FMonotonicTimeSpan::Zero()
913 Объявляет — FReadScopeLock _(State->Lock);
914 Если (State->Status == EBuildTransferStatus::Canceled || State->Status == EBuildTransferStatus::Failed || State->Status == EBuildTransferStatus::Succeeded)
918   Возвращает State->TransferEndTime - State->TransferStartTime
920 Иначе
920   Если (State->Status == EBuildTransferStatus::Active)
922     Возвращает FMonotonicTimePoint::Now() - State->TransferStartTime
924 Возвращает FMonotonicTimeSpan::Zero()
```

<a id="sym-994957"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetCurrentProgress

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 928 · function

```
bool UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetCurrentProgress(FString & OutLabel,FString & OutDetail,float & OutPercent) const
```

Границы Ctags · строки 928–958

```
930 Если (!State)
932   Возвращает false
935 Объявляет — FReadScopeLock _(State->Lock);
936 Если (State->ProgressState.IsEmpty())
938   Если (State->NextOutputLineIndex == 0)
940     Вызывает OutLabel.Empty()
942   Иначе
944     Записывает в OutLabel значение State->RecentOutputLines[State->RecentOutputLines.GetPreviousIndex(State->NextOutputLineIndex)]
946   Если (State->NextOutputLineIndex > 0)
948     Записывает в OutDetail значение State->RecentOutputLines[State->NextOutputLineIndex - 1]
951   Записывает в OutPercent значение 0.f
952   Возвращает true
954 Записывает в OutLabel значение State->ProgressState.Top().Label
955 Записывает в OutDetail значение State->ProgressState.Top().Detail
956 Записывает в OutPercent значение State->ProgressState.Top().Percent
957 Возвращает true
```

<a id="sym-994958"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetOverallProgress

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 961 · function

```
bool UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::GetOverallProgress(FString & OutLabel,FString & OutDetail,float & OutPercent) const
```

Границы Ctags · строки 961–991

```
963 Если (!State)
965   Возвращает false
968 Объявляет — FReadScopeLock _(State->Lock);
969 Если (State->ProgressState.IsEmpty())
971   Если (State->NextOutputLineIndex == 0)
973     Вызывает OutLabel.Empty()
975   Иначе
977     Записывает в OutLabel значение State->RecentOutputLines[State->RecentOutputLines.GetPreviousIndex(State->NextOutputLineIndex)]
979   Если (State->NextOutputLineIndex > 0)
981     Записывает в OutDetail значение State->RecentOutputLines[State->NextOutputLineIndex - 1]
984   Записывает в OutPercent значение 0.f
985   Возвращает true
987 Записывает в OutLabel значение State->ProgressState[0].Label
988 Записывает в OutDetail значение State->ProgressState[0].Detail
989 Записывает в OutPercent значение State->ProgressState[0].Percent
990 Возвращает true
```

<a id="sym-994959"></a>

## UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::RequestCancel

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 994 · function

```
void UE::Zen::Build::FBuildServiceInstance::FBuildTransfer::RequestCancel()
```

Границы Ctags · строки 994–1007

```
996 Если (!State)
998   Завершает вызов без значения
1000 Вызывает State->bCancelRequested.store(true)
1001 Объявляет — FWriteScopeLock _(State->Lock);
1002 Если (State->Status == EBuildTransferStatus::Active)
1004   Записывает в State->TransferEndTime значение FMonotonicTimePoint::Now()
1006 Записывает в State->Status значение EBuildTransferStatus::Canceled
```

<a id="sym-994960"></a>

## UE::Zen::Build::FBuildServiceInstance::GetConnectionState

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1010 · function

```
FBuildServiceInstance::EConnectionState UE::Zen::Build::FBuildServiceInstance::GetConnectionState() const
```

Возвращает результат ConnectionState.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1010–1013

```
1012 Возвращает ConnectionState.load(std::memory_order_relaxed)
```

<a id="sym-994961"></a>

## UE::Zen::Build::FBuildServiceInstance::GetEffectiveDomain

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1016 · function

```
FAnsiStringView UE::Zen::Build::FBuildServiceInstance::GetEffectiveDomain() const
```

AST · строки 1016–1019

```
1018 Возвращает EffectiveDomain
```

<a id="sym-994962"></a>

## UE::Zen::Build::FBuildServiceInstance::Initialize

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1022 · function

```
void UE::Zen::Build::FBuildServiceInstance::Initialize()
```

AST · строки 1022–1032

```
1024 Ветка препроцессора — #if WITH_SSL
1027   Вызывает FSslModule::Get()
1029 Вызывает ISocketSubsystem::Get()
1030 Вызывает FDesktopPlatformModule::TryGet()
1031 Записывает в ZenService значение MakePimpl<FScopeZenService>()
```

<a id="sym-994963"></a>

## UE::Zen::Build::FBuildServiceInstance::AcquireAccessToken

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1035 · function

```
bool UE::Zen::Build::FBuildServiceInstance::AcquireAccessToken(EDesktopLoginInteractionLevel InteractionLevel)
```

AST · строки 1035–1104

```
1037 Если (GetEffectiveDomain().StartsWith("http://localhost"))
1039   Вызывает UE_LOGF(LogBuildServiceInstance, Log, "Skipping authorization for connection to localhost.")
1040   Возвращает true
1043 Операция — LoginAttempts++
1046 Если (FailedLoginAttempts > UE_BUILDSERVERINSTANCE_MAX_FAILED_LOGIN_ATTEMPTS)
1048   Вызывает UE_LOGF(LogBuildServiceInstance, Display, "OidcToken: Skipping token refresh due to failed login attempts (%d).", FailedLoginAttempts)
1050   Возвращает false
1053 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildServiceInstance_AcquireAccessToken)
1057 Объявляет — const uint32 WantsToUpdateTokenSerial = Access ? Access->GetSerial() : 0;
1059 Объявляет — FScopeLock Lock(&AccessCs);
1062 Если (Access && Access->GetSerial() > WantsToUpdateTokenSerial)
1064   Вызывает UE_LOGF(LogBuildServiceInstance, Display, "OidcToken: Skipping token refresh due to token serial change.")
1066   Возвращает true
1069 Объявляет — FString AccessTokenString;
1070 Объявляет — FDateTime TokenExpiresAt;
1071 Объявляет — bool bWasInteractiveLogin = false;
1073 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::TryGet();
1074 Если (DesktopPlatform && DesktopPlatform->GetOidcAccessTokenWithRemoteConfig(FPaths::RootDir(), *WriteToString<64>(EffectiveDomain), InteractionLevel, GWarn, AccessTokenString, TokenExpiresAt, bWasInteractiveLogin))
1076   Если (bWasInteractiveLogin)
1078     Операция — InteractiveLoginAttempts++
1081   Объявляет — const double ExpiryTimeSeconds = (TokenExpiresAt - FDateTime::UtcNow()).GetTotalSeconds();
1082   Вызывает UE_LOGF(LogBuildServiceInstance, Display, "OidcToken: Logged in to HTTP Build services. Expires at %ls which is in %.0f seconds.", *TokenExpiresAt.ToString(), ExpiryTimeSeconds)
1085   Вызывает SetAccessTokenAndUnlock(Lock, AccessTokenString, ExpiryTimeSeconds)
1086   Вызывает RecordAcquireAccessTokenEvent(true)
1088   Возвращает true
1090 Иначе
1090   Если (DesktopPlatform)
1092     Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "OidcToken: Failed to log in to HTTP services.")
1093     Вызывает RecordAcquireAccessTokenEvent(false, TEXT("OidcToken: Failed to log in to HTTP services."))
1094     Операция — FailedLoginAttempts++
1095     Возвращает false
1097   Иначе
1099     Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "OidcToken: Use of OAuthProviderIdentifier requires that the target depend on DesktopPlatform.")
1100     Вызывает RecordAcquireAccessTokenEvent(false, TEXT("OidcToken: Use of OAuthProviderIdentifier requires that the target depend on DesktopPlatform."))
1101     Операция — FailedLoginAttempts++
1102     Возвращает false
```

<a id="sym-994964"></a>

## UE::Zen::Build::FBuildServiceInstance::SetAccessTokenAndUnlock

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1107 · function

```
void UE::Zen::Build::FBuildServiceInstance::SetAccessTokenAndUnlock(FScopeLock & Lock,FStringView Token,double RefreshDelay)
```

AST · строки 1107–1159

```
1110 Объявляет — FTSTicker::FDelegateHandle ExpiredRefreshAccessTokenHandle = MoveTemp(RefreshAccessTokenHandle);
1111 Вызывает RefreshAccessTokenHandle.Reset()
1113 Если (!Access)
1115   Записывает в Access значение MakeUnique<Private::FAccessToken>()
1117 Вызывает Access->SetToken(Settings.GetAuthScheme(), Token)
1119 Объявляет — constexpr double RefreshGracePeriod = 20.0f;
1120 Если (RefreshDelay > RefreshGracePeriod)
1123   Если (!IsRunningCommandlet())
1125     Вызывает UE_LOGF(LogBuildServiceInstance, Display, "OidcToken: Scheduling token refresh in %.0f seconds.", float(FMath::Min(RefreshDelay - RefreshGracePeriod, MAX_flt)))
1129     Записывает в RefreshAccessTokenHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [this](float DeltaTime) { UE_LOGF(LogBuildServiceInstance, Display, "OidcToken: Executing token refresh (no interaction)."); AcquireAccessToken(EDesktopLoginInteractionLevel::None); return false; } ), float(FMath::Min(RefreshDelay - RefreshGracePeriod, MAX_flt)))
1141   Записывает в RefreshAccessTokenTime значение FPlatformTime::Seconds() + RefreshDelay - RefreshGracePeriod * 0.5f
1143 Иначе
1145   Записывает в RefreshAccessTokenTime значение 0.0
1149 Записывает в FailedLoginAttempts значение 0
1154 Вызывает Lock.Unlock()
1155 Если (ExpiredRefreshAccessTokenHandle.IsValid())
1157   Вызывает FTSTicker::RemoveTicker(MoveTemp(ExpiredRefreshAccessTokenHandle))
```

<a id="sym-994965"></a>

## UE::Zen::Build::FBuildServiceInstance::SetAccessTokenAndUnlock::__anond8dcb0090802

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1131 · function

```
UE::Zen::Build::FBuildServiceInstance::SetAccessTokenAndUnlock::__anond8dcb0090802(float DeltaTime)
```

Лямбда AST · строки 1131–1136

```
1130 Захват лямбды — [this]
1132 Вызывает UE_LOGF(LogBuildServiceInstance, Display, "OidcToken: Executing token refresh (no interaction).")
1134 Вызывает AcquireAccessToken(EDesktopLoginInteractionLevel::None)
1135 Возвращает false
```

<a id="sym-994966"></a>

## UE::Zen::Build::FBuildServiceInstance::GetAccessToken

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1162 · function

```
FString UE::Zen::Build::FBuildServiceInstance::GetAccessToken() const
```

AST · строки 1162–1170

```
1164 Объявляет — TAnsiStringBuilder<128> AccessTokenBuilder;
1165 Если (Access.IsValid())
1167   Операция — AccessTokenBuilder << *Access
1169 Возвращает FString(AccessTokenBuilder)
```

<a id="sym-994967"></a>

## UE::Zen::Build::FBuildServiceInstance::AddZenUtilityBuildServerArguments

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1173 · function

```
FString UE::Zen::Build::FBuildServiceInstance::AddZenUtilityBuildServerArguments(const TCHAR * InCommandLineArgs) const
```

AST · строки 1173–1177

```
1175 Возвращает FString::Printf(TEXT("%s --host %hs --access-token \"%s\""), InCommandLineArgs, *EffectiveDomain, *GetAccessToken())
```

<a id="sym-994968"></a>

## UE::Zen::Build::FBuildServiceInstance::InvokeZenUtilitySync

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1180 · function

```
bool UE::Zen::Build::FBuildServiceInstance::InvokeZenUtilitySync(FStringView InCommandLineArgs,FString * OutputText)
```

AST · строки 1180–1246

```
1182 Объявляет — FString ZenUtilityPath = UE::Zen::GetLocalInstallUtilityPath();
1184 Объявляет — FString CommandLineArgs(InCommandLineArgs);
1186 Если (OutputText)
1188   Вызывает OutputText->Empty()
1191 Объявляет — FString AbsoluteUtilityPath = FPaths::ConvertRelativePathToFull(ZenUtilityPath);
1192 Объявляет — FMonitoredProcess MonitoredUtilityProcess(AbsoluteUtilityPath, *CommandLineArgs, FPaths::GetPath(AbsoluteUtilityPath), true);
1193 Если (!MonitoredUtilityProcess.Launch())
1195   Объявляет — const FString MessageString = FString::Printf( TEXT("Failed to launch zen utility to gather build data in path '%s'."), *AbsoluteUtilityPath );
1196   Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "%ls", *MessageString)
1197   Вызывает RecordZenServerEvent(false, MessageString)
1199   Возвращает false
1202 Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
1203 Цикл с условием — while (MonitoredUtilityProcess.Update())
1205   Объявляет — double Duration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
1206   Если (Duration > 120.0)
1208     Вызывает MonitoredUtilityProcess.Cancel(true)
1209     Объявляет — const FString MessageString = FString::Printf( TEXT("Cancelled launch of zen utility for gathering build data: '%s' due to timeout."), *AbsoluteUtilityPath);
1210     Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "%ls", *MessageString)
1211     Вызывает RecordZenServerEvent(false, MessageString)
1214     Цикл с условием — while (MonitoredUtilityProcess.Update())
1216       Записывает в Duration значение FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime)
1217       Если (Duration > 15.0)
1219         Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Cancelled launch of zen utility for gathering build data: '%ls'. Failed waiting for termination.", *AbsoluteUtilityPath)
1220         Выходит из ближайшего цикла или switch — break;
1222       Вызывает FPlatformProcess::Sleep(0.2f)
1225     Объявляет — FString OutputString = MonitoredUtilityProcess.GetFullOutputWithoutDelegate();
1226     Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Launch of zen utility for gathering build data: '%ls' failed. Output: '%ls'", *AbsoluteUtilityPath, *OutputString)
1227     Возвращает false
1229   Вызывает FPlatformProcess::Sleep(0.1f)
1232 Объявляет — FString OutputString = MonitoredUtilityProcess.GetFullOutputWithoutDelegate();
1233 Если (MonitoredUtilityProcess.GetReturnCode() != 0)
1235   Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Unexpected return code after launch of zen utility for gathering build data: '%ls' (%d). Output: '%ls'", *AbsoluteUtilityPath, MonitoredUtilityProcess.GetReturnCode(), *OutputString)
1236   Вызывает RecordZenServerEvent(false, TEXT("Unexpected return code after launch of zen utility for gathering build data"))
1237   Возвращает false
1240 Если (OutputText)
1242   Записывает в *OutputText значение OutputString
1245 Возвращает true
```

<a id="sym-994969"></a>

## UE::Zen::Build::FBuildServiceInstance::InvokeZenUtility

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1249 · function

```
void UE::Zen::Build::FBuildServiceInstance::InvokeZenUtility(FStringView InCommandLineArgs,FPreZenUtilityInvocation && PreInvocation,FOnZenUtilityInvocationComplete && OnComplete)
```

AST · строки 1249–1266

```
1251 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, InCommandLineArgs = FString(InCommandLineArgs), PreInvocation = MoveTemp(PreInvocation), OnComplete = MoveTemp(OnComplete)]() mutable { if (PreInvocation) { PreInvocation(InCommandLineArgs); } bool bSuccessfulInvocation = InvokeZenUtilitySync(InCommandLineArgs); if (OnComplete) { OnComplete(bSuccessfulInvocation); } })
```

<a id="sym-994970"></a>

## UE::Zen::Build::FBuildServiceInstance::InvokeZenUtility::__anond8dcb0090902

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1253 · function

```
UE::Zen::Build::FBuildServiceInstance::InvokeZenUtility::__anond8dcb0090902()
```

Лямбда AST · строки 1253–1265

```
1252 Захват лямбды — [this, InCommandLineArgs = FString(InCommandLineArgs), PreInvocation = MoveTemp(PreInvocation), OnComplete = MoveTemp(OnComplete)]
1254 Если (PreInvocation)
1256   Вызывает PreInvocation(InCommandLineArgs)
1259 Объявляет — bool bSuccessfulInvocation = InvokeZenUtilitySync(InCommandLineArgs);
1261 Если (OnComplete)
1263   Вызывает OnComplete(bSuccessfulInvocation)
```

<a id="sym-994971"></a>

## UE::Zen::Build::FBuildServiceInstance::CallOnRefreshNamespacesAndBucketsComplete

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1269 · function

```
void UE::Zen::Build::FBuildServiceInstance::CallOnRefreshNamespacesAndBucketsComplete(FOnRefreshNamespacesAndBucketsComplete && InOnRefreshNamespacesAndBucketsComplete)
```

AST · строки 1269–1277

```
1271 Если (InOnRefreshNamespacesAndBucketsComplete)
1273   Вызывает InOnRefreshNamespacesAndBucketsComplete()
1276 Вызывает RefreshNamespacesAndBucketsComplete.Broadcast()
```

<a id="sym-994972"></a>

## UE::Zen::Build::FBuildServiceInstance::KickBuildTransferThread

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1280 · function

```
void UE::Zen::Build::FBuildServiceInstance::KickBuildTransferThread()
```

AST · строки 1280–1286

```
1282 Если (!bBuildTransferThreadStarting.load(std::memory_order_relaxed) && !bBuildTransferThreadStarting.exchange(true, std::memory_order_relaxed))
1284   Записывает в BuildTransferThread значение FThread(TEXT("BuildTransfer"), [this] { BuildTransferThreadLoop(); }, 128 * 1024)
```

<a id="sym-994973"></a>

## UE::Zen::Build::FBuildServiceInstance::KickBuildTransferThread::__anond8dcb0090a02

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1284 · function

```
UE::Zen::Build::FBuildServiceInstance::KickBuildTransferThread::__anond8dcb0090a02
```

Лямбда AST · строки 1284–1284

```
1284 Захват лямбды — [this]
1284 Вызывает BuildTransferThreadLoop()
```

<a id="sym-994974"></a>

## UE::Zen::Build::FBuildServiceInstance::BuildTransferThreadLoop

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1289 · function

```
void UE::Zen::Build::FBuildServiceInstance::BuildTransferThreadLoop()
```

AST с фрагментами · строки 1289–1724

```
1291 Цикл с условием — while (!BuildTransferThreadStates.IsEmpty() || !bBuildTransferThreadStopping.load(std::memory_order_relaxed))
1293   Объявляет — TOptional<TSharedRef<Private::FBuildTransferState>> OptionalState = BuildTransferThreadStates.Dequeue();
1294   Если (!OptionalState)
1296     Вызывает FPlatformProcess::Sleep(0.2f)
1297     Переходит к следующей итерации — continue;
1299   Объявляет — TSharedRef<Private::FBuildTransferState> State(OptionalState.GetValue());
1301   Если (State->bCancelRequested.load(std::memory_order_relaxed))
1303     Объявляет — FWriteScopeLock _(State->Lock);
1304     Если (State->Status == EBuildTransferStatus::Active)
1306       Записывает в State->TransferEndTime значение FMonotonicTimePoint::Now()
1308     Записывает в State->Status значение EBuildTransferStatus::Canceled
1309     Переходит к следующей итерации — continue;
1312   Объявляет — FString ZenUtilityPath = FPaths::ConvertRelativePathToFull(UE::Zen::GetLocalInstallUtilityPath());
1313   Объявляет — FString OidcTokenExecutableFilename = FPaths::ConvertRelativePathToFull(FDesktopPlatformModule::TryGet()->GetOidcTokenExecutableFilename(FPaths::RootDir()));
1315   Объявляет — FString DownloadSpecTempFile;
1316   Операция — ON_SCOPE_EXIT { if (!DownloadSpecTempFile.IsEmpty()) { IFileManager::Get().Delete(*DownloadSpecTempFile); } }
1323   Объявляет — FString DestinationDirectory;
1324   Объявляет — TStringBuilder<256> CommandLineBuilder;
1325   Выбор ветви — switch (State->Type)
1327     Ветка FBuildTransfer::EType::Files
1328       Записывает в DestinationDirectory значение FPaths::ConvertRelativePathToFull(State->Destination)
1329       Вызывает CommandLineBuilder.Append(FString::Printf(TEXT("builds download --log-progress --host %hs --local-path \"%s\" --namespace %s --bucket %s --build-id %s%s%s --oidctoken-exe-path \"%s\""), *EffectiveDomain, *DestinationDirectory, *State->Namespace, *State->Bucket, *WriteToString<64>(State->BuildId), State->IncludeFilter.IsEmpty() ? TEXT("") : *WriteToString<64>(TEXT(" --wildcard \""), State->IncludeFilter, TEXT("\"")), State->ExcludeFilter.IsEmpty() ? TEXT("") : *WriteToString<64>(TEXT(" --exclude-wildcard \""), State->ExcludeFilter, TEXT("\"")), *OidcTokenExecutableFilename))
1336       Если (!State->HostOverride.IsEmpty())
1338         Вызывает CommandLineBuilder.Appendf(TEXT(" --override-host \"%s\""), *State->HostOverride)
1341       Если (!State->PartIds.IsEmpty())
1343         Вызывает CommandLineBuilder.Appendf(TEXT(" --build-part-id \"%s\""), *FString::Join(State->PartIds, TEXT(",")))
1346       Если (!State->PartNames.IsEmpty())
1348         Вызывает CommandLineBuilder.Appendf(TEXT(" --build-part-name \"%s\""), *FString::Join(State->PartNames, TEXT(",")))
1351       Если (!State->DownloadSpecJSONContents.IsEmpty())
1353         Записывает в DownloadSpecTempFile значение FPaths::CreateTempFilename(FPlatformProcess::UserTempDir(), TEXT("download"), TEXT(".json"))
1354         Если (FFileHelper::SaveStringToFile(State->DownloadSpecJSONContents, *DownloadSpecTempFile))
1356           Вызывает CommandLineBuilder.Appendf(TEXT(" --download-spec-path \"%s\""), *DownloadSpecTempFile)
1358         Иначе
1360           Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Failed to write download specification file, full build will be downloaded.")
1361           Вызывает DownloadSpecTempFile.Empty()
1365       Если (EnumHasAnyFlags(State->RequestFlags, EBuildTransferRequestFlags::Scavenge))
1367         Вызывает CommandLineBuilder.Append(TEXT(" --enable-scavenge"))
1370       Если (EnumHasAnyFlags(State->RequestFlags, EBuildTransferRequestFlags::Verify))
1372         Вызывает CommandLineBuilder.Append(TEXT(" --verify"))
1375       Если (EnumHasAnyFlags(State->RequestFlags, EBuildTransferRequestFlags::Append))
1377         Вызывает CommandLineBuilder.Append(TEXT(" --append"))
1379       Выходит из ближайшего цикла или switch — break;
1380     Ветка FBuildTransfer::EType::Oplog
1382       Объявляет — FString DestinationProjectId, DestinationOplogId;
1383       Объявляет — FString SplitDelim(TEXT("/"));
1384       Вызывает State->Destination.Split(SplitDelim, &DestinationProjectId, &DestinationOplogId)
1386       Объявляет — UE::Zen::FZenLocalServiceRunContext RunContext;
1387       Объявляет — uint16 LocalPort = 8558;
1388       Если (UE::Zen::TryGetLocalServiceRunContext(RunContext))
1390         Если (!UE::Zen::IsLocalServiceRunning(*RunContext.GetDataPath(), &LocalPort))
1392           Вызывает UE::Zen::StartLocalService(RunContext)
1393           Вызывает UE::Zen::IsLocalServiceRunning(*RunContext.GetDataPath(), &LocalPort)
1397       Объявляет — FString RootDir;
1398       Объявляет — FString EngineDir;
1399       Объявляет — FString ProjectFilePath;
1402       Объявляет — FString ProjectInfoText;
1403       Если (InvokeZenUtilitySync(FString::Printf(TEXT("project-info --project \"%s\""), *DestinationProjectId), &ProjectInfoText))
1406         Объявляет — int32 StartOfJson = INDEX_NONE;
1407         Если (ProjectInfoText.FindChar(TEXT('{'), StartOfJson))
1409           Вызывает ProjectInfoText.RightChopInline(StartOfJson)
1411           Объявляет — TSharedPtr<FJsonObject> ProjectInfoObject;
1412           Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ProjectInfoText);
1413           Если (FJsonSerializer::Deserialize(Reader, ProjectInfoObject) && ProjectInfoObject.IsValid())
1415             Вызывает ProjectInfoObject->TryGetStringField(TEXT("root"), RootDir)
1416             Вызывает ProjectInfoObject->TryGetStringField(TEXT("engine"), EngineDir)
1417             Вызывает ProjectInfoObject->TryGetStringField(TEXT("projectfile"), ProjectFilePath)
1423       Если (RootDir.IsEmpty())
1425         Записывает в RootDir значение State->RootDir
1427       Если (EngineDir.IsEmpty())
1429         Записывает в EngineDir значение State->EngineDir
1431       Если (ProjectFilePath.IsEmpty())
1433         Записывает в ProjectFilePath значение State->ProjectFilePath
1436       Если (!ProjectFilePath.IsEmpty())
1438         Записывает в DestinationDirectory значение FPaths::Combine(FPaths::GetPath(ProjectFilePath), TEXT("Saved"), TEXT("Cooked"), DestinationOplogId)
1443         Объявляет — FString OplogLifetimeMarkerPath = FPaths::Combine(DestinationDirectory, TEXT("ue.projectstore"));
1446         Объявляет — FString HostAuthJson;
1447         Вызывает UE::Zen::GetLocalServiceHostAuth(HostAuthJson)
1449         Объявляет — Zen::FZenProjectStoreWriter ProjectStoreWriter(*OplogLifetimeMarkerPath);
1450         Вызывает ProjectStoreWriter.Write(TEXT("[::1]"), LocalPort, HostAuthJson, true, DestinationProjectId, DestinationOplogId, State->TargetPlatformName)
1452         Вызывает FPaths::NormalizeDirectoryName(EngineDir)
1453         Объявляет — FString ProjectDir = FPaths::GetPath(ProjectFilePath);
1454         Вызывает FPaths::NormalizeDirectoryName(ProjectDir)
1455         Объявляет — FString ProjectPath = ProjectFilePath;
1456         Вызывает FPaths::NormalizeFilename(ProjectPath)
1458         Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1459         Объявляет — FString AbsServerRoot = PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*RootDir);
1460         Объявляет — FString AbsEngineDir = PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*EngineDir);
1461         Объявляет — FString AbsProjectDir = PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*ProjectDir);
1462         Объявляет — FString AbsProjectFilePath = PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*ProjectPath);
1464         Вызывает InvokeZenUtilitySync(FString::Printf(TEXT("project-create --project \"%s\" --rootdir \"%s\" --enginedir \"%s\" --projectdir \"%s\" --projectfile \"%s\""), *DestinationProjectId, *AbsServerRoot, *AbsEngineDir, *AbsProjectDir, *AbsProjectFilePath))
1467         Вызывает InvokeZenUtilitySync(FString::Printf(TEXT("oplog-create --project \"%s\" --oplog \"%s\" --gcpath \"%s\""), *DestinationProjectId, *DestinationOplogId, *OplogLifetimeMarkerPath))
1470       Иначе
1472         Вызывает InvokeZenUtilitySync(FString::Printf(TEXT("project-create --project \"%s\""), *DestinationProjectId))
1475         Вызывает InvokeZenUtilitySync(FString::Printf(TEXT("oplog-create --project \"%s\" --oplog \"%s\""), *DestinationProjectId, *DestinationOplogId))
1478       Вызывает CommandLineBuilder.Append(FString::Printf(TEXT("oplog-import %s %s --builds %hs --namespace %s --bucket %s --builds-id %s --oidctoken-exe-path \"%s\""), *DestinationProjectId, *DestinationOplogId, *EffectiveDomain, *State->Namespace, *State->Bucket, *WriteToString<64>(State->BuildId), *OidcTokenExecutableFilename))
1483       Если (!State->HostOverride.IsEmpty())
1485         Вызывает CommandLineBuilder.Appendf(TEXT(" --builds-override-host \"%s\""), *State->HostOverride)
1488       Выходит из ближайшего цикла или switch — break;
1491   Если (EnumHasAnyFlags(State->RequestFlags, EBuildTransferRequestFlags::Clean))
1493     Вызывает CommandLineBuilder.Append(TEXT(" --clean"))
1496   Если (EnumHasAnyFlags(State->RequestFlags, EBuildTransferRequestFlags::Force))
1498     Вызывает CommandLineBuilder.Append(TEXT(" --force"))
1501   Если (EnumHasAllFlags(State->RequestFlags, EBuildTransferRequestFlags::BoostWorkers))
1503     Вызывает CommandLineBuilder.Append(TEXT(" --boost-workers"))
1505   Иначе
1505     Если (EnumHasAllFlags(State->RequestFlags, EBuildTransferRequestFlags::BoostWorkerCount))
1507       Вызывает CommandLineBuilder.Append(TEXT(" --boost-worker-count"))
1509     Иначе
1509       Если (EnumHasAllFlags(State->RequestFlags, EBuildTransferRequestFlags::BoostWorkerMemory))
1511         Вызывает CommandLineBuilder.Append(TEXT(" --boost-worker-memory"))
1514   Вызывает UE_LOGF(LogBuildServiceInstance, Display, "Running: \"%ls\" %ls.", *ZenUtilityPath, *CommandLineBuilder)
1515   Объявляет — FMonitoredProcess MonitoredUtilityProcess(ZenUtilityPath, *CommandLineBuilder, FPaths::GetPath(ZenUtilityPath), true);
1516   Вызывает MonitoredUtilityProcess.OnOutput().BindSPLambda(State, [State](FString Output) { FReadScopeLock _(State->Lock); if (State->OutputLogFile) { State->OutputLogFile->Logf(TEXT("%s"), *Output); // Log should be unaltered output State->OutputLogFile->Flush(); } if (!Output.IsEmpty()) // Skip empty lines { if (Output.StartsWith(TEXT("@progress push"))) { Output = Output.RightChop(15); Private::FProgressState NewState; NewState.Label = Output; State->ProgressState.Push(MoveTemp(NewState)); return; } else if (Output.StartsWith(TEXT("@progress pop"))) { State->ProgressState.Pop(); return; } else if (Output.StartsWith(TEXT("@progress"))) { if (State->ProgressState.IsEmpty()) { Private::FProgressState NewState; State->ProgressState.Push(MoveTemp(NewState)); } Private::FProgressState& CurrentState = State->ProgressState.Top(); Output = Output.RightChop(10); if (Output.EndsWith(TEXT("%"))) { FString PossiblePercentText = Output.LeftChop(1); if (!PossiblePercentText.IsEmpty()) { float Percent = FCString::Atof(*PossiblePercentText); if ((Percent != 0.0f) || (PossiblePercentText.Len() == 1 && PossiblePercentText[0] == TCHAR('0'))) { CurrentState.Percent = Percent; return; // Do not print the percent progress alone } } } CurrentState.Detail = Output; Output = FString::Printf(TEXT("[%s %d%%] %s"), *CurrentState.Label, (int32)CurrentState.Percent, *Output); // Deliberate fall-through so that the text is printed; } State->RecentOutputLines[State->NextOutputLineIndex++] = MoveTemp(Output); } })
1570   Объявляет — FWriteScopeLock _(State->Lock);
1571   Объявляет — FString LogFilename = State->GetLogFilename();
1572   Вызывает FOutputDeviceFile::CreateBackupCopy(*LogFilename)
1573   Записывает в State->OutputLogFile значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*LogFilename, FILEWRITE_Silent | FILEWRITE_AllowRead))
1574   Вызывает State->OutputLogFile->Logf(TEXT("Running: \"%s\" %s"), *ZenUtilityPath, *CommandLineBuilder)
1575   Вызывает State->OutputLogFile->Flush()
1576   Записывает в State->Status значение EBuildTransferStatus::Active
1577   Записывает в State->TransferStartTime значение FMonotonicTimePoint::Now()
1580   Если (!MonitoredUtilityProcess.Launch())
1582     Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Failed to launch zen utility to download build.")
1583     Объявляет — FWriteScopeLock _(State->Lock);
1584     Записывает в State->TransferEndTime значение FMonotonicTimePoint::Now()
1585     Записывает в State->Status значение EBuildTransferStatus::Failed
1586     Вызывает State->OutputLogFile->Logf(TEXT("Failed to launch."))
1587     Вызывает State->OutputLogFile.Reset()
1588     Переходит к следующей итерации — continue;
1591   Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
1592   Цикл с условием — while (MonitoredUtilityProcess.Update())
1594     Объявляет — double Duration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
1595     Если (bBuildTransferThreadStopping.load(std::memory_order_relaxed) || State->bCancelRequested.load(std::memory_order_relaxed))
1598       Объявляет — bool bSentSignal = SendSoftTerminationSignal(MonitoredUtilityProcess.GetProcessHandle());
1599       Если (bSentSignal)
1601         Вызывает UE_LOGF(LogBuildServiceInstance, Display, "Sent Ctrl+Break to zen utility for build data transfer: '%ls'. Waiting up to %.0f seconds for graceful shutdown.", *ZenUtilityPath, GracefulTerminationTimeoutSeconds)
1605       Иначе
1607         Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Failed to send Ctrl+Break to zen utility: '%ls'. Falling back to hard termination.", *ZenUtilityPath)
1610         Вызывает MonitoredUtilityProcess.Cancel(true)
1614       Объявляет — const uint64 GraceStartTime = FPlatformTime::Cycles64();
1615       Объявляет — bool bExitedGracefully = false;
1616       Цикл с условием — while (MonitoredUtilityProcess.Update())
1618         Объявляет — double GraceDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - GraceStartTime);
1619         Если (GraceDuration > GracefulTerminationTimeoutSeconds)
1621           Выходит из ближайшего цикла или switch — break;
1623         Вызывает FPlatformProcess::Sleep(0.2f)
1626       Если (!MonitoredUtilityProcess.Update())
1628         Записывает в bExitedGracefully значение true
1632       Если (!bExitedGracefully && bSentSignal)
1634         Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Zen utility '%ls' did not respond to Ctrl+Break signal within %.0f second grace period. Hard-terminating.", *ZenUtilityPath, GracefulTerminationTimeoutSeconds)
1637         Вызывает MonitoredUtilityProcess.Cancel(true)
1639         Объявляет — const uint64 HardKillStartTime = FPlatformTime::Cycles64();
1640         Цикл с условием — while (MonitoredUtilityProcess.Update())
1642           Объявляет — double HardKillDuration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - HardKillStartTime);
1643           Если (HardKillDuration > 10.0)
1645             Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Zen utility '%ls' did not terminate after hard kill within 10 seconds.", *ZenUtilityPath)
1647             Выходит из ближайшего цикла или switch — break;
1649           Вызывает FPlatformProcess::Sleep(0.2f)
1653       Объявляет — FWriteScopeLock _(State->Lock);
1654       Записывает в State->TransferEndTime значение FMonotonicTimePoint::Now()
1655       Записывает в State->Status значение EBuildTransferStatus::Canceled
1656       Объявляет — double DurationSeconds = (State->TransferEndTime - State->TransferStartTime).ToSeconds();
1657       Вызывает UE_LOGF(LogBuildServiceInstance, Display, "Transfer canceled after %.1f minutes.", DurationSeconds / 60.0f)
1658       Вызывает State->OutputLogFile->Logf(TEXT("Transfer canceled after %.1f minutes."), DurationSeconds / 60.0f)
1659       Вызывает State->OutputLogFile.Reset()
1660       Вызывает RecordTransferStateEvent(State)
1662       Выходит из ближайшего цикла или switch — break;
1664     Вызывает FPlatformProcess::Sleep(0.1f)
1667   Если (!State->bCancelRequested.load(std::memory_order_relaxed))
1669     Если (MonitoredUtilityProcess.GetReturnCode() == 0)
1671       Объявляет — FWriteScopeLock _(State->Lock);
1672       Записывает в State->ReturnCode значение MonitoredUtilityProcess.GetReturnCode()
1673       Записывает в State->TransferEndTime значение FMonotonicTimePoint::Now()
1674       Записывает в State->Status значение EBuildTransferStatus::Succeeded
1675       Объявляет — double DurationSeconds = (State->TransferEndTime - State->TransferStartTime).ToSeconds();
1676       Вызывает UE_LOGF(LogBuildServiceInstance, Display, "Transfer completed successfully after %.1f minutes.", DurationSeconds/60.0f)
1677       Вызывает State->OutputLogFile->Logf(TEXT("Transfer completed successfully after %.1f minutes."), DurationSeconds/60.0f)
1678       Вызывает State->OutputLogFile.Reset()
1679       Вызывает RecordTransferStateEvent(State)
1681     Иначе
1683       Объявляет — FWriteScopeLock _(State->Lock);
1684       Вызывает UE_LOGF(LogBuildServiceInstance, Warning, "Unexpected return code after launch of zen utility for downloading build data: '%ls' (%d). Output: '%ls'", *ZenUtilityPath, MonitoredUtilityProcess.GetReturnCode(), *State->GetRecentOutput())
1685       Записывает в State->ReturnCode значение MonitoredUtilityProcess.GetReturnCode()
1686       Записывает в State->TransferEndTime значение FMonotonicTimePoint::Now()
1687       Записывает в State->Status значение EBuildTransferStatus::Failed
1688       Объявляет — double DurationSeconds = (State->TransferEndTime - State->TransferStartTime).ToSeconds();
1689       Вызывает State->OutputLogFile->Logf(TEXT("Unexpected return code (%d) from transfer after %.1f minutes"), State->ReturnCode, DurationSeconds/60.0f)
1690       Вызывает State->OutputLogFile.Reset()
1691       Вызывает RecordTransferStateEvent(State)
1695   Объявляет — bool bCleanDestination = false;
1697   Объявляет — FReadScopeLock _(State->Lock);
1698   Записывает в bCleanDestination значение (State->Status == EBuildTransferStatus::Succeeded) && (State->Type == FBuildTransfer::EType::Oplog) && !DestinationDirectory.IsEmpty()
1703   Если (bCleanDestination)
1705     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1706     Вызывает PlatformFile.IterateDirectory(*DestinationDirectory, [&PlatformFile](const TCHAR* FoundFullPath, bool bDirectory) { if (bDirectory) { PlatformFile.DeleteDirectoryRecursively(FoundFullPath); } else { if (FPathViews::GetCleanFilename(FoundFullPath) != TEXT("ue.projectstore")) { PlatformFile.DeleteFile(FoundFullPath); } } return true; })
```

<a id="sym-994975"></a>

## UE::Zen::Build::FBuildServiceInstance::BuildTransferThreadLoop::__anond8dcb0090b02

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1517 · function

```
UE::Zen::Build::FBuildServiceInstance::BuildTransferThreadLoop::__anond8dcb0090b02(FString Output)
```

Лямбда AST · строки 1517–1567

```
1516 Захват лямбды — [State]
1518 Объявляет — FReadScopeLock _(State->Lock);
1519 Если (State->OutputLogFile)
1521   Вызывает State->OutputLogFile->Logf(TEXT("%s"), *Output)
1522   Вызывает State->OutputLogFile->Flush()
1524 Если (!Output.IsEmpty())
1526   Если (Output.StartsWith(TEXT("@progress push")))
1528     Записывает в Output значение Output.RightChop(15)
1529     Объявляет — Private::FProgressState NewState;
1530     Записывает в NewState.Label значение Output
1531     Вызывает State->ProgressState.Push(MoveTemp(NewState))
1532     Завершает вызов без значения
1534   Иначе
1534     Если (Output.StartsWith(TEXT("@progress pop")))
1536       Вызывает State->ProgressState.Pop()
1537       Завершает вызов без значения
1539     Иначе
1539       Если (Output.StartsWith(TEXT("@progress")))
1541         Если (State->ProgressState.IsEmpty())
1543           Объявляет — Private::FProgressState NewState;
1544           Вызывает State->ProgressState.Push(MoveTemp(NewState))
1546         Объявляет — Private::FProgressState& CurrentState = State->ProgressState.Top();
1547         Записывает в Output значение Output.RightChop(10)
1548         Если (Output.EndsWith(TEXT("%")))
1550           Объявляет — FString PossiblePercentText = Output.LeftChop(1);
1551           Если (!PossiblePercentText.IsEmpty())
1553             Объявляет — float Percent = FCString::Atof(*PossiblePercentText);
1554             Если ((Percent != 0.0f) || (PossiblePercentText.Len() == 1 && PossiblePercentText[0] == TCHAR('0')))
1556               Записывает в CurrentState.Percent значение Percent
1557               Завершает вызов без значения
1561         Записывает в CurrentState.Detail значение Output
1562         Записывает в Output значение FString::Printf(TEXT("[%s %d%%] %s"), *CurrentState.Label, (int32)CurrentState.Percent, *Output)
1565   Записывает в State->RecentOutputLines[State->NextOutputLineIndex++] значение MoveTemp(Output)
```

<a id="sym-994976"></a>

## UE::Zen::Build::FBuildServiceInstance::BuildTransferThreadLoop::__anond8dcb0090c02

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1708 · function

```
UE::Zen::Build::FBuildServiceInstance::BuildTransferThreadLoop::__anond8dcb0090c02(const TCHAR* FoundFullPath, bool bDirectory)
```

Лямбда AST · строки 1708–1721

```
1707 Захват лямбды — [&PlatformFile]
1709 Если (bDirectory)
1711   Вызывает PlatformFile.DeleteDirectoryRecursively(FoundFullPath)
1713 Иначе
1715   Если (FPathViews::GetCleanFilename(FoundFullPath) != TEXT("ue.projectstore"))
1717     Вызывает PlatformFile.DeleteFile(FoundFullPath)
1720 Возвращает true
```

<a id="sym-994977"></a>

## UE::Zen::Build::FBuildServiceInstance::RecordAcquireAccessTokenEvent

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1727 · function

```
void UE::Zen::Build::FBuildServiceInstance::RecordAcquireAccessTokenEvent(bool Succeeded,const FString & MessageString)
```

AST · строки 1727–1742

```
1730 Если (FStudioTelemetry::IsAvailable())
1732   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1733   Объявляет — const int SchemaVersion = 1;
1734   Вызывает Attributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
1735   Вызывает Attributes.Emplace(TEXT("Host"), Settings.GetHost())
1736   Вызывает Attributes.Emplace(TEXT("Outcome"), Succeeded ? TEXT("Succeeded") : TEXT("Failed"))
1737   Вызывает Attributes.Emplace(TEXT("Message"), MessageString)
1738   Вызывает Attributes.Emplace(TEXT("FailedAttempts"), FailedLoginAttempts)
1739   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.BuildService.AcquireAccessToken"), Attributes)
1740   Вызывает FStudioTelemetry::Get().FlushEvents()
```

<a id="sym-994978"></a>

## UE::Zen::Build::FBuildServiceInstance::RecordConnectionEvent

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1744 · function

```
void UE::Zen::Build::FBuildServiceInstance::RecordConnectionEvent(bool Succeeded,const FString & MessageString)
```

AST · строки 1744–1758

```
1747 Если (FStudioTelemetry::IsAvailable())
1749   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1750   Объявляет — const int SchemaVersion = 1;
1751   Вызывает Attributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
1752   Вызывает Attributes.Emplace(TEXT("Host"), Settings.GetHost())
1753   Вызывает Attributes.Emplace(TEXT("Outcome"), Succeeded ? TEXT("Succeeded") : TEXT("Failed"))
1754   Вызывает Attributes.Emplace(TEXT("Message"), MessageString)
1755   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.BuildService.Connect"), Attributes)
1756   Вызывает FStudioTelemetry::Get().FlushEvents()
```

<a id="sym-994979"></a>

## UE::Zen::Build::FBuildServiceInstance::RecordZenServerEvent

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1761 · function

```
void UE::Zen::Build::FBuildServiceInstance::RecordZenServerEvent(bool Succeeded,const FString & MessageString)
```

AST · строки 1761–1775

```
1764 Если (FStudioTelemetry::IsAvailable())
1766   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1767   Объявляет — const int SchemaVersion = 1;
1768   Вызывает Attributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
1769   Вызывает Attributes.Emplace(TEXT("Host"), Settings.GetHost())
1770   Вызывает Attributes.Emplace(TEXT("Outcome"), Succeeded ? TEXT("Succeeded") : TEXT("Failed"))
1771   Вызывает Attributes.Emplace(TEXT("Message"), MessageString)
1772   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.BuildService.Zen"), Attributes)
1773   Вызывает FStudioTelemetry::Get().FlushEvents()
```

<a id="sym-994980"></a>

## UE::Zen::Build::FBuildServiceInstance::RecordTransferStateEvent

Source/Developer/Zen/Private/BuildServerInterface.cpp, строка 1778 · function

```
void UE::Zen::Build::FBuildServiceInstance::RecordTransferStateEvent(TSharedRef<Private::FBuildTransferState> State)
```

AST · строки 1778–1832

```
1781 Если (FStudioTelemetry::IsAvailable())
1783   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1784   Объявляет — const int SchemaVersion = 1;
1786   Объявляет — FString Status;
1787   Выбор ветви — switch (State->Status)
1789     Ветка EBuildTransferStatus::Canceled
1791       Записывает в Status значение TEXT("Cancelled")
1792       Выходит из ближайшего цикла или switch — break;
1794     Ветка EBuildTransferStatus::Failed
1796       Записывает в Status значение TEXT("Failed")
1797       Выходит из ближайшего цикла или switch — break;
1799     Ветка EBuildTransferStatus::Succeeded
1801       Записывает в Status значение TEXT("Succeeded")
1802       Выходит из ближайшего цикла или switch — break;
1804     Ветка EBuildTransferStatus::Queued
1806       Записывает в Status значение TEXT("Queued")
1807       Выходит из ближайшего цикла или switch — break;
1809     Ветка default
1811       Записывает в Status значение TEXT("Undefined")
1812       Выходит из ближайшего цикла или switch — break;
1816   Вызывает Attributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
1817   Вызывает Attributes.Emplace(TEXT("Host"), Settings.GetHost())
1818   Вызывает Attributes.Emplace(TEXT("Status"), Status)
1819   Вызывает Attributes.Emplace(TEXT("Name"), State->Name)
1820   Вызывает Attributes.Emplace(TEXT("Namespace"), State->Namespace)
1821   Вызывает Attributes.Emplace(TEXT("Bucket"), State->Bucket)
1822   Вызывает Attributes.Emplace(TEXT("ReturnCode"), State->ReturnCode)
1823   Вызывает Attributes.Emplace(TEXT("Platform"), State->TargetPlatformName)
1824   Вызывает Attributes.Emplace(TEXT("HostOverride"), State->HostOverride)
1825   Вызывает Attributes.Emplace(TEXT("UsedDownloadSpec"), State->DownloadSpecJSONContents.IsEmpty() ? false : true)
1826   Вызывает Attributes.Emplace(TEXT("RequestFlags"), static_cast<uint32>(State->RequestFlags))
1827   Вызывает Attributes.Emplace(TEXT("Duration"), FPlatformTime::Seconds() - State->StartTime)
1829   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.BuildService.Transfer"), Attributes)
1830   Вызывает FStudioTelemetry::Get().FlushEvents()
```

<a id="sym-994981"></a>

## UE::Zen::FAsyncCbPackageReceiver::FAsyncCbPackageReceiver

Source/Developer/Zen/Private/ZenAsyncCbPackageReceiver.cpp, строка 13 · function

```
UE::Zen::FAsyncCbPackageReceiver::FAsyncCbPackageReceiver(THttpUniquePtr<IHttpRequest> && InRequest,Zen::FZenServiceInstance & InZenServiceInstance,FOnComplete && InOnComplete,int InMaxAttempts,bool InUseSoftRecovery)
```

AST · строки 13–27

```
19 Инициализирует — : Request(MoveTemp(InRequest)) , ZenServiceInstance(InZenServiceInstance) , BaseReceiver(Package, this) , OnCompleteCallback(MoveTemp(InOnComplete)) , MaxAttempts(InMaxAttempts) , UseSoftRecovery(InUseSoftRecovery) , Attempt(0)
26 Пустое тело функции.
```

<a id="sym-994982"></a>

## UE::Zen::FAsyncCbPackageReceiver::GetHttpResponse

Source/Developer/Zen/Private/ZenAsyncCbPackageReceiver.cpp, строка 29 · function

```
const IHttpResponse & UE::Zen::FAsyncCbPackageReceiver::GetHttpResponse()
```

Границы Ctags · строки 29–29

```
29 Возвращает *Response
```

<a id="sym-994983"></a>

## UE::Zen::FAsyncCbPackageReceiver::GetResponsePackage

Source/Developer/Zen/Private/ZenAsyncCbPackageReceiver.cpp, строка 30 · function

```
const FCbPackage & UE::Zen::FAsyncCbPackageReceiver::GetResponsePackage()
```

Границы Ctags · строки 30–30

```
30 Возвращает Package
```

<a id="sym-994984"></a>

## UE::Zen::FAsyncCbPackageReceiver::SendAsync

Source/Developer/Zen/Private/ZenAsyncCbPackageReceiver.cpp, строка 32 · function

```
void UE::Zen::FAsyncCbPackageReceiver::SendAsync()
```

Передаёт управление Request->SendAsync с аргументами this, Response. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Request->SendAsync(this, Response)
```

<a id="sym-994985"></a>

## UE::Zen::FAsyncCbPackageReceiver::OnCreate

Source/Developer/Zen/Private/ZenAsyncCbPackageReceiver.cpp, строка 37 · function

```
IHttpReceiver * UE::Zen::FAsyncCbPackageReceiver::OnCreate(IHttpResponse & LocalResponse)
```

Применяет унарный оператор & к BaseReceiver и возвращает результат.

AST · строки 37–40

```
39 Возвращает &BaseReceiver
```

<a id="sym-994986"></a>

## UE::Zen::FAsyncCbPackageReceiver::OnComplete

Source/Developer/Zen/Private/ZenAsyncCbPackageReceiver.cpp, строка 42 · function

```
IHttpReceiver * UE::Zen::FAsyncCbPackageReceiver::OnComplete(IHttpResponse & LocalResponse)
```

AST · строки 42–61

```
44 Если ((++Attempt < MaxAttempts) && BaseReceiver.ShouldRetry(ZenServiceInstance, LocalResponse, UseSoftRecovery))
46   Вызывает BaseReceiver.Reset()
47   Вызывает SendAsync()
48   Возвращает nullptr
51 Вызывает Request.Reset()
52 Если (OnCompleteCallback)
55   Объявляет — FOnComplete LocalOnComplete = MoveTemp(OnCompleteCallback);
58   Вызывает LocalOnComplete(this)
60 Возвращает nullptr
```

<a id="sym-994987"></a>

## UE::Zen::FAsyncCbPackageReceiver::GetPayloadAsString

Source/Developer/Zen/Private/ZenAsyncCbPackageReceiver.cpp, строка 63 · function

```
FString UE::Zen::FAsyncCbPackageReceiver::GetPayloadAsString() const
```

AST · строки 63–66

```
65 Возвращает BaseReceiver.GetPayloadAsString(Response->GetContentType(), BaseReceiver.Body())
```

<a id="sym-994988"></a>

## UE::Zen::Build::TryParseBuildReferenceFromUrl

Source/Developer/Zen/Private/ZenBuildUtils.cpp, строка 9 · function

```
bool UE::Zen::Build::TryParseBuildReferenceFromUrl(FStringView Url,FBuildReference & OutReference)
```

AST · строки 9–42

```
12 Объявляет — FString Path = FGenericPlatformHttp::GetUrlPath(Url);
13 Если (Path.IsEmpty())
15   Возвращает false
18 Объявляет — TArray<FStringView> PathParts;
19 Вызывает UE::String::ParseTokens(Path, TCHAR('/'), [&PathParts](FStringView PathPart) { PathParts.Add(PathPart); }, UE::String::EParseTokensOptions::SkipEmpty)
26 Если (PathParts.Num() < 3)
28   Возвращает false
31 Объявляет — FCbObjectId::ByteArray BuildIdBytes;
32 Объявляет — FString BuildIdString(PathParts[PathParts.Num() - 1]);
33 Если (UE::String::HexToBytes(BuildIdString, BuildIdBytes) != sizeof(BuildIdBytes))
35   Возвращает false
38 Записывает в OutReference.Namespace значение PathParts[PathParts.Num() - 3]
39 Записывает в OutReference.Bucket значение PathParts[PathParts.Num() - 2]
40 Записывает в OutReference.BuildId значение FCbObjectId(BuildIdBytes)
41 Возвращает true
```

<a id="sym-994989"></a>

## UE::Zen::Build::TryParseBuildReferenceFromUrl::__anon3a9cb8ff0102

Source/Developer/Zen/Private/ZenBuildUtils.cpp, строка 22 · function

```
UE::Zen::Build::TryParseBuildReferenceFromUrl::__anon3a9cb8ff0102(FStringView PathPart)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [&PathParts]
23 Вызывает PathParts.Add(PathPart)
```

<a id="sym-994990"></a>

## UE::Zen::FCbPackageReceiver::FCbPackageReceiver

Source/Developer/Zen/Private/ZenCbPackageReceiver.cpp, строка 13 · function

```
UE::Zen::FCbPackageReceiver::FCbPackageReceiver(FCbPackage & OutPackage,IHttpReceiver * InNext)
```

AST · строки 13–17

```
14 Инициализирует — : Package(OutPackage) , Next(InNext)
16 Пустое тело функции.
```

<a id="sym-994991"></a>

## UE::Zen::FCbPackageReceiver::Reset

Source/Developer/Zen/Private/ZenCbPackageReceiver.cpp, строка 19 · function

```
void UE::Zen::FCbPackageReceiver::Reset()
```

Передаёт управление BodyArray.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает BodyArray.Reset()
```

<a id="sym-994992"></a>

## UE::Zen::FCbPackageReceiver::Body

Source/Developer/Zen/Private/ZenCbPackageReceiver.cpp, строка 24 · function

```
const FMemoryView UE::Zen::FCbPackageReceiver::Body() const
```

Возвращает результат MakeMemoryView с аргументами BodyArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeMemoryView(BodyArray)
```

<a id="sym-994993"></a>

## UE::Zen::FCbPackageReceiver::ShouldRetry

Source/Developer/Zen/Private/ZenCbPackageReceiver.cpp, строка 29 · function

```
bool UE::Zen::FCbPackageReceiver::ShouldRetry(Zen::FZenServiceInstance & ZenServiceInstance,IHttpResponse & LocalResponse,bool UseSoftRecovery) const
```

AST · строки 29–53

```
31 Если (!UseSoftRecovery)
33   Если (LocalResponse.GetErrorCode() == EHttpErrorCode::Unknown)
35     Возвращает TryRecover(ZenServiceInstance, UseSoftRecovery)
39 Если ((LocalResponse.GetErrorCode() == EHttpErrorCode::Connect) || (LocalResponse.GetErrorCode() == EHttpErrorCode::TlsConnect) || (LocalResponse.GetErrorCode() == EHttpErrorCode::TimedOut))
43   Возвращает TryRecover(ZenServiceInstance, UseSoftRecovery)
46 Если (LocalResponse.GetStatusCode() == 404 && GetPayloadAsString(LocalResponse.GetContentType(), Body()).Contains("No suitable route found"))
49   Возвращает TryRecover(ZenServiceInstance, UseSoftRecovery)
52 Возвращает false
```

<a id="sym-994994"></a>

## UE::Zen::FCbPackageReceiver::TryRecover

Source/Developer/Zen/Private/ZenCbPackageReceiver.cpp, строка 55 · function

```
bool UE::Zen::FCbPackageReceiver::TryRecover(Zen::FZenServiceInstance & ZenServiceInstance,bool UseSoftRecovery) const
```

AST · строки 55–62

```
57 Если (ZenServiceInstance.IsServiceRunningLocally())
59   Возвращает ZenServiceInstance.TryRecovery(UseSoftRecovery ? Zen::FZenServiceInstance::ERecoveryMode::Soft : Zen::FZenServiceInstance::ERecoveryMode::Hard)
61 Возвращает true
```

<a id="sym-994995"></a>

## UE::Zen::FCbPackageReceiver::GetPayloadAsString

Source/Developer/Zen/Private/ZenCbPackageReceiver.cpp, строка 64 · function

```
FString UE::Zen::FCbPackageReceiver::GetPayloadAsString(EHttpMediaType ContentType,FMemoryView BodyView)
```

AST · строки 64–85

```
66 Выбор ветви — switch (ContentType)
68   Ветка EHttpMediaType::Text
69   Ветка EHttpMediaType::Yaml
70   Ветка EHttpMediaType::Json
71     Если (BodyView.GetSize() > 0)
73       Объявляет — TStringBuilder<128> PayloadText;
74       Операция — PayloadText << FAnsiStringView((const ANSICHAR*)BodyView.GetData(), (int)(BodyView.GetSize()))
75       Возвращает *PayloadText
77     Возвращает {}
78   Ветка default
80     Объявляет — TStringBuilder<128> SizeText;
81     Операция — SizeText << "Payload (" << LexToString(ContentType) << "): " << BodyView.GetSize() << " bytes"
82     Возвращает *SizeText
```

<a id="sym-994996"></a>

## UE::Zen::FCbPackageReceiver::OnCreate

Source/Developer/Zen/Private/ZenCbPackageReceiver.cpp, строка 87 · function

```
IHttpReceiver * UE::Zen::FCbPackageReceiver::OnCreate(IHttpResponse & Response)
```

Применяет унарный оператор & к BodyReceiver и возвращает результат.

AST · строки 87–90

```
89 Возвращает &BodyReceiver
```

<a id="sym-994997"></a>

## UE::Zen::FCbPackageReceiver::OnComplete

Source/Developer/Zen/Private/ZenCbPackageReceiver.cpp, строка 92 · function

```
IHttpReceiver * UE::Zen::FCbPackageReceiver::OnComplete(IHttpResponse & Response)
```

AST · строки 92–120

```
94 Если (Response.GetErrorCode() == EHttpErrorCode::None)
96   Объявляет — EHttpMediaType ContentType = Response.GetContentType();
97   Выбор ветви — switch (ContentType)
99     Ветка EHttpMediaType::CbPackage
101       Объявляет — const FMemoryView MemoryView = Body();
103       Объявляет — FMemoryReaderView Ar(MemoryView);
104       Если (Zen::Http::TryLoadCbPackage(Package, Ar))
106         Вызывает BodyArray.Reset()
107         Возвращает Next
110       Объявляет — FMemoryReaderView Ar(MemoryView);
111       Если (Package.TryLoad(Ar))
113         Вызывает BodyArray.Reset()
116       Выходит из ближайшего цикла или switch — break;
119 Возвращает Next
```

<a id="sym-994998"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Zen/Private/ZenClient.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogZenClient,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-994999"></a>

## UE::Zen::SendData

Source/Developer/Zen/Private/ZenClient.cpp, строка 26 · function

```
bool UE::Zen::SendData(FSocket & Socket,FMemoryView Data)
```

AST · строки 26–41

```
28 Цикл с условием — while (Data.IsEmpty() == false)
30   Объявляет — const int32 BytesToSend = (int32)FMath::Clamp<uint64>(Data.GetSize(), 0, MAX_int32);
31   Объявляет — int32 BytesSent = 0;
32   Если (Socket.Send((const uint8*)Data.GetData(), BytesToSend, BytesSent) == false)
34     Возвращает false
37   Обновляет Data операцией += с BytesSent
40 Возвращает true
```

<a id="sym-995000"></a>

## UE::Zen::CreateHttpUpgradeRequest

Source/Developer/Zen/Private/ZenClient.cpp, строка 43 · function

```
void UE::Zen::CreateHttpUpgradeRequest(const TArray<FString> & Protocols,FAnsiStringBuilderBase & OutRequest)
```

AST · строки 43–71

```
45 Объявляет — const FAnsiStringView Endpoint = ANSITEXTVIEW("/zen");
47 Операция — OutRequest << ANSITEXTVIEW("GET ") << Endpoint << ANSITEXTVIEW(" HTTP/1.1\r\n")
48 Операция — OutRequest << ANSITEXTVIEW("Upgrade: websocket\r\n")
49 Операция — OutRequest << ANSITEXTVIEW("Connection: upgrade\r\n")
50 Операция — OutRequest << ANSITEXTVIEW("Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n")
52 Если (Protocols.Num())
54   Операция — OutRequest << ANSITEXTVIEW("Sec-WebSocket-Protocol: ")
56   Цикл — for (int32 Idx = 0, Count = Protocols.Num(); Idx < Count; ++Idx)
58     Если (Idx > 0)
60       Операция — OutRequest << ANSITEXTVIEW(" ")
63     Объявляет — FTCHARToUTF8 Utf8(*Protocols[Idx]);
64     Операция — OutRequest << FAnsiStringView(Utf8.Get(), Utf8.Length())
67   Операция — OutRequest << ANSITEXTVIEW("\r\n")
70 Операция — OutRequest << ANSITEXTVIEW("\r\n")
```

