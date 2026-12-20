# Записи 992001–993000

[По модулям](README.md) · [Предыдущий том](symbols-0992.md) · [Следующий том](symbols-0994.md)

<a id="sym-992001"></a>

## actions::PostCompile::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 225 · function

```
bool actions::PostCompile::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 225–231

```
227 Вызывает LiveCodingPostCompile(command->postCompileResult)
228 Вызывает pipe->SendAck()
230 Возвращает true
```

<a id="sym-992002"></a>

## actions::TriggerReload::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 234 · function

```
bool actions::TriggerReload::Execute(const CommandType *,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 234–242

```
236 Вызывает LiveCodingTriggerReload()
237 Вызывает syncPoint::Leave()
238 Вызывает syncPoint::Enter()
239 Вызывает pipe->SendAck()
241 Возвращает true
```

<a id="sym-992003"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 24 · prototype

```
actions::DECLARE_ACTION(RegisterProcessFinished)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992004"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 25 · prototype

```
actions::DECLARE_ACTION(EnableModulesFinished)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992005"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 26 · prototype

```
actions::DECLARE_ACTION(DisableModulesFinished)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992006"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 27 · prototype

```
actions::DECLARE_ACTION(EnterSyncPoint)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992007"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 28 · prototype

```
actions::DECLARE_ACTION(LeaveSyncPoint)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992008"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 29 · prototype

```
actions::DECLARE_ACTION(CallHooks)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992009"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 30 · prototype

```
actions::DECLARE_ACTION(LoadPatch)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992010"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 31 · prototype

```
actions::DECLARE_ACTION(UnloadPatch)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992011"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 32 · prototype

```
actions::DECLARE_ACTION(CallEntryPoint)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992012"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 33 · prototype

```
actions::DECLARE_ACTION(LogOutput)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992013"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 34 · prototype

```
actions::DECLARE_ACTION(CompilationFinished)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992014"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 35 · prototype

```
actions::DECLARE_ACTION(HandleExceptionFinished)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992015"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 37 · prototype

```
actions::DECLARE_ACTION(PreCompile)
```

[Одноимённые определения макроса](macros.md#macro-225)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-992016"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 38 · prototype

```
actions::DECLARE_ACTION(PostCompile)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992017"></a>

## actions::DECLARE_ACTION

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.h, строка 39 · prototype

```
actions::DECLARE_ACTION(TriggerReload)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-992018"></a>

## ClientCommandThread::ClientCommandThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.cpp, строка 19 · function

```
ClientCommandThread::ClientCommandThread(DuplexPipeClient * pipeClient)
```

AST · строки 19–23

```
20 Инициализирует — : m_thread(Thread::INVALID_HANDLE) , m_pipe(pipeClient)
22 Пустое тело функции.
```

<a id="sym-992019"></a>

## ClientCommandThread::~ClientCommandThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.cpp, строка 26 · function

```
ClientCommandThread::~ClientCommandThread(void)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-992020"></a>

## ClientCommandThread::Start

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.cpp, строка 31 · function

```
Thread::Id ClientCommandThread::Start(const std::wstring & processGroupName,Event * compilationEvent,Event * waitForStartEvent,CriticalSection * pipeAccessCS)
```

AST · строки 31–39

```
35 Записывает в m_thread значение Thread::CreateFromMemberFunction("Live coding commands", 128u * 1024u, this, &ClientCommandThread::ThreadFunction, processGroupName, compilationEvent, waitForStartEvent, pipeAccessCS)
38 Возвращает Thread::GetId(m_thread)
```

<a id="sym-992021"></a>

## ClientCommandThread::Join

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.cpp, строка 42 · function

```
void ClientCommandThread::Join(void)
```

AST · строки 42–49

```
44 Если (m_thread != Thread::INVALID_HANDLE)
46   Вызывает Thread::Join(m_thread)
47   Вызывает Thread::Close(m_thread)
```

<a id="sym-992022"></a>

## ClientCommandThread::ThreadFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.cpp, строка 52 · function

```
Thread::ReturnValue ClientCommandThread::ThreadFunction(const std::wstring & processGroupName,Event * compilationEvent,Event * waitForStartEvent,CriticalSection * pipeAccessCS)
```

AST · строки 52–105

```
54 Вызывает waitForStartEvent->Wait()
56 Объявляет — CommandMap commandMap;
57 Вызывает commandMap.RegisterAction<actions::LoadPatch>()
58 Вызывает commandMap.RegisterAction<actions::UnloadPatch>()
59 Вызывает commandMap.RegisterAction<actions::EnterSyncPoint>()
60 Вызывает commandMap.RegisterAction<actions::LeaveSyncPoint>()
61 Вызывает commandMap.RegisterAction<actions::CallEntryPoint>()
62 Вызывает commandMap.RegisterAction<actions::CallHooks>()
63 Вызывает commandMap.RegisterAction<actions::LogOutput>()
64 Вызывает commandMap.RegisterAction<actions::CompilationFinished>()
66 Вызывает commandMap.RegisterAction<actions::PreCompile>()
67 Вызывает commandMap.RegisterAction<actions::PostCompile>()
68 Вызывает commandMap.RegisterAction<actions::TriggerReload>()
71 Объявляет — HeartBeat heartBeat(processGroupName.c_str(), Process::Current::GetId());
73 Цикл — for (;;)
76   Цикл с условием — while (!compilationEvent->WaitTimeout(10))
78     Если (!m_pipe->IsValid())
81       Возвращает Thread::ReturnValue(1u)
84     Вызывает heartBeat.Store()
87   Если (!m_pipe->IsValid())
90     Возвращает Thread::ReturnValue(1u)
95   Объявляет — CriticalSection::ScopedLock lock(pipeAccessCS);
97   Вызывает m_pipe->SendCommandAndWaitForAck(commands::ReadyForCompilation {}, nullptr, 0u)
99   Вызывает commandMap.HandleCommands(m_pipe, nullptr)
103 Возвращает Thread::ReturnValue(0u)
```

<a id="sym-992023"></a>

## ClientCommandThread::ClientCommandThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.h, строка 24 · prototype

```
ClientCommandThread::ClientCommandThread(DuplexPipeClient * pipeClient)
```

[Разбор связанной реализации](symbols-0993.md#sym-992018)

<a id="sym-992024"></a>

## ClientCommandThread::~ClientCommandThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.h, строка 25 · prototype

```
ClientCommandThread::~ClientCommandThread(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992019)

<a id="sym-992025"></a>

## ClientCommandThread::Start

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.h, строка 29 · prototype

```
Thread::Id ClientCommandThread::Start(const std::wstring & processGroupName,Event * compilationEvent,Event * waitForStartEvent,CriticalSection * pipeAccessCS)
```

[Разбор связанной реализации](symbols-0993.md#sym-992020)

Комментарий исходника

```
Starts the thread that takes care of handling incoming commands on the pipe.
Returns the thread ID.
```

<a id="sym-992026"></a>

## ClientCommandThread::Join

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.h, строка 32 · prototype

```
void ClientCommandThread::Join(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992021)

Комментарий исходника

```
Joins this thread.
```

<a id="sym-992027"></a>

## ClientCommandThread::ThreadFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandThread.h, строка 35 · prototype

```
Thread::ReturnValue ClientCommandThread::ThreadFunction(const std::wstring & processGroupName,Event * compilationEvent,Event * waitForStartEvent,CriticalSection * pipeAccessCS)
```

[Разбор связанной реализации](symbols-0993.md#sym-992022)

<a id="sym-992028"></a>

## JumpToSelf

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 33 · prototype

```
void JumpToSelf(void)
```

Комментарий исходника

```
JumpToSelf is an extern function coming from assembler source
```

<a id="sym-992029"></a>

## __anon05580eac0111::DeleteAndNull

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 38 · function

```
void __anon05580eac0111::DeleteAndNull(T * & instance)
```

AST · строки 38–42

```
40 Операция — delete instance
41 Записывает в instance значение nullptr
```

<a id="sym-992030"></a>

## ClientStartupThread::ClientStartupThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 46 · function

```
ClientStartupThread::ClientStartupThread(void)
```

AST · строки 46–65

```
47 Инициализирует — : m_thread(Thread::INVALID_HANDLE) , m_job(nullptr) , m_sharedMemory(nullptr) , m_mainProcessContext(nullptr) , m_processHandle(nullptr) , m_successfulInit(false) , m_pipeClient(nullptr) , m_exceptionPipeClient(nullptr) , m_pipeClientCS(nullptr) , m_commandThread(nullptr) , m_userCommandThread(nullptr) , m_startEvent(nullptr) , m_compilationEvent(nullptr)
61 Записывает в m_pipeClient значение new DuplexPipeClient
62 Записывает в m_exceptionPipeClient значение new DuplexPipeClient
63 Записывает в m_commandThread значение new ClientCommandThread(m_pipeClient)
64 Записывает в m_userCommandThread значение new ClientUserCommandThread(m_pipeClient, m_exceptionPipeClient)
```

<a id="sym-992031"></a>

## ClientStartupThread::~ClientStartupThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 68 · function

```
ClientStartupThread::~ClientStartupThread(void)
```

AST · строки 68–123

```
72 Если (m_pipeClient)
75   Если (m_pipeClient->IsValid())
77     Вызывает m_pipeClient->SendCommandAndWaitForAck(commands::DisconnectClient {}, nullptr, 0u)
79   Вызывает m_pipeClient->Close()
82 Если (m_exceptionPipeClient)
84   Вызывает m_exceptionPipeClient->Close()
88 Если (m_commandThread)
90   Вызывает m_commandThread->Join()
94 Если (m_userCommandThread)
96   Вызывает m_userCommandThread->End()
97   Вызывает m_userCommandThread->Join()
100 Вызывает DeleteAndNull(m_pipeClient)
101 Вызывает DeleteAndNull(m_exceptionPipeClient)
102 Вызывает DeleteAndNull(m_commandThread)
103 Вызывает DeleteAndNull(m_userCommandThread)
105 Вызывает DeleteAndNull(m_startEvent)
106 Вызывает DeleteAndNull(m_compilationEvent)
107 Вызывает DeleteAndNull(m_pipeClientCS)
109 Если (m_mainProcessContext)
111   Вызывает Process::Destroy(m_mainProcessContext)
116 Вызывает ::CloseHandle(m_job)
119 Если (m_sharedMemory)
121   Вызывает Process::DestroyNamedSharedMemory(m_sharedMemory)
```

<a id="sym-992032"></a>

## ClientStartupThread::Start

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 126 · function

```
void ClientStartupThread::Start(const char * const groupName,RunMode::Enum runMode)
```

AST · строки 126–135

```
131 Объявляет — std::wstring safeProcessGroupName = string::MakeSafeName(string::ToWideString(groupName));
133 Записывает в m_thread значение Thread::CreateFromMemberFunction("Live coding startup", 128u * 1024u, this, &ClientStartupThread::ThreadFunction, safeProcessGroupName, runMode)
```

<a id="sym-992033"></a>

## ClientStartupThread::Join

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 138 · function

```
void ClientStartupThread::Join(void)
```

AST · строки 138–145

```
140 Если (m_thread != Thread::INVALID_HANDLE)
142   Вызывает Thread::Join(m_thread)
143   Вызывает Thread::Close(m_thread)
```

<a id="sym-992034"></a>

## ClientStartupThread::EnableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 148 · function

```
void * ClientStartupThread::EnableModule(const wchar_t * nameOfExeOrDll)
```

AST · строки 148–159

```
151 Вызывает Join()
153 Если (m_userCommandThread)
155   Возвращает m_userCommandThread->EnableModule(nameOfExeOrDll)
158 Возвращает nullptr
```

<a id="sym-992035"></a>

## ClientStartupThread::EnableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 162 · function

```
void * ClientStartupThread::EnableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

AST · строки 162–173

```
165 Вызывает Join()
167 Если (m_userCommandThread)
169   Возвращает m_userCommandThread->EnableModules(namesOfExeOrDll, count)
172 Возвращает nullptr
```

<a id="sym-992036"></a>

## ClientStartupThread::EnableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 176 · function

```
void * ClientStartupThread::EnableAllModules(const wchar_t * nameOfExeOrDll)
```

AST · строки 176–187

```
179 Вызывает Join()
181 Если (m_userCommandThread)
183   Возвращает m_userCommandThread->EnableAllModules(nameOfExeOrDll)
186 Возвращает nullptr
```

<a id="sym-992037"></a>

## ClientStartupThread::DisableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 190 · function

```
void * ClientStartupThread::DisableModule(const wchar_t * nameOfExeOrDll)
```

AST · строки 190–201

```
193 Вызывает Join()
195 Если (m_userCommandThread)
197   Возвращает m_userCommandThread->DisableModule(nameOfExeOrDll)
200 Возвращает nullptr
```

<a id="sym-992038"></a>

## ClientStartupThread::DisableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 204 · function

```
void * ClientStartupThread::DisableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

AST · строки 204–215

```
207 Вызывает Join()
209 Если (m_userCommandThread)
211   Возвращает m_userCommandThread->DisableModules(namesOfExeOrDll, count)
214 Возвращает nullptr
```

<a id="sym-992039"></a>

## ClientStartupThread::DisableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 218 · function

```
void * ClientStartupThread::DisableAllModules(const wchar_t * nameOfExeOrDll)
```

AST · строки 218–229

```
221 Вызывает Join()
223 Если (m_userCommandThread)
225   Возвращает m_userCommandThread->DisableAllModules(nameOfExeOrDll)
228 Возвращает nullptr
```

<a id="sym-992040"></a>

## ClientStartupThread::TryWaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 232 · function

```
bool ClientStartupThread::TryWaitForToken(void * token)
```

AST · строки 232–244

```
235 Вызывает Join()
237 Если (m_userCommandThread)
239   Возвращает m_userCommandThread->TryWaitForToken(token)
243 Возвращает false
```

<a id="sym-992041"></a>

## ClientStartupThread::WaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 247 · function

```
void ClientStartupThread::WaitForToken(void * token)
```

AST · строки 247–256

```
250 Вызывает Join()
252 Если (m_userCommandThread)
254   Вызывает m_userCommandThread->WaitForToken(token)
```

<a id="sym-992042"></a>

## ClientStartupThread::TriggerRecompile

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 259 · function

```
void ClientStartupThread::TriggerRecompile(void)
```

AST · строки 259–268

```
262 Вызывает Join()
264 Если (m_userCommandThread)
266   Вызывает m_userCommandThread->TriggerRecompile()
```

<a id="sym-992043"></a>

## ClientStartupThread::LogMessage

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 271 · function

```
void ClientStartupThread::LogMessage(const wchar_t * message)
```

AST · строки 271–280

```
274 Вызывает Join()
276 Если (m_userCommandThread)
278   Вызывает m_userCommandThread->LogMessage(message)
```

<a id="sym-992044"></a>

## ClientStartupThread::BuildPatch

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 283 · function

```
void ClientStartupThread::BuildPatch(const wchar_t * moduleNames[],const wchar_t * objPaths[],const wchar_t * amalgamatedObjPaths[],unsigned int count)
```

AST · строки 283–292

```
286 Вызывает Join()
288 Если (m_userCommandThread)
290   Вызывает m_userCommandThread->BuildPatch(moduleNames, objPaths, amalgamatedObjPaths, count)
```

<a id="sym-992045"></a>

## ClientStartupThread::InstallExceptionHandler

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 295 · function

```
void ClientStartupThread::InstallExceptionHandler(void)
```

AST · строки 295–304

```
298 Вызывает Join()
300 Если (m_userCommandThread)
302   Вызывает m_userCommandThread->InstallExceptionHandler()
```

<a id="sym-992046"></a>

## ClientStartupThread::TriggerRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 307 · function

```
void ClientStartupThread::TriggerRestart(void)
```

AST · строки 307–316

```
310 Вызывает Join()
312 Если (m_userCommandThread)
314   Вызывает m_userCommandThread->TriggerRestart()
```

<a id="sym-992047"></a>

## ClientStartupThread::ShowConsole

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 320 · function

```
void ClientStartupThread::ShowConsole(void)
```

AST · строки 320–329

```
323 Вызывает Join()
325 Если (m_userCommandThread)
327   Вызывает m_userCommandThread->ShowConsole()
```

<a id="sym-992048"></a>

## ClientStartupThread::SetVisible

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 334 · function

```
void ClientStartupThread::SetVisible(bool visible)
```

AST · строки 334–343

```
337 Вызывает Join()
339 Если (m_userCommandThread)
341   Вызывает m_userCommandThread->SetVisible(visible)
```

<a id="sym-992049"></a>

## ClientStartupThread::SetActive

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 348 · function

```
void ClientStartupThread::SetActive(bool active)
```

AST · строки 348–357

```
351 Вызывает Join()
353 Если (m_userCommandThread)
355   Вызывает m_userCommandThread->SetActive(active)
```

<a id="sym-992050"></a>

## ClientStartupThread::SetBuildArguments

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 362 · function

```
void ClientStartupThread::SetBuildArguments(const wchar_t * arguments)
```

AST · строки 362–371

```
365 Вызывает Join()
367 Если (m_userCommandThread)
369   Вызывает m_userCommandThread->SetBuildArguments(arguments)
```

<a id="sym-992051"></a>

## ClientStartupThread::EnableLazyLoadedModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 375 · function

```
void * ClientStartupThread::EnableLazyLoadedModule(const wchar_t * fileName,Windows::HMODULE moduleBase)
```

AST · строки 375–386

```
378 Вызывает Join()
380 Если (m_userCommandThread)
382   Возвращает m_userCommandThread->EnableLazyLoadedModule(fileName, moduleBase)
385 Возвращает nullptr
```

<a id="sym-992052"></a>

## ClientStartupThread::SetReinstancingFlow

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 390 · function

```
void ClientStartupThread::SetReinstancingFlow(bool enable)
```

AST · строки 390–399

```
393 Вызывает Join()
395 Если (m_userCommandThread)
397   Вызывает m_userCommandThread->SetReinstancingFlow(enable)
```

<a id="sym-992053"></a>

## ClientStartupThread::DisableCompileFinishNotification

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 403 · function

```
void ClientStartupThread::DisableCompileFinishNotification()
```

AST · строки 403–412

```
406 Вызывает Join()
408 Если (m_userCommandThread)
410   Вызывает m_userCommandThread->DisableCompileFinishNotification()
```

<a id="sym-992054"></a>

## ClientStartupThread::EnableModulesEx

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 416 · function

```
void * ClientStartupThread::EnableModulesEx(const wchar_t * moduleNames[],unsigned int moduleCount,const wchar_t * lazyLoadModuleNames[],unsigned int lazyLoadModuleCount,const uintptr_t * reservedPages,unsigned int reservedPagesCount)
```

AST · строки 416–427

```
419 Вызывает Join()
421 Если (m_userCommandThread)
423   Возвращает m_userCommandThread->EnableModulesEx(moduleNames, moduleCount, lazyLoadModuleNames, lazyLoadModuleCount, reservedPages, reservedPagesCount)
426 Возвращает nullptr
```

<a id="sym-992055"></a>

## ClientStartupThread::ApplySettingBool

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 431 · function

```
void ClientStartupThread::ApplySettingBool(const char * settingName,int value)
```

AST · строки 431–440

```
434 Вызывает Join()
436 Если (m_userCommandThread)
438   Вызывает m_userCommandThread->ApplySettingBool(settingName, value)
```

<a id="sym-992056"></a>

## ClientStartupThread::ApplySettingInt

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 443 · function

```
void ClientStartupThread::ApplySettingInt(const char * settingName,int value)
```

AST · строки 443–452

```
446 Вызывает Join()
448 Если (m_userCommandThread)
450   Вызывает m_userCommandThread->ApplySettingInt(settingName, value)
```

<a id="sym-992057"></a>

## ClientStartupThread::ApplySettingString

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 455 · function

```
void ClientStartupThread::ApplySettingString(const char * settingName,const wchar_t * value)
```

AST · строки 455–464

```
458 Вызывает Join()
460 Если (m_userCommandThread)
462   Вызывает m_userCommandThread->ApplySettingString(settingName, value)
```

<a id="sym-992058"></a>

## ClientStartupThread::ThreadFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.cpp, строка 467 · function

```
Thread::ReturnValue ClientStartupThread::ThreadFunction(const std::wstring & processGroupName,RunMode::Enum runMode)
```

AST · строки 467–693

```
474 Записывает в m_job значение ::CreateJobObjectW(NULL, primitiveNames::JobGroup(processGroupName).c_str())
475 Объявляет — JOBOBJECT_EXTENDED_LIMIT_INFORMATION jobInfo = {};
481 Записывает в jobInfo.BasicLimitInformation.LimitFlags значение JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK
483 Вызывает ::SetInformationJobObject(m_job, JobObjectExtendedLimitInformation, &jobInfo, sizeof(jobInfo))
488 Объявляет — InterprocessMutex initProcessMutex(primitiveNames::StartupMutex(processGroupName).c_str());
489 Объявляет — InterprocessMutex::ScopedLock mutexLock(&initProcessMutex);
491 Записывает в m_sharedMemory значение Process::CreateNamedSharedMemory(primitiveNames::StartupNamedSharedMemory(processGroupName).c_str(), 4096u)
492 Если (Process::Current::DoesOwnNamedSharedMemory(m_sharedMemory))
496   Вызывает LC_LOG_USER("First instance in process group \"%S\", spawning console", processGroupName.c_str())
499   Объявляет — extern FString GLiveCodingConsolePath;
500   Объявляет — const std::wstring& exePath = *GLiveCodingConsolePath;
502   Объявляет — std::wstring commandLine;
503   Обновляет commandLine операцией += с L"-Group="
504   Обновляет commandLine операцией += с processGroupName
506   Объявляет — extern FString GLiveCodingConsoleArguments;
507   Если (GLiveCodingConsoleArguments.Len() > 0)
509     Обновляет commandLine операцией += с L" "
510     Обновляет commandLine операцией += с *GLiveCodingConsoleArguments
512   Если (!FApp::IsProjectNameEmpty())
514     Обновляет commandLine операцией += с L" -ProjectName=\""
515     Обновляет commandLine операцией += с FApp::GetProjectName()
516     Обновляет commandLine операцией += с L"\""
519   Записывает в m_mainProcessContext значение Process::Spawn(exePath.c_str(), nullptr, commandLine.c_str(), nullptr, Process::SpawnFlags::NONE)
520   Если (Process::GetId(m_mainProcessContext) != Process::Id(0u))
522     Записывает в m_processHandle значение Process::GetHandle(m_mainProcessContext)
523     Вызывает ::AssignProcessToJobObject(m_job, +m_processHandle)
526     Вызывает Process::WriteNamedSharedMemory(m_sharedMemory, +Process::GetId(m_mainProcessContext))
530 Иначе
533   Объявляет — const Process::Id::Type processId = Process::ReadNamedSharedMemory<Process::Id::Type>(m_sharedMemory);
535   Вызывает LC_LOG_USER("Detected running instance in process group \"%S\", connecting to console process (PID: %d)", processGroupName.c_str(), processId)
538   Если (processId != 0u)
540     Записывает в m_processHandle значение Process::Open(Process::Id(processId))
541     Вызывает ::AssignProcessToJobObject(m_job, +m_processHandle)
546 Если (+m_processHandle == nullptr)
550   Вызывает LC_ERROR_USER("%s", "Unable to attach to console process")
552   Вызывает Process::DestroyNamedSharedMemory(m_sharedMemory)
554   Возвращает Thread::ReturnValue(1u)
559 Вызывает LC_LOG_USER("%s", "Waiting for server")
561 Объявляет — Event serverReadyEvent(primitiveNames::ServerReadyEvent(processGroupName).c_str(), Event::Type::AUTO_RESET);
562 Вызывает serverReadyEvent.Wait()
566 Если (!m_pipeClient->Connect(primitiveNames::Pipe(processGroupName).c_str()))
570   Вызывает LC_ERROR_USER("%s", "Could not connect named pipe to console process")
573   Возвращает Thread::ReturnValue(2u)
577 Если (!m_exceptionPipeClient->Connect(primitiveNames::ExceptionPipe(processGroupName).c_str()))
581   Вызывает LC_ERROR_USER("%s", "Could not connect exception pipe to console process")
584   Возвращает Thread::ReturnValue(3u)
587 Записывает в m_pipeClientCS значение new CriticalSection
590 Записывает в m_compilationEvent значение new Event(primitiveNames::CompilationEvent(processGroupName).c_str(), Event::Type::MANUAL_RESET)
595 Записывает в m_startEvent значение new Event(nullptr, Event::Type::MANUAL_RESET)
597 Объявляет — const Thread::Id commandThreadId = m_commandThread->Start(processGroupName, m_compilationEvent, m_startEvent, m_pipeClientCS);
598 Вызывает m_userCommandThread->Start(processGroupName, m_startEvent, m_pipeClientCS)
603 Объявляет — Process::Id restartedProcessId(0u);
604 Объявляет — const std::wstring& processIdStr = environment::GetVariable(L"LPP_PROCESS_RESTART_ID", nullptr);
605 Если (processIdStr.length() != 0u)
607   Записывает в restartedProcessId значение static_cast<unsigned int>(std::stoi(processIdStr))
608   Вызывает environment::RemoveVariable(L"LPP_PROCESS_RESTART_ID")
615 Объявляет — const Process::Id processID = Process::Current::GetId();
616 Вызывает environment::SetVariable(L"LPP_PROCESS_RESTART_ID", std::to_wstring(+processID).c_str())
619 Объявляет — const std::wstring imagePath = Process::Current::GetImagePath().GetString();
620 Объявляет — const std::wstring& commandLine = Process::Current::GetCommandLine();
621 Объявляет — const std::wstring& workingDirectory = Process::Current::GetWorkingDirectory().GetString();
622 Объявляет — Process::Environment environment = Process::CreateEnvironment(Process::Current::GetHandle());
624 Объявляет — const commands::RegisterProcess command = { Process::Current::GetBase(), Process::Current::GetId(), restartedProcessId, commandThreadId, reinterpret_cast<void*>(&JumpToSelf), (imagePath.size() + 1u) * sizeof(wchar_t), (commandLine.size() + 1u) * sizeof(wchar_t), (workingDirectory.size() + 1u) * sizeof(wchar_t), environment.size };
633 Объявляет — memoryStream::Writer payload(command.imagePathSize + command.commandLineSize + command.workingDirectorySize + command.environmentSize);
634 Вызывает payload.Write(imagePath.data(), command.imagePathSize)
635 Вызывает payload.Write(commandLine.data(), command.commandLineSize)
636 Вызывает payload.Write(workingDirectory.data(), command.workingDirectorySize)
637 Вызывает payload.Write(environment.data, environment.size)
639 Вызывает m_pipeClient->SendCommandAndWaitForAck(command, payload.GetData(), payload.GetSize())
641 Вызывает Process::DestroyEnvironment(environment)
646 Объявляет — CommandMap commandMap;
647 Вызывает commandMap.RegisterAction<actions::RegisterProcessFinished>()
648 Вызывает commandMap.HandleCommands(m_pipeClient, &m_successfulInit)
651 Если (!m_successfulInit)
655   Вызывает LC_ERROR_USER("%s", "Could not register live coding process")
660   Вызывает m_pipeClient->Close()
661   Вызывает m_exceptionPipeClient->Close()
665   Вызывает m_startEvent->Signal()
668   Вызывает m_compilationEvent->Signal()
669   Вызывает m_commandThread->Join()
672   Вызывает m_userCommandThread->End()
673   Вызывает m_userCommandThread->Join()
675   Вызывает DeleteAndNull(m_pipeClient)
676   Вызывает DeleteAndNull(m_exceptionPipeClient)
677   Вызывает DeleteAndNull(m_commandThread)
678   Вызывает DeleteAndNull(m_userCommandThread)
680   Вызывает DeleteAndNull(m_startEvent)
681   Вызывает DeleteAndNull(m_compilationEvent)
682   Вызывает DeleteAndNull(m_pipeClientCS)
684   Возвращает Thread::ReturnValue(3u)
687 Вызывает LC_LOG_USER("%s", "Successfully initialized, removing startup thread")
690 Вызывает m_startEvent->Signal()
692 Возвращает Thread::ReturnValue(0u)
```

<a id="sym-992059"></a>

## ClientStartupThread::ClientStartupThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 28 · prototype

```
ClientStartupThread::ClientStartupThread(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992030)

<a id="sym-992060"></a>

## ClientStartupThread::~ClientStartupThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 29 · prototype

```
ClientStartupThread::~ClientStartupThread(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992031)

<a id="sym-992061"></a>

## ClientStartupThread::Start

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 32 · prototype

```
void ClientStartupThread::Start(const char * const groupName,RunMode::Enum runMode)
```

[Разбор связанной реализации](symbols-0993.md#sym-992032)

Комментарий исходника

```
Spawns a thread that runs client initialization
```

<a id="sym-992062"></a>

## ClientStartupThread::Join

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 35 · prototype

```
void ClientStartupThread::Join(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992033)

Комментарий исходника

```
Joins the thread, waiting for initialization to finish
```

<a id="sym-992063"></a>

## ClientStartupThread::EnableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 37 · prototype

```
void * ClientStartupThread::EnableModule(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0993.md#sym-992034)

<a id="sym-992064"></a>

## ClientStartupThread::EnableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 38 · prototype

```
void * ClientStartupThread::EnableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

[Разбор связанной реализации](symbols-0993.md#sym-992035)

<a id="sym-992065"></a>

## ClientStartupThread::EnableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 39 · prototype

```
void * ClientStartupThread::EnableAllModules(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0993.md#sym-992036)

<a id="sym-992066"></a>

## ClientStartupThread::DisableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 41 · prototype

```
void * ClientStartupThread::DisableModule(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0993.md#sym-992037)

<a id="sym-992067"></a>

## ClientStartupThread::DisableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 42 · prototype

```
void * ClientStartupThread::DisableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

[Разбор связанной реализации](symbols-0993.md#sym-992038)

<a id="sym-992068"></a>

## ClientStartupThread::DisableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 43 · prototype

```
void * ClientStartupThread::DisableAllModules(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0993.md#sym-992039)

<a id="sym-992069"></a>

## ClientStartupThread::TryWaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 46 · prototype

```
bool ClientStartupThread::TryWaitForToken(void * token)
```

[Разбор связанной реализации](symbols-0993.md#sym-992040)

Комментарий исходника

```
BEGIN EPIC MOD - Adding TryWaitForToken
```

<a id="sym-992070"></a>

## ClientStartupThread::WaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 49 · prototype

```
void ClientStartupThread::WaitForToken(void * token)
```

[Разбор связанной реализации](symbols-0993.md#sym-992041)

<a id="sym-992071"></a>

## ClientStartupThread::TriggerRecompile

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 50 · prototype

```
void ClientStartupThread::TriggerRecompile(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992042)

<a id="sym-992072"></a>

## ClientStartupThread::LogMessage

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 51 · prototype

```
void ClientStartupThread::LogMessage(const wchar_t * message)
```

[Разбор связанной реализации](symbols-0993.md#sym-992043)

<a id="sym-992073"></a>

## ClientStartupThread::BuildPatch

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 52 · prototype

```
void ClientStartupThread::BuildPatch(const wchar_t * moduleNames[],const wchar_t * objPaths[],const wchar_t * amalgamatedObjPaths[],unsigned int count)
```

[Разбор связанной реализации](symbols-0993.md#sym-992044)

<a id="sym-992074"></a>

## ClientStartupThread::InstallExceptionHandler

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 54 · prototype

```
void ClientStartupThread::InstallExceptionHandler(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992045)

<a id="sym-992075"></a>

## ClientStartupThread::TriggerRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 56 · prototype

```
void ClientStartupThread::TriggerRestart(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992046)

<a id="sym-992076"></a>

## ClientStartupThread::ApplySettingBool

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 58 · prototype

```
void ClientStartupThread::ApplySettingBool(const char * settingName,int value)
```

[Разбор связанной реализации](symbols-0993.md#sym-992055)

<a id="sym-992077"></a>

## ClientStartupThread::ApplySettingInt

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 59 · prototype

```
void ClientStartupThread::ApplySettingInt(const char * settingName,int value)
```

[Разбор связанной реализации](symbols-0993.md#sym-992056)

<a id="sym-992078"></a>

## ClientStartupThread::ApplySettingString

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 60 · prototype

```
void ClientStartupThread::ApplySettingString(const char * settingName,const wchar_t * value)
```

[Разбор связанной реализации](symbols-0993.md#sym-992057)

<a id="sym-992079"></a>

## ClientStartupThread::ShowConsole

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 63 · prototype

```
void ClientStartupThread::ShowConsole()
```

Комментарий исходника

```
BEGIN EPIC MOD - Adding ShowConsole command
```

<a id="sym-992080"></a>

## ClientStartupThread::SetVisible

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 67 · prototype

```
void ClientStartupThread::SetVisible(bool visible)
```

[Разбор связанной реализации](symbols-0993.md#sym-992048)

Комментарий исходника

```
BEGIN EPIC MOD - Adding SetVisible command
```

<a id="sym-992081"></a>

## ClientStartupThread::SetActive

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 71 · prototype

```
void ClientStartupThread::SetActive(bool active)
```

[Разбор связанной реализации](symbols-0993.md#sym-992049)

Комментарий исходника

```
BEGIN EPIC MOD - Adding SetActive command
```

<a id="sym-992082"></a>

## ClientStartupThread::SetBuildArguments

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 75 · prototype

```
void ClientStartupThread::SetBuildArguments(const wchar_t * arguments)
```

[Разбор связанной реализации](symbols-0993.md#sym-992050)

Комментарий исходника

```
BEGIN EPIC MOD - Adding SetBuildArguments command
```

<a id="sym-992083"></a>

## ClientStartupThread::EnableLazyLoadedModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 79 · prototype

```
void * ClientStartupThread::EnableLazyLoadedModule(const wchar_t * fileName,Windows::HMODULE moduleBase)
```

[Разбор связанной реализации](symbols-0993.md#sym-992051)

Комментарий исходника

```
BEGIN EPIC MOD - Support for lazy-loading modules
```

<a id="sym-992084"></a>

## ClientStartupThread::SetReinstancingFlow

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 83 · prototype

```
void ClientStartupThread::SetReinstancingFlow(bool Enable)
```

[Разбор связанной реализации](symbols-0993.md#sym-992052)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-992085"></a>

## ClientStartupThread::DisableCompileFinishNotification

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 87 · prototype

```
void ClientStartupThread::DisableCompileFinishNotification()
```

[Разбор связанной реализации](symbols-0993.md#sym-992053)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-992086"></a>

## ClientStartupThread::EnableModulesEx

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 91 · prototype

```
void * ClientStartupThread::EnableModulesEx(const wchar_t * moduleNames[],unsigned int moduleCount,const wchar_t * lazyLoadModuleNames[],unsigned int lazyLoadModuleCount,const uintptr_t * reservedPages,unsigned int reservedPagesCount)
```

[Разбор связанной реализации](symbols-0993.md#sym-992054)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-992087"></a>

## ClientStartupThread::ThreadFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientStartupThread.h, строка 95 · prototype

```
Thread::ReturnValue ClientStartupThread::ThreadFunction(const std::wstring & groupName,RunMode::Enum runMode)
```

[Разбор связанной реализации](symbols-0993.md#sym-992058)

<a id="sym-992088"></a>

## __anon6f0a79970111::ProxyCommand::ProxyCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 37 · function

```
__anon6f0a79970111::ProxyCommand::ProxyCommand(bool expectResponse,size_t payloadSize)
```

AST · строки 37–42

```
38 Инициализирует — : BaseCommand(expectResponse) , m_command() , m_payload(payloadSize)
41 Пустое тело функции.
```

<a id="sym-992089"></a>

## __anon6f0a79970111::ProxyCommand::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 44 · function

```
void __anon6f0a79970111::ProxyCommand::Execute(DuplexPipe * pipe)
```

AST · строки 44–47

```
46 Вызывает pipe->SendCommandAndWaitForAck(m_command, m_payload.GetData(), m_payload.GetSize())
```

<a id="sym-992090"></a>

## __anon6f0a79970111::ProxyCommand::LC_DISABLE_COPY

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 52 · prototype

```
__anon6f0a79970111::ProxyCommand::LC_DISABLE_COPY(ProxyCommand)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-992091"></a>

## __anon6f0a79970111::ProxyCommand::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 53 · prototype

```
__anon6f0a79970111::ProxyCommand::LC_DISABLE_MOVE(ProxyCommand)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-992092"></a>

## __anon6f0a79970111::ProxyCommand::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 54 · prototype

```
__anon6f0a79970111::ProxyCommand::LC_DISABLE_ASSIGNMENT(ProxyCommand)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-992093"></a>

## __anon6f0a79970111::ProxyCommand::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 55 · prototype

```
__anon6f0a79970111::ProxyCommand::LC_DISABLE_MOVE_ASSIGNMENT(ProxyCommand)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-992094"></a>

## __anon6f0a79970111::GatherImportModuleData

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 61 · function

```
std::vector<commands::ModuleData> __anon6f0a79970111::GatherImportModuleData(Windows::HMODULE mainModule)
```

AST · строки 61–145

```
65 Объявляет — std::vector<commands::ModuleData> moduleDatas;
67 Вызывает moduleDatas.reserve(1024u)
70 Объявляет — std::unordered_set<std::wstring> loadedModules;
72 Вызывает loadedModules.reserve(1024u)
75 Объявляет — std::vector<Windows::HMODULE> modules;
77 Вызывает modules.reserve(1024u)
79 Вызывает modules.push_back(mainModule)
80 Цикл с условием — while (!modules.empty())
82   Объявляет — const Windows::HMODULE module = modules.back();
83   Вызывает modules.pop_back()
89   Объявляет — wchar_t fullPath[MAX_PATH];
90   Вызывает ::GetModuleFileNameW(module, fullPath, MAX_PATH)
93   Объявляет — auto findIt = loadedModules.find(fullPath);
94   Если (findIt == loadedModules.end())
96     Вызывает loadedModules.insert(fullPath)
100     Объявляет — commands::ModuleData moduleData = {};
101     Записывает в moduleData.base значение module
102     Вызывает wcscpy_s(moduleData.path, fullPath)
103     Вызывает moduleDatas.emplace_back(moduleData)
106     Объявляет — executable::Image* image = executable::OpenImage(fullPath, Filesystem::OpenMode::READ);
107     Если (image)
109       Объявляет — executable::ImageSectionDB* imageSections = executable::GatherImageSectionDB(image);
110       Если (imageSections)
112         Объявляет — executable::ImportModuleDB* importModules = executable::GatherImportModuleDB(image, imageSections);
113         Если (importModules)
115           Цикл — for (size_t i = 0; i < importModules->modules.size(); ++i)
117             Объявляет — const char* importModulePath = importModules->modules[i].path;
121             Объявляет — Windows::HMODULE importModule = ::GetModuleHandleA(importModulePath);
123             Если (importModule)
125               Вызывает modules.push_back(importModule)
127             Иначе
129               Вызывает LC_ERROR_USER("Cannot enable module %s because it is not loaded by this process.", importModulePath)
133           Вызывает executable::DestroyImportModuleDB(importModules)
136         Вызывает executable::DestroyImageSectionDB(imageSections)
139       Вызывает executable::CloseImage(image)
144 Возвращает moduleDatas
```

<a id="sym-992095"></a>

## ClientUserCommandThread::BaseCommand::BaseCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 149 · function

```
ClientUserCommandThread::BaseCommand::BaseCommand(bool expectResponse)
```

Границы Ctags · строки 149–152

```
151 Пустое тело функции.
```

<a id="sym-992096"></a>

## ClientUserCommandThread::BaseCommand::~BaseCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 155 · function

```
ClientUserCommandThread::BaseCommand::~BaseCommand(void)
```

Границы Ctags · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-992097"></a>

## ClientUserCommandThread::BaseCommand::ExpectsResponse

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 160 · function

```
bool ClientUserCommandThread::BaseCommand::ExpectsResponse(void) const
```

Границы Ctags · строки 160–163

```
162 Возвращает m_expectResponse
```

<a id="sym-992098"></a>

## ClientUserCommandThread::ClientUserCommandThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 166 · function

```
ClientUserCommandThread::ClientUserCommandThread(DuplexPipeClient * pipeClient,DuplexPipeClient * exceptionPipeClient)
```

AST · строки 166–175

```
167 Инициализирует — : m_thread(Thread::INVALID_HANDLE) , m_processGroupName() , m_pipe(pipeClient) , m_exceptionPipe(exceptionPipeClient) , m_userCommandQueue() , m_userCommandQueueCS() , m_userCommandQueueSema(0, 65535u)
174 Пустое тело функции.
```

<a id="sym-992099"></a>

## ClientUserCommandThread::~ClientUserCommandThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 178 · function

```
ClientUserCommandThread::~ClientUserCommandThread(void)
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-992100"></a>

## ClientUserCommandThread::Start

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 183 · function

```
Thread::Id ClientUserCommandThread::Start(const std::wstring & processGroupName,Event * waitForStartEvent,CriticalSection * pipeAccessCS)
```

AST · строки 183–193

```
185 Записывает в m_processGroupName значение processGroupName
189 Записывает в m_thread значение Thread::CreateFromMemberFunction("Live coding user commands", 128u * 1024u, this, &ClientUserCommandThread::ThreadFunction, waitForStartEvent, pipeAccessCS)
192 Возвращает Thread::GetId(m_thread)
```

<a id="sym-992101"></a>

## ClientUserCommandThread::Join

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 196 · function

```
void ClientUserCommandThread::Join(void)
```

AST · строки 196–203

```
198 Если (m_thread != Thread::INVALID_HANDLE)
200   Вызывает Thread::Join(m_thread)
201   Вызывает Thread::Close(m_thread)
```

<a id="sym-992102"></a>

## ClientUserCommandThread::EnableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 206 · function

```
void * ClientUserCommandThread::EnableModule(const wchar_t * nameOfExeOrDll)
```

Возвращает результат EnableModules с аргументами &nameOfExeOrDll, 1u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает EnableModules(&nameOfExeOrDll, 1u)
```

<a id="sym-992103"></a>

## ClientUserCommandThread::EnableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 212 · function

```
void * ClientUserCommandThread::EnableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

AST · строки 212–262

```
215 Объявляет — std::vector<Windows::HMODULE> loadedModules;
217 Вызывает loadedModules.reserve(count)
219 Цикл — for (unsigned int i = 0u; i < count; ++i)
222   Объявляет — Windows::HMODULE module = ::GetModuleHandleW(namesOfExeOrDll[i]);
224   Если (module)
226     Вызывает loadedModules.push_back(module)
228   Иначе
230     Вызывает LC_ERROR_USER("Cannot enable module %S because it is not loaded by this process.", namesOfExeOrDll[i])
234 Объявляет — const size_t loadedModuleCount = loadedModules.size();
235 Если (loadedModuleCount == 0u)
238   Возвращает nullptr
241 Объявляет — ProxyCommand<commands::EnableModules>* proxy = new ProxyCommand<commands::EnableModules>(true, sizeof(commands::ModuleData) * loadedModuleCount);
242 Записывает в proxy->m_command.processId значение Process::Current::GetId()
243 Записывает в proxy->m_command.moduleCount значение static_cast<unsigned int>(loadedModuleCount)
244 Записывает в proxy->m_command.token значение new Event(nullptr, Event::Type::AUTO_RESET)
246 Цикл — for (size_t i = 0u; i < loadedModuleCount; ++i)
249   Объявляет — Windows::HMODULE module = loadedModules[i];
252   Объявляет — commands::ModuleData moduleData = {};
253   Записывает в moduleData.base значение module
254   Вызывает ::GetModuleFileNameW(module, moduleData.path, MAX_PATH)
256   Вызывает proxy->m_payload.Write(moduleData)
259 Вызывает PushUserCommand(proxy)
261 Возвращает proxy->m_command.token
```

<a id="sym-992104"></a>

## ClientUserCommandThread::EnableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 265 · function

```
void * ClientUserCommandThread::EnableAllModules(const wchar_t * nameOfExeOrDll)
```

AST · строки 265–295

```
268 Объявляет — Windows::HMODULE module = ::GetModuleHandleW(nameOfExeOrDll);
270 Если (!module)
272   Вызывает LC_ERROR_USER("Cannot enable module %S because it is not loaded by this process.", nameOfExeOrDll)
273   Возвращает nullptr
277 Объявляет — const std::vector<commands::ModuleData>& allModuleData = GatherImportModuleData(module);
279 Объявляет — const size_t moduleCount = allModuleData.size();
281 Объявляет — ProxyCommand<commands::EnableModules>* proxy = new ProxyCommand<commands::EnableModules>(true, sizeof(commands::ModuleData) * moduleCount);
282 Записывает в proxy->m_command.processId значение Process::Current::GetId()
283 Записывает в proxy->m_command.moduleCount значение static_cast<unsigned int>(moduleCount)
284 Записывает в proxy->m_command.token значение new Event(nullptr, Event::Type::AUTO_RESET)
286 Цикл — for (size_t i = 0u; i < moduleCount; ++i)
288   Объявляет — const commands::ModuleData& moduleData = allModuleData[i];
289   Вызывает proxy->m_payload.Write(moduleData)
292 Вызывает PushUserCommand(proxy)
294 Возвращает proxy->m_command.token
```

<a id="sym-992105"></a>

## ClientUserCommandThread::DisableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 298 · function

```
void * ClientUserCommandThread::DisableModule(const wchar_t * nameOfExeOrDll)
```

Возвращает результат DisableModules с аргументами &nameOfExeOrDll, 1u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает DisableModules(&nameOfExeOrDll, 1u)
```

<a id="sym-992106"></a>

## ClientUserCommandThread::DisableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 304 · function

```
void * ClientUserCommandThread::DisableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

AST · строки 304–354

```
307 Объявляет — std::vector<Windows::HMODULE> loadedModules;
309 Вызывает loadedModules.reserve(count)
311 Цикл — for (unsigned int i = 0u; i < count; ++i)
314   Объявляет — Windows::HMODULE module = ::GetModuleHandleW(namesOfExeOrDll[i]);
316   Если (module)
318     Вызывает loadedModules.push_back(module)
320   Иначе
322     Вызывает LC_ERROR_USER("Cannot disable module %S because it is not loaded by this process.", namesOfExeOrDll[i])
326 Объявляет — const size_t loadedModuleCount = loadedModules.size();
327 Если (loadedModuleCount == 0u)
330   Возвращает nullptr
333 Объявляет — ProxyCommand<commands::DisableModules>* proxy = new ProxyCommand<commands::DisableModules>(true, sizeof(commands::ModuleData) * loadedModuleCount);
334 Записывает в proxy->m_command.processId значение Process::Current::GetId()
335 Записывает в proxy->m_command.moduleCount значение static_cast<unsigned int>(loadedModuleCount)
336 Записывает в proxy->m_command.token значение new Event(nullptr, Event::Type::AUTO_RESET)
338 Цикл — for (size_t i = 0u; i < loadedModuleCount; ++i)
341   Объявляет — Windows::HMODULE module = loadedModules[i];
344   Объявляет — commands::ModuleData moduleData = {};
345   Записывает в moduleData.base значение module
346   Вызывает ::GetModuleFileNameW(module, moduleData.path, MAX_PATH)
348   Вызывает proxy->m_payload.Write(moduleData)
351 Вызывает PushUserCommand(proxy)
353 Возвращает proxy->m_command.token
```

<a id="sym-992107"></a>

## ClientUserCommandThread::DisableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 357 · function

```
void * ClientUserCommandThread::DisableAllModules(const wchar_t * nameOfExeOrDll)
```

AST · строки 357–387

```
360 Объявляет — Windows::HMODULE module = ::GetModuleHandleW(nameOfExeOrDll);
362 Если (!module)
364   Вызывает LC_ERROR_USER("Cannot disable module %S because it is not loaded by this process.", nameOfExeOrDll)
365   Возвращает nullptr
369 Объявляет — const std::vector<commands::ModuleData>& allModuleData = GatherImportModuleData(module);
371 Объявляет — const size_t moduleCount = allModuleData.size();
373 Объявляет — ProxyCommand<commands::DisableModules>* proxy = new ProxyCommand<commands::DisableModules>(true, sizeof(commands::ModuleData) * moduleCount);
374 Записывает в proxy->m_command.processId значение Process::Current::GetId()
375 Записывает в proxy->m_command.moduleCount значение static_cast<unsigned int>(moduleCount)
376 Записывает в proxy->m_command.token значение new Event(nullptr, Event::Type::AUTO_RESET)
378 Цикл — for (size_t i = 0u; i < moduleCount; ++i)
380   Объявляет — const commands::ModuleData& moduleData = allModuleData[i];
381   Вызывает proxy->m_payload.Write(moduleData)
384 Вызывает PushUserCommand(proxy)
386 Возвращает proxy->m_command.token
```

<a id="sym-992108"></a>

## ClientUserCommandThread::TryWaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 390 · function

```
bool ClientUserCommandThread::TryWaitForToken(void * token)
```

AST · строки 390–405

```
392 Объявляет — Event* event = static_cast<Event*>(token);
394 Если (m_thread != Thread::INVALID_HANDLE)
397   Если (event->TryWait())
399     Операция — delete event
400     Возвращает true
404 Возвращает false
```

<a id="sym-992109"></a>

## ClientUserCommandThread::WaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 408 · function

```
void ClientUserCommandThread::WaitForToken(void * token)
```

AST · строки 408–419

```
410 Объявляет — Event* event = static_cast<Event*>(token);
412 Если (m_thread != Thread::INVALID_HANDLE)
415   Вызывает event->Wait()
418 Операция — delete event
```

<a id="sym-992110"></a>

## ClientUserCommandThread::TriggerRecompile

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 422 · function

```
void ClientUserCommandThread::TriggerRecompile(void)
```

AST · строки 422–427

```
424 Объявляет — ProxyCommand<commands::TriggerRecompile>* proxy = new ProxyCommand<commands::TriggerRecompile>(false, 0u);
426 Вызывает PushUserCommand(proxy)
```

<a id="sym-992111"></a>

## ClientUserCommandThread::LogMessage

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 430 · function

```
void ClientUserCommandThread::LogMessage(const wchar_t * message)
```

AST · строки 430–439

```
432 Объявляет — const size_t lengthWithoutNull = wcslen(message);
433 Объявляет — const size_t payloadSize = sizeof(wchar_t) * (lengthWithoutNull + 1u);
435 Объявляет — ProxyCommand<commands::LogMessage>* proxy = new ProxyCommand<commands::LogMessage>(false, payloadSize);
436 Вызывает proxy->m_payload.Write(message, payloadSize)
438 Вызывает PushUserCommand(proxy)
```

<a id="sym-992112"></a>

## ClientUserCommandThread::BuildPatch

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 442 · function

```
void ClientUserCommandThread::BuildPatch(const wchar_t * moduleNames[],const wchar_t * objPaths[],const wchar_t * amalgamatedObjPaths[],unsigned int count)
```

AST · строки 442–465

```
444 Объявляет — const size_t perFileSize = sizeof(wchar_t) * MAX_PATH * 3u;
446 Объявляет — ProxyCommand<commands::BuildPatch>* proxy = new ProxyCommand<commands::BuildPatch>(false, perFileSize*count);
447 Записывает в proxy->m_command.fileCount значение count
449 Цикл — for (unsigned int i = 0u; i < count; ++i)
451   Объявляет — commands::BuildPatch::PatchData patchData = {};
452   Вызывает wcscpy_s(patchData.moduleName, moduleNames[i])
453   Вызывает wcscpy_s(patchData.objPath, objPaths[i])
456   Если (amalgamatedObjPaths && amalgamatedObjPaths[i])
458     Вызывает wcscpy_s(patchData.amalgamatedObjPath, amalgamatedObjPaths[i])
461   Вызывает proxy->m_payload.Write(patchData)
464 Вызывает PushUserCommand(proxy)
```

<a id="sym-992113"></a>

## ClientUserCommandThread::TriggerRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 468 · function

```
void ClientUserCommandThread::TriggerRestart(void)
```

AST · строки 468–473

```
470 Объявляет — ProxyCommand<commands::TriggerRestart>* proxy = new ProxyCommand<commands::TriggerRestart>(false, 0u);
472 Вызывает PushUserCommand(proxy)
```

<a id="sym-992114"></a>

## ClientUserCommandThread::ApplySettingBool

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 476 · function

```
void ClientUserCommandThread::ApplySettingBool(const char * settingName,int value)
```

AST · строки 476–483

```
478 Объявляет — ProxyCommand<commands::ApplySettingBool>* proxy = new ProxyCommand<commands::ApplySettingBool>(false, 0u);
479 Вызывает strcpy_s(proxy->m_command.settingName, settingName)
480 Записывает в proxy->m_command.settingValue значение value
482 Вызывает PushUserCommand(proxy)
```

<a id="sym-992115"></a>

## ClientUserCommandThread::ApplySettingInt

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 486 · function

```
void ClientUserCommandThread::ApplySettingInt(const char * settingName,int value)
```

AST · строки 486–493

```
488 Объявляет — ProxyCommand<commands::ApplySettingInt>* proxy = new ProxyCommand<commands::ApplySettingInt>(false, 0u);
489 Вызывает strcpy_s(proxy->m_command.settingName, settingName)
490 Записывает в proxy->m_command.settingValue значение value
492 Вызывает PushUserCommand(proxy)
```

<a id="sym-992116"></a>

## ClientUserCommandThread::ApplySettingString

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 496 · function

```
void ClientUserCommandThread::ApplySettingString(const char * settingName,const wchar_t * value)
```

AST · строки 496–503

```
498 Объявляет — ProxyCommand<commands::ApplySettingString>* proxy = new ProxyCommand<commands::ApplySettingString>(false, 0u);
499 Вызывает strcpy_s(proxy->m_command.settingName, settingName)
500 Вызывает wcscpy_s(proxy->m_command.settingValue, value)
502 Вызывает PushUserCommand(proxy)
```

<a id="sym-992117"></a>

## ClientUserCommandThread::ShowConsole

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 506 · function

```
void ClientUserCommandThread::ShowConsole()
```

AST · строки 506–510

```
508 Объявляет — ProxyCommand<commands::ShowConsole>* proxy = new ProxyCommand<commands::ShowConsole>(false, 0u);
509 Вызывает PushUserCommand(proxy)
```

<a id="sym-992118"></a>

## ClientUserCommandThread::SetVisible

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 514 · function

```
void ClientUserCommandThread::SetVisible(bool visible)
```

AST · строки 514–520

```
516 Объявляет — ProxyCommand<commands::SetVisible>* proxy = new ProxyCommand<commands::SetVisible>(false, 0u);
517 Записывает в proxy->m_command.visible значение visible
519 Вызывает PushUserCommand(proxy)
```

<a id="sym-992119"></a>

## ClientUserCommandThread::SetActive

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 524 · function

```
void ClientUserCommandThread::SetActive(bool active)
```

AST · строки 524–530

```
526 Объявляет — ProxyCommand<commands::SetActive>* proxy = new ProxyCommand<commands::SetActive>(false, 0u);
527 Записывает в proxy->m_command.active значение active
529 Вызывает PushUserCommand(proxy)
```

<a id="sym-992120"></a>

## ClientUserCommandThread::SetBuildArguments

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 534 · function

```
void ClientUserCommandThread::SetBuildArguments(const wchar_t * arguments)
```

AST · строки 534–541

```
536 Объявляет — ProxyCommand<commands::SetBuildArguments>* proxy = new ProxyCommand<commands::SetBuildArguments>(false, 0u);
537 Записывает в proxy->m_command.processId значение Process::Current::GetId()
538 Вызывает wcscpy_s(proxy->m_command.arguments, arguments)
540 Вызывает PushUserCommand(proxy)
```

<a id="sym-992121"></a>

## ClientUserCommandThread::EnableLazyLoadedModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 545 · function

```
void * ClientUserCommandThread::EnableLazyLoadedModule(const wchar_t * fileName,Windows::HMODULE moduleBase)
```

AST · строки 545–556

```
547 Объявляет — ProxyCommand<commands::EnableLazyLoadedModule>* proxy = new ProxyCommand<commands::EnableLazyLoadedModule>(true, 0u);
548 Записывает в proxy->m_command.processId значение Process::Current::GetId()
549 Вызывает wcscpy_s(proxy->m_command.fileName, fileName)
550 Записывает в proxy->m_command.moduleBase значение moduleBase
551 Записывает в proxy->m_command.token значение new Event(nullptr, Event::Type::AUTO_RESET)
553 Вызывает PushUserCommand(proxy)
555 Возвращает proxy->m_command.token
```

<a id="sym-992122"></a>

## ClientUserCommandThread::SetReinstancingFlow

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 560 · function

```
void ClientUserCommandThread::SetReinstancingFlow(bool enable)
```

AST · строки 560–567

```
562 Объявляет — ProxyCommand<commands::SetReinstancingFlow>* proxy = new ProxyCommand<commands::SetReinstancingFlow>(false, 0u);
563 Записывает в proxy->m_command.processId значение Process::Current::GetId()
564 Записывает в proxy->m_command.enable значение enable
566 Вызывает PushUserCommand(proxy)
```

<a id="sym-992123"></a>

## ClientUserCommandThread::DisableCompileFinishNotification

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 571 · function

```
void ClientUserCommandThread::DisableCompileFinishNotification()
```

AST · строки 571–577

```
573 Объявляет — ProxyCommand<commands::DisableCompileFinishNotification>* proxy = new ProxyCommand<commands::DisableCompileFinishNotification>(false, 0u);
574 Записывает в proxy->m_command.processId значение Process::Current::GetId()
576 Вызывает PushUserCommand(proxy)
```

<a id="sym-992124"></a>

## __anon6f0a79970211::GatherModuleHandles

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 583 · function

```
std::vector<Windows::HMODULE> __anon6f0a79970211::GatherModuleHandles(const wchar_t * moduleNames[],unsigned int moduleCount)
```

AST · строки 583–601

```
585 Объявляет — std::vector<Windows::HMODULE> moduleHandles;
586 Вызывает moduleHandles.reserve(moduleCount)
588 Цикл — for (unsigned int i = 0u; i < moduleCount; ++i)
590   Объявляет — Windows::HMODULE module = ::GetModuleHandleW(moduleNames[i]);
591   Если (module)
593     Вызывает moduleHandles.push_back(module)
595   Иначе
597     Вызывает LC_ERROR_USER("Cannot enable module %S because it is not loaded by this process.", moduleNames[i])
600 Возвращает moduleHandles
```

<a id="sym-992125"></a>

## __anon6f0a79970211::AppendModuleHandles

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 603 · function

```
void __anon6f0a79970211::AppendModuleHandles(ProxyCommand<commands::EnableModulesEx> * proxy,const std::vector<Windows::HMODULE> & moduleHandles)
```

AST · строки 603–612

```
605 Перебор — for (Windows::HMODULE moduleHandle : moduleHandles)
607   Объявляет — commands::ModuleData moduleData = {};
608   Записывает в moduleData.base значение moduleHandle
609   Вызывает ::GetModuleFileNameW(moduleHandle, moduleData.path, MAX_PATH)
610   Вызывает proxy->m_payload.Write(moduleData)
```

<a id="sym-992126"></a>

## ClientUserCommandThread::EnableModulesEx

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 615 · function

```
void * ClientUserCommandThread::EnableModulesEx(const wchar_t * moduleNames[],unsigned int moduleCount,const wchar_t * lazyLoadModuleNames[],unsigned int lazyLoadModuleCount,const uintptr_t * reservedPages,unsigned int reservedPagesCount)
```

AST · строки 615–645

```
617 Объявляет — std::vector<Windows::HMODULE> moduleHandles = GatherModuleHandles(moduleNames, moduleCount);
618 Объявляет — std::vector<Windows::HMODULE> lazyLoadModuleHandles = GatherModuleHandles(lazyLoadModuleNames, lazyLoadModuleCount);
619 Если (moduleHandles.size() == 0 && lazyLoadModuleHandles.size() == 0)
621   Возвращает nullptr
624 Объявляет — ProxyCommand<commands::EnableModulesEx>* proxy = new ProxyCommand<commands::EnableModulesEx>(true, sizeof(commands::ModuleData) * moduleHandles.size() + sizeof(commands::ModuleData) * lazyLoadModuleHandles.size() + sizeof(uintptr_t) * reservedPagesCount);
629 Записывает в proxy->m_command.processId значение Process::Current::GetId()
630 Записывает в proxy->m_command.moduleCount значение static_cast<unsigned int>(moduleHandles.size())
631 Записывает в proxy->m_command.lazyLoadModuleCount значение static_cast<unsigned int>(lazyLoadModuleHandles.size())
632 Записывает в proxy->m_command.reservedPagesCount значение reservedPagesCount
633 Записывает в proxy->m_command.token значение new Event(nullptr, Event::Type::AUTO_RESET)
634 Вызывает AppendModuleHandles(proxy, moduleHandles)
635 Вызывает AppendModuleHandles(proxy, lazyLoadModuleHandles)
636 Цикл — for (unsigned int i = 0; i < reservedPagesCount; ++i)
638   Вызывает proxy->m_payload.Write(reservedPages[i])
641 Вызывает PushUserCommand(proxy)
643 Возвращает proxy->m_command.token
```

<a id="sym-992127"></a>

## ClientUserCommandThread::InstallExceptionHandler

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 648 · function

```
void ClientUserCommandThread::InstallExceptionHandler(void)
```

AST · строки 648–653

```
649 Пустое тело функции.
```

<a id="sym-992128"></a>

## ClientUserCommandThread::HandleException

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 656 · function

```
ClientUserCommandThread::ExceptionResult ClientUserCommandThread::HandleException(EXCEPTION_RECORD * exception,CONTEXT * context,Thread::Id threadId)
```

AST · строки 656–674

```
658 Объявляет — commands::HandleException serverCommand;
659 Записывает в serverCommand.processId значение Process::Current::GetId()
660 Записывает в serverCommand.threadId значение threadId
661 Записывает в serverCommand.exception значение *exception
662 Записывает в serverCommand.context значение *context
663 Записывает в serverCommand.clientContextPtr значение context
665 Вызывает m_exceptionPipe->SendCommandAndWaitForAck(serverCommand, nullptr, 0u)
667 Объявляет — ExceptionResult result = {};
669 Объявляет — CommandMap commandMap;
670 Вызывает commandMap.RegisterAction<actions::HandleExceptionFinished>()
671 Вызывает commandMap.HandleCommands(m_exceptionPipe, &result)
673 Возвращает result
```

<a id="sym-992129"></a>

## ClientUserCommandThread::End

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 677 · function

```
void ClientUserCommandThread::End(void)
```

Передаёт управление PushUserCommand с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 677–681

```
680 Вызывает PushUserCommand(nullptr)
```

<a id="sym-992130"></a>

## ClientUserCommandThread::PushUserCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 684 · function

```
void ClientUserCommandThread::PushUserCommand(BaseCommand * command)
```

AST · строки 684–693

```
687 Объявляет — CriticalSection::ScopedLock lock(&m_userCommandQueueCS);
688 Вызывает m_userCommandQueue.push_front(command)
692 Вызывает m_userCommandQueueSema.Signal()
```

<a id="sym-992131"></a>

## ClientUserCommandThread::PopUserCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 696 · function

```
ClientUserCommandThread::BaseCommand * ClientUserCommandThread::PopUserCommand(void)
```

AST · строки 696–705

```
698 Вызывает m_userCommandQueueSema.Wait()
700 Объявляет — CriticalSection::ScopedLock lock(&m_userCommandQueueCS);
701 Объявляет — BaseCommand* command = m_userCommandQueue.back();
702 Вызывает m_userCommandQueue.pop_back()
704 Возвращает command
```

<a id="sym-992132"></a>

## ClientUserCommandThread::ThreadFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.cpp, строка 708 · function

```
Thread::ReturnValue ClientUserCommandThread::ThreadFunction(Event * waitForStartEvent,CriticalSection * pipeAccessCS)
```

AST · строки 708–766

```
711 Вызывает waitForStartEvent->Wait()
713 Объявляет — CommandMap moduleCommandMap;
714 Вызывает moduleCommandMap.RegisterAction<actions::EnableModulesFinished>()
715 Вызывает moduleCommandMap.RegisterAction<actions::DisableModulesFinished>()
718 Вызывает moduleCommandMap.RegisterAction<actions::LoadPatch>()
719 Вызывает moduleCommandMap.RegisterAction<actions::UnloadPatch>()
720 Вызывает moduleCommandMap.RegisterAction<actions::EnterSyncPoint>()
721 Вызывает moduleCommandMap.RegisterAction<actions::LeaveSyncPoint>()
722 Вызывает moduleCommandMap.RegisterAction<actions::CallEntryPoint>()
723 Вызывает moduleCommandMap.RegisterAction<actions::CallHooks>()
725 Вызывает moduleCommandMap.RegisterAction<actions::PreCompile>()
726 Вызывает moduleCommandMap.RegisterAction<actions::PostCompile>()
727 Вызывает moduleCommandMap.RegisterAction<actions::TriggerReload>()
730 Цикл — for (;;)
733   Объявляет — BaseCommand* command = PopUserCommand();
734   Если (command == nullptr)
740     Возвращает Thread::ReturnValue(2u)
743   Если (!m_pipe->IsValid())
749     Возвращает Thread::ReturnValue(1u)
755   Объявляет — CriticalSection::ScopedLock pipeLock(pipeAccessCS);
757   Вызывает command->Execute(m_pipe)
758   Если (command->ExpectsResponse())
760     Вызывает moduleCommandMap.HandleCommands(m_pipe, nullptr)
764   Операция — delete command
```

<a id="sym-992133"></a>

## ClientUserCommandThread::BaseCommand::BaseCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 30 · prototype

```
ClientUserCommandThread::BaseCommand::BaseCommand(bool expectResponse)
```

[Разбор связанной реализации](symbols-0993.md#sym-992095)

<a id="sym-992134"></a>

## ClientUserCommandThread::BaseCommand::~BaseCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 31 · prototype

```
ClientUserCommandThread::BaseCommand::~BaseCommand(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992096)

<a id="sym-992135"></a>

## ClientUserCommandThread::BaseCommand::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 33 · prototype

```
void ClientUserCommandThread::BaseCommand::Execute(DuplexPipe * pipe)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-992136"></a>

## ClientUserCommandThread::BaseCommand::ExpectsResponse

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 35 · prototype

```
bool ClientUserCommandThread::BaseCommand::ExpectsResponse(void) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992097)

<a id="sym-992137"></a>

## ClientUserCommandThread::ClientUserCommandThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 49 · prototype

```
ClientUserCommandThread::ClientUserCommandThread(DuplexPipeClient * pipeClient,DuplexPipeClient * exceptionPipeClient)
```

[Разбор связанной реализации](symbols-0993.md#sym-992098)

<a id="sym-992138"></a>

## ClientUserCommandThread::~ClientUserCommandThread

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 50 · prototype

```
ClientUserCommandThread::~ClientUserCommandThread(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992099)

<a id="sym-992139"></a>

## ClientUserCommandThread::Start

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 53 · prototype

```
Thread::Id ClientUserCommandThread::Start(const std::wstring & processGroupName,Event * waitForStartEvent,CriticalSection * pipeAccessCS)
```

[Разбор связанной реализации](symbols-0993.md#sym-992100)

Комментарий исходника

```
Starts the thread that takes care of handling incoming commands on the pipe.
```

<a id="sym-992140"></a>

## ClientUserCommandThread::Join

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 56 · prototype

```
void ClientUserCommandThread::Join(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992101)

Комментарий исходника

```
Joins this thread.
```

<a id="sym-992141"></a>

## ClientUserCommandThread::EnableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 58 · prototype

```
void * ClientUserCommandThread::EnableModule(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0993.md#sym-992102)

<a id="sym-992142"></a>

## ClientUserCommandThread::EnableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 59 · prototype

```
void * ClientUserCommandThread::EnableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

[Разбор связанной реализации](symbols-0993.md#sym-992103)

<a id="sym-992143"></a>

## ClientUserCommandThread::EnableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 60 · prototype

```
void * ClientUserCommandThread::EnableAllModules(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0993.md#sym-992104)

<a id="sym-992144"></a>

## ClientUserCommandThread::DisableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 62 · prototype

```
void * ClientUserCommandThread::DisableModule(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0993.md#sym-992105)

<a id="sym-992145"></a>

## ClientUserCommandThread::DisableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 63 · prototype

```
void * ClientUserCommandThread::DisableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

[Разбор связанной реализации](symbols-0993.md#sym-992106)

<a id="sym-992146"></a>

## ClientUserCommandThread::DisableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 64 · prototype

```
void * ClientUserCommandThread::DisableAllModules(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0993.md#sym-992107)

<a id="sym-992147"></a>

## ClientUserCommandThread::TryWaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 67 · prototype

```
bool ClientUserCommandThread::TryWaitForToken(void * token)
```

[Разбор связанной реализации](symbols-0993.md#sym-992108)

Комментарий исходника

```
BEGIN EPIC MOD - Adding TryWaitForToken
```

<a id="sym-992148"></a>

## ClientUserCommandThread::WaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 70 · prototype

```
void ClientUserCommandThread::WaitForToken(void * token)
```

[Разбор связанной реализации](symbols-0993.md#sym-992109)

<a id="sym-992149"></a>

## ClientUserCommandThread::TriggerRecompile

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 71 · prototype

```
void ClientUserCommandThread::TriggerRecompile(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992110)

<a id="sym-992150"></a>

## ClientUserCommandThread::LogMessage

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 72 · prototype

```
void ClientUserCommandThread::LogMessage(const wchar_t * message)
```

[Разбор связанной реализации](symbols-0993.md#sym-992111)

<a id="sym-992151"></a>

## ClientUserCommandThread::BuildPatch

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 73 · prototype

```
void ClientUserCommandThread::BuildPatch(const wchar_t * moduleNames[],const wchar_t * objPaths[],const wchar_t * amalgamatedObjPaths[],unsigned int count)
```

[Разбор связанной реализации](symbols-0993.md#sym-992112)

<a id="sym-992152"></a>

## ClientUserCommandThread::TriggerRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 75 · prototype

```
void ClientUserCommandThread::TriggerRestart(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992113)

<a id="sym-992153"></a>

## ClientUserCommandThread::ShowConsole

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 78 · prototype

```
void ClientUserCommandThread::ShowConsole()
```

[Разбор связанной реализации](symbols-0993.md#sym-992117)

Комментарий исходника

```
BEGIN EPIC MOD - Adding ShowConsole command
```

<a id="sym-992154"></a>

## ClientUserCommandThread::SetVisible

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 82 · prototype

```
void ClientUserCommandThread::SetVisible(bool visible)
```

[Разбор связанной реализации](symbols-0993.md#sym-992118)

Комментарий исходника

```
BEGIN EPIC MOD - Adding SetVisible command
```

<a id="sym-992155"></a>

## ClientUserCommandThread::SetActive

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 86 · prototype

```
void ClientUserCommandThread::SetActive(bool active)
```

[Разбор связанной реализации](symbols-0993.md#sym-992119)

Комментарий исходника

```
BEGIN EPIC MOD - Adding SetActive command
```

<a id="sym-992156"></a>

## ClientUserCommandThread::SetBuildArguments

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 90 · prototype

```
void ClientUserCommandThread::SetBuildArguments(const wchar_t * arguments)
```

[Разбор связанной реализации](symbols-0993.md#sym-992120)

Комментарий исходника

```
BEGIN EPIC MOD - Adding SetBuildArguments command
```

<a id="sym-992157"></a>

## ClientUserCommandThread::EnableLazyLoadedModule

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 94 · prototype

```
void * ClientUserCommandThread::EnableLazyLoadedModule(const wchar_t * fileName,Windows::HMODULE moduleBase)
```

[Разбор связанной реализации](symbols-0993.md#sym-992121)

Комментарий исходника

```
BEGIN EPIC MOD - Support for lazy-loading modules
```

<a id="sym-992158"></a>

## ClientUserCommandThread::SetReinstancingFlow

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 98 · prototype

```
void ClientUserCommandThread::SetReinstancingFlow(bool enable)
```

[Разбор связанной реализации](symbols-0993.md#sym-992122)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-992159"></a>

## ClientUserCommandThread::DisableCompileFinishNotification

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 102 · prototype

```
void ClientUserCommandThread::DisableCompileFinishNotification()
```

[Разбор связанной реализации](symbols-0993.md#sym-992123)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-992160"></a>

## ClientUserCommandThread::EnableModulesEx

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 106 · prototype

```
void * ClientUserCommandThread::EnableModulesEx(const wchar_t * moduleNames[],unsigned int moduleCount,const wchar_t * lazyLoadModuleNames[],unsigned int lazyLoadModuleCount,const uintptr_t * reservedPages,unsigned int reservedPagesCount)
```

[Разбор связанной реализации](symbols-0993.md#sym-992126)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-992161"></a>

## ClientUserCommandThread::ApplySettingBool

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 109 · prototype

```
void ClientUserCommandThread::ApplySettingBool(const char * settingName,int value)
```

[Разбор связанной реализации](symbols-0993.md#sym-992114)

<a id="sym-992162"></a>

## ClientUserCommandThread::ApplySettingInt

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 110 · prototype

```
void ClientUserCommandThread::ApplySettingInt(const char * settingName,int value)
```

[Разбор связанной реализации](symbols-0993.md#sym-992115)

<a id="sym-992163"></a>

## ClientUserCommandThread::ApplySettingString

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 111 · prototype

```
void ClientUserCommandThread::ApplySettingString(const char * settingName,const wchar_t * value)
```

[Разбор связанной реализации](symbols-0993.md#sym-992116)

<a id="sym-992164"></a>

## ClientUserCommandThread::InstallExceptionHandler

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 113 · prototype

```
void ClientUserCommandThread::InstallExceptionHandler(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992127)

<a id="sym-992165"></a>

## ClientUserCommandThread::HandleException

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 114 · prototype

```
ExceptionResult ClientUserCommandThread::HandleException(EXCEPTION_RECORD * exception,CONTEXT * context,Thread::Id threadId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992128)

<a id="sym-992166"></a>

## ClientUserCommandThread::End

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 115 · prototype

```
void ClientUserCommandThread::End(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992129)

<a id="sym-992167"></a>

## ClientUserCommandThread::PushUserCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 119 · prototype

```
void ClientUserCommandThread::PushUserCommand(BaseCommand * command)
```

[Разбор связанной реализации](symbols-0993.md#sym-992130)

Комментарий исходника

```
pushes a user command into the command queue
```

<a id="sym-992168"></a>

## ClientUserCommandThread::PopUserCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 123 · prototype

```
BaseCommand * ClientUserCommandThread::PopUserCommand(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992131)

Комментарий исходника

```
pops a user command from the command queue.
blocks until a command becomes available.
```

<a id="sym-992169"></a>

## ClientUserCommandThread::ThreadFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientUserCommandThread.h, строка 125 · prototype

```
Thread::ReturnValue ClientUserCommandThread::ThreadFunction(Event * waitForStartEvent,CriticalSection * pipeAccessCS)
```

[Разбор связанной реализации](symbols-0993.md#sym-992132)

<a id="sym-992170"></a>

## __anonf5eda81f0111::DefaultAction

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.cpp, строка 15 · function

```
bool __anonf5eda81f0111::DefaultAction(const DuplexPipe * pipe,void *,void * payload,size_t payloadSize)
```

AST · строки 15–28

```
18 Объявляет — T command = {};
19 Объявляет — const bool success = pipe->ReceiveCommand(&command, payload, payloadSize);
20 Вызывает pipe->SendAck()
22 Если (!success)
24   Возвращает false
27 Возвращает true
```

<a id="sym-992171"></a>

## __anonf5eda81f0111::RegisterDefaultAction

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.cpp, строка 31 · function

```
void __anonf5eda81f0111::RegisterDefaultAction(CommandMap::Action * actions)
```

AST · строки 31–34

```
33 Записывает в actions[T::ID] значение &DefaultAction<T>
```

<a id="sym-992172"></a>

## CommandMap::CommandMap

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.cpp, строка 38 · function

```
CommandMap::CommandMap(void)
```

AST · строки 38–96

```
39 Инициализирует — : m_actions()
42 Вызывает RegisterDefaultAction<commands::Acknowledge>(m_actions)
43 Вызывает RegisterDefaultAction<commands::RegisterProcess>(m_actions)
44 Вызывает RegisterDefaultAction<commands::RegisterProcessFinished>(m_actions)
46 Вызывает RegisterDefaultAction<commands::EnableModules>(m_actions)
47 Вызывает RegisterDefaultAction<commands::EnableModulesFinished>(m_actions)
48 Вызывает RegisterDefaultAction<commands::DisableModules>(m_actions)
49 Вызывает RegisterDefaultAction<commands::DisableModulesFinished>(m_actions)
51 Вызывает RegisterDefaultAction<commands::EnterSyncPoint>(m_actions)
52 Вызывает RegisterDefaultAction<commands::LeaveSyncPoint>(m_actions)
53 Вызывает RegisterDefaultAction<commands::CallHooks>(m_actions)
54 Вызывает RegisterDefaultAction<commands::LoadPatch>(m_actions)
55 Вызывает RegisterDefaultAction<commands::LoadPatchInfo>(m_actions)
56 Вызывает RegisterDefaultAction<commands::UnloadPatch>(m_actions)
57 Вызывает RegisterDefaultAction<commands::CallEntryPoint>(m_actions)
58 Вызывает RegisterDefaultAction<commands::LogOutput>(m_actions)
59 Вызывает RegisterDefaultAction<commands::ReadyForCompilation>(m_actions)
60 Вызывает RegisterDefaultAction<commands::CompilationFinished>(m_actions)
61 Вызывает RegisterDefaultAction<commands::DisconnectClient>(m_actions)
62 Вызывает RegisterDefaultAction<commands::TriggerRecompile>(m_actions)
63 Вызывает RegisterDefaultAction<commands::TriggerRestart>(m_actions)
64 Вызывает RegisterDefaultAction<commands::LogMessage>(m_actions)
65 Вызывает RegisterDefaultAction<commands::BuildPatch>(m_actions)
66 Вызывает RegisterDefaultAction<commands::HandleException>(m_actions)
67 Вызывает RegisterDefaultAction<commands::HandleExceptionFinished>(m_actions)
69 Вызывает RegisterDefaultAction<commands::ApplySettingBool>(m_actions)
70 Вызывает RegisterDefaultAction<commands::ApplySettingInt>(m_actions)
71 Вызывает RegisterDefaultAction<commands::ApplySettingString>(m_actions)
74 Вызывает RegisterDefaultAction<commands::ShowConsole>(m_actions)
78 Вызывает RegisterDefaultAction<commands::SetVisible>(m_actions)
82 Вызывает RegisterDefaultAction<commands::SetActive>(m_actions)
86 Вызывает RegisterDefaultAction<commands::SetBuildArguments>(m_actions)
90 Вызывает RegisterDefaultAction<commands::PreCompile>(m_actions)
91 Вызывает RegisterDefaultAction<commands::PostCompile>(m_actions)
92 Вызывает RegisterDefaultAction<commands::TriggerReload>(m_actions)
93 Вызывает RegisterDefaultAction<commands::SetReinstancingFlow>(m_actions)
94 Вызывает RegisterDefaultAction<commands::DisableCompileFinishNotification>(m_actions)
```

<a id="sym-992173"></a>

## CommandMap::~CommandMap

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.cpp, строка 99 · function

```
CommandMap::~CommandMap(void)
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-992174"></a>

## CommandMap::HandleCommands

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.cpp, строка 104 · function

```
bool CommandMap::HandleCommands(const DuplexPipe * pipe,void * context)
```

AST · строки 104–152

```
106 Цикл — for (;;)
109   Объявляет — commands::Header header = {};
111   Объявляет — const bool success = pipe->ReceiveHeader(&header);
112   Если (!success)
114     Возвращает false
119   Если (header.commandId >= commands::COUNT)
121     Возвращает false
125   Объявляет — const Action action = m_actions[header.commandId];
128   Если (action == nullptr)
130     Возвращает false
135   Объявляет — void* payload = nullptr;
136   Если (header.payloadSize != 0u)
138     Записывает в payload значение malloc(header.payloadSize)
142   Объявляет — const bool continueExecution = action(pipe, context, payload, header.payloadSize);
145   Вызывает free(payload)
147   Если (!continueExecution)
149     Возвращает true
```

<a id="sym-992175"></a>

## CommandMap::ReceiveAndCallAction

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.h, строка 20 · function

```
bool CommandMap::ReceiveAndCallAction(const DuplexPipe * pipe,void * context,void * payload,size_t payloadSize)
```

AST · строки 20–32

```
23 Объявляет — typename T::CommandType command = {};
24 Объявляет — const bool success = pipe->ReceiveCommand(&command, payload, payloadSize);
25 Если (!success)
27   Вызывает pipe->SendAck()
28   Возвращает false
31 Возвращает T::Execute(&command, pipe, context, payload, payloadSize)
```

<a id="sym-992176"></a>

## CommandMap::CommandMap

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.h, строка 38 · prototype

```
CommandMap::CommandMap(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992172)

<a id="sym-992177"></a>

## CommandMap::~CommandMap

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.h, строка 39 · prototype

```
CommandMap::~CommandMap(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992173)

<a id="sym-992178"></a>

## CommandMap::RegisterAction

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.h, строка 42 · function

```
void CommandMap::RegisterAction(void)
```

AST · строки 42–45

```
44 Записывает в m_actions[T::CommandType::ID] значение &ReceiveAndCallAction<T>
```

<a id="sym-992179"></a>

## CommandMap::HandleCommands

Source/Developer/Windows/LiveCoding/Private/External/LC_CommandMap.h, строка 47 · prototype

```
bool CommandMap::HandleCommands(const DuplexPipe * pipe,void * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992174)

<a id="sym-992180"></a>

## CriticalSection::CriticalSection

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.cpp, строка 11 · function

```
CriticalSection::CriticalSection(void)
```

Передаёт управление Windows::InitializeCriticalSection с аргументами &m_cs. Сам вызов записан как отдельная инструкция.

AST · строки 11–16

```
14 Вызывает Windows::InitializeCriticalSection(&m_cs)
```

<a id="sym-992181"></a>

## CriticalSection::~CriticalSection

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.cpp, строка 19 · function

```
CriticalSection::~CriticalSection(void)
```

Передаёт управление Windows::DeleteCriticalSection с аргументами &m_cs. Сам вызов записан как отдельная инструкция.

AST · строки 19–24

```
22 Вызывает Windows::DeleteCriticalSection(&m_cs)
```

<a id="sym-992182"></a>

## CriticalSection::Enter

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.cpp, строка 27 · function

```
void CriticalSection::Enter(void)
```

Передаёт управление Windows::EnterCriticalSection с аргументами &m_cs. Сам вызов записан как отдельная инструкция.

AST · строки 27–32

```
30 Вызывает Windows::EnterCriticalSection(&m_cs)
```

<a id="sym-992183"></a>

## CriticalSection::Leave

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.cpp, строка 35 · function

```
void CriticalSection::Leave(void)
```

Передаёт управление Windows::LeaveCriticalSection с аргументами &m_cs. Сам вызов записан как отдельная инструкция.

AST · строки 35–40

```
38 Вызывает Windows::LeaveCriticalSection(&m_cs)
```

<a id="sym-992184"></a>

## CriticalSection::CriticalSection

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 17 · prototype

```
CriticalSection::CriticalSection(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992180)

<a id="sym-992185"></a>

## CriticalSection::~CriticalSection

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 18 · prototype

```
CriticalSection::~CriticalSection(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992181)

<a id="sym-992186"></a>

## CriticalSection::Enter

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 20 · prototype

```
void CriticalSection::Enter(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992182)

<a id="sym-992187"></a>

## CriticalSection::Leave

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 21 · prototype

```
void CriticalSection::Leave(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992183)

<a id="sym-992188"></a>

## CriticalSection::ScopedLock::ScopedLock

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 26 · function

```
CriticalSection::ScopedLock::ScopedLock(CriticalSection * cs)
```

AST · строки 26–30

```
27 Инициализирует — : m_cs(cs)
29 Вызывает cs->Enter()
```

<a id="sym-992189"></a>

## CriticalSection::ScopedLock::~ScopedLock

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 32 · function

```
CriticalSection::ScopedLock::~ScopedLock(void)
```

Передаёт управление m_cs->Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает m_cs->Leave()
```

<a id="sym-992190"></a>

## CriticalSection::ScopedLock::LC_DISABLE_COPY

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 38 · prototype

```
CriticalSection::ScopedLock::LC_DISABLE_COPY(ScopedLock)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-992191"></a>

## CriticalSection::ScopedLock::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 39 · prototype

```
CriticalSection::ScopedLock::LC_DISABLE_MOVE(ScopedLock)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-992192"></a>

## CriticalSection::ScopedLock::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 40 · prototype

```
CriticalSection::ScopedLock::LC_DISABLE_ASSIGNMENT(ScopedLock)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-992193"></a>

## CriticalSection::ScopedLock::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_CriticalSection.h, строка 41 · prototype

```
CriticalSection::ScopedLock::LC_DISABLE_MOVE_ASSIGNMENT(ScopedLock)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-992194"></a>

## Debugger::IsConnected

Source/Developer/Windows/LiveCoding/Private/External/LC_Debugger_Windows.cpp, строка 14 · function

```
bool Debugger::IsConnected(void)
```

AST · строки 14–17

```
16 Возвращает (::IsDebuggerPresent() != 0)
```

<a id="sym-992195"></a>

## Debugger::IsConnected

Source/Developer/Windows/LiveCoding/Private/External/LC_Debugger_Windows.h, строка 13 · prototype

```
bool Debugger::IsConnected(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992194)

<a id="sym-992196"></a>

## DuplexPipe::DuplexPipe

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.cpp, строка 13 · function

```
DuplexPipe::DuplexPipe(void)
```

AST · строки 13–16

```
14 Инициализирует — : m_pipe(INVALID_HANDLE_VALUE)
15 Пустое тело функции.
```

<a id="sym-992197"></a>

## DuplexPipe::~DuplexPipe

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.cpp, строка 19 · function

```
DuplexPipe::~DuplexPipe(void)
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Close()
```

<a id="sym-992198"></a>

## DuplexPipe::Close

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.cpp, строка 25 · function

```
void DuplexPipe::Close(void)
```

AST · строки 25–29

```
27 Вызывает ::CloseHandle(m_pipe)
28 Записывает в m_pipe значение INVALID_HANDLE_VALUE
```

<a id="sym-992199"></a>

## DuplexPipe::IsValid

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.cpp, строка 32 · function

```
bool DuplexPipe::IsValid(void) const
```

AST · строки 32–35

```
34 Возвращает (m_pipe != INVALID_HANDLE_VALUE)
```

<a id="sym-992200"></a>

## DuplexPipe::ReceiveHeader

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.cpp, строка 38 · function

```
bool DuplexPipe::ReceiveHeader(commands::Header * header) const
```

AST · строки 38–42

```
40 Объявляет — const bool success = Read(header, sizeof(commands::Header));
41 Возвращает success
```

<a id="sym-992201"></a>

## DuplexPipe::Send

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.cpp, строка 45 · function

```
void DuplexPipe::Send(const void * buffer,size_t size) const
```

AST · строки 45–69

```
47 Объявляет — size_t writtenSoFar = 0u;
48 Тело цикла — do
50   Объявляет — DWORD bytesWritten = 0u;
51   Объявляет — const BOOL success = ::WriteFile(m_pipe, static_cast<const char*>(buffer) + writtenSoFar, static_cast<DWORD>(size - writtenSoFar), &bytesWritten, NULL);
52   Если (success == 0)
55     Объявляет — const DWORD error = ::GetLastError();
56     Если (error == ERROR_NO_DATA)
59       Завершает вызов без значения
62     Вызывает LC_ERROR_USER("Error 0x%X while writing to pipe: Size: %zu, written: %d", error, size, bytesWritten)
63     Завершает вызов без значения
66   Обновляет writtenSoFar операцией += с bytesWritten
48 Условие продолжения — (writtenSoFar != size)
```

<a id="sym-992202"></a>

## DuplexPipe::Read

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.cpp, строка 72 · function

```
bool DuplexPipe::Read(void * buffer,size_t size) const
```

AST · строки 72–98

```
74 Объявляет — size_t readSoFar = 0u;
75 Тело цикла — do
77   Объявляет — DWORD bytesRead = 0u;
78   Объявляет — const BOOL success = ::ReadFile(m_pipe, static_cast<char*>(buffer) + readSoFar, static_cast<DWORD>(size - readSoFar), &bytesRead, NULL);
79   Если (success == 0)
82     Объявляет — const DWORD error = ::GetLastError();
83     Если ((error == ERROR_BROKEN_PIPE) || (error == ERROR_PIPE_NOT_CONNECTED) || (error == ERROR_OPERATION_ABORTED))
86       Возвращает false
89     Вызывает LC_ERROR_USER("Error 0x%X while reading from pipe. Size: %zu, read: %d", error, size, bytesRead)
90     Возвращает false
93   Обновляет readSoFar операцией += с bytesRead
75 Условие продолжения — (readSoFar != size)
97 Возвращает true
```

<a id="sym-992203"></a>

## DuplexPipe::DuplexPipe

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 19 · prototype

```
DuplexPipe::DuplexPipe(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992196)

<a id="sym-992204"></a>

## DuplexPipe::~DuplexPipe

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 20 · prototype

```
DuplexPipe::~DuplexPipe(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992197)

<a id="sym-992205"></a>

## DuplexPipe::Close

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 22 · prototype

```
void DuplexPipe::Close(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992198)

<a id="sym-992206"></a>

## DuplexPipe::IsValid

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 23 · prototype

```
bool DuplexPipe::IsValid(void) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992199)

<a id="sym-992207"></a>

## DuplexPipe::SendCommandAndWaitForAck

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 27 · function

```
void DuplexPipe::SendCommandAndWaitForAck(const T & command,const void * payload,size_t payloadSize) const
```

AST · строки 27–42

```
30 Объявляет — const commands::Header header = { T::ID, static_cast<uint32_t>(payloadSize) };
31 Вызывает Send(&header, sizeof(commands::Header))
32 Вызывает Send(&command, sizeof(T))
34 Если (payloadSize != 0u)
36   Вызывает LC_ASSERT(payload != nullptr, "Cannot send command payload.")
37   Вызывает Send(payload, payloadSize)
40 Объявляет — commands::Acknowledge ack = {};
41 Вызывает Read(&ack, sizeof(commands::Acknowledge))
```

<a id="sym-992208"></a>

## DuplexPipe::ReceiveHeader

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 45 · prototype

```
bool DuplexPipe::ReceiveHeader(commands::Header * header) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992200)

Комментарий исходника

```
receive command header
```

<a id="sym-992209"></a>

## DuplexPipe::ReceiveCommand

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 49 · function

```
bool DuplexPipe::ReceiveCommand(T * command,void * payload,size_t payloadSize) const
```

AST · строки 49–61

```
52 Объявляет — bool success = Read(command, sizeof(T));
54 Если (payloadSize != 0u)
56   Вызывает LC_ASSERT(payload != nullptr, "Cannot receive command payload.")
57   Обновляет success операцией &= с Read(payload, payloadSize)
60 Возвращает success
```

<a id="sym-992210"></a>

## DuplexPipe::SendAck

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 64 · function

```
void DuplexPipe::SendAck(void) const
```

AST · строки 64–68

```
66 Объявляет — commands::Acknowledge ack = {};
67 Вызывает Send(&ack, sizeof(commands::Acknowledge))
```

<a id="sym-992211"></a>

## DuplexPipe::Send

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 74 · prototype

```
void DuplexPipe::Send(const void * buffer,size_t size) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992201)

<a id="sym-992212"></a>

## DuplexPipe::Read

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipe.h, строка 75 · prototype

```
bool DuplexPipe::Read(void * buffer,size_t size) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992202)

<a id="sym-992213"></a>

## DuplexPipeClient::Connect

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipeClient.cpp, строка 13 · function

```
bool DuplexPipeClient::Connect(const wchar_t * name)
```

AST · строки 13–41

```
15 Записывает в m_pipe значение ::CreateFile( name, GENERIC_READ | GENERIC_WRITE, 0, NULL, OPEN_EXISTING, 0, NULL)
24 Если (m_pipe == INVALID_HANDLE_VALUE)
26   Объявляет — const DWORD error = ::GetLastError();
27   Вызывает LC_ERROR_USER("Error 0x%X while trying to connect to named pipe", error)
28   Возвращает false
31 Объявляет — DWORD mode = PIPE_READMODE_MESSAGE;
32 Объявляет — const BOOL success = ::SetNamedPipeHandleState(m_pipe, &mode, NULL, NULL);
33 Если (!success)
35   Объявляет — const DWORD error = ::GetLastError();
36   Вызывает LC_ERROR_USER("Error 0x%X while trying to set named pipe state", error)
37   Возвращает false
40 Возвращает true
```

<a id="sym-992214"></a>

## DuplexPipeClient::Connect

Source/Developer/Windows/LiveCoding/Private/External/LC_DuplexPipeClient.h, строка 16 · prototype

```
bool DuplexPipeClient::Connect(const wchar_t * name)
```

[Разбор связанной реализации](symbols-0993.md#sym-992213)

<a id="sym-992215"></a>

## Startup

Source/Developer/Windows/LiveCoding/Private/External/LC_EntryPoint.h, строка 10 · prototype

```
void Startup(Windows::HINSTANCE hInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-992216"></a>

## Shutdown

Source/Developer/Windows/LiveCoding/Private/External/LC_EntryPoint.h, строка 11 · prototype

```
void Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-992217"></a>

## environment::RemoveVariable

Source/Developer/Windows/LiveCoding/Private/External/LC_Environment.cpp, строка 22 · function

```
void environment::RemoveVariable(const wchar_t * variable)
```

AST · строки 22–29

```
24 Объявляет — const BOOL result = ::SetEnvironmentVariableW(variable, NULL);
25 Если (result == 0)
27   Вызывает LC_LOG_DEV("Could not remove environment variable %S (Error: %d)", variable, ::GetLastError())
```

<a id="sym-992218"></a>

## environment::SetVariable

Source/Developer/Windows/LiveCoding/Private/External/LC_Environment.cpp, строка 32 · function

```
void environment::SetVariable(const wchar_t * variable,const wchar_t * value)
```

AST · строки 32–39

```
34 Объявляет — const BOOL result = ::SetEnvironmentVariableW(variable, value);
35 Если (result == 0)
37   Вызывает LC_LOG_DEV("Could not set environment variable %S to value %S (Error: %d)", variable, value, ::GetLastError())
```

<a id="sym-992219"></a>

## environment::GetVariable

Source/Developer/Windows/LiveCoding/Private/External/LC_Environment.cpp, строка 42 · function

```
std::wstring environment::GetVariable(const wchar_t * variable,const wchar_t * defaultValue)
```

AST · строки 42–66

```
44 Объявляет — std::wstring value;
46 Вызывает value.resize(MAX_ENVIRONMENT_VARIABLE_SIZE)
50 Объявляет — const DWORD result = ::GetEnvironmentVariableW(variable, &value[0], MAX_ENVIRONMENT_VARIABLE_SIZE);
52 Если (result == 0)
55   Если (defaultValue)
57     Возвращает std::wstring(defaultValue)
59   Иначе
61     Возвращает std::wstring()
65 Возвращает value
```

<a id="sym-992220"></a>

## environment::RemoveVariable

Source/Developer/Windows/LiveCoding/Private/External/LC_Environment.h, строка 15 · prototype

```
void environment::RemoveVariable(const wchar_t * variable)
```

[Разбор связанной реализации](symbols-0993.md#sym-992217)

Комментарий исходника

```
Removes a variable from the environment of the calling process.
```

<a id="sym-992221"></a>

## environment::SetVariable

Source/Developer/Windows/LiveCoding/Private/External/LC_Environment.h, строка 18 · prototype

```
void environment::SetVariable(const wchar_t * variable,const wchar_t * value)
```

[Разбор связанной реализации](symbols-0993.md#sym-992218)

Комментарий исходника

```
Sets a variable in the environment of the calling process.
```

<a id="sym-992222"></a>

## environment::GetVariable

Source/Developer/Windows/LiveCoding/Private/External/LC_Environment.h, строка 21 · prototype

```
std::wstring environment::GetVariable(const wchar_t * variable,const wchar_t * defaultValue)
```

[Разбор связанной реализации](symbols-0993.md#sym-992219)

Комментарий исходника

```
Gets a variable from the environment of the calling process.
```

<a id="sym-992223"></a>

## Event::Event

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.cpp, строка 15 · function

```
Event::Event(const wchar_t * name,Type::Enum type)
```

AST · строки 15–29

```
17 Инициализирует — : m_event(::CreateEventW(NULL, (type == Type::MANUAL_RESET) ? Windows::TRUE : Windows::FALSE, Windows::FALSE, name))
20 Объявляет — const DWORD error = ::GetLastError();
21 Если (m_event == NULL)
23   Вызывает LC_ERROR_USER("Cannot create event %S. Error: 0x%X", name ? name : L"(unnamed)", error)
25 Иначе
25   Если (error == ERROR_ALREADY_EXISTS)
```

<a id="sym-992224"></a>

## Event::~Event

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.cpp, строка 32 · function

```
Event::~Event(void)
```

AST · строки 32–35

```
34 Вызывает ::CloseHandle(m_event)
```

<a id="sym-992225"></a>

## Event::Reset

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.cpp, строка 38 · function

```
void Event::Reset(void)
```

AST · строки 38–41

```
40 Вызывает ::ResetEvent(m_event)
```

<a id="sym-992226"></a>

## Event::Signal

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.cpp, строка 44 · function

```
void Event::Signal(void)
```

AST · строки 44–47

```
46 Вызывает ::SetEvent(m_event)
```

<a id="sym-992227"></a>

## Event::Wait

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.cpp, строка 50 · function

```
bool Event::Wait(void)
```

Возвращает результат WaitTimeout с аргументами INFINITE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает WaitTimeout(INFINITE)
```

<a id="sym-992228"></a>

## Event::WaitTimeout

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.cpp, строка 56 · function

```
bool Event::WaitTimeout(unsigned int milliSeconds)
```

AST · строки 56–84

```
58 Объявляет — const DWORD result = ::WaitForSingleObject(m_event, milliSeconds);
59 Выбор ветви — switch (result)
61   Ветка WAIT_OBJECT_0
63     Возвращает true
65   Ветка WAIT_TIMEOUT
67     Если (milliSeconds == INFINITE)
69       Вызывает LC_ERROR_DEV("%s", "Event timed out.")
71     Возвращает false
73   Ветка WAIT_ABANDONED
74     Вызывает LC_ERROR_DEV("%s", "Wait() was called on a stale event which was not released by the owning thread.")
75     Возвращает false
77   Ветка WAIT_FAILED
78     Вызывает LC_ERROR_DEV("%s", "Failed to Wait() on an event.")
79     Возвращает false
81   Ветка default
82     Возвращает false
```

<a id="sym-992229"></a>

## Event::TryWait

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.cpp, строка 87 · function

```
bool Event::TryWait(void)
```

Возвращает результат WaitTimeout с аргументами 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает WaitTimeout(0u)
```

<a id="sym-992230"></a>

## Event::Event

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.h, строка 26 · prototype

```
Event::Event(const wchar_t * name,Type::Enum type)
```

[Разбор связанной реализации](symbols-0993.md#sym-992223)

<a id="sym-992231"></a>

## Event::~Event

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.h, строка 27 · prototype

```
Event::~Event(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992224)

<a id="sym-992232"></a>

## Event::Reset

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.h, строка 30 · prototype

```
void Event::Reset(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992225)

Комментарий исходника

```
Resets the event.
```

<a id="sym-992233"></a>

## Event::Signal

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.h, строка 33 · prototype

```
void Event::Signal(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992226)

Комментарий исходника

```
Signals the event.
```

<a id="sym-992234"></a>

## Event::Wait

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.h, строка 36 · prototype

```
bool Event::Wait(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992227)

Комментарий исходника

```
Waits until the event becomes signaled, blocking.
```

<a id="sym-992235"></a>

## Event::WaitTimeout

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.h, строка 40 · prototype

```
bool Event::WaitTimeout(unsigned int milliSeconds)
```

[Разбор связанной реализации](symbols-0993.md#sym-992228)

Комментарий исходника

```
Waits until the event becomes signaled, blocking until the timeout is reached.
Returns whether the event was signaled.
```

<a id="sym-992236"></a>

## Event::TryWait

Source/Developer/Windows/LiveCoding/Private/External/LC_Event.h, строка 43 · prototype

```
bool Event::TryWait(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992229)

Комментарий исходника

```
Returns whether the event was signaled, non-blocking.
```

<a id="sym-992237"></a>

## _DllMainCRTStartup

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 17 · prototype

```
BOOL WINAPI _DllMainCRTStartup(HINSTANCE const instance,DWORD const reason,LPVOID const reserved)
```

Комментарий исходника

```
this is the default DLL entry point, taken from the CRT. we don't need it, but can extract its signature.
```

<a id="sym-992238"></a>

## detail::SortSectionByAscendingRVA

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 26 · function

```
bool detail::SortSectionByAscendingRVA(const executable::ImageSection & lhs,const executable::ImageSection & rhs)
```

Результат определяет оператор < для левого операнда lhs.rva и правого операнда rhs.rva.

AST · строки 26–29

```
28 Возвращает lhs.rva < rhs.rva
```

<a id="sym-992239"></a>

## detail::GetNtHeader

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 32 · function

```
const IMAGE_NT_HEADERS * detail::GetNtHeader(const executable::Image * image)
```

AST · строки 32–52

```
34 Объявляет — const void* base = Filesystem::GetMemoryMappedFileData(image);
37 Объявляет — const IMAGE_DOS_HEADER* dosHeader = static_cast<const IMAGE_DOS_HEADER*>(base);
38 Если (dosHeader->e_magic != IMAGE_DOS_SIGNATURE)
40   Вызывает LC_ERROR_USER("%s", "Image has unknown file format")
41   Возвращает nullptr
44 Объявляет — const IMAGE_NT_HEADERS* ntHeader = pointer::Offset<const IMAGE_NT_HEADERS*>(dosHeader, dosHeader->e_lfanew);
45 Если (ntHeader->Signature != IMAGE_NT_SIGNATURE)
47   Вызывает LC_ERROR_USER("%s", "Invalid .exe file")
48   Возвращает nullptr
51 Возвращает ntHeader
```

<a id="sym-992240"></a>

## detail::GetNtHeader

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 55 · function

```
IMAGE_NT_HEADERS * detail::GetNtHeader(executable::Image * image)
```

AST · строки 55–58

```
57 Возвращает const_cast<IMAGE_NT_HEADERS*>(GetNtHeader(const_cast<const executable::Image*>(image)))
```

<a id="sym-992241"></a>

## detail::GetSectionHeader

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 61 · function

```
const IMAGE_SECTION_HEADER * detail::GetSectionHeader(const IMAGE_NT_HEADERS * ntHeader)
```

Возвращает результат IMAGE_FIRST_SECTION с аргументами ntHeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает IMAGE_FIRST_SECTION(ntHeader)
```

<a id="sym-992242"></a>

## executable::GetEntryPointRva

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 68 · function

```
uint32_t executable::GetEntryPointRva(const Image * image)
```

AST · строки 68–77

```
70 Объявляет — const IMAGE_NT_HEADERS* ntHeader = detail::GetNtHeader(image);
71 Если (!ntHeader)
73   Возвращает 0u
76 Возвращает ntHeader->OptionalHeader.AddressOfEntryPoint
```

<a id="sym-992243"></a>

## executable::GetPreferredBase

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 80 · function

```
executable::PreferredBase executable::GetPreferredBase(const Image * image)
```

AST · строки 80–89

```
82 Объявляет — const IMAGE_NT_HEADERS* ntHeader = detail::GetNtHeader(image);
83 Если (!ntHeader)
85   Возвращает 0ull
88 Возвращает ntHeader->OptionalHeader.ImageBase
```

<a id="sym-992244"></a>

## executable::GetHeader

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 92 · function

```
executable::Header executable::GetHeader(const Image * image)
```

AST · строки 92–102

```
94 Объявляет — const IMAGE_NT_HEADERS* ntHeader = detail::GetNtHeader(image);
95 Если (!ntHeader)
97   Возвращает executable::Header {}
100 Объявляет — const uint64_t sizeOnDisk = Filesystem::GetMemoryMappedFileSizeOnDisk(image);
101 Возвращает executable::Header { sizeOnDisk, ntHeader->FileHeader, ntHeader->OptionalHeader }
```

<a id="sym-992245"></a>

## executable::IsValidHeader

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 105 · function

```
bool executable::IsValidHeader(const Header & header)
```

Результат определяет оператор != для левого операнда header.imageHeader.NumberOfSections и правого операнда 0.

AST · строки 105–108

```
107 Возвращает header.imageHeader.NumberOfSections != 0
```

<a id="sym-992246"></a>

## executable::GetSize

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 111 · function

```
uint32_t executable::GetSize(const Image * image)
```

AST · строки 111–120

```
113 Объявляет — const IMAGE_NT_HEADERS* ntHeader = detail::GetNtHeader(image);
114 Если (!ntHeader)
116   Возвращает 0ull
119 Возвращает ntHeader->OptionalHeader.SizeOfImage
```

<a id="sym-992247"></a>

## executable::RvaToFileOffset

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 123 · function

```
uint32_t executable::RvaToFileOffset(const ImageSectionDB * database,uint32_t rva)
```

AST · строки 123–148

```
125 Вызывает LC_ASSERT(rva != 0u, "RVA cannot be mapped to image.")
127 Объявляет — const size_t count = database->sections.size();
128 Цикл — for (size_t i = 0u; i < count; ++i)
130   Объявляет — const ImageSection& section = database->sections[i];
131   Если ((rva >= section.rva) && (rva < section.rva + section.size))
133     Объявляет — const uint32_t sectionOffset = rva - section.rva;
134     Если (sectionOffset >= section.rawDataSize)
139       Возвращает 0u
142     Возвращает section.rawDataRva + sectionOffset
146 Вызывает LC_ERROR_DEV("Cannot map RVA 0x%X to executable image file offset", rva)
147 Возвращает 0u
```

<a id="sym-992248"></a>

## executable::ReadFromFileOffset

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 151 · function

```
void executable::ReadFromFileOffset(const Image * image,uint32_t offset,void * destination,size_t byteCount)
```

AST · строки 151–155

```
153 Объявляет — const void* address = pointer::Offset<const void*>(Filesystem::GetMemoryMappedFileData(image), offset);
154 Вызывает memcpy(destination, address, byteCount)
```

<a id="sym-992249"></a>

## executable::WriteToFileOffset

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 158 · function

```
void executable::WriteToFileOffset(Image * image,uint32_t offset,const void * source,size_t byteCount)
```

AST · строки 158–162

```
160 Объявляет — void* address = pointer::Offset<void*>(Filesystem::GetMemoryMappedFileData(image), offset);
161 Вызывает memcpy(address, source, byteCount)
```

<a id="sym-992250"></a>

## executable::OpenImage

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 165 · function

```
executable::Image * executable::OpenImage(const wchar_t * filename,Filesystem::OpenMode::Enum openMode)
```

Возвращает результат Filesystem::OpenMemoryMappedFile с аргументами filename, openMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает Filesystem::OpenMemoryMappedFile(filename, openMode)
```

<a id="sym-992251"></a>

## executable::CloseImage

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 171 · function

```
void executable::CloseImage(Image * & image)
```

Передаёт управление Filesystem::CloseMemoryMappedFile с аргументами image. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает Filesystem::CloseMemoryMappedFile(image)
```

<a id="sym-992252"></a>

## executable::RebaseImage

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 177 · function

```
void executable::RebaseImage(Image * image,PreferredBase preferredBase)
```

AST · строки 177–266

```
179 Объявляет — void* base = Filesystem::GetMemoryMappedFileData(image);
181 Объявляет — IMAGE_NT_HEADERS* ntHeader = detail::GetNtHeader(image);
182 Если (!ntHeader)
184   Завершает вызов без значения
187 Объявляет — const IMAGE_SECTION_HEADER* sectionHeader = detail::GetSectionHeader(ntHeader);
188 Если (!sectionHeader)
190   Завершает вызов без значения
193 Объявляет — ImageSectionDB* database = GatherImageSectionDB(image);
198 Объявляет — const int64_t baseDelta = static_cast<int64_t>(preferredBase - ntHeader->OptionalHeader.ImageBase);
201 Записывает в ntHeader->OptionalHeader.ImageBase значение preferredBase
204 Объявляет — const DWORD relocSectionSize = ntHeader->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_BASERELOC].Size;
205 Если (relocSectionSize != 0u)
208   Объявляет — const DWORD baseRelocationOffset = RvaToFileOffset(database, ntHeader->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_BASERELOC].VirtualAddress);
209   Объявляет — const IMAGE_BASE_RELOCATION* baseRelocations = pointer::Offset<const IMAGE_BASE_RELOCATION*>(base, baseRelocationOffset);
211   Объявляет — DWORD blockSizeLeft = relocSectionSize;
212   Цикл с условием — while (blockSizeLeft > 0u)
214     Объявляет — const DWORD pageRVA = baseRelocations->VirtualAddress;
215     Объявляет — const DWORD blockSize = baseRelocations->SizeOfBlock;
216     Объявляет — const DWORD blockOffset = RvaToFileOffset(database, pageRVA);
220     Объявляет — const DWORD numberOfEntriesInThisBlock = (blockSize - sizeof(IMAGE_BASE_RELOCATION)) / sizeof(WORD);
221     Объявляет — const WORD* entries = pointer::Offset<const WORD*>(baseRelocations, sizeof(IMAGE_BASE_RELOCATION));
222     Цикл — for (DWORD i = 0u; i < numberOfEntriesInThisBlock; ++i)
226       Объявляет — const WORD low12BitMask = 0x0FFF;
227       Объявляет — const WORD type = static_cast<WORD>(entries[i] >> 12u);
228       Объявляет — const WORD offset = static_cast<WORD>(entries[i] & low12BitMask);
243       Если (type == IMAGE_REL_BASED_ABSOLUTE)
245         Переходит к следующей итерации — continue;
247       Иначе
247         Если (type == IMAGE_REL_BASED_HIGHLOW)
249           Объявляет — uint32_t* relocation = pointer::Offset<uint32_t*>(base, blockOffset + offset);
250           Обновляет *relocation операцией += с static_cast<uint32_t>(baseDelta)
252         Иначе
252           Если (type == IMAGE_REL_BASED_DIR64)
254             Объявляет — uint64_t* relocation = pointer::Offset<uint64_t*>(base, blockOffset + offset);
255             Обновляет *relocation операцией += с static_cast<uint64_t>(baseDelta)
259     Записывает в baseRelocations значение pointer::Offset<const IMAGE_BASE_RELOCATION*>(baseRelocations, baseRelocations->SizeOfBlock)
260     Вызывает LC_ASSERT(blockSizeLeft >= blockSize, "Underflow while reading image relocations")
261     Обновляет blockSizeLeft операцией -= с blockSize
265 Вызывает DestroyImageSectionDB(database)
```

<a id="sym-992253"></a>

## executable::GatherImageSectionDB

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 269 · function

```
executable::ImageSectionDB * executable::GatherImageSectionDB(const Image * image)
```

AST · строки 269–296

```
271 Объявляет — const IMAGE_NT_HEADERS* ntHeader = detail::GetNtHeader(image);
272 Если (!ntHeader)
274   Возвращает nullptr
277 Объявляет — const IMAGE_SECTION_HEADER* sectionHeader = detail::GetSectionHeader(ntHeader);
278 Если (!sectionHeader)
280   Возвращает nullptr
283 Объявляет — ImageSectionDB* database = new ImageSectionDB;
284 Объявляет — const size_t sectionCount = ntHeader->FileHeader.NumberOfSections;
285 Вызывает database->sections.reserve(sectionCount)
287 Цикл — for (size_t i = 0u; i < sectionCount; ++i)
289   Вызывает database->sections.emplace_back(ImageSection { sectionHeader->VirtualAddress, sectionHeader->Misc.VirtualSize, sectionHeader->PointerToRawData, sectionHeader->SizeOfRawData })
290   Операция — ++sectionHeader
293 Вызывает std::sort(database->sections.begin(), database->sections.end(), &detail::SortSectionByAscendingRVA)
295 Возвращает database
```

<a id="sym-992254"></a>

## executable::DestroyImageSectionDB

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 299 · function

```
void executable::DestroyImageSectionDB(ImageSectionDB * database)
```

AST · строки 299–302

```
301 Операция — delete database
```

<a id="sym-992255"></a>

## executable::GatherImportModuleDB

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 305 · function

```
executable::ImportModuleDB * executable::GatherImportModuleDB(const Image * image,const ImageSectionDB * imageSections)
```

AST · строки 305–352

```
307 Объявляет — const IMAGE_NT_HEADERS* ntHeader = detail::GetNtHeader(image);
308 Если (!ntHeader)
310   Возвращает nullptr
313 Объявляет — const IMAGE_SECTION_HEADER* sectionHeader = detail::GetSectionHeader(ntHeader);
314 Если (!sectionHeader)
316   Возвращает nullptr
319 Объявляет — ImportModuleDB* database = new ImportModuleDB;
322 Объявляет — const size_t count = ntHeader->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT].Size / sizeof(IMAGE_IMPORT_DESCRIPTOR);
323 Если (count == 0u)
326   Возвращает database
329 Объявляет — const DWORD baseImportModule = RvaToFileOffset(imageSections, ntHeader->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT].VirtualAddress);
330 Если (baseImportModule == 0u)
333   Возвращает database
336 Вызывает database->modules.reserve(count)
338 Объявляет — const IMAGE_IMPORT_DESCRIPTOR* importModules = pointer::Offset<const IMAGE_IMPORT_DESCRIPTOR*>(Filesystem::GetMemoryMappedFileData(image), baseImportModule);
339 Цикл с условием — while (importModules->Name != 0)
341   Объявляет — const DWORD fileOffset = RvaToFileOffset(imageSections, importModules->Name);
342   Объявляет — const char* importModuleName = pointer::Offset<const char*>(Filesystem::GetMemoryMappedFileData(image), fileOffset);
344   Объявляет — ImportModule module;
345   Вызывает strcpy_s(module.path, importModuleName)
346   Вызывает database->modules.emplace_back(module)
348   Операция — ++importModules
351 Возвращает database
```

<a id="sym-992256"></a>

## executable::DestroyImportModuleDB

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 355 · function

```
void executable::DestroyImportModuleDB(ImportModuleDB * database)
```

AST · строки 355–358

```
357 Операция — delete database
```

<a id="sym-992257"></a>

## executable::GatherPdbInfo

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 361 · function

```
executable::PdbInfo * executable::GatherPdbInfo(const Image * image,const ImageSectionDB * imageSections)
```

AST · строки 361–423

```
363 Объявляет — const IMAGE_NT_HEADERS* ntHeader = detail::GetNtHeader(image);
364 Если (!ntHeader)
366   Возвращает nullptr
369 Объявляет — const IMAGE_SECTION_HEADER* sectionHeader = detail::GetSectionHeader(ntHeader);
370 Если (!sectionHeader)
372   Возвращает nullptr
376 Объявляет — const size_t count = ntHeader->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_DEBUG].Size / sizeof(IMAGE_DEBUG_DIRECTORY);
377 Если (count == 0u)
380   Возвращает nullptr
383 Объявляет — const DWORD baseDebugDirectory = RvaToFileOffset(imageSections, ntHeader->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_DEBUG].VirtualAddress);
384 Если (baseDebugDirectory == 0u)
387   Возвращает nullptr
390 Объявляет — const IMAGE_DEBUG_DIRECTORY* debugDirectory = pointer::Offset<const IMAGE_DEBUG_DIRECTORY*>(Filesystem::GetMemoryMappedFileData(image), baseDebugDirectory);
391 Цикл — for (size_t i=0u; i < count; ++i)
394   Если (debugDirectory->Type == IMAGE_DEBUG_TYPE_CODEVIEW)
398     Операция — struct PDB70Header { DWORD signature; // 'RSDS' GUID guid; DWORD age; }
405     Объявляет — const DWORD RSDS = 0x53445352u;
406     Объявляет — const PDB70Header* pdbHeader = pointer::Offset<const PDB70Header*>(Filesystem::GetMemoryMappedFileData(image), debugDirectory->PointerToRawData);
407     Если (pdbHeader->signature == RSDS)
410       Объявляет — const char* pdbPath = pointer::Offset<const char*>(pdbHeader, sizeof(PDB70Header));
412       Объявляет — PdbInfo* pdbInfo = new PdbInfo;
413       Записывает в pdbInfo->guid значение pdbHeader->guid
414       Записывает в pdbInfo->age значение pdbHeader->age
415       Вызывает strcpy_s(pdbInfo->path, pdbPath)
417       Возвращает pdbInfo
422 Возвращает nullptr
```

<a id="sym-992258"></a>

## executable::DestroyPdbInfo

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 426 · function

```
void executable::DestroyPdbInfo(PdbInfo * pdbInfo)
```

AST · строки 426–429

```
428 Операция — delete pdbInfo
```

<a id="sym-992259"></a>

## executable::CallDllEntryPoint

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.cpp, строка 432 · function

```
void executable::CallDllEntryPoint(void * moduleBase,uint32_t entryPointRva)
```

AST · строки 432–438

```
434 Операция — typedef decltype(_DllMainCRTStartup) DllEntryPoint;
436 Объявляет — DllEntryPoint* entryPoint = pointer::Offset<DllEntryPoint*>(moduleBase, entryPointRva);
437 Вызывает entryPoint(static_cast<HINSTANCE>(moduleBase), DLL_PROCESS_ATTACH, NULL)
```

<a id="sym-992260"></a>

## executable::OpenImage

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 66 · prototype

```
Image * executable::OpenImage(const wchar_t * filename,Filesystem::OpenMode::Enum openMode)
```

[Разбор связанной реализации](symbols-0993.md#sym-992250)

<a id="sym-992261"></a>

## executable::CloseImage

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 67 · prototype

```
void executable::CloseImage(Image * & image)
```

[Разбор связанной реализации](symbols-0993.md#sym-992251)

<a id="sym-992262"></a>

## executable::RebaseImage

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 69 · prototype

```
void executable::RebaseImage(Image * image,PreferredBase preferredBase)
```

[Разбор связанной реализации](symbols-0993.md#sym-992252)

<a id="sym-992263"></a>

## executable::GatherImageSectionDB

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 72 · prototype

```
ImageSectionDB * executable::GatherImageSectionDB(const Image * image)
```

[Разбор связанной реализации](symbols-0993.md#sym-992253)

<a id="sym-992264"></a>

## executable::DestroyImageSectionDB

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 73 · prototype

```
void executable::DestroyImageSectionDB(ImageSectionDB * database)
```

[Разбор связанной реализации](symbols-0993.md#sym-992254)

<a id="sym-992265"></a>

## executable::GatherImportModuleDB

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 75 · prototype

```
ImportModuleDB * executable::GatherImportModuleDB(const Image * image,const ImageSectionDB * imageSections)
```

[Разбор связанной реализации](symbols-0993.md#sym-992255)

<a id="sym-992266"></a>

## executable::DestroyImportModuleDB

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 76 · prototype

```
void executable::DestroyImportModuleDB(ImportModuleDB * database)
```

[Разбор связанной реализации](symbols-0993.md#sym-992256)

<a id="sym-992267"></a>

## executable::GatherPdbInfo

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 79 · prototype

```
PdbInfo * executable::GatherPdbInfo(const Image * image,const ImageSectionDB * imageSections)
```

[Разбор связанной реализации](symbols-0993.md#sym-992257)

Комментарий исходника

```
reads the PDB info stored in the image's debug directories (if available)
```

<a id="sym-992268"></a>

## executable::DestroyPdbInfo

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 80 · prototype

```
void executable::DestroyPdbInfo(PdbInfo * pdbInfo)
```

[Разбор связанной реализации](symbols-0993.md#sym-992258)

<a id="sym-992269"></a>

## executable::GetEntryPointRva

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 85 · prototype

```
uint32_t executable::GetEntryPointRva(const Image * image)
```

[Разбор связанной реализации](symbols-0993.md#sym-992242)

Комментарий исходника

```
returns the RVA of the entry point of the image when loaded into memory
```

<a id="sym-992270"></a>

## executable::GetPreferredBase

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 88 · prototype

```
PreferredBase executable::GetPreferredBase(const Image * image)
```

[Разбор связанной реализации](symbols-0993.md#sym-992243)

Комментарий исходника

```
returns the preferred address at which the image is to be loaded into memory
```

<a id="sym-992271"></a>

## executable::GetHeader

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 91 · prototype

```
Header executable::GetHeader(const Image * image)
```

[Разбор связанной реализации](symbols-0993.md#sym-992244)

Комментарий исходника

```
returns the image's header
```

<a id="sym-992272"></a>

## executable::IsValidHeader

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 94 · prototype

```
bool executable::IsValidHeader(const Header & header)
```

[Разбор связанной реализации](symbols-0993.md#sym-992245)

Комментарий исходника

```
checks whether a header is valid
```

<a id="sym-992273"></a>

## executable::GetSize

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 97 · prototype

```
uint32_t executable::GetSize(const Image * image)
```

[Разбор связанной реализации](symbols-0993.md#sym-992246)

Комментарий исходника

```
returns the size of the image when loaded into memory
```

<a id="sym-992274"></a>

## executable::RvaToFileOffset

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 100 · prototype

```
uint32_t executable::RvaToFileOffset(const ImageSectionDB * database,uint32_t rva)
```

[Разбор связанной реализации](symbols-0993.md#sym-992247)

Комментарий исходника

```
helper functions
```

<a id="sym-992275"></a>

## executable::ReadFromFileOffset

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 102 · prototype

```
void executable::ReadFromFileOffset(const Image * file,uint32_t offset,void * destination,size_t byteCount)
```

[Разбор связанной реализации](symbols-0993.md#sym-992248)

<a id="sym-992276"></a>

## executable::WriteToFileOffset

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 103 · prototype

```
void executable::WriteToFileOffset(Image * file,uint32_t offset,const void * source,size_t byteCount)
```

[Разбор связанной реализации](symbols-0993.md#sym-992249)

<a id="sym-992277"></a>

## executable::ReadFromImage

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 108 · function

```
T executable::ReadFromImage(const Image * image,const ImageSectionDB * database,uint32_t rva)
```

AST · строки 108–119

```
110 Объявляет — const uint32_t fileOffset = RvaToFileOffset(database, rva);
111 Если (fileOffset == 0u)
114   Возвращает T(0)
117 Объявляет — const T* address = pointer::Offset<const T*>(Filesystem::GetMemoryMappedFileData(image), fileOffset);
118 Возвращает *address
```

<a id="sym-992278"></a>

## executable::CallDllEntryPoint

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 121 · prototype

```
void executable::CallDllEntryPoint(void * moduleBase,uint32_t entryPointRva)
```

[Разбор связанной реализации](symbols-0993.md#sym-992259)

<a id="sym-992279"></a>

## std::hash::operator ()

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 131 · function

```
std::size_t std::hash::operator ()(const executable::Header & header) const
```

AST · строки 131–137

```
133 Объявляет — const uint32_t hash1 = Hashing::Hash32(&header.imageHeader, sizeof(executable::Header::imageHeader), 0u);
134 Объявляет — const uint32_t hash2 = Hashing::Hash32(&header.optionalHeader, sizeof(executable::Header::optionalHeader), hash1);
136 Возвращает hash2
```

<a id="sym-992280"></a>

## std::equal_to::operator ()

Source/Developer/Windows/LiveCoding/Private/External/LC_Executable.h, строка 143 · function

```
bool std::equal_to::operator ()(const executable::Header & lhs,const executable::Header & rhs) const
```

AST · строки 143–162

```
146 Если (lhs.sizeOnDisk != rhs.sizeOnDisk)
148   Возвращает false
151 Иначе
151   Если (::memcmp(&lhs.imageHeader, &rhs.imageHeader, sizeof(executable::Header::imageHeader)) != 0)
153     Возвращает false
156   Иначе
156     Если (::memcmp(&lhs.optionalHeader, &rhs.optionalHeader, sizeof(executable::Header::optionalHeader)) != 0)
158       Возвращает false
161 Возвращает true
```

<a id="sym-992281"></a>

## FixedSizeString::FixedSizeString

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 19 · function

```
FixedSizeString::FixedSizeString(void)
```

AST · строки 19–23

```
20 Инициализирует — : m_length(0u)
22 Записывает в m_data[0] значение '\0'
```

<a id="sym-992282"></a>

## FixedSizeString::FixedSizeString

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 27 · function

```
FixedSizeString::FixedSizeString(const T * other)
```

AST · строки 27–31

```
28 Инициализирует — : m_length(static_cast<unsigned int>(string::GetLength(other)))
30 Вызывает memcpy(m_data, other, sizeof(T)*(m_length + 1u))
```

<a id="sym-992283"></a>

## FixedSizeString::FixedSizeString

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 35 · function

```
FixedSizeString::FixedSizeString(const FixedSizeString<T,N> & other)
```

AST · строки 35–39

```
36 Инициализирует — : m_length(other.m_length)
38 Вызывает memcpy(m_data, other.m_data, sizeof(T)*(other.m_length + 1u))
```

<a id="sym-992284"></a>

## FixedSizeString::FixedSizeString

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 43 · function

```
FixedSizeString::FixedSizeString(const T * other,unsigned int length)
```

AST · строки 43–48

```
44 Инициализирует — : m_length(length)
46 Вызывает memcpy(m_data, other, sizeof(T)*length)
47 Записывает в m_data[length] значение '\0'
```

<a id="sym-992285"></a>

## FixedSizeString::operator =

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 52 · function

```
FixedSizeString<T,N> & FixedSizeString::operator =(const FixedSizeString<T,N> & other)
```

Границы Ctags · строки 52–61

```
54 Если (this != &other)
56   Вызывает memcpy(m_data, other.m_data, sizeof(T)*(other.m_length + 1u))
57   Записывает в m_length значение other.m_length
60 Возвращает *this
```

<a id="sym-992286"></a>

## FixedSizeString::operator =

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 65 · function

```
FixedSizeString<T,N> & FixedSizeString::operator =(const T * other)
```

Границы Ctags · строки 65–72

```
67 Объявляет — const size_t length = string::GetLength(other);
68 Вызывает memcpy(m_data, other, sizeof(T)*(length + 1u))
69 Записывает в m_length значение static_cast<unsigned int>(length)
71 Возвращает *this
```

<a id="sym-992287"></a>

## FixedSizeString::operator +=

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 76 · function

```
FixedSizeString<T,N> & FixedSizeString::operator +=(const FixedSizeString<T,N> & other)
```

Границы Ctags · строки 76–82

```
78 Вызывает memcpy(m_data + m_length, other.m_data, sizeof(T)*(other.m_length + 1u))
79 Обновляет m_length операцией += с other.m_length
81 Возвращает *this
```

<a id="sym-992288"></a>

## FixedSizeString::operator +=

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 86 · function

```
FixedSizeString<T,N> & FixedSizeString::operator +=(const T * other)
```

Границы Ctags · строки 86–93

```
88 Объявляет — const size_t length = string::GetLength(other);
89 Вызывает memcpy(m_data + m_length, other, sizeof(T)*(length + 1u))
90 Обновляет m_length операцией += с static_cast<unsigned int>(length)
92 Возвращает *this
```

<a id="sym-992289"></a>

## FixedSizeString::ToLower

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 97 · function

```
FixedSizeString<T,N> FixedSizeString::ToLower(void) const
```

AST · строки 97–109

```
99 Объявляет — FixedSizeString<T, N> result;
100 Записывает в result.m_length значение m_length
102 Цикл — for (unsigned int i = 0u; i < m_length; ++i)
104   Записывает в result.m_data[i] значение string::ToLower(m_data[i])
106 Записывает в result.m_data[m_length] значение '\0'
108 Возвращает result
```

<a id="sym-992290"></a>

## FixedSizeString::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.cpp, строка 113 · function

```
FixedSizeString<T,N> FixedSizeString::ToUpper(void) const
```

AST · строки 113–125

```
115 Объявляет — FixedSizeString<T, N> result;
116 Записывает в result.m_length значение m_length
118 Цикл — for (unsigned int i = 0u; i < m_length; ++i)
120   Записывает в result.m_data[i] значение string::ToUpper(m_data[i])
122 Записывает в result.m_data[m_length] значение '\0'
124 Возвращает result
```

<a id="sym-992291"></a>

## FixedSizeString::FixedSizeString

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 18 · prototype

```
FixedSizeString::FixedSizeString(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992281)

<a id="sym-992292"></a>

## FixedSizeString::FixedSizeString

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 19 · prototype

```
FixedSizeString::FixedSizeString(const T * other)
```

[Разбор связанной реализации](symbols-0993.md#sym-992282)

<a id="sym-992293"></a>

## FixedSizeString::FixedSizeString

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 20 · prototype

```
FixedSizeString::FixedSizeString(const FixedSizeString<T,N> & other)
```

[Разбор связанной реализации](symbols-0993.md#sym-992283)

<a id="sym-992294"></a>

## FixedSizeString::FixedSizeString

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 21 · prototype

```
FixedSizeString::FixedSizeString(const T * other,unsigned int length)
```

[Разбор связанной реализации](symbols-0993.md#sym-992284)

<a id="sym-992295"></a>

## FixedSizeString::operator =

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 23 · prototype

```
FixedSizeString<T,N> & FixedSizeString::operator =(const FixedSizeString<T,N> & other)
```

[Разбор связанной реализации](symbols-0993.md#sym-992285)

<a id="sym-992296"></a>

## FixedSizeString::operator =

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 24 · prototype

```
FixedSizeString<T,N> & FixedSizeString::operator =(const T * other)
```

[Разбор связанной реализации](symbols-0993.md#sym-992286)

<a id="sym-992297"></a>

## FixedSizeString::operator +=

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 26 · prototype

```
FixedSizeString<T,N> & FixedSizeString::operator +=(const FixedSizeString<T,N> & other)
```

[Разбор связанной реализации](symbols-0993.md#sym-992287)

<a id="sym-992298"></a>

## FixedSizeString::operator +=

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 27 · prototype

```
FixedSizeString<T,N> & FixedSizeString::operator +=(const T * other)
```

[Разбор связанной реализации](symbols-0993.md#sym-992288)

<a id="sym-992299"></a>

## FixedSizeString::ToLower

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 29 · prototype

```
FixedSizeString<T,N> FixedSizeString::ToLower(void) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992289)

<a id="sym-992300"></a>

## FixedSizeString::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 30 · prototype

```
FixedSizeString<T,N> FixedSizeString::ToUpper(void) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992290)

<a id="sym-992301"></a>

## FixedSizeString::GetLength

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 32 · function

```
unsigned int FixedSizeString::GetLength(void) const
```

AST · строки 32–35

```
34 Возвращает m_length
```

<a id="sym-992302"></a>

## FixedSizeString::GetString

Source/Developer/Windows/LiveCoding/Private/External/LC_FixedSizeString.h, строка 37 · function

```
const T * FixedSizeString::GetString(void) const
```

AST · строки 37–40

```
39 Возвращает m_data
```

<a id="sym-992303"></a>

## Hashing::Hash32

Source/Developer/Windows/LiveCoding/Private/External/LC_Hashing.h, строка 15 · function

```
LC_ALWAYS_INLINE uint32_t Hashing::Hash32(const void * input,size_t length,uint32_t seed)
```

Возвращает результат XXH32 с аргументами input, length, seed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает XXH32(input, length, seed)
```

<a id="sym-992304"></a>

## HeartBeat::HeartBeat

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.cpp, строка 15 · function

```
HeartBeat::HeartBeat(const wchar_t * const processGroupName,Process::Id processId)
```

AST · строки 15–21

```
16 Инициализирует — : m_mutex(nullptr) , m_memory(nullptr)
19 Записывает в m_mutex значение new InterprocessMutex(primitiveNames::HeartBeatMutex(processGroupName, processId).c_str())
20 Записывает в m_memory значение Process::CreateNamedSharedMemory(primitiveNames::HeartBeatNamedSharedMemory(processGroupName, processId).c_str(), 4096u)
```

<a id="sym-992305"></a>

## HeartBeat::~HeartBeat

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.cpp, строка 24 · function

```
HeartBeat::~HeartBeat(void)
```

AST · строки 24–28

```
26 Вызывает Process::DestroyNamedSharedMemory(m_memory)
27 Операция — delete m_mutex
```

<a id="sym-992306"></a>

## HeartBeat::Store

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.cpp, строка 31 · function

```
void HeartBeat::Store(void)
```

AST · строки 31–37

```
33 Объявляет — const uint64_t currentTime = utcTime::GetCurrent();
35 Объявляет — InterprocessMutex::ScopedLock lock(m_mutex);
36 Вызывает Process::WriteNamedSharedMemory(m_memory, currentTime)
```

<a id="sym-992307"></a>

## HeartBeat::ReadBeatDelta

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.cpp, строка 40 · function

```
uint64_t HeartBeat::ReadBeatDelta(void) const
```

AST · строки 40–53

```
42 Объявляет — const uint64_t currentTime = utcTime::GetCurrent();
43 Объявляет — const uint64_t heartBeat = ReadBeat();
45 Если (currentTime >= heartBeat)
47   Возвращает currentTime - heartBeat
49 Иначе
51   Возвращает heartBeat - currentTime
```

<a id="sym-992308"></a>

## HeartBeat::ReadBeat

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.cpp, строка 56 · function

```
uint64_t HeartBeat::ReadBeat(void) const
```

AST · строки 56–60

```
58 Объявляет — InterprocessMutex::ScopedLock lock(m_mutex);
59 Возвращает Process::ReadNamedSharedMemory<uint64_t>(m_memory)
```

<a id="sym-992309"></a>

## HeartBeat::HeartBeat

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.h, строка 21 · prototype

```
HeartBeat::HeartBeat(const wchar_t * const processGroupName,Process::Id processId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992304)

<a id="sym-992310"></a>

## HeartBeat::~HeartBeat

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.h, строка 22 · prototype

```
HeartBeat::~HeartBeat(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992305)

<a id="sym-992311"></a>

## HeartBeat::Store

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.h, строка 25 · prototype

```
void HeartBeat::Store(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992306)

Комментарий исходника

```
stores the current UTC time as heart beat
```

<a id="sym-992312"></a>

## HeartBeat::ReadBeatDelta

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.h, строка 28 · prototype

```
uint64_t HeartBeat::ReadBeatDelta(void) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992307)

Комментарий исходника

```
reads the last stored heart beat and compares it against the current UTC time
```

<a id="sym-992313"></a>

## HeartBeat::ReadBeat

Source/Developer/Windows/LiveCoding/Private/External/LC_HeartBeat.h, строка 31 · prototype

```
uint64_t HeartBeat::ReadBeat(void) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992308)

<a id="sym-992314"></a>

## InterprocessMutex::InterprocessMutex

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.cpp, строка 14 · function

```
InterprocessMutex::InterprocessMutex(const wchar_t * name)
```

AST · строки 14–19

```
16 Инициализирует — : m_mutex(::CreateMutexW(NULL, Windows::FALSE, name))
18 Пустое тело функции.
```

<a id="sym-992315"></a>

## InterprocessMutex::~InterprocessMutex

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.cpp, строка 22 · function

```
InterprocessMutex::~InterprocessMutex(void)
```

AST · строки 22–25

```
24 Вызывает ::CloseHandle(m_mutex)
```

<a id="sym-992316"></a>

## InterprocessMutex::Lock

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.cpp, строка 28 · function

```
void InterprocessMutex::Lock(void)
```

AST · строки 28–53

```
30 Объявляет — const DWORD result = ::WaitForSingleObject(m_mutex, INFINITE);
31 Выбор ветви — switch (result)
33   Ветка WAIT_OBJECT_0
35     Выходит из ближайшего цикла или switch — break;
37   Ветка WAIT_TIMEOUT
39     Вызывает LC_ERROR_DEV("%s", "Mutex timed out.")
40     Выходит из ближайшего цикла или switch — break;
42   Ветка WAIT_ABANDONED
43     Вызывает LC_ERROR_DEV("%s", "Wait() was called on a stale mutex which was not released by the owning thread.")
44     Выходит из ближайшего цикла или switch — break;
46   Ветка WAIT_FAILED
47     Вызывает LC_ERROR_DEV("%s", "Failed to Wait() on a mutex.")
48     Выходит из ближайшего цикла или switch — break;
50   Ветка default
51     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-992317"></a>

## InterprocessMutex::Unlock

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.cpp, строка 56 · function

```
void InterprocessMutex::Unlock(void)
```

AST · строки 56–59

```
58 Вызывает ::ReleaseMutex(m_mutex)
```

<a id="sym-992318"></a>

## InterprocessMutex::InterprocessMutex

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 16 · prototype

```
InterprocessMutex::InterprocessMutex(const wchar_t * name)
```

[Разбор связанной реализации](symbols-0993.md#sym-992314)

<a id="sym-992319"></a>

## InterprocessMutex::~InterprocessMutex

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 17 · prototype

```
InterprocessMutex::~InterprocessMutex(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992315)

<a id="sym-992320"></a>

## InterprocessMutex::Lock

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 19 · prototype

```
void InterprocessMutex::Lock(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992316)

<a id="sym-992321"></a>

## InterprocessMutex::Unlock

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 20 · prototype

```
void InterprocessMutex::Unlock(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992317)

<a id="sym-992322"></a>

## InterprocessMutex::ScopedLock::ScopedLock

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 25 · function

```
InterprocessMutex::ScopedLock::ScopedLock(InterprocessMutex * mutex)
```

AST · строки 25–29

```
26 Инициализирует — : m_mutex(mutex)
28 Вызывает mutex->Lock()
```

<a id="sym-992323"></a>

## InterprocessMutex::ScopedLock::~ScopedLock

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 31 · function

```
InterprocessMutex::ScopedLock::~ScopedLock(void)
```

Передаёт управление m_mutex->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает m_mutex->Unlock()
```

<a id="sym-992324"></a>

## InterprocessMutex::ScopedLock::LC_DISABLE_COPY

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 37 · prototype

```
InterprocessMutex::ScopedLock::LC_DISABLE_COPY(ScopedLock)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-992325"></a>

## InterprocessMutex::ScopedLock::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 38 · prototype

```
InterprocessMutex::ScopedLock::LC_DISABLE_MOVE(ScopedLock)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-992326"></a>

## InterprocessMutex::ScopedLock::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 39 · prototype

```
InterprocessMutex::ScopedLock::LC_DISABLE_ASSIGNMENT(ScopedLock)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-992327"></a>

## InterprocessMutex::ScopedLock::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_InterprocessMutex.h, строка 40 · prototype

```
InterprocessMutex::ScopedLock::LC_DISABLE_MOVE_ASSIGNMENT(ScopedLock)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-992328"></a>

## __anon2dcafe290111::DefaultOutputHandler

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 43 · function

```
void __anon2dcafe290111::DefaultOutputHandler(Logging::Channel::Enum channel,Logging::Type::Enum type,const wchar_t * const Message)
```

AST · строки 43–58

```
45 Объявляет — FString MessageWithoutNewline = FString(Message).TrimEnd();
46 Выбор ветви — switch (type)
48   Ветка Logging::Type::LOG_WARNING
49     Вызывает UE_LOGF(LogLiveCoding, Warning, "%ls", *MessageWithoutNewline)
50     Выходит из ближайшего цикла или switch — break;
51   Ветка Logging::Type::LOG_ERROR
52     Вызывает UE_LOGF(LogLiveCoding, Error, "%ls", *MessageWithoutNewline)
53     Выходит из ближайшего цикла или switch — break;
54   Ветка default
55     Вызывает UE_LOGF(LogLiveCoding, Display, "%ls", *MessageWithoutNewline)
56     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-992329"></a>

## __anon2dcafe290111::IsChannelEnabled

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 67 · function

```
bool __anon2dcafe290111::IsChannelEnabled(Logging::Channel::Enum channel,Logging::Type::Enum type)
```

AST · строки 67–87

```
70 Если (type != Logging::Type::LOG_INFO)
72   Возвращает true
76 Выбор ветви — switch (channel)
78   Ветка Logging::Channel::USER
80     Возвращает true
82   Ветка default
84     Возвращает ChannelEnabled[channel]
```

<a id="sym-992330"></a>

## Logging::Indent::Indent

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 91 · function

```
Logging::Indent::Indent(Channel::Enum channel)
```

Передаёт управление IncrementIndentation с аргументами channel. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 91–95

```
94 Вызывает IncrementIndentation(channel)
```

<a id="sym-992331"></a>

## Logging::Indent::~Indent

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 98 · function

```
Logging::Indent::~Indent(void)
```

Передаёт управление DecrementIndentation с аргументами m_channel. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 98–101

```
100 Вызывает DecrementIndentation(m_channel)
```

<a id="sym-992332"></a>

## Logging::IncrementIndentation

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 104 · function

```
void Logging::IncrementIndentation(Channel::Enum channel)
```

Передаёт управление Atomic::IncrementConsistent с аргументами &g_indentationLevel[channel]. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Atomic::IncrementConsistent(&g_indentationLevel[channel])
```

<a id="sym-992333"></a>

## Logging::DecrementIndentation

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 110 · function

```
void Logging::DecrementIndentation(Channel::Enum channel)
```

Передаёт управление Atomic::DecrementConsistent с аргументами &g_indentationLevel[channel]. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Atomic::DecrementConsistent(&g_indentationLevel[channel])
```

<a id="sym-992334"></a>

## Logging::GetIndentation

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 116 · function

```
const char * Logging::GetIndentation(Logging::Channel::Enum channel)
```

AST · строки 116–125

```
118 Объявляет — int indent = g_indentationLevel[channel];
119 Если (indent >= MAX_INDENTATION_LEVELS)
121   Возвращает INDENTATION_STRINGS[MAX_INDENTATION_LEVELS - 1]
124 Возвращает INDENTATION_STRINGS[indent]
```

<a id="sym-992335"></a>

## Logging::LogNoFormat

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 128 · function

```
void Logging::LogNoFormat(const wchar_t * const buffer)
```

Передаёт управление OutputHandler с аргументами Logging::Channel::Enum::USER, Type::LOG_INFO, buffer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 128–133

```
131 Вызывает OutputHandler(Logging::Channel::Enum::USER, Type::LOG_INFO, buffer)
```

<a id="sym-992336"></a>

## Logging::LogNoFormat

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 136 · function

```
void Logging::LogNoFormat(const char * const buffer)
```

Границы Ctags · строки 136–141

```
139 Вызывает OutputHandler(Logging::Channel::Enum::DEV, Type::LOG_INFO, ANSI_TO_TCHAR(buffer))
```

<a id="sym-992337"></a>

## Logging::Log

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 144 · function

```
void Logging::Log(Channel::Enum channel,Type::Enum type,const char * const format,...)
```

AST · строки 144–162

```
146 Если (!IsChannelEnabled(channel, type))
148   Завершает вызов без значения
151 Объявляет — va_list argptr;
152 Вызывает va_start(argptr, format)
154 Записывает в char (&buffer)[PER_THREAD_BUFFER_SIZE] значение gtls_logBuffer
155 Вызывает _vsnprintf_s(buffer, _TRUNCATE, format, argptr)
158 Вызывает OutputHandler(channel, type, ANSI_TO_TCHAR(buffer))
161 Вызывает va_end(argptr)
```

<a id="sym-992338"></a>

## Logging::EnableChannel

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 165 · function

```
void Logging::EnableChannel(Channel::Enum channel,bool enabled)
```

AST · строки 165–169

```
167 Вызывает check(channel != Logging::Channel::USER || enabled)
168 Записывает в ChannelEnabled[(int)channel] значение enabled
```

<a id="sym-992339"></a>

## Logging::SetOutputHandler

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.cpp, строка 171 · function

```
void Logging::SetOutputHandler(Logging::OutputHandlerType handler)
```

AST · строки 171–181

```
173 Если (handler == nullptr)
175   Записывает в OutputHandler значение &DefaultOutputHandler
177 Иначе
179   Записывает в OutputHandler значение handler
```

<a id="sym-992340"></a>

## Logging::Indent::Indent

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 43 · prototype

```
Logging::Indent::Indent(Channel::Enum channel)
```

[Разбор связанной реализации](symbols-0993.md#sym-992330)

<a id="sym-992341"></a>

## Logging::Indent::~Indent

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 44 · prototype

```
Logging::Indent::~Indent(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992331)

<a id="sym-992342"></a>

## Logging::IncrementIndentation

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 50 · prototype

```
void Logging::IncrementIndentation(Channel::Enum channel)
```

[Разбор связанной реализации](symbols-0993.md#sym-992332)

<a id="sym-992343"></a>

## Logging::DecrementIndentation

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 51 · prototype

```
void Logging::DecrementIndentation(Channel::Enum channel)
```

[Разбор связанной реализации](symbols-0993.md#sym-992333)

<a id="sym-992344"></a>

## Logging::GetIndentation

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 52 · prototype

```
const char * Logging::GetIndentation(Channel::Enum channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-992345"></a>

## Logging::LogNoFormat

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 55 · prototype

```
void Logging::LogNoFormat(const T * const buffer)
```

Комментарий исходника

```
logs without any formatting.
```

<a id="sym-992346"></a>

## Logging::LogNoFormat

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 59 · prototype

```
void Logging::LogNoFormat(const wchar_t * const buffer)
```

[Разбор связанной реализации](symbols-0993.md#sym-992335)

Комментарий исходника

```
template specializations.
USER channel takes wchar_t*, DEV takes char*.
```

<a id="sym-992347"></a>

## Logging::LogNoFormat

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 60 · prototype

```
void Logging::LogNoFormat(const char * const buffer)
```

[Разбор связанной реализации](symbols-0993.md#sym-992336)

Комментарий исходника

```
template specializations.
USER channel takes wchar_t*, DEV takes char*.
```

<a id="sym-992348"></a>

## Logging::Log

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 62 · prototype

```
void Logging::Log(Channel::Enum channel,Type::Enum type,const char * const format,...)
```

[Разбор связанной реализации](symbols-0993.md#sym-992337)

<a id="sym-992349"></a>

## Logging::SetOutputHandler

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 66 · prototype

```
void Logging::SetOutputHandler(OutputHandlerType handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-992350"></a>

## Logging::EnableChannel

Source/Developer/Windows/LiveCoding/Private/External/LC_Logging.h, строка 70 · prototype

```
void Logging::EnableChannel(Channel::Enum channel,bool enabled)
```

[Разбор связанной реализации](symbols-0993.md#sym-992338)

Комментарий исходника

```
BEGIN EPIC MOD - Explicit API for log channels
```

<a id="sym-992351"></a>

## memory::ReleaseAndNull

Source/Developer/Windows/LiveCoding/Private/External/LC_Memory.h, строка 14 · function

```
void memory::ReleaseAndNull(T * & instance)
```

AST · строки 14–21

```
16 Если (instance)
18   Вызывает instance->Release()
19   Записывает в instance значение nullptr
```

<a id="sym-992352"></a>

## memory::DeleteAndNull

Source/Developer/Windows/LiveCoding/Private/External/LC_Memory.h, строка 25 · function

```
void memory::DeleteAndNull(T * & instance)
```

AST · строки 25–29

```
27 Операция — delete instance
28 Записывает в instance значение nullptr
```

<a id="sym-992353"></a>

## memory::DeleteAndNullArray

Source/Developer/Windows/LiveCoding/Private/External/LC_Memory.h, строка 33 · function

```
void memory::DeleteAndNullArray(T * & instance)
```

AST · строки 33–37

```
35 Операция — delete[] instance
36 Записывает в instance значение nullptr
```

<a id="sym-992354"></a>

## memory::Matches

Source/Developer/Windows/LiveCoding/Private/External/LC_Memory.h, строка 41 · function

```
bool memory::Matches(const T (& mem1)[N],const T (& mem2)[N])
```

AST · строки 41–52

```
43 Цикл — for (size_t i = 0u; i < N; ++i)
45   Если (mem1[i] != mem2[i])
47     Возвращает false
51 Возвращает true
```

<a id="sym-992355"></a>

## detail::GetDesiredAccess

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 17 · function

```
DWORD detail::GetDesiredAccess(Filesystem::OpenMode::Enum openMode)
```

AST · строки 17–29

```
19 Выбор ветви — switch (openMode)
21   Ветка Filesystem::OpenMode::READ
22     Возвращает GENERIC_READ
24   Ветка Filesystem::OpenMode::READ_WRITE
25     Возвращает GENERIC_READ | GENERIC_WRITE
28 Возвращает 0u
```

<a id="sym-992356"></a>

## detail::GetShareMode

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 32 · function

```
DWORD detail::GetShareMode(Filesystem::OpenMode::Enum openMode)
```

AST · строки 32–44

```
34 Выбор ветви — switch (openMode)
36   Ветка Filesystem::OpenMode::READ
37     Возвращает FILE_SHARE_READ
39   Ветка Filesystem::OpenMode::READ_WRITE
40     Возвращает FILE_SHARE_READ | FILE_SHARE_WRITE
43 Возвращает 0u
```

<a id="sym-992357"></a>

## detail::GetFileMappingPageProtection

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 47 · function

```
DWORD detail::GetFileMappingPageProtection(Filesystem::OpenMode::Enum openMode)
```

AST · строки 47–59

```
49 Выбор ветви — switch (openMode)
51   Ветка Filesystem::OpenMode::READ
52     Возвращает PAGE_READONLY
54   Ветка Filesystem::OpenMode::READ_WRITE
55     Возвращает PAGE_READWRITE
58 Возвращает 0u
```

<a id="sym-992358"></a>

## detail::GetFileMappingDesiredAccess

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 62 · function

```
DWORD detail::GetFileMappingDesiredAccess(Filesystem::OpenMode::Enum openMode)
```

AST · строки 62–74

```
64 Выбор ветви — switch (openMode)
66   Ветка Filesystem::OpenMode::READ
67     Возвращает FILE_MAP_READ
69   Ветка Filesystem::OpenMode::READ_WRITE
70     Возвращает FILE_MAP_READ | FILE_MAP_WRITE
73 Возвращает 0u
```

<a id="sym-992359"></a>

## Filesystem::MemoryMappedFile::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 87 · prototype

```
Filesystem::MemoryMappedFile::LC_DISABLE_ASSIGNMENT(MemoryMappedFile)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-992360"></a>

## Filesystem::OpenMemoryMappedFile

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 92 · function

```
Filesystem::MemoryMappedFile * Filesystem::OpenMemoryMappedFile(const wchar_t * path,OpenMode::Enum openMode,bool checkIfCompressed)
```

AST · строки 92–168

```
94 Объявляет — Path temp;
95 Записывает в path значение Devirtualize(path, temp)
97 Объявляет — HANDLE file = ::CreateFileW(path, detail::GetDesiredAccess(openMode), detail::GetShareMode(openMode), NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
98 Если (file == INVALID_HANDLE_VALUE)
100   Вызывает LC_ERROR_USER("Cannot open file %S. Error: 0x%X", path, ::GetLastError())
101   Возвращает nullptr
105 Объявляет — HANDLE fileMapping = ::CreateFileMappingW(file, NULL, detail::GetFileMappingPageProtection(openMode), 0, 0, NULL);
106 Если (fileMapping == NULL)
108   Вызывает LC_ERROR_USER("Cannot create mapped file %S. Error: 0x%X", path, ::GetLastError())
109   Вызывает ::CloseHandle(file)
110   Возвращает nullptr
113 Объявляет — void* baseAddress = ::MapViewOfFile(fileMapping, detail::GetFileMappingDesiredAccess(openMode), 0, 0, 0);
114 Если (baseAddress == NULL)
116   Вызывает LC_ERROR_USER("Cannot map file %S. Error: 0x%X", path, ::GetLastError())
117   Вызывает ::CloseHandle(fileMapping)
118   Вызывает ::CloseHandle(file)
119   Возвращает nullptr
122 Объявляет — uint64_t fileSize = 0;
124 Если (checkIfCompressed)
126   Объявляет — auto data = (const BYTE*)baseAddress;
127   Объявляет — static constexpr char UbaMagic[] = { 'U', 'B', 'A', 0x01 };
128   Если (memcmp(data, UbaMagic, sizeof(UbaMagic)) == 0)
130     Обновляет data операцией += с 24
131     Записывает в fileSize значение *(uint64_t*)data
132     Обновляет data операцией += с sizeof(uint64_t)
134     Объявляет — ::ULARGE_INTEGER integer = {};
135     Записывает в integer.QuadPart значение fileSize
136     Объявляет — HANDLE memoryMapping = ::CreateFileMappingW(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, integer.HighPart, integer.LowPart, NULL);
137     Если (memoryMapping == NULL)
139       Вызывает LC_ERROR_USER("Cannot create named shared memory. Error: 0x%X", ::GetLastError())
140       Возвращает nullptr
142     Объявляет — void* memoryView = ::MapViewOfFile(memoryMapping, FILE_MAP_ALL_ACCESS, 0, 0, fileSize);
144     Объявляет — BYTE* destMem = (BYTE*)memoryView;
145     Объявляет — uint64_t left = fileSize;
146     Цикл с условием — while (left)
148       Объявляет — uint32_t compressedBlockSize = *(uint32_t*)data;
149       Обновляет data операцией += с 4
150       Объявляет — uint32_t decompressedBlockSize = *(uint32_t*)data;
151       Обновляет data операцией += с 4
152       Объявляет — OO_SINTa decompLen = OodleLZ_Decompress(data, (OO_SINTa)compressedBlockSize, destMem, (OO_SINTa)decompressedBlockSize, OodleLZ_FuzzSafe_Yes, OodleLZ_CheckCRC_No, OodleLZ_Verbosity_None, NULL, 0, NULL, NULL, NULL, 0);
153       Обновляет data операцией += с compressedBlockSize
154       Обновляет destMem операцией += с decompressedBlockSize
155       Обновляет left операцией -= с decompressedBlockSize
158     Вызывает ::UnmapViewOfFile(baseAddress)
159     Вызывает ::CloseHandle(fileMapping)
161     Записывает в baseAddress значение memoryView
162     Записывает в fileMapping значение memoryMapping
167 Возвращает new MemoryMappedFile { file, fileMapping, baseAddress, fileSize }
```

<a id="sym-992361"></a>

## Filesystem::CloseMemoryMappedFile

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 171 · function

```
void Filesystem::CloseMemoryMappedFile(MemoryMappedFile * & file)
```

AST · строки 171–179

```
173 Вызывает ::UnmapViewOfFile(file->baseAddress)
174 Вызывает ::CloseHandle(file->fileMapping)
175 Вызывает ::CloseHandle(file->file)
177 Операция — delete file
178 Записывает в file значение nullptr
```

<a id="sym-992362"></a>

## Filesystem::GetMemoryMappedFileData

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 182 · function

```
void * Filesystem::GetMemoryMappedFileData(MemoryMappedFile * file)
```

AST · строки 182–185

```
184 Возвращает file->baseAddress
```

<a id="sym-992363"></a>

## Filesystem::GetMemoryMappedFileData

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 188 · function

```
const void * Filesystem::GetMemoryMappedFileData(const MemoryMappedFile * file)
```

AST · строки 188–191

```
190 Возвращает file->baseAddress
```

<a id="sym-992364"></a>

## Filesystem::GetMemoryMappedSize

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 193 · function

```
uint64_t Filesystem::GetMemoryMappedSize(const MemoryMappedFile * file)
```

AST · строки 193–199

```
195 Если (file->size)
196   Возвращает file->size
197 Иначе
198   Возвращает GetMemoryMappedFileSizeOnDisk(file)
```

<a id="sym-992365"></a>

## Filesystem::GetMemoryMappedFileSizeOnDisk

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.cpp, строка 201 · function

```
uint64_t Filesystem::GetMemoryMappedFileSizeOnDisk(const MemoryMappedFile * file)
```

AST · строки 201–211

```
203 Объявляет — ::BY_HANDLE_FILE_INFORMATION info = {};
204 Вызывает ::GetFileInformationByHandle(file->file, &info)
206 Объявляет — ::ULARGE_INTEGER integer = {};
207 Записывает в integer.LowPart значение info.nFileSizeLow
208 Записывает в integer.HighPart значение info.nFileSizeHigh
210 Возвращает static_cast<uint64_t>(integer.QuadPart)
```

<a id="sym-992366"></a>

## Filesystem::OpenMemoryMappedFile

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.h, строка 15 · prototype

```
MemoryMappedFile * Filesystem::OpenMemoryMappedFile(const wchar_t * path,OpenMode::Enum openMode,bool checkIfCompressed=false)
```

[Разбор связанной реализации](symbols-0993.md#sym-992360)

<a id="sym-992367"></a>

## Filesystem::CloseMemoryMappedFile

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.h, строка 16 · prototype

```
void Filesystem::CloseMemoryMappedFile(MemoryMappedFile * & file)
```

[Разбор связанной реализации](symbols-0993.md#sym-992361)

<a id="sym-992368"></a>

## Filesystem::GetMemoryMappedFileData

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.h, строка 18 · prototype

```
void * Filesystem::GetMemoryMappedFileData(MemoryMappedFile * file)
```

[Разбор связанной реализации](symbols-0993.md#sym-992362)

<a id="sym-992369"></a>

## Filesystem::GetMemoryMappedFileData

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.h, строка 19 · prototype

```
const void * Filesystem::GetMemoryMappedFileData(const MemoryMappedFile * file)
```

[Разбор связанной реализации](symbols-0993.md#sym-992363)

<a id="sym-992370"></a>

## Filesystem::GetMemoryMappedSize

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.h, строка 21 · prototype

```
uint64_t Filesystem::GetMemoryMappedSize(const MemoryMappedFile * file)
```

[Разбор связанной реализации](symbols-0993.md#sym-992364)

<a id="sym-992371"></a>

## Filesystem::GetMemoryMappedFileSizeOnDisk

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryMappedFile.h, строка 22 · prototype

```
uint64_t Filesystem::GetMemoryMappedFileSizeOnDisk(const MemoryMappedFile * file)
```

[Разбор связанной реализации](symbols-0993.md#sym-992365)

<a id="sym-992372"></a>

## memoryStream::Reader::Reader

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.cpp, строка 15 · function

```
memoryStream::Reader::Reader(const void * data,size_t capacity)
```

Границы Ctags · строки 15–20

```
19 Пустое тело функции.
```

<a id="sym-992373"></a>

## memoryStream::Reader::Read

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.cpp, строка 23 · function

```
void memoryStream::Reader::Read(void * data,size_t size)
```

Границы Ctags · строки 23–29

```
25 Вызывает LC_ASSERT(m_offset + size <= m_capacity, "Not enough data left to read.")
27 Вызывает memcpy(data, pointer::Offset<const void*>(m_data, m_offset), size)
28 Обновляет m_offset операцией += с size
```

<a id="sym-992374"></a>

## memoryStream::Reader::Seek

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.cpp, строка 32 · function

```
void memoryStream::Reader::Seek(size_t offset)
```

Выполняет присваивание m_offset из offset. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 32–35

```
34 Записывает в m_offset значение offset
```

<a id="sym-992375"></a>

## memoryStream::Writer::Writer

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.cpp, строка 38 · function

```
memoryStream::Writer::Writer(size_t capacity)
```

Границы Ctags · строки 38–43

```
42 Пустое тело функции.
```

<a id="sym-992376"></a>

## memoryStream::Writer::~Writer

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.cpp, строка 46 · function

```
memoryStream::Writer::~Writer(void)
```

Границы Ctags · строки 46–49

```
48 Операция — delete[] m_data
```

<a id="sym-992377"></a>

## memoryStream::Writer::Write

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.cpp, строка 52 · function

```
void memoryStream::Writer::Write(const void * data,size_t size)
```

Границы Ctags · строки 52–58

```
54 Вызывает LC_ASSERT(m_offset + size <= m_capacity, "Not enough space to write data.")
56 Вызывает memcpy(m_data + m_offset, data, size)
57 Обновляет m_offset операцией += с size
```

<a id="sym-992378"></a>

## memoryStream::Reader::Reader

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 18 · prototype

```
memoryStream::Reader::Reader(const void * data,size_t capacity)
```

[Разбор связанной реализации](symbols-0993.md#sym-992372)

<a id="sym-992379"></a>

## memoryStream::Reader::Read

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 20 · prototype

```
void memoryStream::Reader::Read(void * data,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992373)

<a id="sym-992380"></a>

## memoryStream::Reader::Read

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 23 · function

```
T memoryStream::Reader::Read(void)
```

AST · строки 23–28

```
25 Объявляет — T data;
26 Вызывает Read(&data, sizeof(T))
27 Возвращает data
```

<a id="sym-992381"></a>

## memoryStream::Reader::Seek

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 30 · prototype

```
void memoryStream::Reader::Seek(size_t offset)
```

[Разбор связанной реализации](symbols-0993.md#sym-992374)

<a id="sym-992382"></a>

## memoryStream::Reader::LC_DISABLE_COPY

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 37 · prototype

```
memoryStream::Reader::LC_DISABLE_COPY(Reader)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-992383"></a>

## memoryStream::Reader::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 38 · prototype

```
memoryStream::Reader::LC_DISABLE_MOVE(Reader)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-992384"></a>

## memoryStream::Reader::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 39 · prototype

```
memoryStream::Reader::LC_DISABLE_ASSIGNMENT(Reader)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-992385"></a>

## memoryStream::Reader::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 40 · prototype

```
memoryStream::Reader::LC_DISABLE_MOVE_ASSIGNMENT(Reader)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-992386"></a>

## memoryStream::Writer::Writer

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 47 · prototype

```
memoryStream::Writer::Writer(size_t capacity)
```

[Разбор связанной реализации](symbols-0993.md#sym-992375)

<a id="sym-992387"></a>

## memoryStream::Writer::~Writer

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 48 · prototype

```
memoryStream::Writer::~Writer(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992376)

<a id="sym-992388"></a>

## memoryStream::Writer::Write

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 50 · prototype

```
void memoryStream::Writer::Write(const void * data,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992377)

<a id="sym-992389"></a>

## memoryStream::Writer::Write

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 53 · function

```
void memoryStream::Writer::Write(const T & data)
```

AST · строки 53–56

```
55 Вызывает Write(&data, sizeof(T))
```

<a id="sym-992390"></a>

## memoryStream::Writer::GetData

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 58 · function

```
const void * memoryStream::Writer::GetData(void) const
```

AST · строки 58–61

```
60 Возвращает m_data
```

<a id="sym-992391"></a>

## memoryStream::Writer::GetSize

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 63 · function

```
size_t memoryStream::Writer::GetSize(void) const
```

AST · строки 63–66

```
65 Возвращает m_offset
```

<a id="sym-992392"></a>

## memoryStream::Writer::LC_DISABLE_COPY

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 73 · prototype

```
memoryStream::Writer::LC_DISABLE_COPY(Writer)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-992393"></a>

## memoryStream::Writer::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 74 · prototype

```
memoryStream::Writer::LC_DISABLE_MOVE(Writer)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-992394"></a>

## memoryStream::Writer::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 75 · prototype

```
memoryStream::Writer::LC_DISABLE_ASSIGNMENT(Writer)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-992395"></a>

## memoryStream::Writer::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCoding/Private/External/LC_MemoryStream.h, строка 76 · prototype

```
memoryStream::Writer::LC_DISABLE_MOVE_ASSIGNMENT(Writer)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-992396"></a>

## Process::Current::DoesOwnNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.cpp, строка 27 · function

```
bool Process::Current::DoesOwnNamedSharedMemory(const NamedSharedMemory * memory)
```

Границы Ctags · строки 27–30

```
29 Возвращает memory->isOwned
```

<a id="sym-992397"></a>

## Process::CreateNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.cpp, строка 33 · function

```
Process::NamedSharedMemory * Process::CreateNamedSharedMemory(const wchar_t * name,size_t size)
```

AST · строки 33–62

```
35 Объявляет — ::ULARGE_INTEGER integer = {};
36 Записывает в integer.QuadPart значение size
39 Объявляет — Windows::HANDLE memoryMapping = ::CreateFileMappingW(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, integer.HighPart, integer.LowPart, name);
41 Объявляет — const DWORD error = ::GetLastError();
42 Если (memoryMapping == NULL)
44   Вызывает LC_ERROR_USER("Cannot create named shared memory. Error: 0x%X", error)
45   Возвращает nullptr
50 Объявляет — const bool isOwned = (error != ERROR_ALREADY_EXISTS);
52 Объявляет — void* memoryView = ::MapViewOfFile(memoryMapping, FILE_MAP_ALL_ACCESS, 0, 0, size);
53 Если (memoryView == NULL)
55   Вызывает LC_ERROR_USER("Cannot map view for named shared memory. Error: 0x%X", ::GetLastError())
57   Вызывает ::CloseHandle(memoryMapping)
58   Возвращает nullptr
61 Возвращает new NamedSharedMemory { memoryMapping, memoryView, isOwned }
```

<a id="sym-992398"></a>

## Process::DestroyNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.cpp, строка 65 · function

```
void Process::DestroyNamedSharedMemory(NamedSharedMemory * & memory)
```

AST · строки 65–77

```
68 Если (memory == nullptr)
70   Завершает вызов без значения
73 Вызывает ::UnmapViewOfFile(memory->memoryView)
74 Вызывает ::CloseHandle(memory->memoryMapping)
75 Операция — delete memory
76 Записывает в memory значение nullptr
```

<a id="sym-992399"></a>

## Process::ReadNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.cpp, строка 80 · function

```
void Process::ReadNamedSharedMemory(const NamedSharedMemory * memory,void * buffer,size_t size)
```

Передаёт управление memcpy с аргументами buffer, memory->memoryView, size. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает memcpy(buffer, memory->memoryView, size)
```

<a id="sym-992400"></a>

## Process::WriteNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.cpp, строка 86 · function

```
void Process::WriteNamedSharedMemory(NamedSharedMemory * memory,const void * buffer,size_t size)
```

Передаёт управление memcpy с аргументами memory->memoryView, buffer, size. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает memcpy(memory->memoryView, buffer, size)
```

<a id="sym-992401"></a>

## Process::Current::DoesOwnNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.h, строка 20 · prototype

```
bool Process::Current::DoesOwnNamedSharedMemory(const NamedSharedMemory * memory)
```

[Разбор связанной реализации](symbols-0993.md#sym-992396)

Комментарий исходника

```
Returns whether the named shared memory is owned by the calling process.
```

<a id="sym-992402"></a>

## Process::CreateNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.h, строка 24 · prototype

```
NamedSharedMemory * Process::CreateNamedSharedMemory(const wchar_t * name,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992397)

Комментарий исходника

```
Creates named shared memory.
```

<a id="sym-992403"></a>

## Process::DestroyNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.h, строка 27 · prototype

```
void Process::DestroyNamedSharedMemory(NamedSharedMemory * & memory)
```

[Разбор связанной реализации](symbols-0993.md#sym-992398)

Комментарий исходника

```
Destroys named shared memory.
```

<a id="sym-992404"></a>

## Process::ReadNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.h, строка 30 · prototype

```
void Process::ReadNamedSharedMemory(const NamedSharedMemory * memory,void * buffer,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992399)

Комментарий исходника

```
Reads from named shared memory into the given buffer.
```

<a id="sym-992405"></a>

## Process::WriteNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.h, строка 33 · prototype

```
void Process::WriteNamedSharedMemory(NamedSharedMemory * memory,const void * buffer,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992400)

Комментарий исходника

```
Writes from the given buffer into named shared memory.
```

<a id="sym-992406"></a>

## Process::ReadNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.h, строка 37 · function

```
T Process::ReadNamedSharedMemory(const NamedSharedMemory * memory)
```

AST · строки 37–43

```
39 Объявляет — T value = {};
40 Вызывает ReadNamedSharedMemory(memory, &value, sizeof(T))
42 Возвращает value
```

<a id="sym-992407"></a>

## Process::WriteNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_NamedSharedMemory.h, строка 47 · function

```
void Process::WriteNamedSharedMemory(NamedSharedMemory * memory,const T & value)
```

AST · строки 47–50

```
49 Вызывает WriteNamedSharedMemory(memory, &value, sizeof(T))
```

<a id="sym-992408"></a>

## pointer::As

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 17 · prototype

```
T pointer::As(void * anyPointer)
```

[Разбор связанной реализации](symbols-0993.md#sym-992416)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-992409"></a>

## pointer::As

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 20 · prototype

```
T pointer::As(const void * anyPointer)
```

[Разбор связанной реализации](symbols-0993.md#sym-992417)

<a id="sym-992410"></a>

## pointer::AsInteger

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 24 · function

```
T pointer::AsInteger(const void * anyPointer)
```

AST · строки 24–30

```
29 Возвращает static_cast<T>(reinterpret_cast<const uintptr_t>(anyPointer))
```

<a id="sym-992411"></a>

## pointer::FromInteger

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 34 · function

```
To pointer::FromInteger(From integer)
```

AST · строки 34–38

```
37 Возвращает reinterpret_cast<To>(static_cast<uintptr_t>(integer))
```

<a id="sym-992412"></a>

## pointer::AlignBottom

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 42 · function

```
T pointer::AlignBottom(void * anyPointer,size_t alignment)
```

AST · строки 42–55

```
44 Операция — union { void* as_void; uintptr_t as_uintptr_t; }
50 Записывает в as_void значение anyPointer
51 Объявляет — const size_t mask = alignment - 1u;
52 Обновляет as_uintptr_t операцией &= с ~mask
54 Возвращает As<T>(as_void)
```

<a id="sym-992413"></a>

## pointer::AlignBottom

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 59 · function

```
T pointer::AlignBottom(const void * anyPointer,size_t alignment)
```

AST · строки 59–72

```
61 Операция — union { const void* as_void; uintptr_t as_uintptr_t; }
67 Записывает в as_void значение anyPointer
68 Объявляет — const size_t mask = alignment - 1u;
69 Обновляет as_uintptr_t операцией &= с ~mask
71 Возвращает As<T>(as_void)
```

<a id="sym-992414"></a>

## pointer::AlignTop

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 76 · function

```
T pointer::AlignTop(void * anyPointer,size_t alignment)
```

AST · строки 76–90

```
78 Операция — union { void* as_void; uintptr_t as_uintptr_t; }
84 Записывает в as_void значение anyPointer
85 Объявляет — const size_t mask = alignment - 1u;
86 Обновляет as_uintptr_t операцией += с mask
87 Обновляет as_uintptr_t операцией &= с ~mask
89 Возвращает As<T>(as_void)
```

<a id="sym-992415"></a>

## pointer::AlignTop

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 94 · function

```
T pointer::AlignTop(const void * anyPointer,size_t alignment)
```

AST · строки 94–108

```
96 Операция — union { const void* as_void; uintptr_t as_uintptr_t; }
102 Записывает в as_void значение anyPointer
103 Объявляет — const size_t mask = alignment - 1u;
104 Обновляет as_uintptr_t операцией += с mask
105 Обновляет as_uintptr_t операцией &= с ~mask
107 Возвращает As<T>(as_void)
```

<a id="sym-992416"></a>

## pointer::As

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 112 · function

```
T pointer::As(void * anyPointer)
```

AST · строки 112–126

```
116 Операция — static_assert(std::is_pointer<T>::value == true, "Expected pointer type");
118 Операция — union { void* as_void; T as_T; }
124 Записывает в as_void значение anyPointer
125 Возвращает as_T
```

<a id="sym-992417"></a>

## pointer::As

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 130 · function

```
T pointer::As(const void * anyPointer)
```

AST · строки 130–145

```
132 Операция — static_assert(std::is_pointer<T>::value == true, "Expected pointer type");
135 Операция — static_assert(std::is_const<typename std::remove_pointer<T>::type>::value == true, "Wrong cv-qualifiers");
137 Операция — union { const void* as_void; T as_T; }
143 Записывает в as_void значение anyPointer
144 Возвращает as_T
```

<a id="sym-992418"></a>

## pointer::Offset

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 149 · function

```
T pointer::Offset(void * anyPointer,U howManyBytes)
```

AST · строки 149–154

```
151 Операция — static_assert(std::is_pointer<T>::value == true, "Expected pointer type");
153 Возвращает As<T>((As<char*>(anyPointer) + howManyBytes))
```

<a id="sym-992419"></a>

## pointer::Offset

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 158 · function

```
T pointer::Offset(const void * anyPointer,U howManyBytes)
```

AST · строки 158–163

```
160 Операция — static_assert(std::is_pointer<T>::value == true, "Expected pointer type");
162 Возвращает As<T>((As<const char*>(anyPointer) + howManyBytes))
```

<a id="sym-992420"></a>

## pointer::Displacement

Source/Developer/Windows/LiveCoding/Private/External/LC_PointerUtil.h, строка 167 · function

```
T pointer::Displacement(const void * from,const void * to)
```

AST · строки 167–172

```
169 Операция — static_assert(std::is_pointer<T>::value == false, "Expected value type");
171 Возвращает static_cast<T>(As<const char*>(to) - As<const char*>(from))
```

<a id="sym-992421"></a>

## primitiveNames::JobGroup

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 32 · function

```
std::wstring primitiveNames::JobGroup(const std::wstring & processGroupName)
```

AST · строки 32–41

```
34 Объявляет — std::wstring name;
35 Вызывает name.reserve(128u)
37 Обновляет name операцией += с processGroupName
38 Обновляет name операцией += с LPP_JOB
40 Возвращает name
```

<a id="sym-992422"></a>

## primitiveNames::StartupMutex

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 44 · function

```
std::wstring primitiveNames::StartupMutex(const std::wstring & processGroupName)
```

AST · строки 44–53

```
46 Объявляет — std::wstring name;
47 Вызывает name.reserve(128u)
49 Обновляет name операцией += с processGroupName
50 Обновляет name операцией += с LPP_MUTEX
52 Возвращает name
```

<a id="sym-992423"></a>

## primitiveNames::StartupNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 56 · function

```
std::wstring primitiveNames::StartupNamedSharedMemory(const std::wstring & processGroupName)
```

AST · строки 56–65

```
58 Объявляет — std::wstring name;
59 Вызывает name.reserve(128u)
61 Обновляет name операцией += с processGroupName
62 Обновляет name операцией += с LPP_MEMORY
64 Возвращает name
```

<a id="sym-992424"></a>

## primitiveNames::ServerReadyEvent

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 68 · function

```
std::wstring primitiveNames::ServerReadyEvent(const std::wstring & processGroupName)
```

AST · строки 68–77

```
70 Объявляет — std::wstring name;
71 Вызывает name.reserve(128u)
73 Обновляет name операцией += с processGroupName
74 Обновляет name операцией += с LPP_SERVER_READY
76 Возвращает name
```

<a id="sym-992425"></a>

## primitiveNames::CompilationEvent

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 80 · function

```
std::wstring primitiveNames::CompilationEvent(const std::wstring & processGroupName)
```

AST · строки 80–89

```
82 Объявляет — std::wstring name;
83 Вызывает name.reserve(128u)
85 Обновляет name операцией += с processGroupName
86 Обновляет name операцией += с LPP_COMPILE
88 Возвращает name
```

<a id="sym-992426"></a>

## primitiveNames::Pipe

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 92 · function

```
std::wstring primitiveNames::Pipe(const std::wstring & processGroupName)
```

AST · строки 92–101

```
94 Объявляет — std::wstring name;
95 Вызывает name.reserve(128u)
97 Обновляет name операцией += с LPP_PIPE
98 Обновляет name операцией += с processGroupName
100 Возвращает name
```

<a id="sym-992427"></a>

## primitiveNames::ExceptionPipe

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 104 · function

```
std::wstring primitiveNames::ExceptionPipe(const std::wstring & processGroupName)
```

AST · строки 104–113

```
106 Объявляет — std::wstring name;
107 Вызывает name.reserve(128u)
109 Обновляет name операцией += с LPP_EXCEPTION_PIPE
110 Обновляет name операцией += с processGroupName
112 Возвращает name
```

<a id="sym-992428"></a>

## primitiveNames::HeartBeatMutex

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 116 · function

```
std::wstring primitiveNames::HeartBeatMutex(const std::wstring & processGroupName,Process::Id processId)
```

AST · строки 116–126

```
118 Объявляет — std::wstring name;
119 Вызывает name.reserve(128u)
121 Обновляет name операцией += с processGroupName
122 Обновляет name операцией += с LPP_HEARTBEAT_MUTEX
123 Обновляет name операцией += с std::to_wstring(+processId)
125 Возвращает name
```

<a id="sym-992429"></a>

## primitiveNames::HeartBeatNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 129 · function

```
std::wstring primitiveNames::HeartBeatNamedSharedMemory(const std::wstring & processGroupName,Process::Id processId)
```

AST · строки 129–139

```
131 Объявляет — std::wstring name;
132 Вызывает name.reserve(128u)
134 Обновляет name операцией += с processGroupName
135 Обновляет name операцией += с LPP_HEARTBEAT_MEMORY
136 Обновляет name операцией += с std::to_wstring(+processId)
138 Возвращает name
```

<a id="sym-992430"></a>

## primitiveNames::RequestRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 142 · function

```
std::wstring primitiveNames::RequestRestart(Process::Id processId)
```

AST · строки 142–151

```
144 Объявляет — std::wstring name;
145 Вызывает name.reserve(128u)
147 Обновляет name операцией += с LPP_RESTART_REQUESTED
148 Обновляет name операцией += с std::to_wstring(+processId)
150 Возвращает name
```

<a id="sym-992431"></a>

## primitiveNames::PreparedRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 154 · function

```
std::wstring primitiveNames::PreparedRestart(Process::Id processId)
```

AST · строки 154–163

```
156 Объявляет — std::wstring name;
157 Вызывает name.reserve(128u)
159 Обновляет name операцией += с LPP_RESTART_PREPARED
160 Обновляет name операцией += с std::to_wstring(+processId)
162 Возвращает name
```

<a id="sym-992432"></a>

## primitiveNames::Restart

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.cpp, строка 166 · function

```
std::wstring primitiveNames::Restart(Process::Id processId)
```

AST · строки 166–175

```
168 Объявляет — std::wstring name;
169 Вызывает name.reserve(128u)
171 Обновляет name операцией += с LPP_RESTART
172 Обновляет name операцией += с std::to_wstring(+processId)
174 Возвращает name
```

<a id="sym-992433"></a>

## primitiveNames::JobGroup

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 19 · prototype

```
std::wstring primitiveNames::JobGroup(const std::wstring & processGroupName)
```

[Разбор связанной реализации](symbols-0993.md#sym-992421)

Комментарий исходника

```
client
```

<a id="sym-992434"></a>

## primitiveNames::StartupMutex

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 20 · prototype

```
std::wstring primitiveNames::StartupMutex(const std::wstring & processGroupName)
```

[Разбор связанной реализации](symbols-0993.md#sym-992422)

<a id="sym-992435"></a>

## primitiveNames::StartupNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 21 · prototype

```
std::wstring primitiveNames::StartupNamedSharedMemory(const std::wstring & processGroupName)
```

[Разбор связанной реализации](symbols-0993.md#sym-992423)

<a id="sym-992436"></a>

## primitiveNames::ServerReadyEvent

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 24 · prototype

```
std::wstring primitiveNames::ServerReadyEvent(const std::wstring & processGroupName)
```

[Разбор связанной реализации](symbols-0993.md#sym-992424)

Комментарий исходника

```
server
```

<a id="sym-992437"></a>

## primitiveNames::CompilationEvent

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 25 · prototype

```
std::wstring primitiveNames::CompilationEvent(const std::wstring & processGroupName)
```

[Разбор связанной реализации](symbols-0993.md#sym-992425)

<a id="sym-992438"></a>

## primitiveNames::Pipe

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 28 · prototype

```
std::wstring primitiveNames::Pipe(const std::wstring & processGroupName)
```

[Разбор связанной реализации](symbols-0993.md#sym-992426)

Комментарий исходника

```
pipes
```

<a id="sym-992439"></a>

## primitiveNames::ExceptionPipe

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 29 · prototype

```
std::wstring primitiveNames::ExceptionPipe(const std::wstring & processGroupName)
```

[Разбор связанной реализации](symbols-0993.md#sym-992427)

<a id="sym-992440"></a>

## primitiveNames::HeartBeatMutex

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 32 · prototype

```
std::wstring primitiveNames::HeartBeatMutex(const std::wstring & processGroupName,Process::Id processId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992428)

Комментарий исходника

```
heart beat
```

<a id="sym-992441"></a>

## primitiveNames::HeartBeatNamedSharedMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 33 · prototype

```
std::wstring primitiveNames::HeartBeatNamedSharedMemory(const std::wstring & processGroupName,Process::Id processId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992429)

<a id="sym-992442"></a>

## primitiveNames::RequestRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 36 · prototype

```
std::wstring primitiveNames::RequestRestart(Process::Id processId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992430)

Комментарий исходника

```
restart
```

<a id="sym-992443"></a>

## primitiveNames::PreparedRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 37 · prototype

```
std::wstring primitiveNames::PreparedRestart(Process::Id processId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992431)

<a id="sym-992444"></a>

## primitiveNames::Restart

Source/Developer/Windows/LiveCoding/Private/External/LC_PrimitiveNames.h, строка 38 · prototype

```
std::wstring primitiveNames::Restart(Process::Id processId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992432)

<a id="sym-992445"></a>

## Process::Current::GetBase

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 40 · function

```
void * Process::Current::GetBase(void)
```

Границы Ctags · строки 40–43

```
42 Возвращает ::GetModuleHandle(NULL)
```

<a id="sym-992446"></a>

## Process::Current::GetHandle

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 46 · function

```
Process::Handle Process::Current::GetHandle(void)
```

Границы Ctags · строки 46–49

```
48 Возвращает Process::Handle(::GetCurrentProcess())
```

<a id="sym-992447"></a>

## Process::Current::GetId

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 52 · function

```
Process::Id Process::Current::GetId(void)
```

Границы Ctags · строки 52–55

```
54 Возвращает Process::Id(::GetCurrentProcessId())
```

<a id="sym-992448"></a>

## Process::Current::GetImagePath

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 58 · function

```
Filesystem::Path Process::Current::GetImagePath(void)
```

Границы Ctags · строки 58–64

```
60 Объявляет — wchar_t filename[Filesystem::Path::CAPACITY] = { '\0' };
61 Вызывает ::GetModuleFileNameW(NULL, filename, Filesystem::Path::CAPACITY)
63 Возвращает Filesystem::Path(filename)
```

<a id="sym-992449"></a>

## Process::Current::GetWorkingDirectory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 67 · function

```
Filesystem::Path Process::Current::GetWorkingDirectory(void)
```

Границы Ctags · строки 67–73

```
69 Объявляет — wchar_t workingDirectory[Filesystem::Path::CAPACITY] = { '\0' };
70 Вызывает ::GetCurrentDirectoryW(Filesystem::Path::CAPACITY, workingDirectory)
72 Возвращает Filesystem::Path(workingDirectory)
```

<a id="sym-992450"></a>

## Process::Current::GetCommandLine

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 76 · function

```
std::wstring Process::Current::GetCommandLine(void)
```

Границы Ctags · строки 76–79

```
78 Возвращает std::wstring(::GetCommandLineW())
```

<a id="sym-992451"></a>

## Process::GetId

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 82 · function

```
Process::Id Process::GetId(const Context * context)
```

Возвращает результат Process::Id с аргументами context->processInformation.dwProcessId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Process::Id(context->processInformation.dwProcessId)
```

<a id="sym-992452"></a>

## Process::GetHandle

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 88 · function

```
Process::Handle Process::GetHandle(const Context * context)
```

Возвращает результат Process::Handle с аргументами context->processInformation.hProcess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Process::Handle(context->processInformation.hProcess)
```

<a id="sym-992453"></a>

## Process::GetStdOutData

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 94 · function

```
std::wstring Process::GetStdOutData(const Context * context)
```

AST · строки 94–97

```
96 Возвращает context->stdoutData
```

<a id="sym-992454"></a>

## __anon1ad3b9410111::DrainPipe

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 102 · function

```
Thread::ReturnValue __anon1ad3b9410111::DrainPipe(Process::Context * context)
```

AST · строки 102–142

```
104 Объявляет — std::vector<char> stdoutData;
105 Вызывает stdoutData.reserve(1024u)
107 Объявляет — char buffer[1024u];
108 Цикл — for (;;)
110   Объявляет — DWORD bytesRead = 0u;
111   Если (!::ReadFile(context->pipeReadEnd, buffer, sizeof(buffer) - 1u, &bytesRead, NULL))
114     Объявляет — const DWORD error = ::GetLastError();
115     Если (error == ERROR_BROKEN_PIPE)
118       Выходит из ближайшего цикла или switch — break;
121     Вызывает LC_ERROR_USER("Error 0x%X while reading from pipe", error)
122     Выходит из ближайшего цикла или switch — break;
125   Вызывает stdoutData.insert(stdoutData.end(), buffer, buffer + bytesRead)
129 Если (stdoutData.size() > 0u)
132   Объявляет — const int sizeNeeded = ::MultiByteToWideChar(CP_OEMCP, 0, stdoutData.data(), static_cast<int>(stdoutData.size()), NULL, 0);
134   Объявляет — wchar_t* strTo = new wchar_t[static_cast<size_t>(sizeNeeded)];
135   Вызывает ::MultiByteToWideChar(CP_OEMCP, 0, stdoutData.data(), static_cast<int>(stdoutData.size()), strTo, sizeNeeded)
137   Вызывает context->stdoutData.assign(strTo, static_cast<size_t>(sizeNeeded))
138   Операция — delete[] strTo
141 Возвращает Thread::ReturnValue(0u)
```

<a id="sym-992455"></a>

## Process::Spawn

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 146 · function

```
Process::Context * Process::Spawn(const wchar_t * exePath,const wchar_t * workingDirectory,const wchar_t * commandLine,const void * environmentBlock,uint32_t flags)
```

AST · строки 146–248

```
148 Объявляет — Context* context = new Context { flags, nullptr, ::PROCESS_INFORMATION {}, Thread::Handle(nullptr), {} };
150 Объявляет — ::SECURITY_ATTRIBUTES saAttr;
151 Записывает в saAttr.nLength значение sizeof(SECURITY_ATTRIBUTES)
153 Записывает в saAttr.bInheritHandle значение Windows::TRUE
155 Записывает в saAttr.lpSecurityDescriptor значение NULL
157 Объявляет — ::STARTUPINFOW startupInfo = {};
158 Записывает в startupInfo.cb значение sizeof(startupInfo)
161 Объявляет — Windows::HANDLE hProcessStdOutRead = NULL;
162 Объявляет — Windows::HANDLE hProcessStdOutWrite = NULL;
163 Объявляет — Windows::HANDLE hProcessStdErrWrite = NULL;
166 Если (flags & SpawnFlags::REDIRECT_STDOUT)
169   Если (!::CreatePipe(&hProcessStdOutRead, &hProcessStdOutWrite, &saAttr, 0))
171     Вызывает LC_ERROR_USER("Cannot create stdout pipe. Error: 0x%X", ::GetLastError())
172     Операция — delete context
173     Возвращает nullptr
179   Если (!::DuplicateHandle(::GetCurrentProcess(), hProcessStdOutWrite, ::GetCurrentProcess(), &hProcessStdErrWrite, 0, Windows::TRUE, DUPLICATE_SAME_ACCESS))
183     Вызывает LC_ERROR_USER("Cannot duplicate stdout pipe. Error: 0x%X", ::GetLastError())
184     Вызывает ::CloseHandle(hProcessStdOutRead)
185     Вызывает ::CloseHandle(hProcessStdOutWrite)
186     Операция — delete context
187     Возвращает nullptr
194   Записывает в context->pipeReadEnd значение hProcessStdOutRead
195   Записывает в context->drainStdoutThread значение Thread::CreateFromFunction("DrainStdoutPipe", 16u * 1024u, &DrainPipe, context)
197   Записывает в startupInfo.hStdOutput значение hProcessStdOutWrite
198   Записывает в startupInfo.hStdError значение hProcessStdErrWrite
199   Записывает в startupInfo.dwFlags значение STARTF_USESTDHANDLES
202 Объявляет — wchar_t* commandLineBuffer = nullptr;
203 Если (commandLine)
205   Записывает в commandLineBuffer значение new wchar_t[32768]
206   Вызывает ::wcscpy_s(commandLineBuffer, 32768u, commandLine)
209 Вызывает LC_LOG_DEV("%s", "Spawning process:")
211 Операция — LC_LOG_INDENT_DEV
212 Вызывает LC_LOG_DEV("Executable: %S", exePath)
213 Вызывает LC_LOG_DEV("Command line: %S", commandLineBuffer ? commandLineBuffer : L"none")
214 Вызывает LC_LOG_DEV("Working directory: %S", workingDirectory ? workingDirectory : L"none")
215 Вызывает LC_LOG_DEV("Custom environment block: %S", environmentBlock ? L"yes" : L"no")
216 Вызывает LC_LOG_DEV("Flags: %u", flags)
219 Объявляет — DWORD creationFlags = CREATE_UNICODE_ENVIRONMENT;
220 Если (flags & SpawnFlags::NO_WINDOW)
222   Обновляет creationFlags операцией |= с CREATE_NO_WINDOW
224 Если (flags & SpawnFlags::SUSPENDED)
226   Обновляет creationFlags операцией |= с CREATE_SUSPENDED
231 Объявляет — const BOOL success = ::CreateProcessW(exePath, commandLineBuffer, NULL, NULL, Windows::TRUE, creationFlags, const_cast<void*>(environmentBlock), workingDirectory, &startupInfo, &context->processInformation);
233 Если (success == 0)
235   Вызывает LC_ERROR_USER("Could not spawn process %S. Error: %d", exePath, ::GetLastError())
238 Операция — delete[] commandLineBuffer
240 Если (flags & SpawnFlags::REDIRECT_STDOUT)
243   Вызывает ::CloseHandle(hProcessStdOutWrite)
244   Вызывает ::CloseHandle(hProcessStdErrWrite)
247 Возвращает context
```

<a id="sym-992456"></a>

## Process::Destroy

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 251 · function

```
void Process::Destroy(Context * & context)
```

AST · строки 251–257

```
253 Вызывает ::CloseHandle(context->processInformation.hProcess)
254 Вызывает ::CloseHandle(context->processInformation.hThread)
256 Вызывает memory::DeleteAndNull(context)
```

<a id="sym-992457"></a>

## Process::ResumeMainThread

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 260 · function

```
void Process::ResumeMainThread(Context * context)
```

AST · строки 260–263

```
262 Вызывает ::ResumeThread(context->processInformation.hThread)
```

<a id="sym-992458"></a>

## Process::Wait

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 266 · function

```
unsigned int Process::Wait(Context * context)
```

AST · строки 266–285

```
269 Вызывает ::WaitForSingleObject(context->processInformation.hProcess, INFINITE)
271 Если (context->flags & SpawnFlags::REDIRECT_STDOUT)
274   Вызывает Thread::Join(context->drainStdoutThread)
275   Вызывает Thread::Close(context->drainStdoutThread)
278   Вызывает ::CloseHandle(context->pipeReadEnd)
281 Объявляет — DWORD exitCode = 0xFFFFFFFFu;
282 Вызывает ::GetExitCodeProcess(context->processInformation.hProcess, &exitCode)
284 Возвращает exitCode
```

<a id="sym-992459"></a>

## Process::Wait

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 288 · function

```
unsigned int Process::Wait(Handle handle)
```

AST · строки 288–297

```
291 Вызывает ::WaitForSingleObject(+handle, INFINITE)
293 Объявляет — DWORD exitCode = 0xFFFFFFFFu;
294 Вызывает ::GetExitCodeProcess(+handle, &exitCode)
296 Возвращает exitCode
```

<a id="sym-992460"></a>

## Process::Terminate

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 300 · function

```
void Process::Terminate(Context * context)
```

AST · строки 300–303

```
302 Вызывает Terminate(Process::Handle(context->processInformation.hProcess))
```

<a id="sym-992461"></a>

## Process::Terminate

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 306 · function

```
void Process::Terminate(Handle handle)
```

AST · строки 306–312

```
308 Вызывает ::TerminateProcess(+handle, 0u)
311 Вызывает ::WaitForSingleObject(+handle, INFINITE)
```

<a id="sym-992462"></a>

## Process::Open

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 315 · function

```
Process::Handle Process::Open(Id processId)
```

AST · строки 315–320

```
318 Возвращает Process::Handle(::OpenProcess(PROCESS_ALL_ACCESS, Windows::FALSE, +processId))
```

<a id="sym-992463"></a>

## Process::Close

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 323 · function

```
void Process::Close(Handle & handle)
```

AST · строки 323–327

```
325 Вызывает ::CloseHandle(+handle)
326 Записывает в handle значение INVALID_HANDLE
```

<a id="sym-992464"></a>

## Process::Suspend

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 330 · function

```
void Process::Suspend(Context * context)
```

Передаёт управление WindowsInternals::NtSuspendProcess с аргументами context->processInformation.hProcess. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает WindowsInternals::NtSuspendProcess(context->processInformation.hProcess)
```

<a id="sym-992465"></a>

## Process::Suspend

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 336 · function

```
void Process::Suspend(Handle handle)
```

Передаёт управление WindowsInternals::NtSuspendProcess с аргументами +handle. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает WindowsInternals::NtSuspendProcess(+handle)
```

<a id="sym-992466"></a>

## Process::Resume

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 342 · function

```
void Process::Resume(Context * context)
```

Передаёт управление WindowsInternals::NtResumeProcess с аргументами context->processInformation.hProcess. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает WindowsInternals::NtResumeProcess(context->processInformation.hProcess)
```

<a id="sym-992467"></a>

## Process::Resume

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 348 · function

```
void Process::Resume(Handle handle)
```

Передаёт управление WindowsInternals::NtResumeProcess с аргументами +handle. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает WindowsInternals::NtResumeProcess(+handle)
```

<a id="sym-992468"></a>

## Process::IsActive

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 354 · function

```
bool Process::IsActive(Handle handle)
```

AST · строки 354–366

```
356 Объявляет — DWORD exitCode = 0u;
357 Объявляет — const BOOL success = ::GetExitCodeProcess(+handle, &exitCode);
358 Если ((success != 0) && (exitCode == STILL_ACTIVE))
360   Возвращает true
365 Возвращает false
```

<a id="sym-992469"></a>

## Process::IsWoW64

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 369 · function

```
bool Process::IsWoW64(Handle handle)
```

AST · строки 369–377

```
373 Объявляет — ULONG_PTR peb32 = 0u;
374 Вызывает WindowsInternals::NtQueryInformationProcess(+handle, WindowsInternals::ProcessWow64Information, &peb32, sizeof(ULONG_PTR), NULL)
376 Возвращает (peb32 != 0u)
```

<a id="sym-992470"></a>

## Process::ReadProcessMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 380 · function

```
void Process::ReadProcessMemory(Handle handle,const void * srcAddress,void * destBuffer,size_t size)
```

AST · строки 380–383

```
382 Вызывает WindowsInternals::NtReadVirtualMemory(+handle, const_cast<PVOID>(srcAddress), destBuffer, static_cast<ULONG>(size), NULL)
```

<a id="sym-992471"></a>

## Process::WriteProcessMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 386 · function

```
void Process::WriteProcessMemory(Handle handle,void * destAddress,const void * srcBuffer,size_t size)
```

AST · строки 386–399

```
388 Объявляет — DWORD oldProtect = 0u;
389 Вызывает ::VirtualProtectEx(+handle, destAddress, size, PAGE_READWRITE, &oldProtect)
396 Вызывает WindowsInternals::NtWriteVirtualMemory(+handle, destAddress, const_cast<PVOID>(srcBuffer), static_cast<ULONG>(size), NULL)
398 Вызывает ::VirtualProtectEx(+handle, destAddress, size, oldProtect, &oldProtect)
```

<a id="sym-992472"></a>

## Process::ScanMemoryRange

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 402 · function

```
void * Process::ScanMemoryRange(Handle handle,const void * lowerBound,const void * upperBound,size_t size,size_t alignment)
```

AST · строки 402–432

```
404 Цикл — for (const void* scan = lowerBound; /* nothing */; /* nothing */)
407   Записывает в scan значение pointer::AlignTop<const void*>(scan, alignment)
408   Если (pointer::Offset<const void*>(scan, size) >= upperBound)
411     Вызывает LC_ERROR_DEV("Could not find memory range that fits 0x%X bytes with alignment 0x%X in range from 0x%p to 0x%p (scan: 0x%p)", size, alignment, lowerBound, upperBound, scan)
412     Возвращает nullptr
414   Иначе
414     Если (scan < lowerBound)
417       Вызывает LC_ERROR_DEV("Could not find memory range that fits 0x%X bytes with alignment 0x%X in range from 0x%p to 0x%p (scan: 0x%p)", size, alignment, lowerBound, upperBound, scan)
418       Возвращает nullptr
421   Объявляет — ::MEMORY_BASIC_INFORMATION memoryInfo = {};
422   Вызывает ::VirtualQueryEx(+handle, scan, &memoryInfo, sizeof(::MEMORY_BASIC_INFORMATION))
424   Если ((memoryInfo.RegionSize >= size) && (memoryInfo.State == MEM_FREE))
426     Возвращает memoryInfo.BaseAddress
430   Записывает в scan значение pointer::Offset<const void*>(memoryInfo.BaseAddress, memoryInfo.RegionSize)
```

<a id="sym-992473"></a>

## Process::ConvertPageProtectionToExecutableProtection

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 435 · function

```
uint32_t Process::ConvertPageProtectionToExecutableProtection(uint32_t protection)
```

AST · строки 435–456

```
438 Объявляет — const uint32_t extraBits = protection & 0xFFFFFF00u;
439 Объявляет — const uint32_t pageProtection = protection & 0x000000FFu;
441 Выбор ветви — switch (pageProtection)
443   Ветка PAGE_NOACCESS
444   Ветка PAGE_READONLY
445   Ветка PAGE_READWRITE
446   Ветка PAGE_WRITECOPY
447     Возвращает (pageProtection << 4u) | extraBits
449   Ветка PAGE_EXECUTE
450   Ветка PAGE_EXECUTE_READ
451   Ветка PAGE_EXECUTE_READWRITE
452   Ветка PAGE_EXECUTE_WRITECOPY
453   Ветка default
454     Возвращает protection
```

<a id="sym-992474"></a>

## Process::MakePagesExecutable

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 459 · function

```
void Process::MakePagesExecutable(Handle handle,void * address,size_t size)
```

AST · строки 459–492

```
461 Объявляет — const uint32_t pageSize = VirtualMemory::GetPageSize();
462 Объявляет — const void* endOfRegion = pointer::Offset<const void*>(address, size);
464 Цикл — for (const void* scan = address; /* nothing */; /* nothing */)
466   Объявляет — ::MEMORY_BASIC_INFORMATION memoryInfo = {};
467   Объявляет — const SIZE_T bytesInBuffer = ::VirtualQueryEx(+handle, scan, &memoryInfo, sizeof(::MEMORY_BASIC_INFORMATION));
468   Если (bytesInBuffer == 0u)
471     Выходит из ближайшего цикла или switch — break;
474   Объявляет — const uint32_t executableProtection = ConvertPageProtectionToExecutableProtection(memoryInfo.Protect);
475   Если (executableProtection != memoryInfo.Protect)
478     Объявляет — DWORD oldProtection = 0u;
479     Вызывает ::VirtualProtectEx(+handle, memoryInfo.BaseAddress, pageSize, executableProtection, &oldProtection)
482   Объявляет — const void* endOfThisRegion = pointer::Offset<const void*>(memoryInfo.BaseAddress, pageSize);
483   Если (endOfThisRegion >= endOfRegion)
486     Выходит из ближайшего цикла или switch — break;
490   Записывает в scan значение endOfThisRegion
```

<a id="sym-992475"></a>

## Process::FlushInstructionCache

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 495 · function

```
void Process::FlushInstructionCache(Handle handle,void * address,size_t size)
```

AST · строки 495–498

```
497 Вызывает ::FlushInstructionCache(+handle, address, size)
```

<a id="sym-992476"></a>

## Process::CreateEnvironment

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 502 · function

```
Process::Environment Process::CreateEnvironment(Handle handle)
```

AST · строки 502–552

```
504 Объявляет — const void* processEnvironment = nullptr;
506 Объявляет — SIZE_T processEnvironmentSize = 0;
509 Объявляет — const bool isWow64 = IsWoW64(handle);
510 Если (!isWow64)
514   Объявляет — WindowsInternals::NT_PROCESS_BASIC_INFORMATION pbi = {};
515   Вызывает WindowsInternals::NtQueryInformationProcess(+handle, WindowsInternals::ProcessBasicInformation, &pbi, sizeof(pbi), NULL)
517   Объявляет — const WindowsInternals::NT_PEB peb = ReadProcessMemory<WindowsInternals::NT_PEB>(handle, pbi.PebBaseAddress);
518   Объявляет — const WindowsInternals::RTL_USER_PROCESS_PARAMETERS parameters = ReadProcessMemory<WindowsInternals::RTL_USER_PROCESS_PARAMETERS>(handle, peb.ProcessParameters);
520   Записывает в processEnvironment значение parameters.Environment
522   Записывает в processEnvironmentSize значение parameters.EnvironmentSize
525 Иначе
529   Объявляет — ULONG_PTR peb32Wow64 = 0u;
530   Вызывает WindowsInternals::NtQueryInformationProcess(+handle, WindowsInternals::ProcessWow64Information, &peb32Wow64, sizeof(ULONG_PTR), NULL)
532   Объявляет — const WindowsInternals::NT_PEB32 peb32 = ReadProcessMemory<WindowsInternals::NT_PEB32>(handle, pointer::FromInteger<const void*>(peb32Wow64));
533   Объявляет — const WindowsInternals::RTL_USER_PROCESS_PARAMETERS32 parameters32 = ReadProcessMemory<WindowsInternals::RTL_USER_PROCESS_PARAMETERS32>(handle, pointer::FromInteger<const void*>(peb32.ProcessParameters32));
535   Записывает в processEnvironment значение pointer::FromInteger<const void*>(parameters32.Environment)
537   Записывает в processEnvironmentSize значение parameters32.EnvironmentSize
541 Если (!processEnvironment)
543   Возвращает Environment { 0u, nullptr }
547 Объявляет — Environment environment = { processEnvironmentSize, ::malloc(processEnvironmentSize) };
549 Вызывает ReadProcessMemory(handle, processEnvironment, environment.data, environment.size)
551 Возвращает environment
```

<a id="sym-992477"></a>

## Process::CreateEnvironment

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 555 · function

```
Process::Environment Process::CreateEnvironment(Context * context)
```

AST · строки 555–558

```
557 Возвращает CreateEnvironment(Process::Handle(context->processInformation.hProcess))
```

<a id="sym-992478"></a>

## Process::DestroyEnvironment

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 561 · function

```
void Process::DestroyEnvironment(Environment & environment)
```

AST · строки 561–566

```
563 Вызывает ::free(environment.data)
564 Записывает в environment.data значение nullptr
565 Записывает в environment.size значение 0u
```

<a id="sym-992479"></a>

## Process::EnumerateThreads

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 569 · function

```
std::vector<Thread::Id> Process::EnumerateThreads(Id processId)
```

AST · строки 569–656

```
573 Объявляет — std::vector<Thread::Id> threadIds;
575 Вызывает threadIds.reserve(256u)
578 Объявляет — ULONG bufferSize = 2048u * 1024u;
579 Объявляет — void* processSnapshot = nullptr;
580 Объявляет — WindowsInternals::NTSTATUS status = 0;
582 Тело цикла — do
584   Записывает в processSnapshot значение ::malloc(bufferSize)
588   Записывает в status значение WindowsInternals::NtQuerySystemInformation.ExecNoResultCheck(WindowsInternals::SystemProcessInformation, processSnapshot, bufferSize, NULL)
591   Если (status == STATUS_INFO_LENGTH_MISMATCH)
594     Вызывает ::free(processSnapshot)
595     Записывает в processSnapshot значение nullptr
597     Обновляет bufferSize операцией *= с 2u
599   Иначе
599     Если (status < 0)
603       Вызывает WindowsInternals::NtQuerySystemInformation.CheckResult(status)
604       Вызывает LC_ERROR_USER("Cannot enumerate threads in process (PID: %d)", static_cast<DWORD>(processId))
606       Вызывает ::free(processSnapshot)
608       Возвращает threadIds
582 Условие продолжения — (status == STATUS_INFO_LENGTH_MISMATCH)
615 Объявляет — WindowsInternals::NT_SYSTEM_PROCESS_INFORMATION* processInfo = static_cast<WindowsInternals::NT_SYSTEM_PROCESS_INFORMATION*>(processSnapshot);
617 Цикл с условием — while (processInfo != nullptr)
619   Если (processInfo->UniqueProcessId == reinterpret_cast<HANDLE>(static_cast<DWORD_PTR>(+processId)))
622     Выходит из ближайшего цикла или switch — break;
625   Если (processInfo->NextEntryOffset == 0u)
629     Вызывает LC_ERROR_USER("Cannot enumerate threads, process not found (PID: %d)", static_cast<DWORD>(processId))
631     Вызывает ::free(processSnapshot)
633     Возвращает threadIds
635   Иначе
638     Записывает в processInfo значение pointer::Offset<WindowsInternals::NT_SYSTEM_PROCESS_INFORMATION*>(processInfo, processInfo->NextEntryOffset)
643 Если (processInfo)
645   Цикл — for (ULONG i = 0u; i < processInfo->NumberOfThreads; ++i)
647     Объявляет — const DWORD threadId = static_cast<DWORD>(reinterpret_cast<DWORD_PTR>(processInfo->Threads[i].ClientId.UniqueThread));
648     Вызывает threadIds.push_back(Thread::Id(threadId))
653 Вызывает ::free(processSnapshot)
655 Возвращает threadIds
```

<a id="sym-992480"></a>

## Process::EnumerateModules

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 659 · function

```
std::vector<Process::Module> Process::EnumerateModules(Handle handle)
```

AST · строки 659–698

```
664 Объявляет — std::vector<Module> modules;
666 Вызывает modules.reserve(1024u)
668 Объявляет — WindowsInternals::NT_PROCESS_BASIC_INFORMATION pbi = {};
669 Вызывает WindowsInternals::NtQueryInformationProcess(+handle, WindowsInternals::ProcessBasicInformation, &pbi, sizeof(pbi), NULL)
671 Объявляет — const WindowsInternals::NT_PEB processPEB = ReadProcessMemory<WindowsInternals::NT_PEB>(handle, pbi.PebBaseAddress);
672 Объявляет — const WindowsInternals::NT_PEB_LDR_DATA loaderData = ReadProcessMemory<WindowsInternals::NT_PEB_LDR_DATA>(handle, processPEB.Ldr);
674 Объявляет — ::LIST_ENTRY* listHeader = loaderData.InLoadOrderModuleList.Flink;
675 Объявляет — ::LIST_ENTRY* currentNode = listHeader;
676 Тело цикла — do
678   Объявляет — const WindowsInternals::NT_LDR_DATA_TABLE_ENTRY entry = ReadProcessMemory<WindowsInternals::NT_LDR_DATA_TABLE_ENTRY>(handle, currentNode);
680   Объявляет — wchar_t fullDllName[Filesystem::Path::CAPACITY] = { '\0' };
683   Если ((entry.DllBase != nullptr) && (entry.FullDllName.Length > 0) && (entry.FullDllName.Buffer != nullptr))
685     Вызывает ReadProcessMemory(handle, entry.FullDllName.Buffer, fullDllName, entry.FullDllName.Length)
686     Вызывает modules.emplace_back(Module { Filesystem::Path(fullDllName), entry.DllBase, entry.SizeOfImage })
689   Записывает в currentNode значение entry.InLoadOrderLinks.Flink
690   Если (currentNode == nullptr)
692     Выходит из ближайшего цикла или switch — break;
676 Условие продолжения — (listHeader != currentNode)
697 Возвращает modules
```

<a id="sym-992481"></a>

## Process::GetImagePath

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 701 · function

```
Filesystem::Path Process::GetImagePath(Handle handle)
```

AST · строки 701–708

```
703 Объявляет — DWORD charCount = Filesystem::Path::CAPACITY;
704 Объявляет — wchar_t processName[Filesystem::Path::CAPACITY] = { '\0' };
705 Вызывает ::QueryFullProcessImageName(+handle, 0u, processName, &charCount)
707 Возвращает Filesystem::Path(processName)
```

<a id="sym-992482"></a>

## Process::GetModuleSize

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 711 · function

```
uint32_t Process::GetModuleSize(Handle handle,void * moduleBase)
```

AST · строки 711–717

```
713 Объявляет — ::MODULEINFO info = {};
714 Вызывает ::GetModuleInformation(+handle, static_cast<HMODULE>(moduleBase), &info, sizeof(::MODULEINFO))
716 Возвращает info.SizeOfImage
```

<a id="sym-992483"></a>

## Process::CreateEnvironmentFromMap

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 720 · function

```
Process::Environment * Process::CreateEnvironmentFromMap(const TMap<FString,FString> & Pairs)
```

AST · строки 720–738

```
722 Объявляет — std::vector<wchar_t> environmentData;
723 Перебор — for (const TPair<FString, FString>& Pair : Pairs)
725   Объявляет — FString Variable = FString::Printf(TEXT("%s=%s"), *Pair.Key, *Pair.Value);
726   Вызывает environmentData.insert(environmentData.end(), *Variable, *Variable + (Variable.Len() + 1))
728 Вызывает environmentData.push_back('\0')
730 Объявляет — Environment* environment = new Environment;
731 Записывает в environment->size значение environmentData.size()
732 Записывает в environment->data значение ::malloc(environmentData.size() * sizeof(wchar_t))
733 Если (environment->data != nullptr)
735   Вызывает memcpy(environment->data, environmentData.data(), environmentData.size() * sizeof(wchar_t))
737 Возвращает environment
```

<a id="sym-992484"></a>

## Process::DumpMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.cpp, строка 742 · function

```
void Process::DumpMemory(Handle handle,const void * address,size_t size)
```

AST · строки 742–755

```
744 Объявляет — uint8_t* memory = new uint8_t[size];
745 Вызывает ReadProcessMemory(handle, address, memory, size)
747 Вызывает LC_LOG_DEV("%s", "Raw data:")
748 Операция — LC_LOG_INDENT_DEV
749 Цикл — for (size_t i = 0u; i < size; ++i)
751   Вызывает LC_LOG_DEV("0x%02X", memory[i])
754 Операция — delete[] memory
```

<a id="sym-992485"></a>

## Process::Current::GetBase

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 27 · prototype

```
void * Process::Current::GetBase(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992445)

Комментарий исходника

```
Returns the base address of the image of the calling process.
```

<a id="sym-992486"></a>

## Process::Current::GetHandle

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 30 · prototype

```
Handle Process::Current::GetHandle(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992446)

Комментарий исходника

```
Returns the process handle of the calling process.
```

<a id="sym-992487"></a>

## Process::Current::GetId

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 33 · prototype

```
Id Process::Current::GetId(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992447)

Комментарий исходника

```
Returns the process Id of the calling process.
```

<a id="sym-992488"></a>

## Process::Current::GetImagePath

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 36 · prototype

```
Filesystem::Path Process::Current::GetImagePath(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992448)

Комментарий исходника

```
Returns the path to the executable image of the calling process.
```

<a id="sym-992489"></a>

## Process::Current::GetWorkingDirectory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 39 · prototype

```
Filesystem::Path Process::Current::GetWorkingDirectory(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992449)

Комментарий исходника

```
returns the working directory of the calling process.
```

<a id="sym-992490"></a>

## Process::Current::GetCommandLine

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 42 · prototype

```
std::wstring Process::Current::GetCommandLine(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992450)

Комментарий исходника

```
Returns the command line of the calling process.
```

<a id="sym-992491"></a>

## Process::GetId

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 46 · prototype

```
Id Process::GetId(const Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992451)

Комментарий исходника

```
Returns the underlying process Id for a process identified by the given context.
```

<a id="sym-992492"></a>

## Process::GetHandle

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 49 · prototype

```
Handle Process::GetHandle(const Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992452)

Комментарий исходника

```
Returns the underlying process handle for a process identified by the given context.
```

<a id="sym-992493"></a>

## Process::GetStdOutData

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 52 · prototype

```
std::wstring Process::GetStdOutData(const Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992453)

Комментарий исходника

```
Returns the underlying stdout data for a process identified by the given context.
```

<a id="sym-992494"></a>

## Process::Spawn

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 56 · prototype

```
Context * Process::Spawn(const wchar_t * exePath,const wchar_t * workingDirectory,const wchar_t * commandLine,const void * environmentBlock,uint32_t flags)
```

[Разбор связанной реализации](symbols-0993.md#sym-992455)

Комментарий исходника

```
Spawns a new process.
```

<a id="sym-992495"></a>

## Process::Destroy

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 59 · prototype

```
void Process::Destroy(Context * & context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992456)

Комментарий исходника

```
Destroys a spawned process.
```

<a id="sym-992496"></a>

## Process::ResumeMainThread

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 62 · prototype

```
void Process::ResumeMainThread(Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992457)

Комментарий исходника

```
Resumes a process that was spawned in a suspended state.
```

<a id="sym-992497"></a>

## Process::Wait

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 65 · prototype

```
unsigned int Process::Wait(Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992458)

Комментарий исходника

```
Waits until a spawned process has exited.
```

<a id="sym-992498"></a>

## Process::Wait

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 68 · prototype

```
unsigned int Process::Wait(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992459)

Комментарий исходника

```
Waits until the given process has exited.
```

<a id="sym-992499"></a>

## Process::Terminate

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 71 · prototype

```
void Process::Terminate(Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992460)

Комментарий исходника

```
Terminates a spawned process.
```

<a id="sym-992500"></a>

## Process::Terminate

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 74 · prototype

```
void Process::Terminate(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992461)

Комментарий исходника

```
Terminates the given process.
```

<a id="sym-992501"></a>

## Process::Open

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 78 · prototype

```
Handle Process::Open(Id processId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992462)

Комментарий исходника

```
Opens a process with the given Id for full access.
```

<a id="sym-992502"></a>

## Process::Close

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 81 · prototype

```
void Process::Close(Handle & handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992463)

Комментарий исходника

```
Closes an opened process.
```

<a id="sym-992503"></a>

## Process::Suspend

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 85 · prototype

```
void Process::Suspend(Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992464)

Комментарий исходника

```
Suspends a process.
```

<a id="sym-992504"></a>

## Process::Suspend

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 88 · prototype

```
void Process::Suspend(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992465)

Комментарий исходника

```
Suspends a process.
```

<a id="sym-992505"></a>

## Process::Resume

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 91 · prototype

```
void Process::Resume(Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992466)

Комментарий исходника

```
Resumes a suspended process.
```

<a id="sym-992506"></a>

## Process::Resume

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 94 · prototype

```
void Process::Resume(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992467)

Комментарий исходника

```
Resumes a suspended process.
```

<a id="sym-992507"></a>

## Process::IsActive

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 97 · prototype

```
bool Process::IsActive(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992468)

Комментарий исходника

```
Returns whether the given process is still active.
```

<a id="sym-992508"></a>

## Process::IsWoW64

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 100 · prototype

```
bool Process::IsWoW64(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992469)

Комментарий исходника

```
Returns whether the given process runs under Wow64 (32-bit emulation on 64-bit versions of Windows).
```

<a id="sym-992509"></a>

## Process::ReadProcessMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 103 · prototype

```
void Process::ReadProcessMemory(Handle handle,const void * srcAddress,void * destBuffer,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992470)

Комментарий исходника

```
Reads from process memory.
```

<a id="sym-992510"></a>

## Process::WriteProcessMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 106 · prototype

```
void Process::WriteProcessMemory(Handle handle,void * destAddress,const void * srcBuffer,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992471)

Комментарий исходника

```
Writes to process memory.
```

<a id="sym-992511"></a>

## Process::ReadProcessMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 110 · function

```
T Process::ReadProcessMemory(Handle handle,const void * srcAddress)
```

AST · строки 110–116

```
112 Объявляет — T value = {};
113 Вызывает ReadProcessMemory(handle, srcAddress, &value, sizeof(T))
115 Возвращает value
```

<a id="sym-992512"></a>

## Process::WriteProcessMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 120 · function

```
void Process::WriteProcessMemory(Handle handle,void * destAddress,const T & value)
```

AST · строки 120–123

```
122 Вызывает WriteProcessMemory(handle, destAddress, &value, sizeof(T))
```

<a id="sym-992513"></a>

## Process::ScanMemoryRange

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 126 · prototype

```
void * Process::ScanMemoryRange(Handle handle,const void * lowerBound,const void * upperBound,size_t size,size_t alignment)
```

[Разбор связанной реализации](symbols-0993.md#sym-992472)

Комментарий исходника

```
Scans a region of memory in the given process until a free block of a given size is found. Will only consider blocks at addresses with the given alignment.
```

<a id="sym-992514"></a>

## Process::ConvertPageProtectionToExecutableProtection

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 129 · prototype

```
uint32_t Process::ConvertPageProtectionToExecutableProtection(uint32_t protection)
```

[Разбор связанной реализации](symbols-0993.md#sym-992473)

Комментарий исходника

```
Converts any combination of page protection flags (e.g. PAGE_NOACCESS, PAGE_GUARD, ...) to protection flags that specify an executable page (e.g. PAGE_EXECUTE).
```

<a id="sym-992515"></a>

## Process::MakePagesExecutable

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 132 · prototype

```
void Process::MakePagesExecutable(Handle handle,void * address,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992474)

Комментарий исходника

```
Makes the memory pages in the given region executable (in case they aren't already), while keeping other protection flags intact.
```

<a id="sym-992516"></a>

## Process::FlushInstructionCache

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 135 · prototype

```
void Process::FlushInstructionCache(Handle handle,void * address,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992475)

Комментарий исходника

```
Flushes a process's instruction cache.
```

<a id="sym-992517"></a>

## Process::CreateEnvironment

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 139 · prototype

```
Environment Process::CreateEnvironment(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992476)

Комментарий исходника

```
Reads and reads the environment of a given process.
```

<a id="sym-992518"></a>

## Process::CreateEnvironment

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 142 · prototype

```
Environment Process::CreateEnvironment(Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992477)

Комментарий исходника

```
Reads the environment of a process identified by the given context.
```

<a id="sym-992519"></a>

## Process::DestroyEnvironment

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 145 · prototype

```
void Process::DestroyEnvironment(Environment & environment)
```

[Разбор связанной реализации](symbols-0993.md#sym-992478)

Комментарий исходника

```
Destroys an environment.
```

<a id="sym-992520"></a>

## Process::EnumerateThreads

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 150 · prototype

```
std::vector<Thread::Id> Process::EnumerateThreads(Id processId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992479)

Комментарий исходника

```
Enumerates all threads of a process. Only call on suspended processes.
BEGIN EPIC MOD
```

<a id="sym-992521"></a>

## Process::EnumerateModules

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 155 · prototype

```
std::vector<Module> Process::EnumerateModules(Handle handle)
```

Комментарий исходника

```
Enumerates all modules of a process. Only call on suspended processes.
BEGIN EPIC MOD
```

<a id="sym-992522"></a>

## Process::GetImagePath

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 159 · prototype

```
Filesystem::Path Process::GetImagePath(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992481)

Комментарий исходника

```
Returns the full path of a process's image, e.g. "C:\Directory\Application.exe".
```

<a id="sym-992523"></a>

## Process::GetModuleSize

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 162 · prototype

```
uint32_t Process::GetModuleSize(Handle handle,void * moduleBase)
```

[Разбор связанной реализации](symbols-0993.md#sym-992482)

Комментарий исходника

```
Returns the size of a module loaded into the virtual address space of a given process.
```

<a id="sym-992524"></a>

## Process::DumpMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 166 · prototype

```
void Process::DumpMemory(Handle handle,const void * address,size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992484)

Комментарий исходника

```
Dumps any process's memory.
```

<a id="sym-992525"></a>

## Process::CreateEnvironmentFromMap

Source/Developer/Windows/LiveCoding/Private/External/LC_Process.h, строка 169 · prototype

```
Environment * Process::CreateEnvironmentFromMap(const TMap<FString,FString> & Pairs)
```

[Разбор связанной реализации](symbols-0993.md#sym-992483)

Комментарий исходника

```
BEGIN EPIC MOD - Allow passing environment block for linker
```

<a id="sym-992526"></a>

## restart::Startup

Source/Developer/Windows/LiveCoding/Private/External/LC_Restart.cpp, строка 25 · function

```
void restart::Startup(void)
```

AST · строки 25–32

```
27 Объявляет — const Process::Id processId = Process::Current::GetId();
29 Записывает в g_requestRestart значение new Event(primitiveNames::RequestRestart(processId).c_str(), Event::Type::AUTO_RESET)
30 Записывает в g_restartPrepared значение new Event(primitiveNames::PreparedRestart(processId).c_str(), Event::Type::AUTO_RESET)
31 Записывает в g_executeRestart значение new Event(primitiveNames::Restart(processId).c_str(), Event::Type::AUTO_RESET)
```

<a id="sym-992527"></a>

## restart::Shutdown

Source/Developer/Windows/LiveCoding/Private/External/LC_Restart.cpp, строка 35 · function

```
void restart::Shutdown(void)
```

AST · строки 35–40

```
37 Вызывает memory::DeleteAndNull(g_requestRestart)
38 Вызывает memory::DeleteAndNull(g_restartPrepared)
39 Вызывает memory::DeleteAndNull(g_executeRestart)
```

<a id="sym-992528"></a>

## restart::WasRequested

Source/Developer/Windows/LiveCoding/Private/External/LC_Restart.cpp, строка 43 · function

```
int restart::WasRequested(void)
```

AST · строки 43–52

```
46 Если (g_requestRestart->TryWait())
48   Возвращает 1
51 Возвращает 0
```

<a id="sym-992529"></a>

## restart::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_Restart.cpp, строка 55 · function

```
void restart::Execute(lpp::RestartBehaviour behaviour,unsigned int exitCode)
```

AST · строки 55–88

```
58 Вызывает g_restartPrepared->Signal()
61 Вызывает g_executeRestart->Wait()
63 Выбор ветви — switch (behaviour)
66   Ветка lpp::LPP_RESTART_BEHAVIOR_REQUEST_EXIT
67     Вызывает FPlatformMisc::RequestExit(true)
68     Выходит из ближайшего цикла или switch — break;
72   Ветка lpp::LPP_RESTART_BEHAVIOUR_DEFAULT_EXIT
73     Вызывает ExitProcess(exitCode)
76   Ветка lpp::LPP_RESTART_BEHAVIOUR_EXIT_WITH_FLUSH
77     Вызывает exit(static_cast<int>(exitCode))
80   Ветка lpp::LPP_RESTART_BEHAVIOUR_EXIT
81     Вызывает _Exit(static_cast<int>(exitCode))
84   Ветка lpp::LPP_RESTART_BEHAVIOUR_INSTANT_TERMINATION
85     Вызывает ::TerminateProcess(::GetCurrentProcess(), exitCode)
86     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-992530"></a>

## restart::Startup

Source/Developer/Windows/LiveCoding/Private/External/LC_Restart.h, строка 12 · prototype

```
void restart::Startup(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992526)

<a id="sym-992531"></a>

## restart::Shutdown

Source/Developer/Windows/LiveCoding/Private/External/LC_Restart.h, строка 13 · prototype

```
void restart::Shutdown(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992527)

<a id="sym-992532"></a>

## restart::WasRequested

Source/Developer/Windows/LiveCoding/Private/External/LC_Restart.h, строка 15 · prototype

```
int restart::WasRequested(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992528)

<a id="sym-992533"></a>

## restart::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_Restart.h, строка 16 · prototype

```
void restart::Execute(lpp::RestartBehaviour behaviour,unsigned int exitCode)
```

[Разбор связанной реализации](symbols-0993.md#sym-992529)

<a id="sym-992534"></a>

## Semaphore::Semaphore

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.cpp, строка 14 · function

```
Semaphore::Semaphore(unsigned int initialValue,unsigned int maximumValue)
```

AST · строки 14–17

```
14 Инициализирует — : m_sema(::CreateSemaphore(nullptr, static_cast<LONG>(initialValue), static_cast<LONG>(maximumValue), nullptr))
16 Пустое тело функции.
```

<a id="sym-992535"></a>

## Semaphore::~Semaphore

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.cpp, строка 20 · function

```
Semaphore::~Semaphore(void)
```

AST · строки 20–23

```
22 Вызывает ::CloseHandle(m_sema)
```

<a id="sym-992536"></a>

## Semaphore::Signal

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.cpp, строка 26 · function

```
void Semaphore::Signal(void)
```

AST · строки 26–29

```
28 Вызывает ::ReleaseSemaphore(m_sema, 1, nullptr)
```

<a id="sym-992537"></a>

## Semaphore::Wait

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.cpp, строка 32 · function

```
bool Semaphore::Wait(void)
```

Возвращает результат WaitTimeout с аргументами INFINITE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает WaitTimeout(INFINITE)
```

<a id="sym-992538"></a>

## Semaphore::WaitTimeout

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.cpp, строка 38 · function

```
bool Semaphore::WaitTimeout(unsigned int milliSeconds)
```

AST · строки 38–66

```
40 Объявляет — const DWORD result = ::WaitForSingleObject(m_sema, milliSeconds);
41 Выбор ветви — switch (result)
43   Ветка WAIT_OBJECT_0
45     Возвращает true
47   Ветка WAIT_TIMEOUT
49     Если (milliSeconds == INFINITE)
51       Вызывает LC_ERROR_DEV("%s", "Semaphore timed out.")
53     Возвращает false
55   Ветка WAIT_ABANDONED
56     Вызывает LC_ERROR_DEV("%s", "Wait() was called on a stale semaphore which was not released by the owning thread.")
57     Возвращает false
59   Ветка WAIT_FAILED
60     Вызывает LC_ERROR_DEV("%s", "Failed to Wait() on a semaphore.")
61     Возвращает false
63   Ветка default
64     Возвращает false
```

<a id="sym-992539"></a>

## Semaphore::TryWait

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.cpp, строка 69 · function

```
bool Semaphore::TryWait(void)
```

Возвращает результат WaitTimeout с аргументами 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает WaitTimeout(0u)
```

<a id="sym-992540"></a>

## Semaphore::Semaphore

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.h, строка 14 · prototype

```
Semaphore::Semaphore(unsigned int initialValue,unsigned int maximumValue)
```

[Разбор связанной реализации](symbols-0993.md#sym-992534)

<a id="sym-992541"></a>

## Semaphore::~Semaphore

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.h, строка 15 · prototype

```
Semaphore::~Semaphore(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992535)

<a id="sym-992542"></a>

## Semaphore::Signal

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.h, строка 18 · prototype

```
void Semaphore::Signal(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992536)

Комментарий исходника

```
Signals the semaphore.
```

<a id="sym-992543"></a>

## Semaphore::Wait

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.h, строка 21 · prototype

```
bool Semaphore::Wait(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992537)

Комментарий исходника

```
Waits until the semaphore becomes signaled, blocking.
```

<a id="sym-992544"></a>

## Semaphore::WaitTimeout

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.h, строка 25 · prototype

```
bool Semaphore::WaitTimeout(unsigned int milliSeconds)
```

[Разбор связанной реализации](symbols-0993.md#sym-992538)

Комментарий исходника

```
Waits until the semaphore becomes signaled, blocking until the timeout is reached.
Returns whether the semaphore was signaled.
```

<a id="sym-992545"></a>

## Semaphore::TryWait

Source/Developer/Windows/LiveCoding/Private/External/LC_Semaphore.h, строка 28 · prototype

```
bool Semaphore::TryWait(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992539)

Комментарий исходника

```
Returns whether the semaphore was signaled, non-blocking.
```

<a id="sym-992546"></a>

## shortcut::ConvertKeysToShortcut

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.cpp, строка 13 · function

```
int shortcut::ConvertKeysToShortcut(bool control,bool alt,bool shift,unsigned int virtualKey)
```

AST · строки 13–21

```
15 Объявляет — int shortcutValue = static_cast<int>(virtualKey & 0xFFu);
16 Обновляет shortcutValue операцией |= с control ? (1 << 8) : 0
17 Обновляет shortcutValue операцией |= с alt ? (1 << 9) : 0
18 Обновляет shortcutValue операцией |= с shift ? (1 << 10) : 0
20 Возвращает shortcutValue
```

<a id="sym-992547"></a>

## shortcut::ContainsControl

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.cpp, строка 24 · function

```
bool shortcut::ContainsControl(int shortcutValue)
```

AST · строки 24–27

```
26 Возвращает (shortcutValue & (1 << 8)) != 0
```

<a id="sym-992548"></a>

## shortcut::ContainsAlt

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.cpp, строка 30 · function

```
bool shortcut::ContainsAlt(int shortcutValue)
```

AST · строки 30–33

```
32 Возвращает (shortcutValue & (1 << 9)) != 0
```

<a id="sym-992549"></a>

## shortcut::ContainsShift

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.cpp, строка 36 · function

```
bool shortcut::ContainsShift(int shortcutValue)
```

AST · строки 36–39

```
38 Возвращает (shortcutValue & (1 << 10)) != 0
```

<a id="sym-992550"></a>

## shortcut::GetVirtualKeyCode

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.cpp, строка 42 · function

```
int shortcut::GetVirtualKeyCode(int shortcutValue)
```

AST · строки 42–45

```
44 Возвращает shortcutValue & 0xFF
```

<a id="sym-992551"></a>

## shortcut::ConvertShortcutToText

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.cpp, строка 48 · function

```
std::wstring shortcut::ConvertShortcutToText(int shortcutValue)
```

AST · строки 48–90

```
50 Объявляет — const bool control = ContainsControl(shortcutValue);
51 Объявляет — const bool alt = ContainsAlt(shortcutValue);
52 Объявляет — const bool shift = ContainsShift(shortcutValue);
53 Объявляет — const int virtualKey = GetVirtualKeyCode(shortcutValue);
56 Объявляет — const size_t MANDATORY_KEY_COUNT = 3u;
57 Объявляет — const unsigned int MANDATORY_KEYS[MANDATORY_KEY_COUNT] = { VK_CONTROL, VK_MENU, VK_SHIFT };
58 Объявляет — const bool MANDATORY_KEYS_DOWN[MANDATORY_KEY_COUNT] = { control, alt, shift };
60 Объявляет — std::wstring text;
61 Цикл — for (unsigned int i = 0u; i < MANDATORY_KEY_COUNT; ++i)
63   Если (MANDATORY_KEYS_DOWN[i])
65     Объявляет — const UINT scanCode = ::MapVirtualKey(MANDATORY_KEYS[i], MAPVK_VK_TO_VSC);
67     Объявляет — wchar_t buffer[1024] = {};
68     Вызывает ::GetKeyNameText(static_cast<LONG>(scanCode << 16), buffer, 1024)
71     Если (text.size() != 0u)
73       Обновляет text операцией += с L"+"
75     Обновляет text операцией += с buffer
80 Объявляет — const UINT scanCode = ::MapVirtualKey(static_cast<UINT>(virtualKey), MAPVK_VK_TO_VSC);
82 Объявляет — wchar_t buffer[1024] = {};
83 Вызывает ::GetKeyNameText(static_cast<LONG>(scanCode << 16), buffer, 1024)
85 Обновляет text операцией += с L"+"
86 Обновляет text операцией += с buffer
89 Возвращает text
```

<a id="sym-992552"></a>

## shortcut::ConvertKeysToShortcut

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.h, строка 14 · prototype

```
int shortcut::ConvertKeysToShortcut(bool control,bool alt,bool shift,unsigned int virtualKey)
```

[Разбор связанной реализации](symbols-0993.md#sym-992546)

<a id="sym-992553"></a>

## shortcut::ContainsControl

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.h, строка 15 · prototype

```
bool shortcut::ContainsControl(int shortcutValue)
```

[Разбор связанной реализации](symbols-0993.md#sym-992547)

<a id="sym-992554"></a>

## shortcut::ContainsAlt

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.h, строка 16 · prototype

```
bool shortcut::ContainsAlt(int shortcutValue)
```

[Разбор связанной реализации](symbols-0993.md#sym-992548)

<a id="sym-992555"></a>

## shortcut::ContainsShift

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.h, строка 17 · prototype

```
bool shortcut::ContainsShift(int shortcutValue)
```

[Разбор связанной реализации](symbols-0993.md#sym-992549)

<a id="sym-992556"></a>

## shortcut::GetVirtualKeyCode

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.h, строка 18 · prototype

```
int shortcut::GetVirtualKeyCode(int shortcutValue)
```

[Разбор связанной реализации](symbols-0993.md#sym-992550)

<a id="sym-992557"></a>

## shortcut::ConvertShortcutToText

Source/Developer/Windows/LiveCoding/Private/External/LC_Shortcut.h, строка 19 · prototype

```
std::wstring shortcut::ConvertShortcutToText(int shortcutValue)
```

[Разбор связанной реализации](symbols-0993.md#sym-992551)

<a id="sym-992558"></a>

## detail::ToWideString

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 21 · function

```
std::wstring detail::ToWideString(const char * utf8Str,size_t length)
```

AST · строки 21–29

```
23 Объявляет — const int sizeNeeded = ::MultiByteToWideChar(CP_UTF8, 0, utf8Str, static_cast<int>(length), NULL, 0);
25 Объявляет — wchar_t* wstrTo = static_cast<wchar_t*>(_alloca(static_cast<size_t>(sizeNeeded) * sizeof(wchar_t)));
27 Вызывает ::MultiByteToWideChar(CP_UTF8, 0, utf8Str, static_cast<int>(length), wstrTo, sizeNeeded)
28 Возвращает std::wstring(wstrTo, static_cast<size_t>(sizeNeeded))
```

<a id="sym-992559"></a>

## detail::Matches

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 33 · function

```
bool detail::Matches(const T * str1,const T * str2)
```

AST · строки 33–54

```
35 Объявляет — unsigned int index = 0u;
36 Объявляет — T c1 = str1[index];
37 Объявляет — T c2 = str2[index];
39 Цикл с условием — while ((c1 != '\0') && (c2 != '\0'))
41   Если (c1 != c2)
44     Возвращает false
47   Операция — ++index
48   Записывает в c1 значение str1[index]
49   Записывает в c2 значение str2[index]
53 Возвращает (c1 == c2)
```

<a id="sym-992560"></a>

## detail::StartsWith

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 58 · function

```
bool detail::StartsWith(const T * str,const T * subString)
```

AST · строки 58–85

```
60 Объявляет — unsigned int index = 0u;
61 Объявляет — T c1 = str[index];
62 Объявляет — T c2 = subString[index];
64 Цикл с условием — while ((c1 != '\0') && (c2 != '\0'))
66   Если (c1 != c2)
69     Возвращает false
72   Операция — ++index
73   Записывает в c1 значение str[index]
74   Записывает в c2 значение subString[index]
79 Если ((c1 == '\0') && (c2 != '\0'))
81   Возвращает false
84 Возвращает true
```

<a id="sym-992561"></a>

## detail::StartsWithEx

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 89 · function

```
const T * detail::StartsWithEx(const T * str,const T * subString)
```

AST · строки 89–108

```
91 Цикл — for (;;)
94   Объявляет — T c2 = *subString++;
95   Если (c2 == 0)
97     Возвращает str
102   Объявляет — T c1 = *str++;
103   Если (c1 != c2)
105     Возвращает nullptr
```

<a id="sym-992562"></a>

## detail::MatchesWildcardRecursive

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 111 · function

```
bool detail::MatchesWildcardRecursive(const T * target,const T * wildcard)
```

AST · строки 111–164

```
113 Цикл — for (;;)
115   Объявляет — T w = *wildcard++;
118   Если (w == 0)
120     Возвращает *target == 0
124   Иначе
124     Если (w == '*')
128       Цикл — for (; *wildcard == '*'; ++wildcard)
132       Записывает в w значение *wildcard++
135       Если (w == 0)
137         Возвращает true
144       Цикл — for (;;)
146         Объявляет — T t = *target++;
147         Если (t == 0)
149           Возвращает false
151         Иначе
151           Если (t == w && MatchesWildcardRecursive(target, wildcard))
153             Возвращает true
159     Иначе
159       Если (w != *target++)
161         Возвращает false
```

<a id="sym-992563"></a>

## detail::WideFindOffset

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 167 · function

```
size_t detail::WideFindOffset(const std::wstring & haystack,const std::wstring & needle)
```

AST · строки 167–183

```
169 Ветка препроцессора — #if defined(__clang__) && defined(_MSC_VER) && _MSVC_LANG > 201402L && __clang_major__ < 13
171   Объявляет — const wchar_t* found = ::wcsstr(haystack.c_str(), needle.c_str());
172   Если (found)
174     Возвращает static_cast<size_t>(found - haystack.c_str())
176   Иначе
178     Возвращает std::wstring::npos
180   Ветка препроцессора — #else
181     Возвращает haystack.find(needle)
```

<a id="sym-992564"></a>

## string::ToWideString

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 191 · function

```
std::wstring string::ToWideString(const char * utf8Str)
```

AST · строки 191–194

```
193 Возвращает detail::ToWideString(utf8Str, strlen(utf8Str))
```

<a id="sym-992565"></a>

## string::ToWideString

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 197 · function

```
std::wstring string::ToWideString(const char * utf8Str,size_t count)
```

AST · строки 197–209

```
199 Объявляет — size_t length = 0u;
201 Цикл с условием — while ((length < count) && (utf8Str[length] != '\0')) // END EPIC MOD
205   Операция — ++length
208 Возвращает detail::ToWideString(utf8Str, length)
```

<a id="sym-992566"></a>

## string::ToWideString

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 212 · function

```
std::wstring string::ToWideString(const std::string & str)
```

AST · строки 212–215

```
214 Возвращает detail::ToWideString(str.c_str(), str.length())
```

<a id="sym-992567"></a>

## string::Replace

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 218 · function

```
std::wstring string::Replace(const std::wstring & str,const std::wstring & from,const std::wstring & to)
```

AST · строки 218–230

```
220 Объявляет — std::wstring result = str;
223 Объявляет — size_t startPos = detail::WideFindOffset(str, from);
225 Если (startPos == std::wstring::npos)
226   Возвращает result
228 Вызывает result.replace(startPos, from.length(), to)
229 Возвращает result
```

<a id="sym-992568"></a>

## string::Replace

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 233 · function

```
std::string string::Replace(const std::string & str,const std::string & from,const std::string & to)
```

AST · строки 233–243

```
235 Объявляет — std::string result = str;
237 Объявляет — size_t startPos = str.find(from);
238 Если (startPos == std::string::npos)
239   Возвращает result
241 Вызывает result.replace(startPos, from.length(), to)
242 Возвращает result
```

<a id="sym-992569"></a>

## string::ReplaceAll

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 246 · function

```
std::string string::ReplaceAll(const std::string & str,const std::string & from,const std::string & to)
```

AST · строки 246–260

```
248 Объявляет — std::string result(str);
250 Цикл — for (;;)
252   Объявляет — const size_t pos = result.find(from);
253   Если (pos == std::string::npos)
255     Возвращает result
258   Вызывает result.replace(pos, from.length(), to)
```

<a id="sym-992570"></a>

## string::ReplaceAll

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 263 · function

```
std::wstring string::ReplaceAll(const std::wstring & str,const std::wstring & from,const std::wstring & to)
```

AST · строки 263–279

```
265 Объявляет — std::wstring result(str);
267 Цикл — for (;;)
270   Объявляет — const size_t pos = detail::WideFindOffset(result, from);
272   Если (pos == std::wstring::npos)
274     Возвращает result
277   Вызывает result.replace(pos, from.length(), to)
```

<a id="sym-992571"></a>

## string::EraseAll

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 282 · function

```
std::string string::EraseAll(const std::string & str,const std::string & subString)
```

AST · строки 282–297

```
284 Объявляет — const size_t subStringLength = subString.length();
285 Объявляет — std::string result(str);
287 Цикл — for (;;)
289   Объявляет — const size_t pos = result.find(subString);
290   Если (pos == std::string::npos)
292     Возвращает result
295   Вызывает result.erase(pos, subStringLength)
```

<a id="sym-992572"></a>

## string::EraseAll

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 300 · function

```
std::wstring string::EraseAll(const std::wstring & str,const std::wstring & subString)
```

AST · строки 300–317

```
302 Объявляет — const size_t subStringLength = subString.length();
303 Объявляет — std::wstring result(str);
305 Цикл — for (;;)
308   Объявляет — const size_t pos = detail::WideFindOffset(result, subString);
310   Если (pos == std::wstring::npos)
312     Возвращает result
315   Вызывает result.erase(pos, subStringLength)
```

<a id="sym-992573"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 320 · function

```
char * string::Find(char * str,const char * subString)
```

Возвращает результат strstr с аргументами str, subString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает strstr(str, subString)
```

<a id="sym-992574"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 326 · function

```
wchar_t * string::Find(wchar_t * str,const wchar_t * subString)
```

Возвращает результат wcsstr с аргументами str, subString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает wcsstr(str, subString)
```

<a id="sym-992575"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 332 · function

```
const char * string::Find(const char * str,const char * subString)
```

Возвращает результат strstr с аргументами str, subString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает strstr(str, subString)
```

<a id="sym-992576"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 338 · function

```
const wchar_t * string::Find(const wchar_t * str,const wchar_t * subString)
```

Возвращает результат wcsstr с аргументами str, subString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает wcsstr(str, subString)
```

<a id="sym-992577"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 344 · function

```
const wchar_t * string::Find(const wchar_t * str,size_t strLength,const wchar_t * subString,size_t subStringLength)
```

AST · строки 344–363

```
346 Объявляет — const wchar_t* end = str + strLength;
347 Цикл с условием — while (str < end - subStringLength)
349   Объявляет — size_t i = 0;
350   Цикл — for (; i < subStringLength; ++i)
352     Если (str[i] != subString[i])
353       Выходит из ближайшего цикла или switch — break;
356   Если (i == subStringLength)
357     Возвращает str
359   Операция — ++str
362 Возвращает nullptr
```

<a id="sym-992578"></a>

## string::Matches

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 366 · function

```
bool string::Matches(const char * str1,const char * str2)
```

Возвращает результат detail::Matches с аргументами str1, str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает detail::Matches(str1, str2)
```

<a id="sym-992579"></a>

## string::Matches

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 372 · function

```
bool string::Matches(const wchar_t * str1,const wchar_t * str2)
```

Возвращает результат detail::Matches с аргументами str1, str2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает detail::Matches(str1, str2)
```

<a id="sym-992580"></a>

## string::Contains

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 378 · function

```
bool string::Contains(const char * str,const char * subString)
```

AST · строки 378–381

```
380 Возвращает Find(str, subString) != nullptr
```

<a id="sym-992581"></a>

## string::Contains

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 384 · function

```
bool string::Contains(const wchar_t * str,const wchar_t * subString)
```

AST · строки 384–387

```
386 Возвращает Find(str, subString) != nullptr
```

<a id="sym-992582"></a>

## string::StartsWith

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 390 · function

```
bool string::StartsWith(const char * str,const char * subString)
```

Возвращает результат detail::StartsWith с аргументами str, subString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает detail::StartsWith(str, subString)
```

<a id="sym-992583"></a>

## string::StartsWith

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 396 · function

```
bool string::StartsWith(const wchar_t * str,const wchar_t * subString)
```

Возвращает результат detail::StartsWith с аргументами str, subString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает detail::StartsWith(str, subString)
```

<a id="sym-992584"></a>

## string::StartsWithEx

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 403 · function

```
const char * string::StartsWithEx(const char * str,const char * subString)
```

Возвращает результат detail::StartsWithEx с аргументами str, subString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает detail::StartsWithEx(str, subString)
```

<a id="sym-992585"></a>

## string::StartsWithEx

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 408 · function

```
const wchar_t * string::StartsWithEx(const wchar_t * str,const wchar_t * subString)
```

Возвращает результат detail::StartsWithEx с аргументами str, subString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает detail::StartsWithEx(str, subString)
```

<a id="sym-992586"></a>

## string::MatchWildcard

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 414 · function

```
bool string::MatchWildcard(const char * target,const char * wildcard)
```

Возвращает результат detail::MatchesWildcardRecursive с аргументами target, wildcard. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает detail::MatchesWildcardRecursive(target, wildcard)
```

<a id="sym-992587"></a>

## string::MatchWildcard

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 419 · function

```
bool string::MatchWildcard(const wchar_t * target,const wchar_t * wildcard)
```

Возвращает результат detail::MatchesWildcardRecursive с аргументами target, wildcard. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает detail::MatchesWildcardRecursive(target, wildcard)
```

<a id="sym-992588"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 426 · function

```
std::string string::ToUpper(const char * str)
```

AST · строки 426–437

```
428 Объявляет — std::string upperStr(str);
430 Объявляет — char* dest = &upperStr[0];
431 Цикл — for (size_t i = 0u; i < upperStr.size(); ++i)
433   Записывает в dest[i] значение static_cast<char>(::toupper(dest[i]))
436 Возвращает upperStr
```

<a id="sym-992589"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 440 · function

```
std::string string::ToUpper(const std::string & str)
```

AST · строки 440–443

```
442 Возвращает ToUpper(str.c_str())
```

<a id="sym-992590"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 446 · function

```
std::wstring string::ToUpper(const wchar_t * str)
```

AST · строки 446–457

```
448 Объявляет — std::wstring upperStr(str);
450 Объявляет — wchar_t* dest = &upperStr[0];
451 Цикл — for (size_t i = 0u; i < upperStr.size(); ++i)
453   Записывает в dest[i] значение static_cast<wchar_t>(::towupper(dest[i]))
456 Возвращает upperStr
```

<a id="sym-992591"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 460 · function

```
std::wstring string::ToUpper(const std::wstring & str)
```

AST · строки 460–463

```
462 Возвращает ToUpper(str.c_str())
```

<a id="sym-992592"></a>

## string::ToLower

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 466 · function

```
std::wstring string::ToLower(const wchar_t * str)
```

AST · строки 466–477

```
468 Объявляет — std::wstring lowerStr(str);
470 Объявляет — wchar_t* dest = &lowerStr[0];
471 Цикл — for (size_t i = 0u; i < lowerStr.size(); ++i)
473   Записывает в dest[i] значение static_cast<wchar_t>(::towlower(dest[i]))
476 Возвращает lowerStr
```

<a id="sym-992593"></a>

## string::ToLower

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 480 · function

```
std::wstring string::ToLower(const std::wstring & str)
```

AST · строки 480–483

```
482 Возвращает ToLower(str.c_str())
```

<a id="sym-992594"></a>

## string::MakeSafeName

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.cpp, строка 486 · function

```
std::wstring string::MakeSafeName(const std::wstring & name)
```

AST · строки 486–511

```
488 Объявляет — std::wstring safeName(name);
490 Объявляет — const size_t length = name.length();
491 Цикл — for (size_t i = 0u; i < length; ++i)
493   Если ((name[i] == '\\') || (name[i] == '/') || (name[i] == '*') || (name[i] == '?') || (name[i] == '"') || (name[i] == '<') || (name[i] == '>') || (name[i] == '|') || (name[i] == ':') || (name[i] == ';') || (name[i] == ',') || (name[i] == '.'))
506     Записывает в safeName[i] значение '_'
510 Возвращает safeName
```

<a id="sym-992595"></a>

## string::ToWideString

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 14 · prototype

```
std::wstring string::ToWideString(const char * utf8Str)
```

[Разбор связанной реализации](symbols-0993.md#sym-992564)

<a id="sym-992596"></a>

## string::ToWideString

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 15 · prototype

```
std::wstring string::ToWideString(const char * utf8Str,size_t count)
```

[Разбор связанной реализации](symbols-0993.md#sym-992565)

<a id="sym-992597"></a>

## string::ToWideString

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 16 · prototype

```
std::wstring string::ToWideString(const std::string & str)
```

[Разбор связанной реализации](symbols-0993.md#sym-992566)

<a id="sym-992598"></a>

## string::Replace

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 18 · prototype

```
std::string string::Replace(const std::string & str,const std::string & from,const std::string & to)
```

[Разбор связанной реализации](symbols-0993.md#sym-992568)

<a id="sym-992599"></a>

## string::Replace

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 19 · prototype

```
std::wstring string::Replace(const std::wstring & str,const std::wstring & from,const std::wstring & to)
```

[Разбор связанной реализации](symbols-0993.md#sym-992567)

<a id="sym-992600"></a>

## string::ReplaceAll

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 20 · prototype

```
std::string string::ReplaceAll(const std::string & str,const std::string & from,const std::string & to)
```

[Разбор связанной реализации](symbols-0993.md#sym-992569)

<a id="sym-992601"></a>

## string::ReplaceAll

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 21 · prototype

```
std::wstring string::ReplaceAll(const std::wstring & str,const std::wstring & from,const std::wstring & to)
```

[Разбор связанной реализации](symbols-0993.md#sym-992570)

<a id="sym-992602"></a>

## string::EraseAll

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 23 · prototype

```
std::string string::EraseAll(const std::string & str,const std::string & subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992571)

<a id="sym-992603"></a>

## string::EraseAll

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 24 · prototype

```
std::wstring string::EraseAll(const std::wstring & str,const std::wstring & subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992572)

<a id="sym-992604"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 26 · prototype

```
char * string::Find(char * str,const char * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992573)

<a id="sym-992605"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 27 · prototype

```
wchar_t * string::Find(wchar_t * str,const wchar_t * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992574)

<a id="sym-992606"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 29 · prototype

```
const char * string::Find(const char * str,const char * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992575)

<a id="sym-992607"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 30 · prototype

```
const wchar_t * string::Find(const wchar_t * str,const wchar_t * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992576)

<a id="sym-992608"></a>

## string::Find

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 31 · prototype

```
const wchar_t * string::Find(const wchar_t * str,size_t strLength,const wchar_t * subString,size_t subStringLength)
```

[Разбор связанной реализации](symbols-0993.md#sym-992577)

<a id="sym-992609"></a>

## string::Matches

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 33 · prototype

```
bool string::Matches(const char * str1,const char * str2)
```

[Разбор связанной реализации](symbols-0993.md#sym-992578)

<a id="sym-992610"></a>

## string::Matches

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 34 · prototype

```
bool string::Matches(const wchar_t * str1,const wchar_t * str2)
```

[Разбор связанной реализации](symbols-0993.md#sym-992579)

<a id="sym-992611"></a>

## string::Contains

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 36 · prototype

```
bool string::Contains(const char * str,const char * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992580)

<a id="sym-992612"></a>

## string::Contains

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 37 · prototype

```
bool string::Contains(const wchar_t * str,const wchar_t * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992581)

<a id="sym-992613"></a>

## string::StartsWith

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 39 · prototype

```
bool string::StartsWith(const char * str,const char * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992582)

<a id="sym-992614"></a>

## string::StartsWith

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 40 · prototype

```
bool string::StartsWith(const wchar_t * str,const wchar_t * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992583)

<a id="sym-992615"></a>

## string::StartsWithEx

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 43 · prototype

```
const char * string::StartsWithEx(const char * str,const char * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992584)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-992616"></a>

## string::StartsWithEx

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 44 · prototype

```
const wchar_t * string::StartsWithEx(const wchar_t * str,const wchar_t * subString)
```

[Разбор связанной реализации](symbols-0993.md#sym-992585)

<a id="sym-992617"></a>

## string::MatchWildcard

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 46 · prototype

```
bool string::MatchWildcard(const char * target,const char * wildcard)
```

[Разбор связанной реализации](symbols-0993.md#sym-992586)

<a id="sym-992618"></a>

## string::MatchWildcard

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 47 · prototype

```
bool string::MatchWildcard(const wchar_t * target,const wchar_t * wildcard)
```

[Разбор связанной реализации](symbols-0993.md#sym-992587)

<a id="sym-992619"></a>

## string::ToLower

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 50 · function

```
char string::ToLower(char c)
```

AST · строки 50–53

```
52 Возвращает static_cast<char>(::tolower(c))
```

<a id="sym-992620"></a>

## string::ToLower

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 55 · function

```
wchar_t string::ToLower(wchar_t c)
```

AST · строки 55–58

```
57 Возвращает static_cast<wchar_t>(::towlower(c))
```

<a id="sym-992621"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 60 · function

```
char string::ToUpper(char c)
```

AST · строки 60–63

```
62 Возвращает static_cast<char>(::toupper(c))
```

<a id="sym-992622"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 65 · function

```
wchar_t string::ToUpper(wchar_t c)
```

AST · строки 65–68

```
67 Возвращает static_cast<wchar_t>(::towupper(c))
```

<a id="sym-992623"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 71 · prototype

```
std::string string::ToUpper(const char * str)
```

[Разбор связанной реализации](symbols-0993.md#sym-992588)

<a id="sym-992624"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 72 · prototype

```
std::string string::ToUpper(const std::string & str)
```

[Разбор связанной реализации](symbols-0993.md#sym-992589)

<a id="sym-992625"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 73 · prototype

```
std::wstring string::ToUpper(const wchar_t * str)
```

[Разбор связанной реализации](symbols-0993.md#sym-992590)

<a id="sym-992626"></a>

## string::ToUpper

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 74 · prototype

```
std::wstring string::ToUpper(const std::wstring & str)
```

[Разбор связанной реализации](symbols-0993.md#sym-992591)

<a id="sym-992627"></a>

## string::ToLower

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 76 · prototype

```
std::wstring string::ToLower(const wchar_t * str)
```

[Разбор связанной реализации](symbols-0993.md#sym-992592)

<a id="sym-992628"></a>

## string::ToLower

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 77 · prototype

```
std::wstring string::ToLower(const std::wstring & str)
```

[Разбор связанной реализации](symbols-0993.md#sym-992593)

<a id="sym-992629"></a>

## string::MakeSafeName

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 80 · prototype

```
std::wstring string::MakeSafeName(const std::wstring & name)
```

[Разбор связанной реализации](symbols-0993.md#sym-992594)

Комментарий исходника

```
Turns invalid characters (\ / : * ? " < > | : ; , .) in file names, names for OS objects, etc. into underscores
```

<a id="sym-992630"></a>

## string::GetLength

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 83 · function

```
size_t string::GetLength(const char * str)
```

Возвращает результат strlen с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает strlen(str)
```

<a id="sym-992631"></a>

## string::GetLength

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 89 · function

```
size_t string::GetLength(const wchar_t * str)
```

Возвращает результат wcslen с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает wcslen(str)
```

<a id="sym-992632"></a>

## string::StringToInt

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 97 · function

```
T string::StringToInt(const wchar_t * str)
```

AST · строки 97–100

```
99 Возвращает static_cast<T>(::_wtoi(str))
```

<a id="sym-992633"></a>

## string::IntToString

Source/Developer/Windows/LiveCoding/Private/External/LC_StringUtil.h, строка 103 · function

```
std::wstring string::IntToString(T value)
```

AST · строки 103–110

```
106 Объявляет — wchar_t result[22u] = {};
107 Вызывает _itow_s(static_cast<int>(value), result, 10)
109 Возвращает std::wstring(result)
```

<a id="sym-992634"></a>

## StrongTypedef::StrongTypedef

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 20 · function

```
StrongTypedef::StrongTypedef(void)
```

AST · строки 20–23

```
21 Инициализирует — : m_value()
22 Пустое тело функции.
```

<a id="sym-992635"></a>

## StrongTypedef::StrongTypedef

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 26 · function

```
StrongTypedef::StrongTypedef(T value)
```

AST · строки 26–29

```
27 Инициализирует — : m_value(value)
28 Пустое тело функции.
```

<a id="sym-992636"></a>

## StrongTypedef::operator T

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 32 · function

```
StrongTypedef::operator T(void) const
```

Границы Ctags · строки 32–35

```
34 Возвращает m_value
```

<a id="sym-992637"></a>

## StrongTypedef::operator +

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 38 · function

```
T StrongTypedef::operator +(void) const
```

AST · строки 38–41

```
40 Возвращает m_value
```

<a id="sym-992638"></a>

## StrongTypedef::operator ==

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 44 · function

```
bool StrongTypedef::operator ==(StrongTypedef<T> other) const
```

AST · строки 44–47

```
46 Возвращает (m_value == other.m_value)
```

<a id="sym-992639"></a>

## StrongTypedef::operator !=

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 50 · function

```
bool StrongTypedef::operator !=(StrongTypedef<T> other) const
```

AST · строки 50–53

```
52 Возвращает (m_value != other.m_value)
```

<a id="sym-992640"></a>

## StrongTypedef::operator =

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 56 · function

```
StrongTypedef<T> & StrongTypedef::operator =(T value)
```

Границы Ctags · строки 56–60

```
58 Записывает в m_value значение value
59 Возвращает *this
```

<a id="sym-992641"></a>

## StrongTypedef::Access

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 63 · function

```
T * StrongTypedef::Access(void)
```

Применяет унарный оператор & к m_value и возвращает результат.

AST · строки 63–66

```
65 Возвращает &m_value
```

<a id="sym-992642"></a>

## StrongTypedef::Access

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 69 · function

```
const T * StrongTypedef::Access(void) const
```

Применяет унарный оператор & к m_value и возвращает результат.

AST · строки 69–72

```
71 Возвращает &m_value
```

<a id="sym-992643"></a>

## std::hash::operator ()

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 86 · function

```
std::size_t std::hash::operator ()(StrongTypedef<T> value) const
```

AST · строки 86–89

```
88 Возвращает +value
```

<a id="sym-992644"></a>

## std::equal_to::operator ()

Source/Developer/Windows/LiveCoding/Private/External/LC_StrongTypedef.h, строка 95 · function

```
bool std::equal_to::operator ()(StrongTypedef<T> lhs,StrongTypedef<T> rhs) const
```

AST · строки 95–98

```
97 Возвращает (lhs == rhs)
```

<a id="sym-992645"></a>

## syncPoint::Enter

Source/Developer/Windows/LiveCoding/Private/External/LC_SyncPoint.cpp, строка 24 · function

```
void syncPoint::Enter(void)
```

AST · строки 24–35

```
27 Если (!g_isSyncPointUsed)
29   Завершает вызов без значения
33 Вызывает g_dllSyncPoint.Signal()
34 Вызывает g_enterUserSyncPoint.Wait()
```

<a id="sym-992646"></a>

## syncPoint::Leave

Source/Developer/Windows/LiveCoding/Private/External/LC_SyncPoint.cpp, строка 38 · function

```
void syncPoint::Leave(void)
```

AST · строки 38–48

```
41 Если (!g_isSyncPointUsed)
43   Завершает вызов без значения
47 Вызывает g_leaveUserSyncPoint.Signal()
```

<a id="sym-992647"></a>

## syncPoint::EnterTarget

Source/Developer/Windows/LiveCoding/Private/External/LC_SyncPoint.cpp, строка 51 · function

```
void syncPoint::EnterTarget(void)
```

AST · строки 51–65

```
55 Объявляет — CriticalSection::ScopedLock lock(&g_syncPointCS);
56 Записывает в g_isSyncPointUsed значение true
59 Если (g_dllSyncPoint.TryWait())
62   Вызывает g_enterUserSyncPoint.Signal()
63   Вызывает g_leaveUserSyncPoint.Wait()
```

<a id="sym-992648"></a>

## syncPoint::Enter

Source/Developer/Windows/LiveCoding/Private/External/LC_SyncPoint.h, строка 14 · prototype

```
void syncPoint::Enter(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992645)

Комментарий исходника

```
Called when a host process wants to enter the sync point
```

<a id="sym-992649"></a>

## syncPoint::Leave

Source/Developer/Windows/LiveCoding/Private/External/LC_SyncPoint.h, строка 17 · prototype

```
void syncPoint::Leave(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992646)

Комментарий исходника

```
Called when a host process wants to leave the sync point
```

<a id="sym-992650"></a>

## syncPoint::EnterTarget

Source/Developer/Windows/LiveCoding/Private/External/LC_SyncPoint.h, строка 20 · prototype

```
void syncPoint::EnterTarget(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992647)

Комментарий исходника

```
Called by the LPP API when user code in a target process wants to enter the sync point
```

<a id="sym-992651"></a>

## Thread::Current::SetName

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 21 · function

```
void Thread::Current::SetName(const char * name)
```

Границы Ctags · строки 21–48

```
23 Объявляет — const DWORD MS_VC_EXCEPTION = 0x406D1388;
25 Операция — struct THREADNAME_INFO { ULONG_PTR dwType; // Must be 0x1000. ULONG_PTR szName; // Pointer to name (in user addr space). ULONG_PTR dwThreadID; // Thread ID (-1 = caller thread). ULONG_PTR dwFlags; // Reserved for future use, must be zero. }
35 Объявляет — THREADNAME_INFO info;
36 Записывает в info.dwType значение 0x1000
37 Записывает в info.szName значение reinterpret_cast<ULONG_PTR>(name)
38 Записывает в info.dwThreadID значение static_cast<ULONG_PTR>(-1)
39 Записывает в info.dwFlags значение 0
41 Операция — __try { RaiseException(MS_VC_EXCEPTION, 0, 4u, reinterpret_cast<ULONG_PTR*>(&info)); } __except (EXCEPTION_EXECUTE_HANDLER) { }
```

<a id="sym-992652"></a>

## Thread::Current::SleepSeconds

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 51 · function

```
void Thread::Current::SleepSeconds(unsigned int seconds)
```

Границы Ctags · строки 51–54

```
53 Вызывает ::Sleep(seconds * 1000u)
```

<a id="sym-992653"></a>

## Thread::Current::SleepMilliSeconds

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 57 · function

```
void Thread::Current::SleepMilliSeconds(unsigned int milliSeconds)
```

Границы Ctags · строки 57–60

```
59 Вызывает ::Sleep(milliSeconds)
```

<a id="sym-992654"></a>

## Thread::Current::Yield

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 63 · function

```
void Thread::Current::Yield(void)
```

Границы Ctags · строки 63–66

```
65 Вызывает ::_mm_pause()
```

<a id="sym-992655"></a>

## Thread::Current::GetId

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 69 · function

```
Thread::Id Thread::Current::GetId(void)
```

Границы Ctags · строки 69–72

```
71 Возвращает Thread::Id(::GetCurrentThreadId())
```

<a id="sym-992656"></a>

## Thread::Create

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 75 · function

```
Thread::Handle Thread::Create(unsigned int stackSize,Function function,void * context)
```

AST · строки 75–87

```
77 Объявляет — const uintptr_t result = _beginthreadex(nullptr, stackSize, function, context, 0u, nullptr);
78 Если (result == 0u)
80   Объявляет — const DWORD error = ::GetLastError();
81   Вызывает LC_ERROR_USER("Error 0x%X while trying to create thread", error)
85 Возвращает Thread::Handle(reinterpret_cast<Windows::HANDLE>(result))
```

<a id="sym-992657"></a>

## Thread::Join

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 90 · function

```
void Thread::Join(Handle handle)
```

AST · строки 90–93

```
92 Вызывает ::WaitForSingleObject(+handle, INFINITE)
```

<a id="sym-992658"></a>

## Thread::Terminate

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 96 · function

```
void Thread::Terminate(Handle handle)
```

AST · строки 96–99

```
98 Вызывает ::TerminateThread(+handle, 0u)
```

<a id="sym-992659"></a>

## Thread::Open

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 102 · function

```
Thread::Handle Thread::Open(Id threadId)
```

AST · строки 102–107

```
105 Возвращает Thread::Handle(::OpenThread(THREAD_ALL_ACCESS, Windows::FALSE, +threadId))
```

<a id="sym-992660"></a>

## Thread::Close

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 110 · function

```
void Thread::Close(Handle & handle)
```

AST · строки 110–114

```
112 Вызывает ::CloseHandle(+handle)
113 Записывает в handle значение INVALID_HANDLE
```

<a id="sym-992661"></a>

## Thread::Suspend

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 117 · function

```
void Thread::Suspend(Handle handle)
```

AST · строки 117–120

```
119 Вызывает ::SuspendThread(+handle)
```

<a id="sym-992662"></a>

## Thread::Resume

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 123 · function

```
void Thread::Resume(Handle handle)
```

AST · строки 123–126

```
125 Вызывает ::ResumeThread(+handle)
```

<a id="sym-992663"></a>

## Thread::SetPriority

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 129 · function

```
void Thread::SetPriority(Handle handle,int priority)
```

AST · строки 129–132

```
131 Вызывает ::SetThreadPriority(+handle, priority)
```

<a id="sym-992664"></a>

## Thread::GetPriority

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 135 · function

```
int Thread::GetPriority(Handle handle)
```

AST · строки 135–138

```
137 Возвращает ::GetThreadPriority(+handle)
```

<a id="sym-992665"></a>

## Thread::SetContext

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 141 · function

```
void Thread::SetContext(Handle handle,const Context * context)
```

AST · строки 141–144

```
143 Вызывает ::SetThreadContext(+handle, context->Access())
```

<a id="sym-992666"></a>

## Thread::GetContext

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 147 · function

```
Thread::Context Thread::GetContext(Handle handle)
```

AST · строки 147–154

```
149 Объявляет — CONTEXT threadContext = {};
150 Записывает в threadContext.ContextFlags значение CONTEXT_ALL
151 Вызывает ::GetThreadContext(+handle, &threadContext)
153 Возвращает Thread::Context(threadContext)
```

<a id="sym-992667"></a>

## Thread::ReadInstructionPointer

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 157 · function

```
const void * Thread::ReadInstructionPointer(const Context * context)
```

AST · строки 157–164

```
159 Ветка препроцессора — #if LC_64_BIT
160   Возвращает reinterpret_cast<const void*>(context->Access()->Rip)
161   Ветка препроцессора — #else
162     Возвращает reinterpret_cast<const void*>(context->Access()->Eip)
```

<a id="sym-992668"></a>

## Thread::WriteInstructionPointer

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 167 · function

```
void Thread::WriteInstructionPointer(Context * context,const void * ip)
```

AST · строки 167–174

```
169 Ветка препроцессора — #if LC_64_BIT
170   Записывает в context->Access()->Rip значение reinterpret_cast<DWORD64>(ip)
171   Ветка препроцессора — #else
172     Записывает в context->Access()->Eip значение reinterpret_cast<DWORD>(ip)
```

<a id="sym-992669"></a>

## Thread::GetId

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.cpp, строка 177 · function

```
Thread::Id Thread::GetId(Handle handle)
```

AST · строки 177–180

```
179 Возвращает Thread::Id(::GetThreadId(+handle))
```

<a id="sym-992670"></a>

## Thread::Current::SetName

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 22 · prototype

```
void Thread::Current::SetName(const char * name)
```

[Разбор связанной реализации](symbols-0993.md#sym-992651)

Комментарий исходника

```
Sets the name of the calling thread.
```

<a id="sym-992671"></a>

## Thread::Current::SleepSeconds

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 25 · prototype

```
void Thread::Current::SleepSeconds(unsigned int seconds)
```

[Разбор связанной реализации](symbols-0993.md#sym-992652)

Комментарий исходника

```
Sleeps the calling thread for the given number of seconds.
```

<a id="sym-992672"></a>

## Thread::Current::SleepMilliSeconds

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 28 · prototype

```
void Thread::Current::SleepMilliSeconds(unsigned int milliSeconds)
```

[Разбор связанной реализации](symbols-0993.md#sym-992653)

Комментарий исходника

```
Sleeps the calling thread for the given number of milliseconds.
```

<a id="sym-992673"></a>

## Thread::Current::Yield

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 31 · prototype

```
void Thread::Current::Yield(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992654)

Комментарий исходника

```
Yields the calling thread.
```

<a id="sym-992674"></a>

## Thread::Current::GetId

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 34 · prototype

```
Id Thread::Current::GetId(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992655)

Комментарий исходника

```
Returns the thread Id of the calling thread.
```

<a id="sym-992675"></a>

## Thread::Create

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 38 · prototype

```
Handle Thread::Create(unsigned int stackSize,Function function,void * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992656)

Комментарий исходника

```
Creates a raw thread.
```

<a id="sym-992676"></a>

## Thread::CreateFromFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 42 · prototype

```
Handle Thread::CreateFromFunction(const char * threadName,unsigned int stackSize,F ptrToFunction,Args &&...args)
```

[Разбор связанной реализации](symbols-0993.md#sym-992691)

Комментарий исходника

```
Creates a thread from a given function and provided arguments.
```

<a id="sym-992677"></a>

## Thread::CreateFromMemberFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 46 · prototype

```
Handle Thread::CreateFromMemberFunction(const char * threadName,unsigned int stackSize,C * instance,F ptrToMemberFunction,Args &&...args)
```

[Разбор связанной реализации](symbols-0993.md#sym-992694)

Комментарий исходника

```
Creates a thread from a given member function, instance and provided arguments.
```

<a id="sym-992678"></a>

## Thread::Join

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 49 · prototype

```
void Thread::Join(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992657)

Комментарий исходника

```
Joins the given thread.
```

<a id="sym-992679"></a>

## Thread::Terminate

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 52 · prototype

```
void Thread::Terminate(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992658)

Комментарий исходника

```
Terminates the given thread.
```

<a id="sym-992680"></a>

## Thread::Open

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 56 · prototype

```
Handle Thread::Open(Id threadId)
```

[Разбор связанной реализации](symbols-0993.md#sym-992659)

Комментарий исходника

```
Opens a thread with the given Id for full access.
```

<a id="sym-992681"></a>

## Thread::Close

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 59 · prototype

```
void Thread::Close(Handle & handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992660)

Комментарий исходника

```
Closes a created or opened thread.
```

<a id="sym-992682"></a>

## Thread::Suspend

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 63 · prototype

```
void Thread::Suspend(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992661)

Комментарий исходника

```
Suspends a thread.
```

<a id="sym-992683"></a>

## Thread::Resume

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 66 · prototype

```
void Thread::Resume(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992662)

Комментарий исходника

```
Resumes a suspended thread.
```

<a id="sym-992684"></a>

## Thread::SetPriority

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 69 · prototype

```
void Thread::SetPriority(Handle handle,int priority)
```

[Разбор связанной реализации](symbols-0993.md#sym-992663)

Комментарий исходника

```
Sets a thread's priority.
```

<a id="sym-992685"></a>

## Thread::GetPriority

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 72 · prototype

```
int Thread::GetPriority(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992664)

Комментарий исходника

```
Returns a thread's priority.
```

<a id="sym-992686"></a>

## Thread::SetContext

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 75 · prototype

```
void Thread::SetContext(Handle handle,const Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992665)

Комментарий исходника

```
Sets a thread's context. Only call on suspended threads.
```

<a id="sym-992687"></a>

## Thread::GetContext

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 78 · prototype

```
Context Thread::GetContext(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992666)

Комментарий исходника

```
Returns a thread's context. Only call on suspended threads.
```

<a id="sym-992688"></a>

## Thread::ReadInstructionPointer

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 81 · prototype

```
const void * Thread::ReadInstructionPointer(const Context * context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992667)

Комментарий исходника

```
Reads a thread context's instruction pointer.
```

<a id="sym-992689"></a>

## Thread::WriteInstructionPointer

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 84 · prototype

```
void Thread::WriteInstructionPointer(Context * context,const void * ip)
```

[Разбор связанной реализации](symbols-0993.md#sym-992668)

Комментарий исходника

```
Writes a thread context's instruction pointer.
```

<a id="sym-992690"></a>

## Thread::GetId

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 88 · prototype

```
Id Thread::GetId(Handle handle)
```

[Разбор связанной реализации](symbols-0993.md#sym-992669)

Комментарий исходника

```
Returns the thread Id of the given thread.
```

<a id="sym-992691"></a>

## Thread::CreateFromFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 93 · function

```
Thread::Handle Thread::CreateFromFunction(const char * threadName,unsigned int stackSize,F ptrToFunction,Args &&...args)
```

AST · строки 93–129

```
99 Объявляет — auto captureLambda = [threadName, ptrToFunction, args...]() -> Thread::ReturnValue { Thread::Current::SetName(threadName); return (*ptrToFunction)(args...); };
107 Операция — typedef decltype(captureLambda) CaptureLambdaType;
111 Объявляет — CaptureLambdaType* lambdaOnHeap = new CaptureLambdaType(captureLambda);
116 Объявляет — auto capturelessLambda = [](void* lambdaContext) -> unsigned int { CaptureLambdaType* lambdaOnHeap = static_cast<CaptureLambdaType*>(lambdaContext); const Thread::ReturnValue result = (*lambdaOnHeap)(); delete lambdaOnHeap; return +result; };
125 Объявляет — Thread::Function threadFunction = capturelessLambda;
126 Объявляет — Thread::Handle handle = Thread::Create(stackSize, threadFunction, lambdaOnHeap);
128 Возвращает handle
```

<a id="sym-992692"></a>

## Thread::CreateFromFunction::__anon16da02df0102

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 100 · function

```
Thread::ReturnValue Thread::CreateFromFunction::__anon16da02df0102()
```

Лямбда AST · строки 100–104

```
99 Захват лямбды — [threadName, ptrToFunction, args...]
101 Вызывает Thread::Current::SetName(threadName)
103 Возвращает (*ptrToFunction)(args...)
```

<a id="sym-992693"></a>

## Thread::CreateFromFunction::__anon16da02df0202

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 117 · function

```
unsigned int Thread::CreateFromFunction::__anon16da02df0202(void* lambdaContext)
```

Лямбда AST · строки 117–123

```
116 Захват лямбды — []
118 Объявляет — CaptureLambdaType* lambdaOnHeap = static_cast<CaptureLambdaType*>(lambdaContext);
119 Объявляет — const Thread::ReturnValue result = (*lambdaOnHeap)();
120 Операция — delete lambdaOnHeap
122 Возвращает +result
```

<a id="sym-992694"></a>

## Thread::CreateFromMemberFunction

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 133 · function

```
Thread::Handle Thread::CreateFromMemberFunction(const char * threadName,unsigned int stackSize,C * instance,F ptrToMemberFunction,Args &&...args)
```

AST с фрагментами · строки 133–169

```
139 Объявляет — auto captureLambda = [threadName, ptrToMemberFunction, instance, args...]() -> Thread::ReturnValue { Thread::Current::SetName(threadName); return (instance->*ptrToMemberFunction)(args...); };
147 Операция — typedef decltype(captureLambda) CaptureLambdaType;
151 Объявляет — CaptureLambdaType* lambdaOnHeap = new CaptureLambdaType(captureLambda);
156 Объявляет — auto capturelessLambda = [](void* lambdaContext) -> unsigned int { CaptureLambdaType* lambdaOnHeap = static_cast<CaptureLambdaType*>(lambdaContext); const Thread::ReturnValue result = (*lambdaOnHeap)(); delete lambdaOnHeap; return +result; };
165 Объявляет — Thread::Function threadFunction = capturelessLambda;
166 Объявляет — Thread::Handle handle = Thread::Create(stackSize, threadFunction, lambdaOnHeap);
168 Возвращает handle
```

<a id="sym-992695"></a>

## Thread::CreateFromMemberFunction::__anon16da02df0302

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 140 · function

```
Thread::ReturnValue Thread::CreateFromMemberFunction::__anon16da02df0302()
```

Лямбда AST с фрагментами · строки 140–144

```
139 Захват лямбды — [threadName, ptrToMemberFunction, instance, args...]
141 Вызывает Thread::Current::SetName(threadName)
143 Возвращает (instance->*ptrToMemberFunction)(args...)
```

<a id="sym-992696"></a>

## Thread::CreateFromMemberFunction::__anon16da02df0402

Source/Developer/Windows/LiveCoding/Private/External/LC_Thread.h, строка 157 · function

```
unsigned int Thread::CreateFromMemberFunction::__anon16da02df0402(void* lambdaContext)
```

Лямбда AST · строки 157–163

```
156 Захват лямбды — []
158 Объявляет — CaptureLambdaType* lambdaOnHeap = static_cast<CaptureLambdaType*>(lambdaContext);
159 Объявляет — const Thread::ReturnValue result = (*lambdaOnHeap)();
160 Операция — delete lambdaOnHeap
162 Возвращает +result
```

<a id="sym-992697"></a>

## utcTime::GetCurrent

Source/Developer/Windows/LiveCoding/Private/External/LC_UtcTime.cpp, строка 13 · function

```
uint64_t utcTime::GetCurrent(void)
```

AST · строки 13–23

```
15 Объявляет — FILETIME fileTime = {};
16 Вызывает ::GetSystemTimeAsFileTime(&fileTime)
18 Объявляет — ULARGE_INTEGER asLargeInteger = {};
19 Записывает в asLargeInteger.LowPart значение fileTime.dwLowDateTime
20 Записывает в asLargeInteger.HighPart значение fileTime.dwHighDateTime
22 Возвращает asLargeInteger.QuadPart
```

<a id="sym-992698"></a>

## utcTime::GetCurrent

Source/Developer/Windows/LiveCoding/Private/External/LC_UtcTime.h, строка 14 · prototype

```
uint64_t utcTime::GetCurrent(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992697)

<a id="sym-992699"></a>

## Filesystem::AddVfsEntry

Source/Developer/Windows/LiveCoding/Private/External/LC_Vfs.cpp, строка 14 · function

```
void Filesystem::AddVfsEntry(const wchar_t * virtualPath,const wchar_t * localPath)
```

Передаёт управление g_vfsEntries.emplace_back с аргументами virtualPath, localPath. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает g_vfsEntries.emplace_back(virtualPath, localPath)
```

<a id="sym-992700"></a>

## Filesystem::GetVfsEntries

Source/Developer/Windows/LiveCoding/Private/External/LC_Vfs.cpp, строка 19 · function

```
const types::vector<VfsEntry> & Filesystem::GetVfsEntries()
```

Границы Ctags · строки 19–22

```
21 Возвращает g_vfsEntries
```

<a id="sym-992701"></a>

## Filesystem::Devirtualize

Source/Developer/Windows/LiveCoding/Private/External/LC_Vfs.cpp, строка 24 · function

```
std::wstring Filesystem::Devirtualize(const std::wstring & path)
```

AST · строки 24–30

```
26 Перебор — for (auto& entry : g_vfsEntries)
27   Если (entry.virtualPath.compare(0, entry.virtualPath.size(), path, 0, entry.virtualPath.size()) == 0)
28     Возвращает entry.localPath + (path.data() + entry.virtualPath.size())
29 Возвращает path
```

<a id="sym-992702"></a>

## Filesystem::Devirtualize

Source/Developer/Windows/LiveCoding/Private/External/LC_Vfs.cpp, строка 32 · function

```
const wchar_t * Filesystem::Devirtualize(const wchar_t * path,Path & temp)
```

AST · строки 32–43

```
34 Перебор — for (auto& entry : g_vfsEntries)
36   Если (entry.virtualPath.compare(0, entry.virtualPath.size(), path, 0, entry.virtualPath.size()) != 0)
37     Переходит к следующей итерации — continue;
38   Записывает в temp значение entry.localPath.c_str()
39   Обновляет temp операцией += с (path + entry.virtualPath.size())
40   Возвращает temp.GetString()
42 Возвращает path
```

<a id="sym-992703"></a>

## Filesystem::AddVfsEntry

Source/Developer/Windows/LiveCoding/Private/External/LC_Vfs.h, строка 19 · prototype

```
void Filesystem::AddVfsEntry(const wchar_t * virtualPath,const wchar_t * localPath)
```

[Разбор связанной реализации](symbols-0993.md#sym-992699)

<a id="sym-992704"></a>

## Filesystem::GetVfsEntries

Source/Developer/Windows/LiveCoding/Private/External/LC_Vfs.h, строка 21 · prototype

```
const types::vector<VfsEntry> & Filesystem::GetVfsEntries()
```

[Разбор связанной реализации](symbols-0993.md#sym-992700)

<a id="sym-992705"></a>

## Filesystem::Devirtualize

Source/Developer/Windows/LiveCoding/Private/External/LC_Vfs.h, строка 23 · prototype

```
std::wstring Filesystem::Devirtualize(const std::wstring & path)
```

[Разбор связанной реализации](symbols-0993.md#sym-992701)

<a id="sym-992706"></a>

## Filesystem::Devirtualize

Source/Developer/Windows/LiveCoding/Private/External/LC_Vfs.h, строка 25 · prototype

```
const wchar_t * Filesystem::Devirtualize(const wchar_t * path,Path & temp)
```

[Разбор связанной реализации](symbols-0993.md#sym-992702)

<a id="sym-992707"></a>

## __anon313b60420111::GetAllocationGranularity

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.cpp, строка 13 · function

```
uint32_t __anon313b60420111::GetAllocationGranularity(void)
```

AST · строки 13–18

```
15 Объявляет — ::SYSTEM_INFO info = {};
16 Вызывает ::GetSystemInfo(&info)
17 Возвращает info.dwAllocationGranularity
```

<a id="sym-992708"></a>

## __anon313b60420111::GetPageSize

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.cpp, строка 21 · function

```
uint32_t __anon313b60420111::GetPageSize(void)
```

AST · строки 21–26

```
23 Объявляет — ::SYSTEM_INFO info = {};
24 Вызывает ::GetSystemInfo(&info)
25 Возвращает info.dwPageSize
```

<a id="sym-992709"></a>

## VirtualMemory::Allocate

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.cpp, строка 30 · function

```
void * VirtualMemory::Allocate(size_t size)
```

AST · строки 30–33

```
32 Возвращает ::VirtualAlloc(nullptr, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE)
```

<a id="sym-992710"></a>

## VirtualMemory::Free

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.cpp, строка 36 · function

```
void VirtualMemory::Free(void * ptr)
```

AST · строки 36–39

```
38 Вызывает ::VirtualFree(ptr, 0u, MEM_RELEASE)
```

<a id="sym-992711"></a>

## VirtualMemory::Allocate

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.cpp, строка 42 · function

```
void * VirtualMemory::Allocate(Process::Handle handle,size_t size,PageType::Enum pageType)
```

AST · строки 42–45

```
44 Возвращает ::VirtualAllocEx(+handle, nullptr, size, MEM_COMMIT | MEM_RESERVE, pageType)
```

<a id="sym-992712"></a>

## VirtualMemory::Free

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.cpp, строка 48 · function

```
void VirtualMemory::Free(Process::Handle handle,void * ptr)
```

AST · строки 48–51

```
50 Вызывает ::VirtualFreeEx(+handle, ptr, 0u, MEM_RELEASE)
```

<a id="sym-992713"></a>

## VirtualMemory::GetAllocationGranularity

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.cpp, строка 54 · function

```
uint32_t VirtualMemory::GetAllocationGranularity(void)
```

AST · строки 54–58

```
56 Объявляет — static const uint32_t allocationGranularity = ::GetAllocationGranularity();
57 Возвращает allocationGranularity
```

<a id="sym-992714"></a>

## VirtualMemory::GetPageSize

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.cpp, строка 61 · function

```
uint32_t VirtualMemory::GetPageSize(void)
```

AST · строки 61–65

```
63 Объявляет — static const uint32_t pageSize = ::GetPageSize();
64 Возвращает pageSize
```

<a id="sym-992715"></a>

## VirtualMemory::Allocate

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.h, строка 17 · prototype

```
void * VirtualMemory::Allocate(size_t size)
```

[Разбор связанной реализации](symbols-0993.md#sym-992709)

Комментарий исходника

```
Allocates virtual memory.
```

<a id="sym-992716"></a>

## VirtualMemory::Free

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.h, строка 20 · prototype

```
void VirtualMemory::Free(void * ptr)
```

[Разбор связанной реализации](symbols-0993.md#sym-992710)

Комментарий исходника

```
Frees virtual memory.
```

<a id="sym-992717"></a>

## VirtualMemory::Allocate

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.h, строка 23 · prototype

```
void * VirtualMemory::Allocate(Process::Handle handle,size_t size,PageType::Enum pageType)
```

[Разбор связанной реализации](symbols-0993.md#sym-992711)

Комментарий исходника

```
Allocates virtual memory in the given process.
```

<a id="sym-992718"></a>

## VirtualMemory::Free

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.h, строка 26 · prototype

```
void VirtualMemory::Free(Process::Handle handle,void * ptr)
```

[Разбор связанной реализации](symbols-0993.md#sym-992712)

Комментарий исходника

```
Frees virtual memory in the given process.
```

<a id="sym-992719"></a>

## VirtualMemory::GetAllocationGranularity

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.h, строка 30 · prototype

```
uint32_t VirtualMemory::GetAllocationGranularity(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992713)

Комментарий исходника

```
Returns the allocation granularity of the virtual memory system.
```

<a id="sym-992720"></a>

## VirtualMemory::GetPageSize

Source/Developer/Windows/LiveCoding/Private/External/LC_VirtualMemory.h, строка 33 · prototype

```
uint32_t VirtualMemory::GetPageSize(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992714)

Комментарий исходника

```
Returns the page size used by the virtual memory system.
```

<a id="sym-992721"></a>

## WindowsInternals::Function::Function

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 26 · prototype

```
WindowsInternals::Function::Function(const char * moduleName,const char * functionName)
```

[Разбор связанной реализации](symbols-0993.md#sym-992726)

<a id="sym-992722"></a>

## WindowsInternals::Function::operator ()

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 28 · prototype

```
R WindowsInternals::Function::operator ()(Args...args) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992727)

<a id="sym-992723"></a>

## WindowsInternals::Function::ExecNoResultCheck

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 31 · prototype

```
R WindowsInternals::Function::ExecNoResultCheck(Args...args) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992728)

Комментарий исходника

```
BEGIN EPIC MODS
```

<a id="sym-992724"></a>

## WindowsInternals::Function::CheckResult

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 37 · function

```
void WindowsInternals::Function::CheckResult(T) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-992725"></a>

## WindowsInternals::Function::CheckResult

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 41 · function

```
void WindowsInternals::Function::CheckResult(NTSTATUS result) const
```

AST · строки 41–47

```
43 Если (!NT_SUCCESS(result))
45   Вызывает LC_ERROR_USER("Call to function %s in module %s failed. Error: 0x%X", m_functionName, m_moduleName, result)
```

<a id="sym-992726"></a>

## WindowsInternals::Function::Function

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 61 · function

```
WindowsInternals::Function::Function(const char * moduleName,const char * functionName)
```

Границы Ctags · строки 61–78

```
66 Объявляет — HMODULE module = ::GetModuleHandleA(moduleName);
67 Если (!module)
69   Вызывает LC_ERROR_USER("Cannot get handle for module %s", moduleName)
70   Завершает вызов без значения
73 Записывает в m_function значение reinterpret_cast<PtrToFunction>(reinterpret_cast<uintptr_t>(::GetProcAddress(module, functionName)))
74 Если (!m_function)
76   Вызывает LC_ERROR_USER("Cannot get address of function %s in module %s", functionName, moduleName)
```

<a id="sym-992727"></a>

## WindowsInternals::Function::operator ()

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 82 · function

```
R WindowsInternals::Function::operator ()(Args...args) const
```

Границы Ctags · строки 82–88

```
84 Объявляет — const R result = m_function(args...);
85 Вызывает CheckResult(result)
87 Возвращает result
```

<a id="sym-992728"></a>

## WindowsInternals::Function::ExecNoResultCheck

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 92 · function

```
R WindowsInternals::Function::ExecNoResultCheck(Args...args) const
```

Границы Ctags · строки 92–97

```
94 Объявляет — const R result = m_function(args...);
96 Возвращает result
```

<a id="sym-992729"></a>

## NtSuspendProcess

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 102 · prototype

```
WindowsInternals::NTSTATUS NtSuspendProcess(HANDLE ProcessHandle)
```

Комментарий исходника

```
These are undocumented functions found in ntdll.dll.
We don't call them directly, but use them for "extracting" their signature using decltype.
```

<a id="sym-992730"></a>

## NtResumeProcess

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 103 · prototype

```
WindowsInternals::NTSTATUS NtResumeProcess(HANDLE ProcessHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-992731"></a>

## NtReadVirtualMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 104 · prototype

```
WindowsInternals::NTSTATUS NtReadVirtualMemory(HANDLE ProcessHandle,PVOID BaseAddress,PVOID Buffer,ULONG NumberOfBytesToRead,PULONG NumberOfBytesRead)
```

Реализация для этой записи пока не установлена.

<a id="sym-992732"></a>

## NtWriteVirtualMemory

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 105 · prototype

```
WindowsInternals::NTSTATUS NtWriteVirtualMemory(HANDLE ProcessHandle,PVOID BaseAddress,PVOID Buffer,ULONG NumberOfBytesToWrite,PULONG NumberOfBytesWritten)
```

Реализация для этой записи пока не установлена.

<a id="sym-992733"></a>

## NtQuerySystemInformation

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 106 · prototype

```
WindowsInternals::NTSTATUS NtQuerySystemInformation(WindowsInternals::NT_SYSTEM_INFORMATION_CLASS SystemInformationClass,PVOID SystemInformation,ULONG SystemInformationLength,PULONG ReturnLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-992734"></a>

## NtQueryInformationProcess

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 107 · prototype

```
WindowsInternals::NTSTATUS NtQueryInformationProcess(HANDLE ProcessHandle,WindowsInternals::NT_PROCESS_INFORMATION_CLASS ProcessInformationClass,PVOID ProcessInformation,ULONG ProcessInformationLength,PULONG ReturnLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-992735"></a>

## NtContinue

Source/Developer/Windows/LiveCoding/Private/External/LC_WindowsInternalFunctions.h, строка 108 · prototype

```
WindowsInternals::NTSTATUS NtContinue(CONTEXT * ThreadContext,BOOLEAN RaiseAlert)
```

Реализация для этой записи пока не установлена.

<a id="sym-992736"></a>

## XXH_vec_revb

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 373 · function

```
XXH_FORCE_INLINE xxh_u64x2 XXH_vec_revb(xxh_u64x2 val)
```

AST · строки 373–378

```
375 Объявляет — xxh_u8x16 const vByteSwap = { 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0x00, 0x0F, 0x0E, 0x0D, 0x0C, 0x0B, 0x0A, 0x09, 0x08 };
377 Возвращает vec_perm(val, val, vByteSwap)
```

<a id="sym-992737"></a>

## XXH_vec_loadu

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 385 · function

```
XXH_FORCE_INLINE xxh_u64x2 XXH_vec_loadu(const void * ptr)
```

AST · строки 385–393

```
387 Объявляет — xxh_u64x2 ret;
388 Вызывает memcpy(&ret, ptr, sizeof(xxh_u64x2))
389 Ветка препроцессора — # if XXH_VSX_BE
390   Записывает в ret значение XXH_vec_revb(ret)
392 Возвращает ret
```

<a id="sym-992738"></a>

## XXH_vec_mulo

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 412 · function

```
XXH_FORCE_INLINE xxh_u64x2 XXH_vec_mulo(xxh_u32x4 a,xxh_u32x4 b)
```

AST · строки 412–417

```
414 Объявляет — xxh_u64x2 result;
415 Операция — __asm__("vmulouw %0, %1, %2" : "=v" (result) : "v" (a), "v" (b))
416 Возвращает result
```

<a id="sym-992739"></a>

## XXH_vec_mule

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 418 · function

```
XXH_FORCE_INLINE xxh_u64x2 XXH_vec_mule(xxh_u32x4 a,xxh_u32x4 b)
```

AST · строки 418–423

```
420 Объявляет — xxh_u64x2 result;
421 Операция — __asm__("vmuleuw %0, %1, %2" : "=v" (result) : "v" (a), "v" (b))
422 Возвращает result
```

<a id="sym-992740"></a>

## XXH_mult64to128

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 507 · function

```
XXH128_hash_t XXH_mult64to128(xxh_u64 lhs,xxh_u64 rhs)
```

AST · строки 507–607

```
524 Ветка препроцессора — #if defined(__GNUC__) && !defined(__wasm__) \
528   Объявляет — __uint128_t product = (__uint128_t)lhs * (__uint128_t)rhs;
529   Объявляет — XXH128_hash_t const r128 = { (xxh_u64)(product), (xxh_u64)(product >> 64) };
530   Возвращает r128
539   Ветка препроцессора — #elif defined(_M_X64) || defined(_M_IA64)
541     Ветка препроцессора — #ifndef _MSC_VER
542       Операция — # pragma intrinsic(_umul128)
544     Объявляет — xxh_u64 product_high;
545     Объявляет — xxh_u64 const product_low = _umul128(lhs, rhs, &product_high);
546     Объявляет — XXH128_hash_t const r128 = { product_low, product_high };
547     Возвращает r128
549     Ветка препроцессора — #else
594       Объявляет — xxh_u64 const lo_lo = XXH_mult32to64(lhs & 0xFFFFFFFF, rhs & 0xFFFFFFFF);
595       Объявляет — xxh_u64 const hi_lo = XXH_mult32to64(lhs >> 32, rhs & 0xFFFFFFFF);
596       Объявляет — xxh_u64 const lo_hi = XXH_mult32to64(lhs & 0xFFFFFFFF, rhs >> 32);
597       Объявляет — xxh_u64 const hi_hi = XXH_mult32to64(lhs >> 32, rhs >> 32);
600       Объявляет — xxh_u64 const cross = (lo_lo >> 32) + (hi_lo & 0xFFFFFFFF) + lo_hi;
601       Объявляет — xxh_u64 const upper = (hi_lo >> 32) + (cross >> 32) + hi_hi;
602       Объявляет — xxh_u64 const lower = (cross << 32) | (lo_lo & 0xFFFFFFFF);
604       Объявляет — XXH128_hash_t r128 = { lower, upper };
605       Возвращает r128
```

<a id="sym-992741"></a>

## XXH3_mul128_fold64

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 616 · function

```
xxh_u64 XXH3_mul128_fold64(xxh_u64 lhs,xxh_u64 rhs)
```

AST · строки 616–620

```
618 Объявляет — XXH128_hash_t product = XXH_mult64to128(lhs, rhs);
619 Возвращает product.low64 ^ product.high64
```

<a id="sym-992742"></a>

## XXH_xorshift64

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 623 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_xorshift64(xxh_u64 v64,int shift)
```

AST · строки 623–627

```
625 Вызывает XXH_ASSERT(0 <= shift && shift < 64)
626 Возвращает v64 ^ (v64 >> shift)
```

<a id="sym-992743"></a>

## XXH3_avalanche

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 634 · function

```
XXH64_hash_t XXH3_avalanche(xxh_u64 h64)
```

AST · строки 634–640

```
636 Записывает в h64 значение XXH_xorshift64(h64, 37)
637 Обновляет h64 операцией *= с 0x165667919E3779F9ULL
638 Записывает в h64 значение XXH_xorshift64(h64, 32)
639 Возвращает h64
```

<a id="sym-992744"></a>

## XXH3_len_1to3_64b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 677 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_1to3_64b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 677–696

```
679 Вызывает XXH_ASSERT(input != NULL)
680 Вызывает XXH_ASSERT(1 <= len && len <= 3)
681 Вызывает XXH_ASSERT(secret != NULL)
687 Объявляет — xxh_u8 const c1 = input[0];
688 Объявляет — xxh_u8 const c2 = input[len >> 1];
689 Объявляет — xxh_u8 const c3 = input[len - 1];
690 Объявляет — xxh_u32 const combined = ((xxh_u32)c1<<16) | (((xxh_u32)c2) << 24) | (((xxh_u32)c3) << 0) | (((xxh_u32)len) << 8);
691 Объявляет — xxh_u64 const bitflip = (XXH_readLE32(secret) ^ XXH_readLE32(secret+4)) + seed;
692 Объявляет — xxh_u64 const keyed = (xxh_u64)combined ^ bitflip;
693 Объявляет — xxh_u64 const mixed = keyed * PRIME64_1;
694 Возвращает XXH3_avalanche(mixed)
```

<a id="sym-992745"></a>

## XXH3_len_4to8_64b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 699 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_4to8_64b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 699–717

```
701 Вызывает XXH_ASSERT(input != NULL)
702 Вызывает XXH_ASSERT(secret != NULL)
703 Вызывает XXH_ASSERT(4 <= len && len < 8)
704 Обновляет seed операцией ^= с (xxh_u64)XXH_swap32((xxh_u32)seed) << 32
705 Объявляет — xxh_u32 const input1 = XXH_readLE32(input);
706 Объявляет — xxh_u32 const input2 = XXH_readLE32(input + len - 4);
707 Объявляет — xxh_u64 const bitflip = (XXH_readLE64(secret+8) ^ XXH_readLE64(secret+16)) - seed;
708 Объявляет — xxh_u64 const input64 = input2 + (((xxh_u64)input1) << 32);
709 Объявляет — xxh_u64 x = input64 ^ bitflip;
711 Обновляет x операцией ^= с XXH_rotl64(x, 49) ^ XXH_rotl64(x, 24)
712 Обновляет x операцией *= с 0x9FB21C651E98DF25ULL
713 Обновляет x операцией ^= с (x >> 35) + len
714 Обновляет x операцией *= с 0x9FB21C651E98DF25ULL
715 Возвращает XXH_xorshift64(x, 28)
```

<a id="sym-992746"></a>

## XXH3_len_9to16_64b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 720 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_9to16_64b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 720–734

```
722 Вызывает XXH_ASSERT(input != NULL)
723 Вызывает XXH_ASSERT(secret != NULL)
724 Вызывает XXH_ASSERT(8 <= len && len <= 16)
725 Объявляет — xxh_u64 const bitflip1 = (XXH_readLE64(secret+24) ^ XXH_readLE64(secret+32)) + seed;
726 Объявляет — xxh_u64 const bitflip2 = (XXH_readLE64(secret+40) ^ XXH_readLE64(secret+48)) - seed;
727 Объявляет — xxh_u64 const input_lo = XXH_readLE64(input) ^ bitflip1;
728 Объявляет — xxh_u64 const input_hi = XXH_readLE64(input + len - 8) ^ bitflip2;
729 Объявляет — xxh_u64 const acc = len + XXH_swap64(input_lo) + input_hi + XXH3_mul128_fold64(input_lo, input_hi);
732 Возвращает XXH3_avalanche(acc)
```

<a id="sym-992747"></a>

## XXH3_len_0to16_64b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 737 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_0to16_64b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 737–745

```
739 Вызывает XXH_ASSERT(len <= 16)
740 Если (XXH_likely(len > 8))
740   Возвращает XXH3_len_9to16_64b(input, len, secret, seed)
741 Если (XXH_likely(len >= 4))
741   Возвращает XXH3_len_4to8_64b(input, len, secret, seed)
742 Если (len)
742   Возвращает XXH3_len_1to3_64b(input, len, secret, seed)
743 Возвращает XXH3_avalanche((PRIME64_1 + seed) ^ (XXH_readLE64(secret+56) ^ XXH_readLE64(secret+64)))
```

<a id="sym-992748"></a>

## XXH3_mix16B

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 773 · function

```
XXH_FORCE_INLINE xxh_u64 XXH3_mix16B(const xxh_u8 * XXH_RESTRICT input,const xxh_u8 * XXH_RESTRICT secret,xxh_u64 seed64)
```

AST · строки 773–803

```
776 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__) /* GCC, not Clang */ \
794   Операция — __asm__ ("" : "+r" (seed64))
796 Объявляет — xxh_u64 const input_lo = XXH_readLE64(input);
797 Объявляет — xxh_u64 const input_hi = XXH_readLE64(input+8);
798 Возвращает XXH3_mul128_fold64( input_lo ^ (XXH_readLE64(secret) + seed64), input_hi ^ (XXH_readLE64(secret+8) - seed64) )
```

<a id="sym-992749"></a>

## XXH3_len_17to128_64b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 807 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_17to128_64b(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH64_hash_t seed)
```

AST · строки 807–832

```
811 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
811 Операция — (void)secretSize
812 Вызывает XXH_ASSERT(16 < len && len <= 128)
814 Объявляет — xxh_u64 acc = len * PRIME64_1;
815 Если (len > 32)
816   Если (len > 64)
817     Если (len > 96)
818       Обновляет acc операцией += с XXH3_mix16B(input+48, secret+96, seed)
819       Обновляет acc операцией += с XXH3_mix16B(input+len-64, secret+112, seed)
821     Обновляет acc операцией += с XXH3_mix16B(input+32, secret+64, seed)
822     Обновляет acc операцией += с XXH3_mix16B(input+len-48, secret+80, seed)
824   Обновляет acc операцией += с XXH3_mix16B(input+16, secret+32, seed)
825   Обновляет acc операцией += с XXH3_mix16B(input+len-32, secret+48, seed)
827 Обновляет acc операцией += с XXH3_mix16B(input+0, secret+0, seed)
828 Обновляет acc операцией += с XXH3_mix16B(input+len-16, secret+16, seed)
830 Возвращает XXH3_avalanche(acc)
```

<a id="sym-992750"></a>

## XXH3_len_129to240_64b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 837 · function

```
XXH_NO_INLINE XXH64_hash_t XXH3_len_129to240_64b(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH64_hash_t seed)
```

AST · строки 837–887

```
841 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
841 Операция — (void)secretSize
842 Вызывает XXH_ASSERT(128 < len && len <= XXH3_MIDSIZE_MAX)
844 Операция — #define XXH3_MIDSIZE_STARTOFFSET 3
845 Операция — #define XXH3_MIDSIZE_LASTOFFSET 17
847 Объявляет — xxh_u64 acc = len * PRIME64_1;
848 Объявляет — int const nbRounds = (int)len / 16;
849 Объявляет — int i;
850 Цикл — for (i=0; i<8; i++)
851   Обновляет acc операцией += с XXH3_mix16B(input+(16*i), secret+(16*i), seed)
853 Записывает в acc значение XXH3_avalanche(acc)
854 Вызывает XXH_ASSERT(nbRounds >= 8)
855 Ветка препроцессора — #if defined(__clang__) /* Clang */ \
878   Операция — #pragma clang loop vectorize(disable)
880 Цикл — for (i=8 ; i < nbRounds; i++)
881   Обновляет acc операцией += с XXH3_mix16B(input+(16*i), secret+(16*(i-8)) + XXH3_MIDSIZE_STARTOFFSET, seed)
884 Обновляет acc операцией += с XXH3_mix16B(input + len - 16, secret + XXH3_SECRET_SIZE_MIN - XXH3_MIDSIZE_LASTOFFSET, seed)
885 Возвращает XXH3_avalanche(acc)
```

<a id="sym-992751"></a>

## XXH3_accumulate_512

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 921 · function

```
XXH_FORCE_INLINE void XXH3_accumulate_512(void * XXH_RESTRICT acc,const void * XXH_RESTRICT input,const void * XXH_RESTRICT secret,XXH3_accWidth_e accWidth)
```

AST с фрагментами · строки 921–1088

```
926 Ветка препроцессора — #if (XXH_VECTOR == XXH_AVX2)
928   Вызывает XXH_ASSERT((((size_t)acc) & 31) == 0)
929   Вызывает XXH_ALIGN(32)
929   Объявляет — __m256i* const xacc = (__m256i *) acc;
932   Объявляет — const __m256i* const xinput = (const __m256i *) input;
935   Объявляет — const __m256i* const xsecret = (const __m256i *) secret;
937   Объявляет — size_t i;
938   Цикл — for (i=0; i < STRIPE_LEN/sizeof(__m256i); i++)
940     Объявляет — __m256i const data_vec = _mm256_loadu_si256 (xinput+i);
942     Объявляет — __m256i const key_vec = _mm256_loadu_si256 (xsecret+i);
944     Объявляет — __m256i const data_key = _mm256_xor_si256 (data_vec, key_vec);
946     Объявляет — __m256i const data_key_lo = _mm256_shuffle_epi32 (data_key, _MM_SHUFFLE(0, 3, 0, 1));
948     Объявляет — __m256i const product = _mm256_mul_epu32 (data_key, data_key_lo);
949     Если (accWidth == XXH3_acc_128bits)
951       Объявляет — __m256i const data_swap = _mm256_shuffle_epi32(data_vec, _MM_SHUFFLE(1, 0, 3, 2));
952       Объявляет — __m256i const sum = _mm256_add_epi64(xacc[i], data_swap);
954       Записывает в xacc[i] значение _mm256_add_epi64(product, sum)
955     Иначе
957       Объявляет — __m256i const sum = _mm256_add_epi64(xacc[i], data_vec);
959       Записывает в xacc[i] значение _mm256_add_epi64(product, sum)
963   Ветка препроцессора — #elif (XXH_VECTOR == XXH_SSE2)
966     Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
967     Вызывает XXH_ALIGN(16)
967     Объявляет — __m128i* const xacc = (__m128i *) acc;
970     Объявляет — const __m128i* const xinput = (const __m128i *) input;
973     Объявляет — const __m128i* const xsecret = (const __m128i *) secret;
975     Объявляет — size_t i;
976     Цикл — for (i=0; i < STRIPE_LEN/sizeof(__m128i); i++)
978       Объявляет — __m128i const data_vec = _mm_loadu_si128 (xinput+i);
980       Объявляет — __m128i const key_vec = _mm_loadu_si128 (xsecret+i);
982       Объявляет — __m128i const data_key = _mm_xor_si128 (data_vec, key_vec);
984       Объявляет — __m128i const data_key_lo = _mm_shuffle_epi32 (data_key, _MM_SHUFFLE(0, 3, 0, 1));
986       Объявляет — __m128i const product = _mm_mul_epu32 (data_key, data_key_lo);
987       Если (accWidth == XXH3_acc_128bits)
989         Объявляет — __m128i const data_swap = _mm_shuffle_epi32(data_vec, _MM_SHUFFLE(1,0,3,2));
990         Объявляет — __m128i const sum = _mm_add_epi64(xacc[i], data_swap);
992         Записывает в xacc[i] значение _mm_add_epi64(product, sum)
993       Иначе
995         Объявляет — __m128i const sum = _mm_add_epi64(xacc[i], data_vec);
997         Записывает в xacc[i] значение _mm_add_epi64(product, sum)
1001     Ветка препроцессора — #elif (XXH_VECTOR == XXH_NEON)
1003       Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
1005       Вызывает XXH_ALIGN(16)
1005       Объявляет — uint64x2_t* const xacc = (uint64x2_t *) acc;
1007       Объявляет — uint8_t const* const xinput = (const uint8_t *) input;
1008       Объявляет — uint8_t const* const xsecret = (const uint8_t *) secret;
1010       Объявляет — size_t i;
1011       Цикл — for (i=0; i < STRIPE_LEN / sizeof(uint64x2_t); i++)
1013         Объявляет — uint8x16_t data_vec = vld1q_u8(xinput + (i * 16));
1015         Объявляет — uint8x16_t key_vec = vld1q_u8(xsecret + (i * 16));
1017         Объявляет — uint64x2_t data_key = vreinterpretq_u64_u8(veorq_u8(data_vec, key_vec));
1018         Объявляет — uint32x2_t data_key_lo, data_key_hi;
1019         Если (accWidth == XXH3_acc_64bits)
1021           Записывает в xacc[i] значение vaddq_u64 (xacc[i], vreinterpretq_u64_u8(data_vec))
1022         Иначе
1024           Объявляет — uint64x2_t const data64 = vreinterpretq_u64_u8(data_vec);
1025           Объявляет — uint64x2_t const swapped = vextq_u64(data64, data64, 1);
1026           Записывает в xacc[i] значение vaddq_u64 (xacc[i], swapped)
1031         Вызывает XXH_SPLIT_IN_PLACE(data_key, data_key_lo, data_key_hi)
1033         Записывает в xacc[i] значение vmlal_u32 (xacc[i], data_key_lo, data_key_hi)
1038       Ветка препроцессора — #elif (XXH_VECTOR == XXH_VSX)
1039         Объявляет — xxh_u64x2* const xacc = (xxh_u64x2*) acc;
1040         Объявляет — xxh_u64x2 const* const xinput = (xxh_u64x2 const*) input;
1041         Объявляет — xxh_u64x2 const* const xsecret = (xxh_u64x2 const*) secret;
1042         Объявляет — xxh_u64x2 const v32 = { 32, 32 };
1043         Объявляет — size_t i;
1044         Цикл — for (i = 0; i < STRIPE_LEN / sizeof(xxh_u64x2); i++)
1046           Объявляет — xxh_u64x2 const data_vec = XXH_vec_loadu(xinput + i);
1048           Объявляет — xxh_u64x2 const key_vec = XXH_vec_loadu(xsecret + i);
1049           Объявляет — xxh_u64x2 const data_key = data_vec ^ key_vec;
1051           Объявляет — xxh_u32x4 const shuffled = (xxh_u32x4)vec_rl(data_key, v32);
1053           Объявляет — xxh_u64x2 const product = XXH_vec_mulo((xxh_u32x4)data_key, shuffled);
1054           Обновляет xacc[i] операцией += с product
1056           Если (accWidth == XXH3_acc_64bits)
1057             Обновляет xacc[i] операцией += с data_vec
1058           Иначе
1060             Ветка препроцессора — #ifdef __s390x__
1061               Объявляет — xxh_u64x2 const data_swapped = vec_permi(data_vec, data_vec, 2);
1062               Ветка препроцессора — #else
1063                 Объявляет — xxh_u64x2 const data_swapped = vec_xxpermdi(data_vec, data_vec, 2);
1065             Обновляет xacc[i] операцией += с data_swapped
1069         Ветка препроцессора — #else /* scalar variant of Accumulator - universal */
1071           Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
1071           Объявляет — xxh_u64* const xacc = (xxh_u64*) acc;
1072           Объявляет — const xxh_u8* const xinput = (const xxh_u8*) input;
1073           Объявляет — const xxh_u8* const xsecret = (const xxh_u8*) secret;
1074           Объявляет — size_t i;
1075           Вызывает XXH_ASSERT(((size_t)acc & (XXH_ACC_ALIGN-1)) == 0)
1076           Цикл — for (i=0; i < ACC_NB; i++)
1077             Объявляет — xxh_u64 const data_val = XXH_readLE64(xinput + 8*i);
1078             Объявляет — xxh_u64 const data_key = data_val ^ XXH_readLE64(xsecret + i*8);
1080             Если (accWidth == XXH3_acc_64bits)
1081               Обновляет xacc[i] операцией += с data_val
1082             Иначе
1083               Обновляет xacc[i ^ 1] операцией += с data_val
1085             Обновляет xacc[i] операцией += с XXH_mult32to64(data_key & 0xFFFFFFFF, data_key >> 32)
```

<a id="sym-992752"></a>

## XXH3_scrambleAcc

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1111 · function

```
XXH_FORCE_INLINE void XXH3_scrambleAcc(void * XXH_RESTRICT acc,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 1111–1262

```
1113 Ветка препроцессора — #if (XXH_VECTOR == XXH_AVX2)
1115   Вызывает XXH_ASSERT((((size_t)acc) & 31) == 0)
1116   Вызывает XXH_ALIGN(32)
1116   Объявляет — __m256i* const xacc = (__m256i*) acc;
1119   Объявляет — const __m256i* const xsecret = (const __m256i *) secret;
1120   Объявляет — const __m256i prime32 = _mm256_set1_epi32((int)PRIME32_1);
1122   Объявляет — size_t i;
1123   Цикл — for (i=0; i < STRIPE_LEN/sizeof(__m256i); i++)
1125     Объявляет — __m256i const acc_vec = xacc[i];
1126     Объявляет — __m256i const shifted = _mm256_srli_epi64 (acc_vec, 47);
1127     Объявляет — __m256i const data_vec = _mm256_xor_si256 (acc_vec, shifted);
1129     Объявляет — __m256i const key_vec = _mm256_loadu_si256 (xsecret+i);
1130     Объявляет — __m256i const data_key = _mm256_xor_si256 (data_vec, key_vec);
1133     Объявляет — __m256i const data_key_hi = _mm256_shuffle_epi32 (data_key, _MM_SHUFFLE(0, 3, 0, 1));
1134     Объявляет — __m256i const prod_lo = _mm256_mul_epu32 (data_key, prime32);
1135     Объявляет — __m256i const prod_hi = _mm256_mul_epu32 (data_key_hi, prime32);
1136     Записывает в xacc[i] значение _mm256_add_epi64(prod_lo, _mm256_slli_epi64(prod_hi, 32))
1140   Ветка препроцессора — #elif (XXH_VECTOR == XXH_SSE2)
1142     Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
1143     Вызывает XXH_ALIGN(16)
1143     Объявляет — __m128i* const xacc = (__m128i*) acc;
1146     Объявляет — const __m128i* const xsecret = (const __m128i *) secret;
1147     Объявляет — const __m128i prime32 = _mm_set1_epi32((int)PRIME32_1);
1149     Объявляет — size_t i;
1150     Цикл — for (i=0; i < STRIPE_LEN/sizeof(__m128i); i++)
1152       Объявляет — __m128i const acc_vec = xacc[i];
1153       Объявляет — __m128i const shifted = _mm_srli_epi64 (acc_vec, 47);
1154       Объявляет — __m128i const data_vec = _mm_xor_si128 (acc_vec, shifted);
1156       Объявляет — __m128i const key_vec = _mm_loadu_si128 (xsecret+i);
1157       Объявляет — __m128i const data_key = _mm_xor_si128 (data_vec, key_vec);
1160       Объявляет — __m128i const data_key_hi = _mm_shuffle_epi32 (data_key, _MM_SHUFFLE(0, 3, 0, 1));
1161       Объявляет — __m128i const prod_lo = _mm_mul_epu32 (data_key, prime32);
1162       Объявляет — __m128i const prod_hi = _mm_mul_epu32 (data_key_hi, prime32);
1163       Записывает в xacc[i] значение _mm_add_epi64(prod_lo, _mm_slli_epi64(prod_hi, 32))
1167     Ветка препроцессора — #elif (XXH_VECTOR == XXH_NEON)
1169       Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
1171       Объявляет — uint64x2_t* xacc = (uint64x2_t*) acc;
1172       Объявляет — uint8_t const* xsecret = (uint8_t const*) secret;
1173       Объявляет — uint32x2_t prime = vdup_n_u32 (PRIME32_1);
1175       Объявляет — size_t i;
1176       Цикл — for (i=0; i < STRIPE_LEN/sizeof(uint64x2_t); i++)
1178         Объявляет — uint64x2_t acc_vec = xacc[i];
1179         Объявляет — uint64x2_t shifted = vshrq_n_u64 (acc_vec, 47);
1180         Объявляет — uint64x2_t data_vec = veorq_u64 (acc_vec, shifted);
1183         Объявляет — uint8x16_t key_vec = vld1q_u8(xsecret + (i * 16));
1184         Объявляет — uint64x2_t data_key = veorq_u64(data_vec, vreinterpretq_u64_u8(key_vec));
1187         Объявляет — uint32x2_t data_key_lo, data_key_hi;
1191         Вызывает XXH_SPLIT_IN_PLACE(data_key, data_key_lo, data_key_hi)
1210         Объявляет — uint64x2_t prod_hi = vmull_u32 (data_key_hi, prime);
1212         Записывает в xacc[i] значение vshlq_n_u64(prod_hi, 32)
1214         Записывает в xacc[i] значение vmlal_u32(xacc[i], data_key_lo, prime)
1218       Ветка препроцессора — #elif (XXH_VECTOR == XXH_VSX)
1220         Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
1222         Объявляет — xxh_u64x2* const xacc = (xxh_u64x2*) acc;
1223         Объявляет — const xxh_u64x2* const xsecret = (const xxh_u64x2*) secret;
1225         Объявляет — xxh_u64x2 const v32 = { 32, 32 };
1226         Объявляет — xxh_u64x2 const v47 = { 47, 47 };
1227         Объявляет — xxh_u32x4 const prime = { PRIME32_1, PRIME32_1, PRIME32_1, PRIME32_1 };
1228         Объявляет — size_t i;
1229         Цикл — for (i = 0; i < STRIPE_LEN / sizeof(xxh_u64x2); i++)
1231           Объявляет — xxh_u64x2 const acc_vec = xacc[i];
1232           Объявляет — xxh_u64x2 const data_vec = acc_vec ^ (acc_vec >> v47);
1235           Объявляет — xxh_u64x2 const key_vec = XXH_vec_loadu(xsecret + i);
1236           Объявляет — xxh_u64x2 const data_key = data_vec ^ key_vec;
1240           Объявляет — xxh_u64x2 const prod_even = XXH_vec_mule((xxh_u32x4)data_key, prime);
1242           Объявляет — xxh_u64x2 const prod_odd = XXH_vec_mulo((xxh_u32x4)data_key, prime);
1243           Записывает в xacc[i] значение prod_odd + (prod_even << v32)
1246         Ветка препроцессора — #else /* scalar variant of Scrambler - universal */
1248           Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
1248           Объявляет — xxh_u64* const xacc = (xxh_u64*) acc;
1249           Объявляет — const xxh_u8* const xsecret = (const xxh_u8*) secret;
1250           Объявляет — size_t i;
1251           Вызывает XXH_ASSERT((((size_t)acc) & (XXH_ACC_ALIGN-1)) == 0)
1252           Цикл — for (i=0; i < ACC_NB; i++)
1253             Объявляет — xxh_u64 const key64 = XXH_readLE64(xsecret + 8*i);
1254             Объявляет — xxh_u64 acc64 = xacc[i];
1255             Записывает в acc64 значение XXH_xorshift64(acc64, 47)
1256             Обновляет acc64 операцией ^= с key64
1257             Обновляет acc64 операцией *= с PRIME32_1
1258             Записывает в xacc[i] значение acc64
```

<a id="sym-992753"></a>

## XXH3_accumulate

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1272 · function

```
XXH_FORCE_INLINE void XXH3_accumulate(xxh_u64 * XXH_RESTRICT acc,const xxh_u8 * XXH_RESTRICT input,const xxh_u8 * XXH_RESTRICT secret,size_t nbStripes,XXH3_accWidth_e accWidth)
```

Границы Ctags · строки 1272–1287

```
1278 Объявляет — size_t n;
1279 Цикл — for (n = 0; n < nbStripes; n++ )
1280   Объявляет — const xxh_u8* const in = input + n*STRIPE_LEN;
1281   Вызывает XXH_PREFETCH(in + XXH_PREFETCH_DIST)
1282   Вызывает XXH3_accumulate_512(acc, in, secret + n*XXH_SECRET_CONSUME_RATE, accWidth)
```

<a id="sym-992754"></a>

## XXH3_hashLong_internal_loop

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1290 · function

```
XXH_FORCE_INLINE void XXH3_hashLong_internal_loop(xxh_u64 * XXH_RESTRICT acc,const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH3_accWidth_e accWidth)
```

Границы Ctags · строки 1290–1321

```
1295 Объявляет — size_t const nb_rounds = (secretSize - STRIPE_LEN) / XXH_SECRET_CONSUME_RATE;
1296 Объявляет — size_t const block_len = STRIPE_LEN * nb_rounds;
1297 Объявляет — size_t const nb_blocks = len / block_len;
1299 Объявляет — size_t n;
1301 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
1303 Цикл — for (n = 0; n < nb_blocks; n++)
1304   Вызывает XXH3_accumulate(acc, input + n*block_len, secret, nb_rounds, accWidth)
1305   Вызывает XXH3_scrambleAcc(acc, secret + secretSize - STRIPE_LEN)
1309 Вызывает XXH_ASSERT(len > STRIPE_LEN)
1310 Объявляет — size_t const nbStripes = (len - (block_len * nb_blocks)) / STRIPE_LEN;
1311 Вызывает XXH_ASSERT(nbStripes <= (secretSize / XXH_SECRET_CONSUME_RATE))
1312 Вызывает XXH3_accumulate(acc, input + nb_blocks*block_len, secret, nbStripes, accWidth)
1315 Если (len & (STRIPE_LEN - 1))
1316   Объявляет — const xxh_u8* const p = input + len - STRIPE_LEN;
1318   Операция — #define XXH_SECRET_LASTACC_START 7
1319   Вызывает XXH3_accumulate_512(acc, p, secret + secretSize - STRIPE_LEN - XXH_SECRET_LASTACC_START, accWidth)
```

<a id="sym-992755"></a>

## XXH3_mix2Accs

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1324 · function

```
XXH_FORCE_INLINE xxh_u64 XXH3_mix2Accs(const xxh_u64 * XXH_RESTRICT acc,const xxh_u8 * XXH_RESTRICT secret)
```

AST · строки 1324–1329

```
1326 Возвращает XXH3_mul128_fold64( acc[0] ^ XXH_readLE64(secret), acc[1] ^ XXH_readLE64(secret+8) )
```

<a id="sym-992756"></a>

## XXH3_mergeAccs

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1332 · function

```
XXH64_hash_t XXH3_mergeAccs(const xxh_u64 * XXH_RESTRICT acc,const xxh_u8 * XXH_RESTRICT secret,xxh_u64 start)
```

AST · строки 1332–1342

```
1334 Объявляет — xxh_u64 result64 = start;
1336 Обновляет result64 операцией += с XXH3_mix2Accs(acc+0, secret + 0)
1337 Обновляет result64 операцией += с XXH3_mix2Accs(acc+2, secret + 16)
1338 Обновляет result64 операцией += с XXH3_mix2Accs(acc+4, secret + 32)
1339 Обновляет result64 операцией += с XXH3_mix2Accs(acc+6, secret + 48)
1341 Возвращает XXH3_avalanche(result64)
```

<a id="sym-992757"></a>

## XXH3_hashLong_internal

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1348 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_hashLong_internal(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize)
```

AST с фрагментами · строки 1348–1361

```
1351 Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
1351 Объявляет — xxh_u64 acc[ACC_NB] = XXH3_INIT_ACC;
1353 Вызывает XXH3_hashLong_internal_loop(acc, input, len, secret, secretSize, XXH3_acc_64bits)
1356 Вызывает XXH_STATIC_ASSERT(sizeof(acc) == 64)
1358 Операция — #define XXH_SECRET_MERGEACCS_START 11
1359 Вызывает XXH_ASSERT(secretSize >= sizeof(acc) + XXH_SECRET_MERGEACCS_START)
1360 Возвращает XXH3_mergeAccs(acc, secret + XXH_SECRET_MERGEACCS_START, (xxh_u64)len * PRIME64_1)
```

<a id="sym-992758"></a>

## XXH3_hashLong_64b_defaultSecret

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1368 · function

```
XXH_NO_INLINE XXH64_hash_t XXH3_hashLong_64b_defaultSecret(const xxh_u8 * XXH_RESTRICT input,size_t len)
```

AST · строки 1368–1371

```
1370 Возвращает XXH3_hashLong_internal(input, len, kSecret, sizeof(kSecret))
```

<a id="sym-992759"></a>

## XXH3_hashLong_64b_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1378 · function

```
XXH_NO_INLINE XXH64_hash_t XXH3_hashLong_64b_withSecret(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize)
```

Возвращает результат XXH3_hashLong_internal с аргументами input, len, secret, secretSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1378–1382

```
1381 Возвращает XXH3_hashLong_internal(input, len, secret, secretSize)
```

<a id="sym-992760"></a>

## XXH_writeLE64

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1385 · function

```
XXH_FORCE_INLINE void XXH_writeLE64(void * dst,xxh_u64 v64)
```

AST · строки 1385–1389

```
1387 Если (!XXH_CPU_LITTLE_ENDIAN)
1387   Записывает в v64 значение XXH_swap64(v64)
1388 Вызывает memcpy(dst, &v64, sizeof(v64))
```

<a id="sym-992761"></a>

## XXH3_initCustomSecret

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1394 · function

```
XXH_FORCE_INLINE void XXH3_initCustomSecret(xxh_u8 * customSecret,xxh_u64 seed64)
```

AST · строки 1394–1405

```
1396 Объявляет — int const nbRounds = XXH_SECRET_DEFAULT_SIZE / 16;
1397 Объявляет — int i;
1399 Вызывает XXH_STATIC_ASSERT((XXH_SECRET_DEFAULT_SIZE & 15) == 0)
1401 Цикл — for (i=0; i < nbRounds; i++)
1402   Вызывает XXH_writeLE64(customSecret + 16*i, XXH_readLE64(kSecret + 16*i) + seed64)
1403   Вызывает XXH_writeLE64(customSecret + 16*i + 8, XXH_readLE64(kSecret + 16*i + 8) - seed64)
```

<a id="sym-992762"></a>

## XXH3_hashLong_64b_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1420 · function

```
XXH_NO_INLINE XXH64_hash_t XXH3_hashLong_64b_withSeed(const xxh_u8 * input,size_t len,XXH64_hash_t seed)
```

AST с фрагментами · строки 1420–1426

```
1422 Вызывает XXH_ALIGN(8)
1422 Объявляет — xxh_u8 secret[XXH_SECRET_DEFAULT_SIZE];
1423 Если (seed==0)
1423   Возвращает XXH3_hashLong_64b_defaultSecret(input, len)
1424 Вызывает XXH3_initCustomSecret(secret, seed)
1425 Возвращает XXH3_hashLong_internal(input, len, secret, sizeof(secret))
```

<a id="sym-992763"></a>

## XXH3_64bits

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1430 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits(const void * input,size_t len)
```

AST · строки 1430–1436

```
1432 Если (len <= 16)
1432   Возвращает XXH3_len_0to16_64b((const xxh_u8*)input, len, kSecret, 0)
1433 Если (len <= 128)
1433   Возвращает XXH3_len_17to128_64b((const xxh_u8*)input, len, kSecret, sizeof(kSecret), 0)
1434 Если (len <= XXH3_MIDSIZE_MAX)
1434   Возвращает XXH3_len_129to240_64b((const xxh_u8*)input, len, kSecret, sizeof(kSecret), 0)
1435 Возвращает XXH3_hashLong_64b_defaultSecret((const xxh_u8*)input, len)
```

<a id="sym-992764"></a>

## XXH3_64bits_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1439 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSecret(const void * input,size_t len,const void * secret,size_t secretSize)
```

AST · строки 1439–1452

```
1441 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
1448 Если (len <= 16)
1448   Возвращает XXH3_len_0to16_64b((const xxh_u8*)input, len, (const xxh_u8*)secret, 0)
1449 Если (len <= 128)
1449   Возвращает XXH3_len_17to128_64b((const xxh_u8*)input, len, (const xxh_u8*)secret, secretSize, 0)
1450 Если (len <= XXH3_MIDSIZE_MAX)
1450   Возвращает XXH3_len_129to240_64b((const xxh_u8*)input, len, (const xxh_u8*)secret, secretSize, 0)
1451 Возвращает XXH3_hashLong_64b_withSecret((const xxh_u8*)input, len, (const xxh_u8*)secret, secretSize)
```

<a id="sym-992765"></a>

## XXH3_64bits_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1455 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSeed(const void * input,size_t len,XXH64_hash_t seed)
```

AST · строки 1455–1461

```
1457 Если (len <= 16)
1457   Возвращает XXH3_len_0to16_64b((const xxh_u8*)input, len, kSecret, seed)
1458 Если (len <= 128)
1458   Возвращает XXH3_len_17to128_64b((const xxh_u8*)input, len, kSecret, sizeof(kSecret), seed)
1459 Если (len <= XXH3_MIDSIZE_MAX)
1459   Возвращает XXH3_len_129to240_64b((const xxh_u8*)input, len, kSecret, sizeof(kSecret), seed)
1460 Возвращает XXH3_hashLong_64b_withSeed((const xxh_u8*)input, len, seed)
```

<a id="sym-992766"></a>

## XXH3_createState

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1465 · function

```
XXH_PUBLIC_API XXH3_state_t * XXH3_createState(void)
```

Границы Ctags · строки 1465–1468

```
1467 Возвращает (XXH3_state_t*)XXH_malloc(sizeof(XXH3_state_t))
```

<a id="sym-992767"></a>

## XXH3_freeState

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1470 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_freeState(XXH3_state_t * statePtr)
```

AST · строки 1470–1474

```
1472 Вызывает XXH_free(statePtr)
1473 Возвращает XXH_OK
```

<a id="sym-992768"></a>

## XXH3_copyState

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1477 · function

```
XXH_PUBLIC_API void XXH3_copyState(XXH3_state_t * dst_state,const XXH3_state_t * src_state)
```

AST · строки 1477–1480

```
1479 Вызывает memcpy(dst_state, src_state, sizeof(*dst_state))
```

<a id="sym-992769"></a>

## XXH3_64bits_reset_internal

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1483 · function

```
void XXH3_64bits_reset_internal(XXH3_state_t * statePtr,XXH64_hash_t seed,const xxh_u8 * secret,size_t secretSize)
```

AST · строки 1483–1503

```
1487 Вызывает XXH_ASSERT(statePtr != NULL)
1488 Вызывает memset(statePtr, 0, sizeof(*statePtr))
1489 Записывает в statePtr->acc[0] значение PRIME32_3
1490 Записывает в statePtr->acc[1] значение PRIME64_1
1491 Записывает в statePtr->acc[2] значение PRIME64_2
1492 Записывает в statePtr->acc[3] значение PRIME64_3
1493 Записывает в statePtr->acc[4] значение PRIME64_4
1494 Записывает в statePtr->acc[5] значение PRIME32_2
1495 Записывает в statePtr->acc[6] значение PRIME64_5
1496 Записывает в statePtr->acc[7] значение PRIME32_1
1497 Записывает в statePtr->seed значение seed
1498 Вызывает XXH_ASSERT(secret != NULL)
1499 Записывает в statePtr->secret значение secret
1500 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
1501 Записывает в statePtr->secretLimit значение (XXH32_hash_t)(secretSize - STRIPE_LEN)
1502 Записывает в statePtr->nbStripesPerBlock значение statePtr->secretLimit / XXH_SECRET_CONSUME_RATE
```

<a id="sym-992770"></a>

## XXH3_64bits_reset

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1506 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset(XXH3_state_t * statePtr)
```

AST · строки 1506–1511

```
1508 Если (statePtr == NULL)
1508   Возвращает XXH_ERROR
1509 Вызывает XXH3_64bits_reset_internal(statePtr, 0, kSecret, XXH_SECRET_DEFAULT_SIZE)
1510 Возвращает XXH_OK
```

<a id="sym-992771"></a>

## XXH3_64bits_reset_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1514 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset_withSecret(XXH3_state_t * statePtr,const void * secret,size_t secretSize)
```

AST · строки 1514–1521

```
1516 Если (statePtr == NULL)
1516   Возвращает XXH_ERROR
1517 Вызывает XXH3_64bits_reset_internal(statePtr, 0, (const xxh_u8*)secret, secretSize)
1518 Если (secret == NULL)
1518   Возвращает XXH_ERROR
1519 Если (secretSize < XXH3_SECRET_SIZE_MIN)
1519   Возвращает XXH_ERROR
1520 Возвращает XXH_OK
```

<a id="sym-992772"></a>

## XXH3_64bits_reset_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1524 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset_withSeed(XXH3_state_t * statePtr,XXH64_hash_t seed)
```

AST · строки 1524–1531

```
1526 Если (statePtr == NULL)
1526   Возвращает XXH_ERROR
1527 Вызывает XXH3_64bits_reset_internal(statePtr, seed, kSecret, XXH_SECRET_DEFAULT_SIZE)
1528 Вызывает XXH3_initCustomSecret(statePtr->customSecret, seed)
1529 Записывает в statePtr->secret значение statePtr->customSecret
1530 Возвращает XXH_OK
```

<a id="sym-992773"></a>

## XXH3_consumeStripes

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1534 · function

```
XXH_FORCE_INLINE void XXH3_consumeStripes(xxh_u64 * acc,XXH32_hash_t * nbStripesSoFarPtr,XXH32_hash_t nbStripesPerBlock,const xxh_u8 * input,size_t totalStripes,const xxh_u8 * secret,size_t secretLimit,XXH3_accWidth_e accWidth)
```

AST · строки 1534–1552

```
1540 Вызывает XXH_ASSERT(*nbStripesSoFarPtr < nbStripesPerBlock)
1541 Если (nbStripesPerBlock - *nbStripesSoFarPtr <= totalStripes)
1543   Объявляет — size_t const nbStripes = nbStripesPerBlock - *nbStripesSoFarPtr;
1544   Вызывает XXH3_accumulate(acc, input, secret + nbStripesSoFarPtr[0] * XXH_SECRET_CONSUME_RATE, nbStripes, accWidth)
1545   Вызывает XXH3_scrambleAcc(acc, secret + secretLimit)
1546   Вызывает XXH3_accumulate(acc, input + nbStripes * STRIPE_LEN, secret, totalStripes - nbStripes, accWidth)
1547   Записывает в *nbStripesSoFarPtr значение (XXH32_hash_t)(totalStripes - nbStripes)
1548 Иначе
1549   Вызывает XXH3_accumulate(acc, input, secret + nbStripesSoFarPtr[0] * XXH_SECRET_CONSUME_RATE, totalStripes, accWidth)
1550   Обновляет *nbStripesSoFarPtr операцией += с (XXH32_hash_t)totalStripes
```

<a id="sym-992774"></a>

## XXH3_update

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1558 · function

```
XXH_FORCE_INLINE XXH_errorcode XXH3_update(XXH3_state_t * state,const xxh_u8 * input,size_t len,XXH3_accWidth_e accWidth)
```

AST с фрагментами · строки 1558–1617

```
1560 Если (input==NULL)
1560   Операция — 
1561 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
1562   Возвращает XXH_OK
1563   Ветка препроцессора — #else
1564     Возвращает XXH_ERROR
1567 Объявляет — const xxh_u8* const bEnd = input + len;
1569 Обновляет state->totalLen операцией += с len
1571 Если (state->bufferedSize + len <= XXH3_INTERNALBUFFER_SIZE)
1572   Вызывает XXH_memcpy(state->buffer + state->bufferedSize, input, len)
1573   Обновляет state->bufferedSize операцией += с (XXH32_hash_t)len
1574   Возвращает XXH_OK
1578 Операция — #define XXH3_INTERNALBUFFER_STRIPES (XXH3_INTERNALBUFFER_SIZE / STRIPE_LEN)
1579 Вызывает XXH_STATIC_ASSERT(XXH3_INTERNALBUFFER_SIZE % STRIPE_LEN == 0)
1585 Если (state->bufferedSize)
1586   Объявляет — size_t const loadSize = XXH3_INTERNALBUFFER_SIZE - state->bufferedSize;
1587   Вызывает XXH_memcpy(state->buffer + state->bufferedSize, input, loadSize)
1588   Обновляет input операцией += с loadSize
1589   Вызывает XXH3_consumeStripes(state->acc, &state->nbStripesSoFar, state->nbStripesPerBlock, state->buffer, XXH3_INTERNALBUFFER_STRIPES, state->secret, state->secretLimit, accWidth)
1594   Записывает в state->bufferedSize значение 0
1598 Если (input+XXH3_INTERNALBUFFER_SIZE <= bEnd)
1599   Объявляет — const xxh_u8* const limit = bEnd - XXH3_INTERNALBUFFER_SIZE;
1600   Тело цикла — do
1601     Вызывает XXH3_consumeStripes(state->acc, &state->nbStripesSoFar, state->nbStripesPerBlock, input, XXH3_INTERNALBUFFER_STRIPES, state->secret, state->secretLimit, accWidth)
1606     Обновляет input операцией += с XXH3_INTERNALBUFFER_SIZE
1600   Условие продолжения — (input<=limit)
1610 Если (input < bEnd)
1611   Вызывает XXH_memcpy(state->buffer, input, (size_t)(bEnd-input))
1612   Записывает в state->bufferedSize значение (XXH32_hash_t)(bEnd-input)
1616 Возвращает XXH_OK
```

<a id="sym-992775"></a>

## XXH3_64bits_update

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1620 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_update(XXH3_state_t * state,const void * input,size_t len)
```

AST · строки 1620–1623

```
1622 Возвращает XXH3_update(state, (const xxh_u8*)input, len, XXH3_acc_64bits)
```

<a id="sym-992776"></a>

## XXH3_digest_long

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1627 · function

```
XXH_FORCE_INLINE void XXH3_digest_long(XXH64_hash_t * acc,const XXH3_state_t * state,XXH3_accWidth_e accWidth)
```

AST · строки 1627–1659

```
1633 Вызывает memcpy(acc, state->acc, sizeof(state->acc))
1634 Если (state->bufferedSize >= STRIPE_LEN)
1635   Объявляет — size_t const totalNbStripes = state->bufferedSize / STRIPE_LEN;
1636   Объявляет — XXH32_hash_t nbStripesSoFar = state->nbStripesSoFar;
1637   Вызывает XXH3_consumeStripes(acc, &nbStripesSoFar, state->nbStripesPerBlock, state->buffer, totalNbStripes, state->secret, state->secretLimit, accWidth)
1642   Если (state->bufferedSize % STRIPE_LEN)
1643     Вызывает XXH3_accumulate_512(acc, state->buffer + state->bufferedSize - STRIPE_LEN, state->secret + state->secretLimit - XXH_SECRET_LASTACC_START, accWidth)
1648 Иначе
1649   Если (state->bufferedSize)
1650     Объявляет — xxh_u8 lastStripe[STRIPE_LEN];
1651     Объявляет — size_t const catchupSize = STRIPE_LEN - state->bufferedSize;
1652     Вызывает memcpy(lastStripe, state->buffer + sizeof(state->buffer) - catchupSize, catchupSize)
1653     Вызывает memcpy(lastStripe + catchupSize, state->buffer, state->bufferedSize)
1654     Вызывает XXH3_accumulate_512(acc, lastStripe, state->secret + state->secretLimit - XXH_SECRET_LASTACC_START, accWidth)
```

<a id="sym-992777"></a>

## XXH3_64bits_digest

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1661 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_digest(const XXH3_state_t * state)
```

AST с фрагментами · строки 1661–1672

```
1663 Если (state->totalLen > XXH3_MIDSIZE_MAX)
1664   Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
1664   Объявляет — XXH64_hash_t acc[ACC_NB];
1665   Вызывает XXH3_digest_long(acc, state, XXH3_acc_64bits)
1666   Возвращает XXH3_mergeAccs(acc, state->secret + XXH_SECRET_MERGEACCS_START, (xxh_u64)state->totalLen * PRIME64_1)
1669 Если (state->seed)
1670   Возвращает XXH3_64bits_withSeed(state->buffer, (size_t)state->totalLen, state->seed)
1671 Возвращает XXH3_64bits_withSecret(state->buffer, (size_t)(state->totalLen), state->secret, state->secretLimit + STRIPE_LEN)
```

<a id="sym-992778"></a>

## XXH3_len_1to3_128b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1679 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_1to3_128b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 1679–1703

```
1681 Вызывает XXH_ASSERT(input != NULL)
1682 Вызывает XXH_ASSERT(1 <= len && len <= 3)
1683 Вызывает XXH_ASSERT(secret != NULL)
1689 Объявляет — xxh_u8 const c1 = input[0];
1690 Объявляет — xxh_u8 const c2 = input[len >> 1];
1691 Объявляет — xxh_u8 const c3 = input[len - 1];
1692 Объявляет — xxh_u32 const combinedl = ((xxh_u32)c1<<16) | (((xxh_u32)c2) << 24) | (((xxh_u32)c3) << 0) | (((xxh_u32)len) << 8);
1693 Объявляет — xxh_u32 const combinedh = XXH_rotl32(XXH_swap32(combinedl), 13);
1694 Объявляет — xxh_u64 const bitflipl = (XXH_readLE32(secret) ^ XXH_readLE32(secret+4)) + seed;
1695 Объявляет — xxh_u64 const bitfliph = (XXH_readLE32(secret+8) ^ XXH_readLE32(secret+12)) - seed;
1696 Объявляет — xxh_u64 const keyed_lo = (xxh_u64)combinedl ^ bitflipl;
1697 Объявляет — xxh_u64 const keyed_hi = (xxh_u64)combinedh ^ bitfliph;
1698 Объявляет — xxh_u64 const mixedl = keyed_lo * PRIME64_1;
1699 Объявляет — xxh_u64 const mixedh = keyed_hi * PRIME64_5;
1700 Объявляет — XXH128_hash_t const h128 = { XXH3_avalanche(mixedl) /*low64*/, XXH3_avalanche(mixedh) /*high64*/ };
1701 Возвращает h128
```

<a id="sym-992779"></a>

## XXH3_len_4to8_128b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1706 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_4to8_128b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 1706–1730

```
1708 Вызывает XXH_ASSERT(input != NULL)
1709 Вызывает XXH_ASSERT(secret != NULL)
1710 Вызывает XXH_ASSERT(4 <= len && len <= 8)
1711 Обновляет seed операцией ^= с (xxh_u64)XXH_swap32((xxh_u32)seed) << 32
1712 Объявляет — xxh_u32 const input_lo = XXH_readLE32(input);
1713 Объявляет — xxh_u32 const input_hi = XXH_readLE32(input + len - 4);
1714 Объявляет — xxh_u64 const input_64 = input_lo + ((xxh_u64)input_hi << 32);
1715 Объявляет — xxh_u64 const bitflip = (XXH_readLE64(secret+16) ^ XXH_readLE64(secret+24)) + seed;
1716 Объявляет — xxh_u64 const keyed = input_64 ^ bitflip;
1719 Объявляет — XXH128_hash_t m128 = XXH_mult64to128(keyed, PRIME64_1 + (len << 2));
1721 Обновляет m128.high64 операцией += с (m128.low64 << 1)
1722 Обновляет m128.low64 операцией ^= с (m128.high64 >> 3)
1724 Записывает в m128.low64 значение XXH_xorshift64(m128.low64, 35)
1725 Обновляет m128.low64 операцией *= с 0x9FB21C651E98DF25ULL
1726 Записывает в m128.low64 значение XXH_xorshift64(m128.low64, 28)
1727 Записывает в m128.high64 значение XXH3_avalanche(m128.high64)
1728 Возвращает m128
```

<a id="sym-992780"></a>

## XXH3_len_9to16_128b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1733 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_9to16_128b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 1733–1802

```
1735 Вызывает XXH_ASSERT(input != NULL)
1736 Вызывает XXH_ASSERT(secret != NULL)
1737 Вызывает XXH_ASSERT(9 <= len && len <= 16)
1738 Объявляет — xxh_u64 const bitflipl = (XXH_readLE64(secret+32) ^ XXH_readLE64(secret+40)) - seed;
1739 Объявляет — xxh_u64 const bitfliph = (XXH_readLE64(secret+48) ^ XXH_readLE64(secret+56)) + seed;
1740 Объявляет — xxh_u64 const input_lo = XXH_readLE64(input);
1741 Объявляет — xxh_u64 input_hi = XXH_readLE64(input + len - 8);
1742 Объявляет — XXH128_hash_t m128 = XXH_mult64to128(input_lo ^ input_hi ^ bitflipl, PRIME64_1);
1747 Обновляет m128.low64 операцией += с (xxh_u64)(len - 1) << 54
1748 Обновляет input_hi операцией ^= с bitfliph
1756 Если (sizeof(void *) < sizeof(xxh_u64))
1763   Обновляет m128.high64 операцией += с (input_hi & 0xFFFFFFFF00000000) + XXH_mult32to64((xxh_u32)input_hi, PRIME32_2)
1764 Иначе
1789   Обновляет m128.high64 операцией += с input_hi + XXH_mult32to64((xxh_u32)input_hi, PRIME32_2 - 1)
1792 Обновляет m128.low64 операцией ^= с XXH_swap64(m128.high64)
1795 Объявляет — XXH128_hash_t h128 = XXH_mult64to128(m128.low64, PRIME64_2);
1796 Обновляет h128.high64 операцией += с m128.high64 * PRIME64_2
1798 Записывает в h128.low64 значение XXH3_avalanche(h128.low64)
1799 Записывает в h128.high64 значение XXH3_avalanche(h128.high64)
1800 Возвращает h128
```

<a id="sym-992781"></a>

## XXH3_len_0to16_128b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1807 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_0to16_128b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 1807–1820

```
1809 Вызывает XXH_ASSERT(len <= 16)
1810 Если (len > 8)
1810   Возвращает XXH3_len_9to16_128b(input, len, secret, seed)
1811 Если (len >= 4)
1811   Возвращает XXH3_len_4to8_128b(input, len, secret, seed)
1812 Если (len)
1812   Возвращает XXH3_len_1to3_128b(input, len, secret, seed)
1813 Объявляет — XXH128_hash_t h128;
1814 Объявляет — xxh_u64 const bitflipl = XXH_readLE64(secret+64) ^ XXH_readLE64(secret+72);
1815 Объявляет — xxh_u64 const bitfliph = XXH_readLE64(secret+80) ^ XXH_readLE64(secret+88);
1816 Записывает в h128.low64 значение XXH3_avalanche((PRIME64_1 + seed) ^ bitflipl)
1817 Записывает в h128.high64 значение XXH3_avalanche((PRIME64_2 - seed) ^ bitfliph)
1818 Возвращает h128
```

<a id="sym-992782"></a>

## XXH128_mix32B

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1826 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH128_mix32B(XXH128_hash_t acc,const xxh_u8 * input_1,const xxh_u8 * input_2,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 1826–1833

```
1828 Обновляет acc.low64 операцией += с XXH3_mix16B (input_1, secret+0, seed)
1829 Обновляет acc.low64 операцией ^= с XXH_readLE64(input_2) + XXH_readLE64(input_2 + 8)
1830 Обновляет acc.high64 операцией += с XXH3_mix16B (input_2, secret+16, seed)
1831 Обновляет acc.high64 операцией ^= с XXH_readLE64(input_1) + XXH_readLE64(input_1 + 8)
1832 Возвращает acc
```

<a id="sym-992783"></a>

## XXH3_len_17to128_128b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1837 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_17to128_128b(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH64_hash_t seed)
```

AST · строки 1837–1863

```
1841 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
1841 Операция — (void)secretSize
1842 Вызывает XXH_ASSERT(16 < len && len <= 128)
1844 Объявляет — XXH128_hash_t acc;
1845 Записывает в acc.low64 значение len * PRIME64_1
1846 Записывает в acc.high64 значение 0
1847 Если (len > 32)
1848   Если (len > 64)
1849     Если (len > 96)
1850       Записывает в acc значение XXH128_mix32B(acc, input+48, input+len-64, secret+96, seed)
1852     Записывает в acc значение XXH128_mix32B(acc, input+32, input+len-48, secret+64, seed)
1854   Записывает в acc значение XXH128_mix32B(acc, input+16, input+len-32, secret+32, seed)
1856 Записывает в acc значение XXH128_mix32B(acc, input, input+len-16, secret, seed)
1857 Объявляет — xxh_u64 const low64 = acc.low64 + acc.high64;
1858 Объявляет — xxh_u64 const high64 = (acc.low64 * PRIME64_1) + (acc.high64 * PRIME64_4) + ((len - seed) * PRIME64_2);
1859 Объявляет — XXH128_hash_t const h128 = { XXH3_avalanche(low64), (XXH64_hash_t)0 - XXH3_avalanche(high64) };
1860 Возвращает h128
```

<a id="sym-992784"></a>

## XXH3_len_129to240_128b

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1866 · function

```
XXH_NO_INLINE XXH128_hash_t XXH3_len_129to240_128b(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH64_hash_t seed)
```

AST · строки 1866–1896

```
1870 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
1870 Операция — (void)secretSize
1871 Вызывает XXH_ASSERT(128 < len && len <= XXH3_MIDSIZE_MAX)
1873 Объявляет — XXH128_hash_t acc;
1874 Объявляет — int const nbRounds = (int)len / 32;
1875 Объявляет — int i;
1876 Записывает в acc.low64 значение len * PRIME64_1
1877 Записывает в acc.high64 значение 0
1878 Цикл — for (i=0; i<4; i++)
1879   Записывает в acc значение XXH128_mix32B(acc, input+(32*i), input+(32*i)+16, secret+(32*i), seed)
1881 Записывает в acc.low64 значение XXH3_avalanche(acc.low64)
1882 Записывает в acc.high64 значение XXH3_avalanche(acc.high64)
1883 Вызывает XXH_ASSERT(nbRounds >= 4)
1884 Цикл — for (i=4 ; i < nbRounds; i++)
1885   Записывает в acc значение XXH128_mix32B(acc, input+(32*i), input+(32*i)+16, secret+XXH3_MIDSIZE_STARTOFFSET+(32*(i-4)), seed)
1888 Записывает в acc значение XXH128_mix32B(acc, input + len - 16, input + len - 32, secret + XXH3_SECRET_SIZE_MIN - XXH3_MIDSIZE_LASTOFFSET - 16, 0ULL - seed)
1890 Объявляет — xxh_u64 const low64 = acc.low64 + acc.high64;
1891 Объявляет — xxh_u64 const high64 = (acc.low64 * PRIME64_1) + (acc.high64 * PRIME64_4) + ((len - seed) * PRIME64_2);
1892 Объявляет — XXH128_hash_t const h128 = { XXH3_avalanche(low64), (XXH64_hash_t)0 - XXH3_avalanche(high64) };
1893 Возвращает h128
```

<a id="sym-992785"></a>

## XXH3_hashLong_128b_internal

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1899 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_hashLong_128b_internal(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize)
```

AST с фрагментами · строки 1899–1914

```
1902 Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
1902 Объявляет — xxh_u64 acc[ACC_NB] = XXH3_INIT_ACC;
1904 Вызывает XXH3_hashLong_internal_loop(acc, input, len, secret, secretSize, XXH3_acc_128bits)
1907 Вызывает XXH_STATIC_ASSERT(sizeof(acc) == 64)
1908 Вызывает XXH_ASSERT(secretSize >= sizeof(acc) + XXH_SECRET_MERGEACCS_START)
1909 Объявляет — xxh_u64 const low64 = XXH3_mergeAccs(acc, secret + XXH_SECRET_MERGEACCS_START, (xxh_u64)len * PRIME64_1);
1910 Объявляет — xxh_u64 const high64 = XXH3_mergeAccs(acc, secret + secretSize - sizeof(acc) - XXH_SECRET_MERGEACCS_START, ~((xxh_u64)len * PRIME64_2));
1911 Объявляет — XXH128_hash_t const h128 = { low64, high64 };
1912 Возвращает h128
```

<a id="sym-992786"></a>

## XXH3_hashLong_128b_defaultSecret

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1921 · function

```
XXH_NO_INLINE XXH128_hash_t XXH3_hashLong_128b_defaultSecret(const xxh_u8 * input,size_t len)
```

AST · строки 1921–1924

```
1923 Возвращает XXH3_hashLong_128b_internal(input, len, kSecret, sizeof(kSecret))
```

<a id="sym-992787"></a>

## XXH3_hashLong_128b_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1931 · function

```
XXH_NO_INLINE XXH128_hash_t XXH3_hashLong_128b_withSecret(const xxh_u8 * input,size_t len,const xxh_u8 * secret,size_t secretSize)
```

Возвращает результат XXH3_hashLong_128b_internal с аргументами input, len, secret, secretSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1931–1935

```
1934 Возвращает XXH3_hashLong_128b_internal(input, len, secret, secretSize)
```

<a id="sym-992788"></a>

## XXH3_hashLong_128b_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1942 · function

```
XXH_NO_INLINE XXH128_hash_t XXH3_hashLong_128b_withSeed(const xxh_u8 * input,size_t len,XXH64_hash_t seed)
```

AST с фрагментами · строки 1942–1948

```
1944 Вызывает XXH_ALIGN(8)
1944 Объявляет — xxh_u8 secret[XXH_SECRET_DEFAULT_SIZE];
1945 Если (seed == 0)
1945   Возвращает XXH3_hashLong_128b_defaultSecret(input, len)
1946 Вызывает XXH3_initCustomSecret(secret, seed)
1947 Возвращает XXH3_hashLong_128b_internal(input, len, secret, sizeof(secret))
```

<a id="sym-992789"></a>

## XXH3_128bits

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1951 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits(const void * input,size_t len)
```

AST · строки 1951–1957

```
1953 Если (len <= 16)
1953   Возвращает XXH3_len_0to16_128b((const xxh_u8*)input, len, kSecret, 0)
1954 Если (len <= 128)
1954   Возвращает XXH3_len_17to128_128b((const xxh_u8*)input, len, kSecret, sizeof(kSecret), 0)
1955 Если (len <= XXH3_MIDSIZE_MAX)
1955   Возвращает XXH3_len_129to240_128b((const xxh_u8*)input, len, kSecret, sizeof(kSecret), 0)
1956 Возвращает XXH3_hashLong_128b_defaultSecret((const xxh_u8*)input, len)
```

<a id="sym-992790"></a>

## XXH3_128bits_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1960 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSecret(const void * input,size_t len,const void * secret,size_t secretSize)
```

AST · строки 1960–1973

```
1962 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
1969 Если (len <= 16)
1969   Возвращает XXH3_len_0to16_128b((const xxh_u8*)input, len, (const xxh_u8*)secret, 0)
1970 Если (len <= 128)
1970   Возвращает XXH3_len_17to128_128b((const xxh_u8*)input, len, (const xxh_u8*)secret, secretSize, 0)
1971 Если (len <= XXH3_MIDSIZE_MAX)
1971   Возвращает XXH3_len_129to240_128b((const xxh_u8*)input, len, (const xxh_u8*)secret, secretSize, 0)
1972 Возвращает XXH3_hashLong_128b_withSecret((const xxh_u8*)input, len, (const xxh_u8*)secret, secretSize)
```

<a id="sym-992791"></a>

## XXH3_128bits_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1976 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSeed(const void * input,size_t len,XXH64_hash_t seed)
```

AST · строки 1976–1982

```
1978 Если (len <= 16)
1978   Возвращает XXH3_len_0to16_128b((const xxh_u8*)input, len, kSecret, seed)
1979 Если (len <= 128)
1979   Возвращает XXH3_len_17to128_128b((const xxh_u8*)input, len, kSecret, sizeof(kSecret), seed)
1980 Если (len <= XXH3_MIDSIZE_MAX)
1980   Возвращает XXH3_len_129to240_128b((const xxh_u8*)input, len, kSecret, sizeof(kSecret), seed)
1981 Возвращает XXH3_hashLong_128b_withSeed((const xxh_u8*)input, len, seed)
```

<a id="sym-992792"></a>

## XXH128

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1985 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH128(const void * input,size_t len,XXH64_hash_t seed)
```

Возвращает результат XXH3_128bits_withSeed с аргументами input, len, seed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1985–1988

```
1987 Возвращает XXH3_128bits_withSeed(input, len, seed)
```

<a id="sym-992793"></a>

## XXH3_128bits_reset_internal

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 1998 · function

```
void XXH3_128bits_reset_internal(XXH3_state_t * statePtr,XXH64_hash_t seed,const xxh_u8 * secret,size_t secretSize)
```

Передаёт управление XXH3_64bits_reset_internal с аргументами statePtr, seed, secret, secretSize. Сам вызов записан как отдельная инструкция.

AST · строки 1998–2003

```
2002 Вызывает XXH3_64bits_reset_internal(statePtr, seed, secret, secretSize)
```

<a id="sym-992794"></a>

## XXH3_128bits_reset

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 2006 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset(XXH3_state_t * statePtr)
```

AST · строки 2006–2011

```
2008 Если (statePtr == NULL)
2008   Возвращает XXH_ERROR
2009 Вызывает XXH3_128bits_reset_internal(statePtr, 0, kSecret, XXH_SECRET_DEFAULT_SIZE)
2010 Возвращает XXH_OK
```

<a id="sym-992795"></a>

## XXH3_128bits_reset_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 2014 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset_withSecret(XXH3_state_t * statePtr,const void * secret,size_t secretSize)
```

AST · строки 2014–2021

```
2016 Если (statePtr == NULL)
2016   Возвращает XXH_ERROR
2017 Вызывает XXH3_128bits_reset_internal(statePtr, 0, (const xxh_u8*)secret, secretSize)
2018 Если (secret == NULL)
2018   Возвращает XXH_ERROR
2019 Если (secretSize < XXH3_SECRET_SIZE_MIN)
2019   Возвращает XXH_ERROR
2020 Возвращает XXH_OK
```

<a id="sym-992796"></a>

## XXH3_128bits_reset_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 2024 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset_withSeed(XXH3_state_t * statePtr,XXH64_hash_t seed)
```

AST · строки 2024–2031

```
2026 Если (statePtr == NULL)
2026   Возвращает XXH_ERROR
2027 Вызывает XXH3_128bits_reset_internal(statePtr, seed, kSecret, XXH_SECRET_DEFAULT_SIZE)
2028 Вызывает XXH3_initCustomSecret(statePtr->customSecret, seed)
2029 Записывает в statePtr->secret значение statePtr->customSecret
2030 Возвращает XXH_OK
```

<a id="sym-992797"></a>

## XXH3_128bits_update

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 2034 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_update(XXH3_state_t * state,const void * input,size_t len)
```

AST · строки 2034–2037

```
2036 Возвращает XXH3_update(state, (const xxh_u8*)input, len, XXH3_acc_128bits)
```

<a id="sym-992798"></a>

## XXH3_128bits_digest

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 2039 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_digest(const XXH3_state_t * state)
```

AST с фрагментами · строки 2039–2055

```
2041 Если (state->totalLen > XXH3_MIDSIZE_MAX)
2042   Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
2042   Объявляет — XXH64_hash_t acc[ACC_NB];
2043   Вызывает XXH3_digest_long(acc, state, XXH3_acc_128bits)
2044   Вызывает XXH_ASSERT(state->secretLimit + STRIPE_LEN >= sizeof(acc) + XXH_SECRET_MERGEACCS_START)
2045   Объявляет — xxh_u64 const low64 = XXH3_mergeAccs(acc, state->secret + XXH_SECRET_MERGEACCS_START, (xxh_u64)state->totalLen * PRIME64_1);
2046   Объявляет — xxh_u64 const high64 = XXH3_mergeAccs(acc, state->secret + state->secretLimit + STRIPE_LEN - sizeof(acc) - XXH_SECRET_MERGEACCS_START, ~((xxh_u64)state->totalLen * PRIME64_2));
2047   Объявляет — XXH128_hash_t const h128 = { low64, high64 };
2048   Возвращает h128
2052 Если (state->seed)
2053   Возвращает XXH3_128bits_withSeed(state->buffer, (size_t)state->totalLen, state->seed)
2054 Возвращает XXH3_128bits_withSecret(state->buffer, (size_t)(state->totalLen), state->secret, state->secretLimit + STRIPE_LEN)
```

<a id="sym-992799"></a>

## XXH128_isEqual

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 2062 · function

```
XXH_PUBLIC_API int XXH128_isEqual(XXH128_hash_t h1,XXH128_hash_t h2)
```

AST · строки 2062–2066

```
2065 Возвращает !(memcmp(&h1, &h2, sizeof(h1)))
```

<a id="sym-992800"></a>

## XXH128_cmp

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 2072 · function

```
XXH_PUBLIC_API int XXH128_cmp(const void * h128_1,const void * h128_2)
```

AST · строки 2072–2080

```
2074 Объявляет — XXH128_hash_t const h1 = *(const XXH128_hash_t*)h128_1;
2075 Объявляет — XXH128_hash_t const h2 = *(const XXH128_hash_t*)h128_2;
2076 Объявляет — int const hcmp = (h1.high64 > h2.high64) - (h2.high64 > h1.high64);
2078 Если (hcmp)
2078   Возвращает hcmp
2079 Возвращает (h1.low64 > h2.low64) - (h2.low64 > h1.low64)
```

<a id="sym-992801"></a>

## XXH128_canonicalFromHash

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 2085 · function

```
XXH_PUBLIC_API void XXH128_canonicalFromHash(XXH128_canonical_t * dst,XXH128_hash_t hash)
```

AST · строки 2085–2094

```
2087 Вызывает XXH_STATIC_ASSERT(sizeof(XXH128_canonical_t) == sizeof(XXH128_hash_t))
2088 Если (XXH_CPU_LITTLE_ENDIAN)
2089   Записывает в hash.high64 значение XXH_swap64(hash.high64)
2090   Записывает в hash.low64 значение XXH_swap64(hash.low64)
2092 Вызывает memcpy(dst, &hash.high64, sizeof(hash.high64))
2093 Вызывает memcpy((char*)dst + sizeof(hash.high64), &hash.low64, sizeof(hash.low64))
```

<a id="sym-992802"></a>

## XXH128_hashFromCanonical

Source/Developer/Windows/LiveCoding/Private/External/xxh3.h, строка 2097 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH128_hashFromCanonical(const XXH128_canonical_t * src)
```

AST · строки 2097–2103

```
2099 Объявляет — XXH128_hash_t h;
2100 Записывает в h.high64 значение XXH_readBE64(src)
2101 Записывает в h.low64 значение XXH_readBE64(src->digest + 8)
2102 Возвращает h
```

<a id="sym-992803"></a>

## XXH_versionNumber

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 232 · prototype

```
XXH_PUBLIC_API unsigned XXH_versionNumber(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992859)

<a id="sym-992804"></a>

## XXH32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 270 · prototype

```
XXH_PUBLIC_API XXH32_hash_t XXH32(const void * input,size_t length,XXH32_hash_t seed)
```

[Разбор связанной реализации](symbols-0993.md#sym-992864)

Комментарий исходника

```
!
XXH32():
 Calculate the 32-bit hash of sequence "length" bytes stored at memory address "input".
 The memory between input & input+length must be valid (allocated and read-accessible).
 "seed" can be used to alter the result predictably.
 Speed on Core 2 Duo @ 3 GHz (single thread, SMHasher benchmark): 5.4 GB/s
```

<a id="sym-992805"></a>

## XXH32_createState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 298 · prototype

```
XXH_PUBLIC_API XXH32_state_t * XXH32_createState(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992865)

<a id="sym-992806"></a>

## XXH32_freeState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 299 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH32_freeState(XXH32_state_t * statePtr)
```

[Разбор связанной реализации](symbols-0993.md#sym-992866)

<a id="sym-992807"></a>

## XXH32_copyState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 300 · prototype

```
XXH_PUBLIC_API void XXH32_copyState(XXH32_state_t * dst_state,const XXH32_state_t * src_state)
```

[Разбор связанной реализации](symbols-0993.md#sym-992867)

<a id="sym-992808"></a>

## XXH32_reset

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 302 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH32_reset(XXH32_state_t * statePtr,XXH32_hash_t seed)
```

[Разбор связанной реализации](symbols-0993.md#sym-992868)

<a id="sym-992809"></a>

## XXH32_update

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 303 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH32_update(XXH32_state_t * statePtr,const void * input,size_t length)
```

[Разбор связанной реализации](symbols-0993.md#sym-992869)

<a id="sym-992810"></a>

## XXH32_digest

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 304 · prototype

```
XXH_PUBLIC_API XXH32_hash_t XXH32_digest(const XXH32_state_t * statePtr)
```

[Разбор связанной реализации](symbols-0993.md#sym-992870)

<a id="sym-992811"></a>

## XXH32_canonicalFromHash

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 328 · prototype

```
XXH_PUBLIC_API void XXH32_canonicalFromHash(XXH32_canonical_t * dst,XXH32_hash_t hash)
```

[Разбор связанной реализации](symbols-0993.md#sym-992871)

<a id="sym-992812"></a>

## XXH32_hashFromCanonical

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 329 · prototype

```
XXH_PUBLIC_API XXH32_hash_t XXH32_hashFromCanonical(const XXH32_canonical_t * src)
```

[Разбор связанной реализации](symbols-0993.md#sym-992872)

<a id="sym-992813"></a>

## XXH64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 354 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH64(const void * input,size_t length,XXH64_hash_t seed)
```

[Разбор связанной реализации](symbols-0993.md#sym-992887)

Комментарий исходника

```
!
XXH64():
Returns the 64-bit hash of sequence of length @length stored at memory
address @input.
@seed can be used to alter the result predictably.
This function usually runs faster on 64-bit systems, but slower on 32-bit
systems (see benchmark).
```

<a id="sym-992814"></a>

## XXH64_createState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 358 · prototype

```
XXH_PUBLIC_API XXH64_state_t * XXH64_createState(void)
```

[Разбор связанной реализации](symbols-0993.md#sym-992888)

<a id="sym-992815"></a>

## XXH64_freeState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 359 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH64_freeState(XXH64_state_t * statePtr)
```

[Разбор связанной реализации](symbols-0993.md#sym-992889)

<a id="sym-992816"></a>

## XXH64_copyState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 360 · prototype

```
XXH_PUBLIC_API void XXH64_copyState(XXH64_state_t * dst_state,const XXH64_state_t * src_state)
```

[Разбор связанной реализации](symbols-0993.md#sym-992890)

<a id="sym-992817"></a>

## XXH64_reset

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 362 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH64_reset(XXH64_state_t * statePtr,XXH64_hash_t seed)
```

[Разбор связанной реализации](symbols-0993.md#sym-992891)

<a id="sym-992818"></a>

## XXH64_update

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 363 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH64_update(XXH64_state_t * statePtr,const void * input,size_t length)
```

[Разбор связанной реализации](symbols-0993.md#sym-992892)

<a id="sym-992819"></a>

## XXH64_digest

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 364 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH64_digest(const XXH64_state_t * statePtr)
```

[Разбор связанной реализации](symbols-0993.md#sym-992893)

<a id="sym-992820"></a>

## XXH64_canonicalFromHash

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 368 · prototype

```
XXH_PUBLIC_API void XXH64_canonicalFromHash(XXH64_canonical_t * dst,XXH64_hash_t hash)
```

[Разбор связанной реализации](symbols-0993.md#sym-992894)

<a id="sym-992821"></a>

## XXH64_hashFromCanonical

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 369 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH64_hashFromCanonical(const XXH64_canonical_t * src)
```

[Разбор связанной реализации](symbols-0993.md#sym-992895)

<a id="sym-992822"></a>

## XXH3_64bits

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 493 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits(const void * data,size_t len)
```

Комментарий исходника

```
XXH3_64bits():
default 64-bit variant, using default secret and default seed of 0.
It's the fastest variant.
```

<a id="sym-992823"></a>

## XXH3_64bits_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 507 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSecret(const void * data,size_t len,const void * secret,size_t secretSize)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1671](symbols-0993.md#sym-992777)

<a id="sym-992824"></a>

## XXH3_64bits_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 516 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSeed(const void * data,size_t len,XXH64_hash_t seed)
```

Комментарий исходника

```
XXH3_64bits_withSeed():
This variant generates a custom secret on the fly based on the default
secret, altered using the `seed` value.
While this operation is decently fast, note that it's not completely free.
Note: seed==0 produces the same results as XXH3_64bits().
```

<a id="sym-992825"></a>

## XXH3_createState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 571 · prototype

```
XXH_PUBLIC_API XXH3_state_t * XXH3_createState(void)
```

Комментарий исходника

```
Streaming requires state maintenance.
This operation costs memory and CPU.
As a consequence, streaming is slower than one-shot hashing.
For better performance, prefer one-shot functions whenever possible.
```

<a id="sym-992826"></a>

## XXH3_freeState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 572 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_freeState(XXH3_state_t * statePtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-992827"></a>

## XXH3_copyState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 573 · prototype

```
XXH_PUBLIC_API void XXH3_copyState(XXH3_state_t * dst_state,const XXH3_state_t * src_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-992828"></a>

## XXH3_64bits_reset

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 581 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset(XXH3_state_t * statePtr)
```

Комментарий исходника

```
XXH3_64bits_reset():
Initialize with the default parameters.
The result will be equivalent to `XXH3_64bits()`.
```

<a id="sym-992829"></a>

## XXH3_64bits_reset_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 587 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset_withSeed(XXH3_state_t * statePtr,XXH64_hash_t seed)
```

Комментарий исходника

```
XXH3_64bits_reset_withSeed():
Generate a custom secret from `seed`, and store it into `statePtr`.
digest will be equivalent to `XXH3_64bits_withSeed()`.
```

<a id="sym-992830"></a>

## XXH3_64bits_reset_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 594 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset_withSecret(XXH3_state_t * statePtr,const void * secret,size_t secretSize)
```

Комментарий исходника

```
XXH3_64bits_reset_withSecret():
`secret` is referenced, and must outlive the hash streaming session, so
be careful when using stack arrays.
`secretSize` must be >= `XXH3_SECRET_SIZE_MIN`.
```

<a id="sym-992831"></a>

## XXH3_64bits_update

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 596 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_update(XXH3_state_t * statePtr,const void * input,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-992832"></a>

## XXH3_64bits_digest

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 597 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_digest(const XXH3_state_t * statePtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-992833"></a>

## XXH128

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 625 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH128(const void * data,size_t len,XXH64_hash_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-992834"></a>

## XXH3_128bits

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 626 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits(const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-992835"></a>

## XXH3_128bits_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 627 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSeed(const void * data,size_t len,XXH64_hash_t seed)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1987](symbols-0993.md#sym-992792) · [строка 2053](symbols-0993.md#sym-992798)

<a id="sym-992836"></a>

## XXH3_128bits_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 628 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSecret(const void * data,size_t len,const void * secret,size_t secretSize)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2054](symbols-0993.md#sym-992798)

<a id="sym-992837"></a>

## XXH3_128bits_reset

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 630 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset(XXH3_state_t * statePtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-992838"></a>

## XXH3_128bits_reset_withSeed

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 631 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset_withSeed(XXH3_state_t * statePtr,XXH64_hash_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-992839"></a>

## XXH3_128bits_reset_withSecret

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 632 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset_withSecret(XXH3_state_t * statePtr,const void * secret,size_t secretSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-992840"></a>

## XXH3_128bits_update

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 634 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_update(XXH3_state_t * statePtr,const void * input,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-992841"></a>

## XXH3_128bits_digest

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 635 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_digest(const XXH3_state_t * statePtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-992842"></a>

## XXH128_isEqual

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 644 · prototype

```
XXH_PUBLIC_API int XXH128_isEqual(XXH128_hash_t h1,XXH128_hash_t h2)
```

Комментарий исходника

```
!
XXH128_isEqual():
Return: 1 if `h1` and `h2` are equal, 0 if they are not.
```

<a id="sym-992843"></a>

## XXH128_cmp

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 655 · prototype

```
XXH_PUBLIC_API int XXH128_cmp(const void * h128_1,const void * h128_2)
```

Комментарий исходника

```
!
XXH128_cmp():

This comparator is compatible with stdlib's `qsort()`/`bsearch()`.

return: >0 if *h128_1  > *h128_2
        <0 if *h128_1  < *h128_2
        =0 if *h128_1 == *h128_2
```

<a id="sym-992844"></a>

## XXH128_canonicalFromHash

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 660 · prototype

```
XXH_PUBLIC_API void XXH128_canonicalFromHash(XXH128_canonical_t * dst,XXH128_hash_t hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-992845"></a>

## XXH128_hashFromCanonical

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 661 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH128_hashFromCanonical(const XXH128_canonical_t * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-992846"></a>

## XXH_malloc

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 822 · function

```
void * XXH_malloc(size_t s)
```

Возвращает результат malloc с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–822

```
822 Возвращает malloc(s)
```

<a id="sym-992847"></a>

## XXH_free

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 823 · function

```
void XXH_free(void * p)
```

Передаёт управление free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 823–823

```
823 Вызывает free(p)
```

<a id="sym-992848"></a>

## XXH_memcpy

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 826 · function

```
void * XXH_memcpy(void * dest,const void * src,size_t size)
```

Возвращает результат memcpy с аргументами dest,src,size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает memcpy(dest,src,size)
```

<a id="sym-992849"></a>

## XXH_read32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 914 · function

```
xxh_u32 XXH_read32(const void * memPtr)
```

AST · строки 914–914

```
914 Возвращает *(const xxh_u32*) memPtr
```

<a id="sym-992850"></a>

## XXH_read32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 925 · function

```
xxh_u32 XXH_read32(const void * ptr)
```

AST · строки 925–925

```
925 Возвращает ((const unalign*)ptr)->u32
```

<a id="sym-992851"></a>

## XXH_read32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 933 · function

```
xxh_u32 XXH_read32(const void * memPtr)
```

AST · строки 933–938

```
935 Объявляет — xxh_u32 val;
936 Вызывает memcpy(&val, memPtr, sizeof(val))
937 Возвращает val
```

<a id="sym-992852"></a>

## XXH_isLittleEndian

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 967 · function

```
int XXH_isLittleEndian(void)
```

AST · строки 967–975

```
973 Объявляет — const union { xxh_u32 u; xxh_u8 c[4]; } one = { 1 };
974 Возвращает one.c[0]
```

<a id="sym-992853"></a>

## XXH_swap32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1010 · function

```
xxh_u32 XXH_swap32(xxh_u32 x)
```

AST · строки 1010–1016

```
1012 Возвращает ((x << 24) & 0xff000000 ) | ((x << 8) & 0x00ff0000 ) | ((x >> 8) & 0x0000ff00 ) | ((x >> 24) & 0x000000ff )
```

<a id="sym-992854"></a>

## XXH_readLE32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1032 · function

```
XXH_FORCE_INLINE xxh_u32 XXH_readLE32(const void * memPtr)
```

AST · строки 1032–1039

```
1034 Объявляет — const xxh_u8* bytePtr = (const xxh_u8 *)memPtr;
1035 Возвращает bytePtr[0] | ((xxh_u32)bytePtr[1] << 8) | ((xxh_u32)bytePtr[2] << 16) | ((xxh_u32)bytePtr[3] << 24)
```

<a id="sym-992855"></a>

## XXH_readBE32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1041 · function

```
XXH_FORCE_INLINE xxh_u32 XXH_readBE32(const void * memPtr)
```

AST · строки 1041–1048

```
1043 Объявляет — const xxh_u8* bytePtr = (const xxh_u8 *)memPtr;
1044 Возвращает bytePtr[3] | ((xxh_u32)bytePtr[2] << 8) | ((xxh_u32)bytePtr[1] << 16) | ((xxh_u32)bytePtr[0] << 24)
```

<a id="sym-992856"></a>

## XXH_readLE32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1051 · function

```
XXH_FORCE_INLINE xxh_u32 XXH_readLE32(const void * ptr)
```

AST · строки 1051–1054

```
1053 Возвращает XXH_CPU_LITTLE_ENDIAN ? XXH_read32(ptr) : XXH_swap32(XXH_read32(ptr))
```

<a id="sym-992857"></a>

## XXH_readBE32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1056 · function

```
xxh_u32 XXH_readBE32(const void * ptr)
```

AST · строки 1056–1059

```
1058 Возвращает XXH_CPU_LITTLE_ENDIAN ? XXH_swap32(XXH_read32(ptr)) : XXH_read32(ptr)
```

<a id="sym-992858"></a>

## XXH_readLE32_align

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1063 · function

```
XXH_FORCE_INLINE xxh_u32 XXH_readLE32_align(const void * ptr,XXH_alignment align)
```

AST · строки 1063–1070

```
1065 Если (align==XXH_unaligned)
1066   Возвращает XXH_readLE32(ptr)
1067 Иначе
1068   Возвращает XXH_CPU_LITTLE_ENDIAN ? *(const xxh_u32*)ptr : XXH_swap32(*(const xxh_u32*)ptr)
```

<a id="sym-992859"></a>

## XXH_versionNumber

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1076 · function

```
XXH_PUBLIC_API unsigned XXH_versionNumber(void)
```

AST · строки 1076–1076

```
1076 Возвращает XXH_VERSION_NUMBER
```

<a id="sym-992860"></a>

## XXH32_round

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1088 · function

```
xxh_u32 XXH32_round(xxh_u32 acc,xxh_u32 input)
```

AST · строки 1088–1142

```
1090 Обновляет acc операцией += с input * PRIME32_2
1091 Записывает в acc значение XXH_rotl32(acc, 13)
1092 Обновляет acc операцией *= с PRIME32_1
1093 Ветка препроцессора — #if defined(__GNUC__) && defined(__SSE4_1__) && !defined(XXH_ENABLE_AUTOVECTORIZE)
1139   Операция — __asm__("" : "+r" (acc))
1141 Возвращает acc
```

<a id="sym-992861"></a>

## XXH32_avalanche

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1145 · function

```
xxh_u32 XXH32_avalanche(xxh_u32 h32)
```

AST · строки 1145–1153

```
1147 Обновляет h32 операцией ^= с h32 >> 15
1148 Обновляет h32 операцией *= с PRIME32_2
1149 Обновляет h32 операцией ^= с h32 >> 13
1150 Обновляет h32 операцией *= с PRIME32_3
1151 Обновляет h32 операцией ^= с h32 >> 16
1152 Возвращает (h32)
```

<a id="sym-992862"></a>

## XXH32_finalize

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1158 · function

```
xxh_u32 XXH32_finalize(xxh_u32 h32,const xxh_u8 * ptr,size_t len,XXH_alignment align)
```

AST · строки 1158–1224

```
1160 Операция — #define PROCESS1 \ h32 += (*ptr++) * PRIME32_5; \ h32 = XXH_rotl32(h32, 11) * PRIME32_1 ;
1164 Операция — #define PROCESS4 \ h32 += XXH_get32bits(ptr) * PRIME32_3; \ ptr+=4; \ h32 = XXH_rotl32(h32, 17) * PRIME32_4 ;
1170 Если (XXH_REROLL)
1171   Обновляет len операцией &= с 15
1172   Цикл с условием — while (len >= 4)
1173     Операция — PROCESS4
1174     Обновляет len операцией -= с 4
1176   Цикл с условием — while (len > 0)
1177     Операция — PROCESS1
1178     Операция — --len
1180   Возвращает XXH32_avalanche(h32)
1181 Иначе
1182   Выбор ветви — switch(len&15) /* or switch(bEnd - p) */
1183     Ветка 12
1183       Операция — PROCESS4
1185     Ветка 8
1185       Операция — PROCESS4
1187     Ветка 4
1187       Операция — PROCESS4
1188       Возвращает XXH32_avalanche(h32)
1190     Ветка 13
1190       Операция — PROCESS4
1192     Ветка 9
1192       Операция — PROCESS4
1194     Ветка 5
1194       Операция — PROCESS4
1195       Операция — PROCESS1
1196       Возвращает XXH32_avalanche(h32)
1198     Ветка 14
1198       Операция — PROCESS4
1200     Ветка 10
1200       Операция — PROCESS4
1202     Ветка 6
1202       Операция — PROCESS4
1203       Операция — PROCESS1
1204       Операция — PROCESS1
1205       Возвращает XXH32_avalanche(h32)
1207     Ветка 15
1207       Операция — PROCESS4
1209     Ветка 11
1209       Операция — PROCESS4
1211     Ветка 7
1211       Операция — PROCESS4
1213     Ветка 3
1213       Операция — PROCESS1
1215     Ветка 2
1215       Операция — PROCESS1
1217     Ветка 1
1217       Операция — PROCESS1
1219     Ветка 0
1219       Возвращает XXH32_avalanche(h32)
1221   Вызывает XXH_ASSERT(0)
1222   Возвращает h32
```

<a id="sym-992863"></a>

## XXH32_endian_align

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1227 · function

```
XXH_FORCE_INLINE xxh_u32 XXH32_endian_align(const xxh_u8 * input,size_t len,xxh_u32 seed,XXH_alignment align)
```

AST · строки 1227–1262

```
1229 Объявляет — const xxh_u8* bEnd = input + len;
1230 Объявляет — xxh_u32 h32;
1232 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
1233   Если (input==NULL)
1234     Записывает в len значение 0
1235     Записывает в bEnd значение input=(const xxh_u8*)(size_t)16
1239 Если (len>=16)
1240   Объявляет — const xxh_u8* const limit = bEnd - 15;
1241   Объявляет — xxh_u32 v1 = seed + PRIME32_1 + PRIME32_2;
1242   Объявляет — xxh_u32 v2 = seed + PRIME32_2;
1243   Объявляет — xxh_u32 v3 = seed + 0;
1244   Объявляет — xxh_u32 v4 = seed - PRIME32_1;
1246   Тело цикла — do
1247     Записывает в v1 значение XXH32_round(v1, XXH_get32bits(input))
1247     Обновляет input операцией += с 4
1248     Записывает в v2 значение XXH32_round(v2, XXH_get32bits(input))
1248     Обновляет input операцией += с 4
1249     Записывает в v3 значение XXH32_round(v3, XXH_get32bits(input))
1249     Обновляет input операцией += с 4
1250     Записывает в v4 значение XXH32_round(v4, XXH_get32bits(input))
1250     Обновляет input операцией += с 4
1246   Условие продолжения — (input < limit)
1253   Записывает в h32 значение XXH_rotl32(v1, 1) + XXH_rotl32(v2, 7) + XXH_rotl32(v3, 12) + XXH_rotl32(v4, 18)
1255 Иначе
1256   Записывает в h32 значение seed + PRIME32_5
1259 Обновляет h32 операцией += с (xxh_u32)len
1261 Возвращает XXH32_finalize(h32, input, len&15, align)
```

<a id="sym-992864"></a>

## XXH32

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1265 · function

```
XXH_PUBLIC_API XXH32_hash_t XXH32(const void * input,size_t len,XXH32_hash_t seed)
```

Границы Ctags · строки 1265–1283

```
1267 Ветка препроцессора — #if 0
1269   Объявляет — XXH32_state_t state;
1270   Вызывает XXH32_reset(&state, seed)
1271   Вызывает XXH32_update(&state, (const xxh_u8*)input, len)
1272   Возвращает XXH32_digest(&state)
1274   Ветка препроцессора — #else
1276     Если (XXH_FORCE_ALIGN_CHECK)
1277       Если ((((size_t)input) & 3) == 0)
1278         Возвращает XXH32_endian_align((const xxh_u8*)input, len, seed, XXH_aligned)
1281     Возвращает XXH32_endian_align((const xxh_u8*)input, len, seed, XXH_unaligned)
```

<a id="sym-992865"></a>

## XXH32_createState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1289 · function

```
XXH_PUBLIC_API XXH32_state_t * XXH32_createState(void)
```

Границы Ctags · строки 1289–1292

```
1291 Возвращает (XXH32_state_t*)XXH_malloc(sizeof(XXH32_state_t))
```

<a id="sym-992866"></a>

## XXH32_freeState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1293 · function

```
XXH_PUBLIC_API XXH_errorcode XXH32_freeState(XXH32_state_t * statePtr)
```

AST · строки 1293–1297

```
1295 Вызывает XXH_free(statePtr)
1296 Возвращает XXH_OK
```

<a id="sym-992867"></a>

## XXH32_copyState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1299 · function

```
XXH_PUBLIC_API void XXH32_copyState(XXH32_state_t * dstState,const XXH32_state_t * srcState)
```

AST · строки 1299–1302

```
1301 Вызывает memcpy(dstState, srcState, sizeof(*dstState))
```

<a id="sym-992868"></a>

## XXH32_reset

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1304 · function

```
XXH_PUBLIC_API XXH_errorcode XXH32_reset(XXH32_state_t * statePtr,XXH32_hash_t seed)
```

AST · строки 1304–1317

```
1306 Объявляет — XXH32_state_t state;
1307 Вызывает memset(&state, 0, sizeof(state))
1308 Записывает в state.v1 значение seed + PRIME32_1 + PRIME32_2
1309 Записывает в state.v2 значение seed + PRIME32_2
1310 Записывает в state.v3 значение seed + 0
1311 Записывает в state.v4 значение seed - PRIME32_1
1314 Вызывает memcpy(statePtr, &state, sizeof(state) - sizeof(state.reserved))
1316 Возвращает XXH_OK
```

<a id="sym-992869"></a>

## XXH32_update

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1321 · function

```
XXH_PUBLIC_API XXH_errorcode XXH32_update(XXH32_state_t * state,const void * input,size_t len)
```

AST с фрагментами · строки 1321–1381

```
1323 Если (input==NULL)
1323   Операция — 
1324 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
1325   Возвращает XXH_OK
1326   Ветка препроцессора — #else
1327     Возвращает XXH_ERROR
1330 Объявляет — const xxh_u8* p = (const xxh_u8*)input;
1331 Объявляет — const xxh_u8* const bEnd = p + len;
1333 Обновляет state->total_len_32 операцией += с (XXH32_hash_t)len
1334 Обновляет state->large_len операцией |= с (XXH32_hash_t)((len>=16) | (state->total_len_32>=16))
1336 Если (state->memsize + len < 16)
1337   Вызывает XXH_memcpy((xxh_u8*)(state->mem32) + state->memsize, input, len)
1338   Обновляет state->memsize операцией += с (XXH32_hash_t)len
1339   Возвращает XXH_OK
1342 Если (state->memsize)
1343   Вызывает XXH_memcpy((xxh_u8*)(state->mem32) + state->memsize, input, 16-state->memsize)
1344   Объявляет — const xxh_u32* p32 = state->mem32;
1345   Записывает в state->v1 значение XXH32_round(state->v1, XXH_readLE32(p32))
1345   Операция — p32++
1346   Записывает в state->v2 значение XXH32_round(state->v2, XXH_readLE32(p32))
1346   Операция — p32++
1347   Записывает в state->v3 значение XXH32_round(state->v3, XXH_readLE32(p32))
1347   Операция — p32++
1348   Записывает в state->v4 значение XXH32_round(state->v4, XXH_readLE32(p32))
1350   Обновляет p операцией += с 16-state->memsize
1351   Записывает в state->memsize значение 0
1354 Если (p <= bEnd-16)
1355   Объявляет — const xxh_u8* const limit = bEnd - 16;
1356   Объявляет — xxh_u32 v1 = state->v1;
1357   Объявляет — xxh_u32 v2 = state->v2;
1358   Объявляет — xxh_u32 v3 = state->v3;
1359   Объявляет — xxh_u32 v4 = state->v4;
1361   Тело цикла — do
1362     Записывает в v1 значение XXH32_round(v1, XXH_readLE32(p))
1362     Обновляет p операцией += с 4
1363     Записывает в v2 значение XXH32_round(v2, XXH_readLE32(p))
1363     Обновляет p операцией += с 4
1364     Записывает в v3 значение XXH32_round(v3, XXH_readLE32(p))
1364     Обновляет p операцией += с 4
1365     Записывает в v4 значение XXH32_round(v4, XXH_readLE32(p))
1365     Обновляет p операцией += с 4
1361   Условие продолжения — (p<=limit)
1368   Записывает в state->v1 значение v1
1369   Записывает в state->v2 значение v2
1370   Записывает в state->v3 значение v3
1371   Записывает в state->v4 значение v4
1374 Если (p < bEnd)
1375   Вызывает XXH_memcpy(state->mem32, p, (size_t)(bEnd-p))
1376   Записывает в state->memsize значение (unsigned)(bEnd-p)
1380 Возвращает XXH_OK
```

<a id="sym-992870"></a>

## XXH32_digest

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1384 · function

```
XXH_PUBLIC_API XXH32_hash_t XXH32_digest(const XXH32_state_t * state)
```

AST · строки 1384–1400

```
1386 Объявляет — xxh_u32 h32;
1388 Если (state->large_len)
1389   Записывает в h32 значение XXH_rotl32(state->v1, 1) + XXH_rotl32(state->v2, 7) + XXH_rotl32(state->v3, 12) + XXH_rotl32(state->v4, 18)
1393 Иначе
1394   Записывает в h32 значение state->v3 /* == seed */ + PRIME32_5
1397 Обновляет h32 операцией += с state->total_len_32
1399 Возвращает XXH32_finalize(h32, (const xxh_u8*)state->mem32, state->memsize, XXH_aligned)
```

<a id="sym-992871"></a>

## XXH32_canonicalFromHash

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1418 · function

```
XXH_PUBLIC_API void XXH32_canonicalFromHash(XXH32_canonical_t * dst,XXH32_hash_t hash)
```

AST · строки 1418–1423

```
1420 Вызывает XXH_STATIC_ASSERT(sizeof(XXH32_canonical_t) == sizeof(XXH32_hash_t))
1421 Если (XXH_CPU_LITTLE_ENDIAN)
1421   Записывает в hash значение XXH_swap32(hash)
1422 Вызывает memcpy(dst, &hash, sizeof(*dst))
```

<a id="sym-992872"></a>

## XXH32_hashFromCanonical

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1425 · function

```
XXH_PUBLIC_API XXH32_hash_t XXH32_hashFromCanonical(const XXH32_canonical_t * src)
```

Возвращает результат XXH_readBE32 с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1425–1428

```
1427 Возвращает XXH_readBE32(src)
```

<a id="sym-992873"></a>

## XXH_read64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1479 · function

```
xxh_u64 XXH_read64(const void * memPtr)
```

AST · строки 1479–1479

```
1479 Возвращает *(const xxh_u64*) memPtr
```

<a id="sym-992874"></a>

## XXH_read64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1490 · function

```
xxh_u64 XXH_read64(const void * ptr)
```

AST · строки 1490–1490

```
1490 Возвращает ((const unalign64*)ptr)->u64
```

<a id="sym-992875"></a>

## XXH_read64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1498 · function

```
xxh_u64 XXH_read64(const void * memPtr)
```

AST · строки 1498–1503

```
1500 Объявляет — xxh_u64 val;
1501 Вызывает memcpy(&val, memPtr, sizeof(val))
1502 Возвращает val
```

<a id="sym-992876"></a>

## XXH_swap64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1512 · function

```
xxh_u64 XXH_swap64(xxh_u64 x)
```

AST · строки 1512–1522

```
1514 Возвращает ((x << 56) & 0xff00000000000000ULL) | ((x << 40) & 0x00ff000000000000ULL) | ((x << 24) & 0x0000ff0000000000ULL) | ((x << 8) & 0x000000ff00000000ULL) | ((x >> 8) & 0x00000000ff000000ULL) | ((x >> 24) & 0x0000000000ff0000ULL) | ((x >> 40) & 0x000000000000ff00ULL) | ((x >> 56) & 0x00000000000000ffULL)
```

<a id="sym-992877"></a>

## XXH_readLE64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1529 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_readLE64(const void * memPtr)
```

AST · строки 1529–1540

```
1531 Объявляет — const xxh_u8* bytePtr = (const xxh_u8 *)memPtr;
1532 Возвращает bytePtr[0] | ((xxh_u64)bytePtr[1] << 8) | ((xxh_u64)bytePtr[2] << 16) | ((xxh_u64)bytePtr[3] << 24) | ((xxh_u64)bytePtr[4] << 32) | ((xxh_u64)bytePtr[5] << 40) | ((xxh_u64)bytePtr[6] << 48) | ((xxh_u64)bytePtr[7] << 56)
```

<a id="sym-992878"></a>

## XXH_readBE64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1542 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_readBE64(const void * memPtr)
```

AST · строки 1542–1553

```
1544 Объявляет — const xxh_u8* bytePtr = (const xxh_u8 *)memPtr;
1545 Возвращает bytePtr[7] | ((xxh_u64)bytePtr[6] << 8) | ((xxh_u64)bytePtr[5] << 16) | ((xxh_u64)bytePtr[4] << 24) | ((xxh_u64)bytePtr[3] << 32) | ((xxh_u64)bytePtr[2] << 40) | ((xxh_u64)bytePtr[1] << 48) | ((xxh_u64)bytePtr[0] << 56)
```

<a id="sym-992879"></a>

## XXH_readLE64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1556 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_readLE64(const void * ptr)
```

AST · строки 1556–1559

```
1558 Возвращает XXH_CPU_LITTLE_ENDIAN ? XXH_read64(ptr) : XXH_swap64(XXH_read64(ptr))
```

<a id="sym-992880"></a>

## XXH_readBE64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1561 · function

```
xxh_u64 XXH_readBE64(const void * ptr)
```

AST · строки 1561–1564

```
1563 Возвращает XXH_CPU_LITTLE_ENDIAN ? XXH_swap64(XXH_read64(ptr)) : XXH_read64(ptr)
```

<a id="sym-992881"></a>

## XXH_readLE64_align

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1568 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_readLE64_align(const void * ptr,XXH_alignment align)
```

AST · строки 1568–1574

```
1570 Если (align==XXH_unaligned)
1571   Возвращает XXH_readLE64(ptr)
1572 Иначе
1573   Возвращает XXH_CPU_LITTLE_ENDIAN ? *(const xxh_u64*)ptr : XXH_swap64(*(const xxh_u64*)ptr)
```

<a id="sym-992882"></a>

## XXH64_round

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1585 · function

```
xxh_u64 XXH64_round(xxh_u64 acc,xxh_u64 input)
```

AST · строки 1585–1591

```
1587 Обновляет acc операцией += с input * PRIME64_2
1588 Записывает в acc значение XXH_rotl64(acc, 31)
1589 Обновляет acc операцией *= с PRIME64_1
1590 Возвращает acc
```

<a id="sym-992883"></a>

## XXH64_mergeRound

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1593 · function

```
xxh_u64 XXH64_mergeRound(xxh_u64 acc,xxh_u64 val)
```

AST · строки 1593–1599

```
1595 Записывает в val значение XXH64_round(0, val)
1596 Обновляет acc операцией ^= с val
1597 Записывает в acc значение acc * PRIME64_1 + PRIME64_4
1598 Возвращает acc
```

<a id="sym-992884"></a>

## XXH64_avalanche

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1601 · function

```
xxh_u64 XXH64_avalanche(xxh_u64 h64)
```

AST · строки 1601–1609

```
1603 Обновляет h64 операцией ^= с h64 >> 33
1604 Обновляет h64 операцией *= с PRIME64_2
1605 Обновляет h64 операцией ^= с h64 >> 29
1606 Обновляет h64 операцией *= с PRIME64_3
1607 Обновляет h64 операцией ^= с h64 >> 32
1608 Возвращает h64
```

<a id="sym-992885"></a>

## XXH64_finalize

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1615 · function

```
xxh_u64 XXH64_finalize(xxh_u64 h64,const xxh_u8 * ptr,size_t len,XXH_alignment align)
```

AST · строки 1615–1735

```
1617 Операция — #define PROCESS1_64 \ h64 ^= (*ptr++) * PRIME64_5; \ h64 = XXH_rotl64(h64, 11) * PRIME64_1;
1621 Операция — #define PROCESS4_64 \ h64 ^= (xxh_u64)(XXH_get32bits(ptr)) * PRIME64_1; \ ptr+=4; \ h64 = XXH_rotl64(h64, 23) * PRIME64_2 + PRIME64_3;
1626 Операция — #define PROCESS8_64 { \ xxh_u64 const k1 = XXH64_round(0, XXH_get64bits(ptr)); \ ptr+=8; \ h64 ^= k1; \ h64 = XXH_rotl64(h64,27) * PRIME64_1 + PRIME64_4; \ }
1634 Если (XXH_REROLL || XXH_REROLL_XXH64)
1635   Обновляет len операцией &= с 31
1636   Цикл с условием — while (len >= 8)
1637     Операция — PROCESS8_64
1638     Обновляет len операцией -= с 8
1640   Если (len >= 4)
1641     Операция — PROCESS4_64
1642     Обновляет len операцией -= с 4
1644   Цикл с условием — while (len > 0)
1645     Операция — PROCESS1_64
1646     Операция — --len
1648   Возвращает XXH64_avalanche(h64)
1649 Иначе
1650   Выбор ветви — switch(len & 31)
1651     Ветка 24
1651       Операция — PROCESS8_64
1653     Ветка 16
1653       Операция — PROCESS8_64
1655     Ветка 8
1655       Операция — PROCESS8_64
1656       Возвращает XXH64_avalanche(h64)
1658     Ветка 28
1658       Операция — PROCESS8_64
1660     Ветка 20
1660       Операция — PROCESS8_64
1662     Ветка 12
1662       Операция — PROCESS8_64
1664     Ветка 4
1664       Операция — PROCESS4_64
1665       Возвращает XXH64_avalanche(h64)
1667     Ветка 25
1667       Операция — PROCESS8_64
1669     Ветка 17
1669       Операция — PROCESS8_64
1671     Ветка 9
1671       Операция — PROCESS8_64
1672       Операция — PROCESS1_64
1673       Возвращает XXH64_avalanche(h64)
1675     Ветка 29
1675       Операция — PROCESS8_64
1677     Ветка 21
1677       Операция — PROCESS8_64
1679     Ветка 13
1679       Операция — PROCESS8_64
1681     Ветка 5
1681       Операция — PROCESS4_64
1682       Операция — PROCESS1_64
1683       Возвращает XXH64_avalanche(h64)
1685     Ветка 26
1685       Операция — PROCESS8_64
1687     Ветка 18
1687       Операция — PROCESS8_64
1689     Ветка 10
1689       Операция — PROCESS8_64
1690       Операция — PROCESS1_64
1691       Операция — PROCESS1_64
1692       Возвращает XXH64_avalanche(h64)
1694     Ветка 30
1694       Операция — PROCESS8_64
1696     Ветка 22
1696       Операция — PROCESS8_64
1698     Ветка 14
1698       Операция — PROCESS8_64
1700     Ветка 6
1700       Операция — PROCESS4_64
1701       Операция — PROCESS1_64
1702       Операция — PROCESS1_64
1703       Возвращает XXH64_avalanche(h64)
1705     Ветка 27
1705       Операция — PROCESS8_64
1707     Ветка 19
1707       Операция — PROCESS8_64
1709     Ветка 11
1709       Операция — PROCESS8_64
1710       Операция — PROCESS1_64
1711       Операция — PROCESS1_64
1712       Операция — PROCESS1_64
1713       Возвращает XXH64_avalanche(h64)
1715     Ветка 31
1715       Операция — PROCESS8_64
1717     Ветка 23
1717       Операция — PROCESS8_64
1719     Ветка 15
1719       Операция — PROCESS8_64
1721     Ветка 7
1721       Операция — PROCESS4_64
1723     Ветка 3
1723       Операция — PROCESS1_64
1725     Ветка 2
1725       Операция — PROCESS1_64
1727     Ветка 1
1727       Операция — PROCESS1_64
1729     Ветка 0
1729       Возвращает XXH64_avalanche(h64)
1733 Вызывает XXH_ASSERT(0)
1734 Возвращает 0
```

<a id="sym-992886"></a>

## XXH64_endian_align

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1738 · function

```
XXH_FORCE_INLINE xxh_u64 XXH64_endian_align(const xxh_u8 * input,size_t len,xxh_u64 seed,XXH_alignment align)
```

AST · строки 1738–1777

```
1740 Объявляет — const xxh_u8* bEnd = input + len;
1741 Объявляет — xxh_u64 h64;
1743 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
1744   Если (input==NULL)
1745     Записывает в len значение 0
1746     Записывает в bEnd значение input=(const xxh_u8*)(size_t)32
1750 Если (len>=32)
1751   Объявляет — const xxh_u8* const limit = bEnd - 32;
1752   Объявляет — xxh_u64 v1 = seed + PRIME64_1 + PRIME64_2;
1753   Объявляет — xxh_u64 v2 = seed + PRIME64_2;
1754   Объявляет — xxh_u64 v3 = seed + 0;
1755   Объявляет — xxh_u64 v4 = seed - PRIME64_1;
1757   Тело цикла — do
1758     Записывает в v1 значение XXH64_round(v1, XXH_get64bits(input))
1758     Обновляет input операцией += с 8
1759     Записывает в v2 значение XXH64_round(v2, XXH_get64bits(input))
1759     Обновляет input операцией += с 8
1760     Записывает в v3 значение XXH64_round(v3, XXH_get64bits(input))
1760     Обновляет input операцией += с 8
1761     Записывает в v4 значение XXH64_round(v4, XXH_get64bits(input))
1761     Обновляет input операцией += с 8
1757   Условие продолжения — (input<=limit)
1764   Записывает в h64 значение XXH_rotl64(v1, 1) + XXH_rotl64(v2, 7) + XXH_rotl64(v3, 12) + XXH_rotl64(v4, 18)
1765   Записывает в h64 значение XXH64_mergeRound(h64, v1)
1766   Записывает в h64 значение XXH64_mergeRound(h64, v2)
1767   Записывает в h64 значение XXH64_mergeRound(h64, v3)
1768   Записывает в h64 значение XXH64_mergeRound(h64, v4)
1770 Иначе
1771   Записывает в h64 значение seed + PRIME64_5
1774 Обновляет h64 операцией += с (xxh_u64) len
1776 Возвращает XXH64_finalize(h64, input, len, align)
```

<a id="sym-992887"></a>

## XXH64

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1780 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH64(const void * input,size_t len,XXH64_hash_t seed)
```

Границы Ctags · строки 1780–1799

```
1782 Ветка препроцессора — #if 0
1784   Объявляет — XXH64_state_t state;
1785   Вызывает XXH64_reset(&state, seed)
1786   Вызывает XXH64_update(&state, (const xxh_u8*)input, len)
1787   Возвращает XXH64_digest(&state)
1789   Ветка препроцессора — #else
1791     Если (XXH_FORCE_ALIGN_CHECK)
1792       Если ((((size_t)input) & 7)==0)
1793         Возвращает XXH64_endian_align((const xxh_u8*)input, len, seed, XXH_aligned)
1796     Возвращает XXH64_endian_align((const xxh_u8*)input, len, seed, XXH_unaligned)
```

<a id="sym-992888"></a>

## XXH64_createState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1803 · function

```
XXH_PUBLIC_API XXH64_state_t * XXH64_createState(void)
```

Границы Ctags · строки 1803–1806

```
1805 Возвращает (XXH64_state_t*)XXH_malloc(sizeof(XXH64_state_t))
```

<a id="sym-992889"></a>

## XXH64_freeState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1807 · function

```
XXH_PUBLIC_API XXH_errorcode XXH64_freeState(XXH64_state_t * statePtr)
```

AST · строки 1807–1811

```
1809 Вызывает XXH_free(statePtr)
1810 Возвращает XXH_OK
```

<a id="sym-992890"></a>

## XXH64_copyState

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1813 · function

```
XXH_PUBLIC_API void XXH64_copyState(XXH64_state_t * dstState,const XXH64_state_t * srcState)
```

AST · строки 1813–1816

```
1815 Вызывает memcpy(dstState, srcState, sizeof(*dstState))
```

<a id="sym-992891"></a>

## XXH64_reset

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1818 · function

```
XXH_PUBLIC_API XXH_errorcode XXH64_reset(XXH64_state_t * statePtr,XXH64_hash_t seed)
```

AST · строки 1818–1831

```
1820 Объявляет — XXH64_state_t state;
1821 Вызывает memset(&state, 0, sizeof(state))
1822 Записывает в state.v1 значение seed + PRIME64_1 + PRIME64_2
1823 Записывает в state.v2 значение seed + PRIME64_2
1824 Записывает в state.v3 значение seed + 0
1825 Записывает в state.v4 значение seed - PRIME64_1
1828 Вызывает memcpy(statePtr, &state, sizeof(state) - sizeof(state.reserved64))
1830 Возвращает XXH_OK
```

<a id="sym-992892"></a>

## XXH64_update

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1834 · function

```
XXH_PUBLIC_API XXH_errorcode XXH64_update(XXH64_state_t * state,const void * input,size_t len)
```

AST с фрагментами · строки 1834–1891

```
1836 Если (input==NULL)
1836   Операция — 
1837 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
1838   Возвращает XXH_OK
1839   Ветка препроцессора — #else
1840     Возвращает XXH_ERROR
1843 Объявляет — const xxh_u8* p = (const xxh_u8*)input;
1844 Объявляет — const xxh_u8* const bEnd = p + len;
1846 Обновляет state->total_len операцией += с len
1848 Если (state->memsize + len < 32)
1849   Вызывает XXH_memcpy(((xxh_u8*)state->mem64) + state->memsize, input, len)
1850   Обновляет state->memsize операцией += с (xxh_u32)len
1851   Возвращает XXH_OK
1854 Если (state->memsize)
1855   Вызывает XXH_memcpy(((xxh_u8*)state->mem64) + state->memsize, input, 32-state->memsize)
1856   Записывает в state->v1 значение XXH64_round(state->v1, XXH_readLE64(state->mem64+0))
1857   Записывает в state->v2 значение XXH64_round(state->v2, XXH_readLE64(state->mem64+1))
1858   Записывает в state->v3 значение XXH64_round(state->v3, XXH_readLE64(state->mem64+2))
1859   Записывает в state->v4 значение XXH64_round(state->v4, XXH_readLE64(state->mem64+3))
1860   Обновляет p операцией += с 32-state->memsize
1861   Записывает в state->memsize значение 0
1864 Если (p+32 <= bEnd)
1865   Объявляет — const xxh_u8* const limit = bEnd - 32;
1866   Объявляет — xxh_u64 v1 = state->v1;
1867   Объявляет — xxh_u64 v2 = state->v2;
1868   Объявляет — xxh_u64 v3 = state->v3;
1869   Объявляет — xxh_u64 v4 = state->v4;
1871   Тело цикла — do
1872     Записывает в v1 значение XXH64_round(v1, XXH_readLE64(p))
1872     Обновляет p операцией += с 8
1873     Записывает в v2 значение XXH64_round(v2, XXH_readLE64(p))
1873     Обновляет p операцией += с 8
1874     Записывает в v3 значение XXH64_round(v3, XXH_readLE64(p))
1874     Обновляет p операцией += с 8
1875     Записывает в v4 значение XXH64_round(v4, XXH_readLE64(p))
1875     Обновляет p операцией += с 8
1871   Условие продолжения — (p<=limit)
1878   Записывает в state->v1 значение v1
1879   Записывает в state->v2 значение v2
1880   Записывает в state->v3 значение v3
1881   Записывает в state->v4 значение v4
1884 Если (p < bEnd)
1885   Вызывает XXH_memcpy(state->mem64, p, (size_t)(bEnd-p))
1886   Записывает в state->memsize значение (unsigned)(bEnd-p)
1890 Возвращает XXH_OK
```

<a id="sym-992893"></a>

## XXH64_digest

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1894 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH64_digest(const XXH64_state_t * state)
```

AST · строки 1894–1916

```
1896 Объявляет — xxh_u64 h64;
1898 Если (state->total_len >= 32)
1899   Объявляет — xxh_u64 const v1 = state->v1;
1900   Объявляет — xxh_u64 const v2 = state->v2;
1901   Объявляет — xxh_u64 const v3 = state->v3;
1902   Объявляет — xxh_u64 const v4 = state->v4;
1904   Записывает в h64 значение XXH_rotl64(v1, 1) + XXH_rotl64(v2, 7) + XXH_rotl64(v3, 12) + XXH_rotl64(v4, 18)
1905   Записывает в h64 значение XXH64_mergeRound(h64, v1)
1906   Записывает в h64 значение XXH64_mergeRound(h64, v2)
1907   Записывает в h64 значение XXH64_mergeRound(h64, v3)
1908   Записывает в h64 значение XXH64_mergeRound(h64, v4)
1909 Иначе
1910   Записывает в h64 значение state->v3 /*seed*/ + PRIME64_5
1913 Обновляет h64 операцией += с (xxh_u64) state->total_len
1915 Возвращает XXH64_finalize(h64, (const xxh_u8*)state->mem64, (size_t)state->total_len, XXH_aligned)
```

<a id="sym-992894"></a>

## XXH64_canonicalFromHash

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1921 · function

```
XXH_PUBLIC_API void XXH64_canonicalFromHash(XXH64_canonical_t * dst,XXH64_hash_t hash)
```

AST · строки 1921–1926

```
1923 Вызывает XXH_STATIC_ASSERT(sizeof(XXH64_canonical_t) == sizeof(XXH64_hash_t))
1924 Если (XXH_CPU_LITTLE_ENDIAN)
1924   Записывает в hash значение XXH_swap64(hash)
1925 Вызывает memcpy(dst, &hash, sizeof(*dst))
```

<a id="sym-992895"></a>

## XXH64_hashFromCanonical

Source/Developer/Windows/LiveCoding/Private/External/xxhash.h, строка 1928 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH64_hashFromCanonical(const XXH64_canonical_t * src)
```

Возвращает результат XXH_readBE64 с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1928–1931

```
1930 Возвращает XXH_readBE64(src)
```

<a id="sym-992896"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/Windows/LiveCoding/Private/LiveCodingLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveCoding)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-992897"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/Windows/LiveCoding/Private/LiveCodingLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveCoding,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-992898"></a>

## IMPLEMENT_MODULE

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 48 · prototype

```
IMPLEMENT_MODULE(FLiveCodingModule,LiveCoding)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-992899"></a>

## FNullReload::FNullReload

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 66 · function

```
FNullReload::FNullReload(FLiveCodingModule & InLiveCodingModule)
```

AST · строки 66–70

```
67 Инициализирует — : LiveCodingModule(InLiveCodingModule)
69 Вызывает BeginReload(EActiveReloadType::LiveCoding, *this)
```

<a id="sym-992900"></a>

## FNullReload::~FNullReload

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 72 · function

```
FNullReload::~FNullReload()
```

Передаёт управление EndReload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает EndReload()
```

<a id="sym-992901"></a>

## FNullReload::GetType

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 77 · function

```
EActiveReloadType FNullReload::GetType() const
```

AST · строки 77–80

```
79 Возвращает EActiveReloadType::LiveCoding
```

<a id="sym-992902"></a>

## FNullReload::GetPrefix

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 83 · function

```
const TCHAR * FNullReload::GetPrefix() const
```

Возвращает результат TEXT с аргументами "LIVECODING". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TEXT("LIVECODING")
```

<a id="sym-992903"></a>

## FNullReload::NotifyFunctionRemap

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 88 · function

```
void FNullReload::NotifyFunctionRemap(FNativeFuncPtr NewFunctionPointer,FNativeFuncPtr OldFunctionPointer)
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-992904"></a>

## FNullReload::NotifyChange

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 92 · function

```
void FNullReload::NotifyChange(UClass * New,UClass * Old)
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-992905"></a>

## FNullReload::NotifyChange

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 96 · function

```
void FNullReload::NotifyChange(UEnum * New,UEnum * Old)
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-992906"></a>

## FNullReload::NotifyChange

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 100 · function

```
void FNullReload::NotifyChange(UScriptStruct * New,UScriptStruct * Old)
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-992907"></a>

## FNullReload::NotifyChange

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 104 · function

```
void FNullReload::NotifyChange(UPackage * New,UPackage * Old)
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-992908"></a>

## FNullReload::GetEnableReinstancing

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 108 · function

```
bool FNullReload::GetEnableReinstancing(bool bHasChanged) const
```

AST · строки 108–124

```
110 Если (bHasChanged && !bEnabledMessage)
112   Записывает в bEnabledMessage значение true
113   Записывает в bHasReinstancingOccurred значение true
114   Объявляет — static const TCHAR* Message = TEXT("Object structure changes detected.  LiveCoding re-instancing isn't supported in builds without the editor");
115   Вызывает UE_LOGF(LogLiveCoding, Error, "%ls", Message)
116   Ветка препроцессора — #if WITH_ENGINE
117     Если (GEngine)
119       Вызывает GEngine->AddOnScreenDebugMessage(uint64(uintptr_t(&LiveCodingModule)), 5.f, FColor::Red, Message)
123 Возвращает false
```

<a id="sym-992909"></a>

## FNullReload::Reinstance

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 126 · function

```
void FNullReload::Reinstance()
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-992910"></a>

## FNullReload::GetReinstancedCDO

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 130 · function

```
UObject * FNullReload::GetReinstancedCDO(UObject * CDO)
```

AST · строки 130–133

```
132 Возвращает CDO
```

<a id="sym-992911"></a>

## FNullReload::GetReinstancedCDO

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 135 · function

```
const UObject * FNullReload::GetReinstancedCDO(const UObject * CDO)
```

AST · строки 135–138

```
137 Возвращает CDO
```

<a id="sym-992912"></a>

## FNullReload::GetReinstancedClasses

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 140 · function

```
const TMap<UClass *,UClass * > & FNullReload::GetReinstancedClasses()
```

Границы Ctags · строки 140–144

```
142 Объявляет — static const TMap<UClass*, UClass*> Empty;
143 Возвращает Empty
```

<a id="sym-992913"></a>

## FNullReload::GetNewClasses

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 146 · function

```
const TArray<UClass * > & FNullReload::GetNewClasses()
```

Границы Ctags · строки 146–150

```
148 Объявляет — static const TArray<UClass*> Empty;
149 Возвращает Empty
```

<a id="sym-992914"></a>

## FNullReload::HasReinstancingOccurred

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 153 · function

```
bool FNullReload::HasReinstancingOccurred() const
```

AST · строки 153–156

```
155 Возвращает bHasReinstancingOccurred
```

<a id="sym-992915"></a>

## FNullReload::Reset

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 158 · function

```
void FNullReload::Reset()
```

Выполняет присваивание bHasReinstancingOccurred из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–161

```
160 Записывает в bHasReinstancingOccurred значение false
```

<a id="sym-992916"></a>

## LivePP::GetLowerBound

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 174 · function

```
uintptr_t LivePP::GetLowerBound(uintptr_t ModuleBase,uint64 Padding)
```

AST · строки 174–178

```
176 Объявляет — constexpr uintptr_t LowestPossibleAddress = 64ull * 1024ull;
177 Возвращает ModuleBase >= LowestPossibleAddress + Padding ? ModuleBase - Padding : LowestPossibleAddress
```

<a id="sym-992917"></a>

## LivePP::GetUpperBound

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 181 · function

```
uintptr_t LivePP::GetUpperBound(uintptr_t ModuleBase,uint64 Padding)
```

AST · строки 181–185

```
183 Объявляет — constexpr uintptr_t HighestPossibleAddress = 0x00007FFFFFFF0000ull;
184 Возвращает ModuleBase <= HighestPossibleAddress - Padding ? ModuleBase + Padding : HighestPossibleAddress
```

<a id="sym-992918"></a>

## LivePP::ReservePages

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 188 · function

```
void LivePP::ReservePages(TArray<uintptr_t> & ReservedPages,uintptr_t AddressStart,uintptr_t AddressEnd,uint64 PageAlignment)
```

AST · строки 188–232

```
190 Объявляет — HANDLE ProcessHandle = GetCurrentProcess();
194 Цикл — for (uintptr_t Address = AddressStart; Address < AddressEnd; /* nothing */)
197   Записывает в Address значение Align(Address, PageAlignment)
199   Если (Address < AddressStart)
202     Выходит из ближайшего цикла или switch — break;
205   Объявляет — ::MEMORY_BASIC_INFORMATION MemoryInfo = {};
206   Объявляет — const size_t BytesReturned = ::VirtualQueryEx(ProcessHandle, (const void*)Address, &MemoryInfo, sizeof(::MEMORY_BASIC_INFORMATION));
207   Если (BytesReturned == 0)
209     Выходит из ближайшего цикла или switch — break;
213   Если (MemoryInfo.State == MEM_FREE)
217     Объявляет — const uint64 BytesLeft = AddressEnd - (uintptr_t)MemoryInfo.BaseAddress;
218     Объявляет — const uint64 Size = std::min<uint64>(MemoryInfo.RegionSize, BytesLeft);
222     Объявляет — void* BaseAddress = ::VirtualAllocEx(ProcessHandle, MemoryInfo.BaseAddress, Size, MEM_RESERVE, PAGE_NOACCESS);
223     Если (BaseAddress)
225       Вызывает ReservedPages.Add((uintptr_t)BaseAddress)
230   Записывает в Address значение (uintptr_t)MemoryInfo.BaseAddress + MemoryInfo.RegionSize
```

<a id="sym-992919"></a>

## __anon8008e8ec0111::ReservePagesBefore

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 241 · function

```
void __anon8008e8ec0111::ReservePagesBefore(TArray<uintptr_t> & ReservedPages,uintptr_t ModuleBase,uint64 Padding,uint32 PageAlignment)
```

AST · строки 241–244

```
243 Вызывает LivePP::ReservePages(ReservedPages, LivePP::GetLowerBound(ModuleBase, Padding), ModuleBase, PageAlignment)
```

<a id="sym-992920"></a>

## __anon8008e8ec0111::ReservePagesBetween

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 246 · function

```
void __anon8008e8ec0111::ReservePagesBetween(TArray<uintptr_t> & ReservedPages,uintptr_t StartModuleBase,uintptr_t EndModuleBase,uint64 Padding,uint32 PageAlignment)
```

AST · строки 246–249

```
248 Вызывает LivePP::ReservePages(ReservedPages, LivePP::GetLowerBound(StartModuleBase, Padding), LivePP::GetUpperBound(EndModuleBase, Padding), PageAlignment)
```

<a id="sym-992921"></a>

## __anon8008e8ec0111::ReservePagesAfter

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 251 · function

```
void __anon8008e8ec0111::ReservePagesAfter(TArray<uintptr_t> & ReservedPages,uintptr_t ModuleBase,uint64 Padding,uint32 PageAlignment)
```

AST · строки 251–254

```
253 Вызывает LivePP::ReservePages(ReservedPages, ModuleBase, LivePP::GetUpperBound(ModuleBase, Padding), PageAlignment)
```

<a id="sym-992922"></a>

## __anon8008e8ec0111::ReservePages

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 256 · function

```
void __anon8008e8ec0111::ReservePages(TArray<uintptr_t> & ReservedPages,const TArray<uintptr_t> & ModuleBases,uint64 Padding,uint64 PageAlignment)
```

AST · строки 256–288

```
258 Если (ModuleBases.IsEmpty())
260   Завершает вызов без значения
264 Объявляет — TArray<uintptr_t> SortedModuleBases(ModuleBases);
265 Вызывает SortedModuleBases.Sort()
268 Вызывает ReservePagesBefore(ReservedPages, SortedModuleBases[0], Padding, PageAlignment)
271 Цикл — for (int i = 0; i < SortedModuleBases.Num() - 1; ++i)
273   Объявляет — uintptr_t StartModuleBase = SortedModuleBases[i];
274   Объявляет — uintptr_t EndModuleBase = SortedModuleBases[i + 1];
275   Если (EndModuleBase - StartModuleBase < Padding * 2)
277     Вызывает ReservePagesBetween(ReservedPages, StartModuleBase, EndModuleBase, Padding, PageAlignment)
279   Иначе
281     Вызывает ReservePagesAfter(ReservedPages, StartModuleBase, Padding, PageAlignment)
282     Вызывает ReservePagesBefore(ReservedPages, EndModuleBase, Padding, PageAlignment)
287 Вызывает ReservePagesAfter(ReservedPages, SortedModuleBases.Last(), Padding, PageAlignment)
```

<a id="sym-992923"></a>

## FNtDllFunction::FNtDllFunction

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 296 · function

```
FNtDllFunction::FNtDllFunction(const char * Name)
```

AST · строки 296–301

```
298 Объявляет — HMODULE NtDll = LoadLibraryW(L"ntdll.dll");
299 Вызывает check(NtDll)
300 Записывает в Addr значение GetProcAddress(NtDll, Name)
```

<a id="sym-992924"></a>

## FNtDllFunction::operator () 

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 304 · function

```
unsigned int FNtDllFunction::operator () (ArgTypes...Args)
```

AST · строки 304–308

```
306 Операция — typedef unsigned int (NTAPI* Prototype)(ArgTypes...);
307 Возвращает (Prototype((void*)Addr))(Args...)
```

<a id="sym-992925"></a>

## FLiveCodingModule::FLiveCodingModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 311 · function

```
FLiveCodingModule::FLiveCodingModule()
```

AST · строки 311–332

```
312 Инициализирует — : FullEngineDir(FPaths::ConvertRelativePathToFull(FPaths::EngineDir())) , FullEnginePluginsDir(FPaths::ConvertRelativePathToFull(FPaths::EnginePluginsDir())) , FullProjectDir(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())) , FullProjectPluginsDir(FPaths::ConvertRelativePathToFull(FPaths::ProjectPluginsDir()))
317 Записывает в GLiveCodingModule значение this
319 Объявляет — const FString ExecutablePath = FPaths::GetPath(FPlatformProcess::ExecutablePath());
320 Записывает в FullEngineDirFromExecutable значение ExecutablePath / FPaths::EngineDir()
321 Вызывает FPaths::NormalizeDirectoryName(FullEngineDirFromExecutable)
322 Вызывает FPaths::CollapseRelativeDirectories(FullEngineDirFromExecutable)
323 Записывает в FullEnginePluginsDirFromExecutable значение ExecutablePath / FPaths::EnginePluginsDir()
324 Вызывает FPaths::NormalizeDirectoryName(FullEnginePluginsDirFromExecutable)
325 Вызывает FPaths::CollapseRelativeDirectories(FullEnginePluginsDirFromExecutable)
326 Записывает в FullProjectDirFromExecutable значение ExecutablePath / FPaths::ProjectDir()
327 Вызывает FPaths::NormalizeDirectoryName(FullProjectDirFromExecutable)
328 Вызывает FPaths::CollapseRelativeDirectories(FullProjectDirFromExecutable)
329 Записывает в FullProjectPluginsDirFromExecutable значение ExecutablePath / FPaths::ProjectPluginsDir()
330 Вызывает FPaths::NormalizeDirectoryName(FullProjectPluginsDirFromExecutable)
331 Вызывает FPaths::CollapseRelativeDirectories(FullProjectPluginsDirFromExecutable)
```

<a id="sym-992926"></a>

## FLiveCodingModule::~FLiveCodingModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 334 · function

```
FLiveCodingModule::~FLiveCodingModule()
```

Выполняет присваивание GLiveCodingModule из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в GLiveCodingModule значение nullptr
```

<a id="sym-992927"></a>

## FLiveCodingModule::StartupModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 345 · function

```
void FLiveCodingModule::StartupModule()
```

AST · строки 345–511

```
347 Вызывает LLM_SCOPE_BYTAG(LiveCoding)
350 Объявляет — FNtDllFunction RegisterFunc("LdrRegisterDllNotification");
351 Вызывает RegisterFunc(0, OnDllNotification, this, &CallbackCookie)
354 Объявляет — FString MainModuleName;
356 Объявляет — TCHAR Scratch[MAX_PATH];
357 Объявляет — int Length = GetModuleFileNameEx(::GetCurrentProcess(), NULL, Scratch, MAX_PATH);
358 Записывает в MainModuleName значение FString::ConstructFromPtrSize(Scratch, Length)
362 Операция — typedef struct _PEB_LDR_DATA { BYTE Reserved1[8]; PVOID Reserved2[3]; LIST_ENTRY InMemoryOrderModuleList; } PEB_LDR_DATA, * PPEB_LDR_DATA;
369 Операция — typedef struct _PEB { BYTE Reserved1[2]; BYTE BeingDebugged; BYTE Reserved2[1]; PVOID Reserved3[2]; PPEB_LDR_DATA Ldr; //... } PEB, * PPEB;
379 Операция — typedef struct _TEB { PVOID Reserved1[12]; PPEB ProcessEnvironmentBlock; //... } TEB, * PTEB;
386 Операция — typedef struct _LDR_DATA_TABLE_ENTRY { PVOID Reserved1[2]; LIST_ENTRY InMemoryOrderLinks; PVOID Reserved2[2]; PVOID DllBase; PVOID EntryPoint; PVOID Reserved3; UNICODE_STRING FullDllName; //... } LDR_DATA_TABLE_ENTRY, * PLDR_DATA_TABLE_ENTRY;
398 Объявляет — const TEB* ThreadEnvBlock = reinterpret_cast<TEB*>(NtCurrentTeb());
399 Объявляет — const PEB* ProcessEnvBlock = ThreadEnvBlock->ProcessEnvironmentBlock;
400 Объявляет — const LIST_ENTRY* ModuleIter = ProcessEnvBlock->Ldr->InMemoryOrderModuleList.Flink;
401 Объявляет — const LIST_ENTRY* ModuleIterEnd = ModuleIter->Blink;
402 Тело цикла — do
404   Объявляет — const auto& ModuleData = *(LDR_DATA_TABLE_ENTRY*)(ModuleIter - 1);
405   Если (ModuleData.DllBase == 0)
407     Выходит из ближайшего цикла или switch — break;
410   Объявляет — FString FullPath = FString::ConstructFromPtrSize(ModuleData.FullDllName.Buffer, ModuleData.FullDllName.Length / sizeof(ModuleData.FullDllName.Buffer[0]));
411   Если (!FullPath.Equals(MainModuleName, ESearchCase::IgnoreCase))
413     Вызывает FPaths::NormalizeFilename(FullPath)
414     Вызывает OnDllLoaded(FullPath)
416   Записывает в ModuleIter значение ModuleIter->Flink
402 Условие продолжения — (ModuleIter != ModuleIterEnd)
419 Записывает в Settings значение GetMutableDefault<ULiveCodingSettings>()
421 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
423 Записывает в EnableCommand значение ConsoleManager.RegisterConsoleCommand( TEXT("LiveCoding"), TEXT("Enables live coding support"), FConsoleCommandWithOutputDeviceDelegate::CreateRaw(this, &FLiveCodingModule::EnableConsoleCommand), ECVF_Cheat )
430 Записывает в CompileCommand значение ConsoleManager.RegisterConsoleCommand( TEXT("LiveCoding.Compile"), TEXT("Initiates a live coding compile"), FConsoleCommandDelegate::CreateLambda([this] { Compile(ELiveCodingCompileFlags::None, nullptr); }), ECVF_Cheat )
437 Записывает в CompileSyncCommand значение ConsoleManager.RegisterConsoleCommand( TEXT("LiveCoding.CompileSync"), TEXT("Initiates a live coding compile and waits for completion"), FConsoleCommandDelegate::CreateLambda([this] { Compile(ELiveCodingCompileFlags::WaitForCompletion, nullptr); }), ECVF_Cheat )
444 Ветка препроцессора — #if IS_MONOLITHIC
445   Объявляет — FString DefaultEngineDir = BuildSettings::GetLiveCodingEngineDir();
446   Ветка препроцессора — #else
447     Объявляет — FString DefaultEngineDir = FPaths::EngineDir();
449 Записывает в ConsolePathVariable значение ConsoleManager.RegisterConsoleVariable( TEXT("LiveCoding.ConsolePath"), FPaths::ConvertRelativePathToFull(DefaultEngineDir / DefaultConsolePath), TEXT("Path to the live coding console application"), ECVF_Cheat )
456 Ветка препроцессора — #if IS_MONOLITHIC
457   Объявляет — const TCHAR* LiveCodingProject = BuildSettings::GetLiveCodingProject();
458   Объявляет — FString SourceProject = (LiveCodingProject != nullptr)? LiveCodingProject : TEXT("");
459   Ветка препроцессора — #else
460     Объявляет — FString SourceProject = FPaths::IsProjectFilePathSet() ? FPaths::GetProjectFilePath() : TEXT("");
462 Если (SourceProject.Len() > 0)
464   Записывает в SourceProject значение FPaths::ConvertRelativePathToFull(SourceProject)
466 Записывает в SourceProjectVariable значение ConsoleManager.RegisterConsoleVariable( TEXT("LiveCoding.SourceProject"), SourceProject, TEXT("Path to the project that this target was built from"), ECVF_Cheat )
473 Записывает в EndFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FLiveCodingModule::Tick)
475 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
476 Если (SettingsModule != nullptr)
478   Записывает в SettingsSection значение SettingsModule->RegisterSettings("Editor", "General", "Live Coding", LOCTEXT("LiveCodingSettingsName", "Live Coding"), LOCTEXT("LiveCodintSettingsDescription", "Settings for recompiling C++ code while the engine is running."), GetMutableDefault<ULiveCodingSettings>() )
485 Вызывает LppStartup()
487 Объявляет — bool bAllowAutoStart = true;
488 Объявляет — bool bForceStart = false;
490 Если (bool bCommandLineEnable; FParse::Bool(FCommandLine::Get(), TEXT("-LiveCoding="), bCommandLineEnable))
492   Обновляет bAllowAutoStart операцией &= с bCommandLineEnable
493   Записывает в bForceStart значение bCommandLineEnable
495 Иначе
495   Если (FParse::Param(FCommandLine::Get(), TEXT("LiveCoding")))
497     Записывает в bForceStart значение true
500 Записывает в bSettingsEnabledLastTick значение Settings->bEnabled
501 Если (Settings->bEnabled && Settings->Startup != ELiveCodingStartupMode::Manual && !FApp::IsUnattended() && bAllowAutoStart)
503   Вызывает StartLiveCodingAsync(Settings->Startup)
505 Иначе
505   Если (bForceStart)
507     Вызывает StartLiveCodingAsync(ELiveCodingStartupMode::Manual)
510 Записывает в bEnableReinstancingLastTick значение IsReinstancingEnabled()
```

<a id="sym-992928"></a>

## FLiveCodingModule::StartupModule::__anon8008e8ec0202

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 433 · function

```
FLiveCodingModule::StartupModule::__anon8008e8ec0202
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — [this]
433 Вызывает Compile(ELiveCodingCompileFlags::None, nullptr)
```

<a id="sym-992929"></a>

## FLiveCodingModule::StartupModule::__anon8008e8ec0302

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 440 · function

```
FLiveCodingModule::StartupModule::__anon8008e8ec0302
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this]
440 Вызывает Compile(ELiveCodingCompileFlags::WaitForCompletion, nullptr)
```

<a id="sym-992930"></a>

## FLiveCodingModule::ShutdownModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 513 · function

```
void FLiveCodingModule::ShutdownModule()
```

Передаёт управление StopLiveCoding без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает StopLiveCoding()
```

<a id="sym-992931"></a>

## FLiveCodingModule::EnableByDefault

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 518 · function

```
void FLiveCodingModule::EnableByDefault(bool bEnable)
```

AST · строки 518–529

```
520 Если (Settings->bEnabled != bEnable)
522   Записывает в Settings->bEnabled значение bEnable
523   Если (SettingsSection.IsValid())
525     Вызывает SettingsSection->Save()
528 Вызывает EnableForSession(bEnable)
```

<a id="sym-992932"></a>

## FLiveCodingModule::IsEnabledByDefault

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 531 · function

```
bool FLiveCodingModule::IsEnabledByDefault() const
```

AST · строки 531–534

```
533 Возвращает Settings->bEnabled
```

<a id="sym-992933"></a>

## FLiveCodingModule::EnableConsoleCommand

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 536 · function

```
void FLiveCodingModule::EnableConsoleCommand(FOutputDevice & out)
```

AST · строки 536–546

```
538 Вызывает EnableForSession(true)
542 Если (!EnableErrorText.IsEmpty())
544   Вызывает out.Log(EnableErrorText)
```

<a id="sym-992934"></a>

## FLiveCodingModule::EnableForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 548 · function

```
void FLiveCodingModule::EnableForSession(bool bEnable)
```

AST · строки 548–590

```
550 Если (bEnable)
552   Записывает в EnableErrorText значение FText::GetEmpty()
553   Выбор ветви — switch (State)
555     Ветка EState::NotRunning
556       Если (!SetupConsolePath())
558         Завершает вызов без значения
560       Вызывает StartLiveCoding(ELiveCodingStartupMode::Manual)
561       Вызывает ShowConsole()
562       Выходит из ближайшего цикла или switch — break;
564     Ветка EState::Starting
565       Вызывает WaitForStartup()
566       Выходит из ближайшего цикла или switch — break;
568     Ветка EState::Running
569     Ветка EState::RunningAndEnabled
570       Записывает в State значение EState::RunningAndEnabled
571       Вызывает ShowConsole()
572       Выходит из ближайшего цикла или switch — break;
575 Иначе
577   Выбор ветви — switch (State)
579     Ветка EState::NotRunning
580     Ветка EState::Starting
581       Выходит из ближайшего цикла или switch — break;
583     Ветка EState::Running
584     Ветка EState::RunningAndEnabled
585       Вызывает HideConsole()
586       Записывает в State значение EState::Running
587       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-992935"></a>

## FLiveCodingModule::WaitForStartup

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 592 · function

```
void FLiveCodingModule::WaitForStartup()
```

AST · строки 592–599

```
594 Если (State == EState::Starting)
596   Вызывает UE_LOGF(LogLiveCoding, Display, "Waiting for console to start.")
597   Вызывает FPlatformProcess::ConditionalSleep([this]() { return State != EState::Starting; })
```

<a id="sym-992936"></a>

## FLiveCodingModule::WaitForStartup::__anon8008e8ec0402

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 597 · function

```
FLiveCodingModule::WaitForStartup::__anon8008e8ec0402()
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — [this]
597 Возвращает State != EState::Starting
```

<a id="sym-992937"></a>

## FLiveCodingModule::IsEnabledForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 601 · function

```
bool FLiveCodingModule::IsEnabledForSession() const
```

AST · строки 601–616

```
603 Выбор ветви — switch (State)
605   Ветка EState::NotRunning
606   Ветка EState::Starting
607   Ветка EState::Running
608     Возвращает false
610   Ветка EState::RunningAndEnabled
611     Возвращает true
613   Ветка default
614     Возвращает false
```

<a id="sym-992938"></a>

## FLiveCodingModule::GetEnableErrorText

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 618 · function

```
const FText & FLiveCodingModule::GetEnableErrorText() const
```

Границы Ctags · строки 618–621

```
620 Возвращает EnableErrorText
```

<a id="sym-992939"></a>

## FLiveCodingModule::CanEnableForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 623 · function

```
bool FLiveCodingModule::CanEnableForSession() const
```

AST · строки 623–633

```
625 Ветка препроцессора — #if !IS_MONOLITHIC
626   Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
627   Если (ModuleManager.HasAnyOverridenModuleFilename())
629     Возвращает false
632 Возвращает true
```

<a id="sym-992940"></a>

## FLiveCodingModule::HasStarted

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 635 · function

```
bool FLiveCodingModule::HasStarted() const
```

Возвращает результат HasStarted с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает HasStarted(false)
```

<a id="sym-992941"></a>

## FLiveCodingModule::HasStarted

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 640 · function

```
bool FLiveCodingModule::HasStarted(bool bAllowStarting) const
```

AST · строки 640–657

```
642 Выбор ветви — switch (State)
644   Ветка EState::NotRunning
645     Возвращает false
647   Ветка EState::Starting
648     Возвращает bAllowStarting
650   Ветка EState::Running
651   Ветка EState::RunningAndEnabled
652     Возвращает true
654   Ветка default
655     Возвращает false
```

<a id="sym-992942"></a>

## FLiveCodingModule::ShowConsole

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 659 · function

```
void FLiveCodingModule::ShowConsole()
```

Передаёт управление ShowConsole с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 659–662

```
661 Вызывает ShowConsole(false)
```

<a id="sym-992943"></a>

## FLiveCodingModule::ShowConsole

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 664 · function

```
void FLiveCodingModule::ShowConsole(bool bAllowStarting)
```

AST · строки 664–672

```
666 Если (HasStarted(bAllowStarting))
668   Вызывает LppSetVisible(true)
669   Вызывает LppSetActive(true)
670   Вызывает LppShowConsole()
```

<a id="sym-992944"></a>

## FLiveCodingModule::HideConsole

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 674 · function

```
void FLiveCodingModule::HideConsole()
```

AST · строки 674–682

```
676 Если (HasStarted())
678   Вызывает UE_LOGF(LogLiveCoding, Display, "Console will be hidden but remain running in the background. Restart to disable completely.")
679   Вызывает LppSetActive(false)
680   Вызывает LppSetVisible(false)
```

<a id="sym-992945"></a>

## FLiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 684 · function

```
void FLiveCodingModule::Compile()
```

Передаёт управление Compile с аргументами ELiveCodingCompileFlags::None, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает Compile(ELiveCodingCompileFlags::None, nullptr)
```

<a id="sym-992946"></a>

## ReturnResults

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 689 · function

```
bool ReturnResults(ELiveCodingCompileResult InResult,ELiveCodingCompileResult * OutResult)
```

AST · строки 689–696

```
691 Если (OutResult != nullptr)
693   Записывает в *OutResult значение InResult
695 Возвращает InResult == ELiveCodingCompileResult::Success || InResult == ELiveCodingCompileResult::NoChanges || InResult == ELiveCodingCompileResult::InProgress
```

<a id="sym-992947"></a>

## FLiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 698 · function

```
bool FLiveCodingModule::Compile(ELiveCodingCompileFlags CompileFlags,ELiveCodingCompileResult * Result)
```

AST · строки 698–743

```
700 Если (GIsCompileActive)
702   Возвращает ReturnResults(ELiveCodingCompileResult::CompileStillActive, Result)
705 Вызывает EnableForSession(true)
706 Если (!HasStarted())
708   Возвращает ReturnResults(ELiveCodingCompileResult::NotStarted, Result)
712 Вызывает UpdateModules(false)
715 Записывает в GIsCompileActive значение true
716 Записывает в LastResults значение ELiveCodingCompileResult::Failure
717 Вызывает LppTriggerRecompile()
720 Если (!EnumHasAnyFlags(CompileFlags, ELiveCodingCompileFlags::WaitForCompletion))
722   Возвращает ReturnResults(ELiveCodingCompileResult::InProgress, Result)
727 Объявляет — FText StatusUpdate = LOCTEXT("CompileStatusMessage", "Compiling...");
728 Объявляет — FScopedSlowTask SlowTask(0, StatusUpdate, GIsSlowTask);
729 Вызывает SlowTask.MakeDialog()
732 Цикл с условием — while (GIsCompileActive)
734   Вызывает SlowTask.EnterProgressFrame(0.0f)
735   Вызывает AttemptSyncLivePatching()
736   Вызывает FPlatformProcess::Sleep(0.01f)
740 Вызывает AttemptSyncLivePatching()
742 Возвращает ReturnResults(LastResults, Result)
```

<a id="sym-992948"></a>

## FLiveCodingModule::IsCompiling

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 745 · function

```
bool FLiveCodingModule::IsCompiling() const
```

AST · строки 745–748

```
747 Возвращает GIsCompileActive
```

<a id="sym-992949"></a>

## FLiveCodingModule::Tick

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 750 · function

```
void FLiveCodingModule::Tick()
```

AST · строки 750–805

```
754 Если (Settings->bEnabled != bSettingsEnabledLastTick && Settings->Startup != ELiveCodingStartupMode::Manual)
756   Выбор ветви — switch (State)
758     Ветка EState::NotRunning
759       Записывает в bSettingsEnabledLastTick значение Settings->bEnabled
760       Если (Settings->bEnabled)
762         Вызывает EnableForSession(true)
763         Если (!IsEnabledForSession())
765           Вызывает FMessageDialog::Open(EAppMsgType::Ok, EnableErrorText)
768       Выходит из ближайшего цикла или switch — break;
770     Ветка EState::Starting
771     Ветка EState::Running
772       Выходит из ближайшего цикла или switch — break;
774     Ветка EState::RunningAndEnabled
775       Записывает в bSettingsEnabledLastTick значение Settings->bEnabled
776       Если (!Settings->bEnabled)
778         Вызывает EnableForSession(false)
780       Выходит из ближайшего цикла или switch — break;
784 Если (HasStarted())
786   Если (LppWantsRestart())
788     Вызывает LppRestart(lpp::LPP_RESTART_BEHAVIOR_REQUEST_EXIT, 0)
791   Если (HasStarted() && IsReinstancingEnabled() != bEnableReinstancingLastTick)
793     Записывает в bEnableReinstancingLastTick значение IsReinstancingEnabled()
794     Вызывает LppSetReinstancingFlow(bEnableReinstancingLastTick)
797   Если (bUpdateModulesInTick)
799     Вызывает UpdateModules(false)
800     Записывает в bUpdateModulesInTick значение false
803   Вызывает AttemptSyncLivePatching()
```

<a id="sym-992950"></a>

## FLiveCodingModule::AttemptSyncLivePatching

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 807 · function

```
void FLiveCodingModule::AttemptSyncLivePatching()
```

AST · строки 807–1014

```
813 Цикл — for (int Index = LppPendingTokens.Num(); Index-- > 0;)
815   Если (LppTryWaitForToken(LppPendingTokens[Index]))
817     Вызывает LppPendingTokens.RemoveAt(Index)
822 Объявляет — extern void LppSyncPoint();
823 Вызывает LppSyncPoint()
825 Если ((!GIsCompileActive || GTriggerReload) && Reload.IsValid())
827   Если (GHasLoadedPatch)
829     Ветка препроцессора — #if WITH_COREUOBJECT && WITH_ENGINE
832       Объявляет — TArray<UObject*> StartingObjects;
833       Если (Reload->GetEnableReinstancing(false))
835         Вызывает StartingObjects.Reserve(1024)
836         Цикл — for (TObjectIterator<UObject> It(EObjectFlags::RF_NoFlags); It; ++It)
838           Вызывает StartingObjects.Add(*It)
840         Вызывает Algo::Sort(StartingObjects)
846       Вызывает ProcessNewlyLoadedUObjects()
849       Ветка препроцессора — #if WITH_EDITOR
850         Вызывает Reload->Finalize(false)
853       Объявляет — TArray<TStrongObjectPtr<UObject>> NewObjects;
854       Если (Reload->GetEnableReinstancing(false))
859         Цикл — for (TObjectIterator<UObject> It(EObjectFlags::RF_NoFlags); It; ++It)
861           Если (Algo::BinarySearch(StartingObjects, *It) == INDEX_NONE)
863             Если (!It->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
865               Вызывает NewObjects.Add(TStrongObjectPtr<UObject>(*It))
876         Объявляет — static UObject* DummyDefaultObject = UObject::StaticClass()->GetDefaultObject(false);
877         Цикл — for (TObjectIterator<UClass> It; It; ++It)
879           Объявляет — UClass* Class = *It;
880           Если (Class->GetName().StartsWith(TEXT("LIVECODING_")) || Class->GetName().StartsWith(TEXT("REINST_")))
883             Вызывает Class->SetDefaultObject(DummyDefaultObject)
889       Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.Broadcast(EReloadCompleteReason::None)
892       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
896     Если (GTriggerReload)
898       Вызывает LppSyncPoint()
901     Ветка препроцессора — #if WITH_COREUOBJECT && WITH_ENGINE
903       Вызывает NewObjects.Empty()
906     Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::LiveCodingReload)
908     Вызывает OnPatchCompleteDelegate.Broadcast()
909     Записывает в GHasLoadedPatch значение false
911     Обновляет bHasReinstancingOccurred операцией |= с Reload->HasReinstancingOccurred()
913   Иначе
913     Если (GTriggerReload)
915       Вызывает LppSyncPoint()
918   Если (!GIsCompileActive)
920     Объявляет — static const FString Success("Live coding succeeded");
923     Вызывает Reload.Reset()
925     Выбор ветви — switch (GPostCompileResult)
927       Ветка commands::PostCompileResult::Success
928         Записывает в LastResults значение ELiveCodingCompileResult::Success
929         Если (bHasReinstancingOccurred)
931           Если (!IsReinstancingEnabled())
933             Вызывает UE_LOGF(LogLiveCoding, Warning, "%ls, %ls", *Success, TEXT("data type changes with re-instancing disabled is not supported and will likely lead to a crash"))
935           Иначе
937             Ветка препроцессора — #if WITH_EDITOR
938               Вызывает UE_LOGF(LogLiveCoding, Warning, "%ls, %ls", *Success, TEXT("data type changes may cause packaging to fail if assets reference the new or updated data types"))
939               Ветка препроцессора — #else
940                 Вызывает UE_LOGF(LogLiveCoding, Warning, "%ls, %ls", *Success, TEXT("data type changes may cause unexpected failures"))
944         Иначе
946           Вызывает UE_LOGF(LogLiveCoding, Display, "%ls", *Success)
948         Выходит из ближайшего цикла или switch — break;
949       Ветка commands::PostCompileResult::NoChanges
950         Записывает в LastResults значение ELiveCodingCompileResult::NoChanges
951         Вызывает UE_LOGF(LogLiveCoding, Display, "%ls, %ls", *Success, TEXT("no code changes detected"))
952         Выходит из ближайшего цикла или switch — break;
953       Ветка commands::PostCompileResult::Cancelled
954         Записывает в LastResults значение ELiveCodingCompileResult::Cancelled
955         Вызывает UE_LOGF(LogLiveCoding, Error, "Live coding canceled")
956         Выходит из ближайшего цикла или switch — break;
957       Ветка commands::PostCompileResult::Failure
958         Записывает в LastResults значение ELiveCodingCompileResult::Failure
959         Вызывает UE_LOGF(LogLiveCoding, Error, "Live coding failed, please see Live console for more information")
960         Выходит из ближайшего цикла или switch — break;
961       Ветка default
962         Записывает в LastResults значение ELiveCodingCompileResult::Failure
963         Вызывает check(false)
966     Ветка препроцессора — #if WITH_EDITOR
967       Объявляет — static const FText SuccessText = LOCTEXT("Success", "Live coding succeeded");
968       Объявляет — static const FText NoChangesText = LOCTEXT("NoChanges", "No code changes were detected.");
969       Объявляет — static const FText FailureText = LOCTEXT("Failed", "Live coding failed");
970       Объявляет — static const FText FailureDetailText = LOCTEXT("FailureDetail", "Please see Live Coding console for more information.");
971       Объявляет — static const FText CancelledText = LOCTEXT("Cancelled", "Live coding cancelled");
972       Объявляет — static const FText ReinstancingText = LOCTEXT("Reinstancing", "Data type changes may cause packaging to fail if assets reference the new or updated data types.");
973       Объявляет — static const FText DisabledText = LOCTEXT("ReinstancingDisabled", "Data type changes with re-instancing disabled is not supported and will likely lead to a crash.");
975       Выбор ветви — switch (GPostCompileResult)
977         Ветка commands::PostCompileResult::Success
978           Если (bHasReinstancingOccurred)
980             Если (!IsReinstancingEnabled())
982               Вызывает ShowNotification(true, SuccessText, &DisabledText)
984             Иначе
986               Вызывает ShowNotification(true, SuccessText, &ReinstancingText)
989           Иначе
991             Вызывает ShowNotification(true, SuccessText, nullptr)
993           Выходит из ближайшего цикла или switch — break;
994         Ветка commands::PostCompileResult::NoChanges
995           Вызывает ShowNotification(true, SuccessText, &NoChangesText)
996           Выходит из ближайшего цикла или switch — break;
997         Ветка commands::PostCompileResult::Cancelled
998           Вызывает ShowNotification(false, CancelledText, nullptr)
999           Выходит из ближайшего цикла или switch — break;
1000         Ветка commands::PostCompileResult::Failure
1001           Вызывает ShowNotification(false, FailureText, &FailureDetailText)
1002           Выходит из ближайшего цикла или switch — break;
1003         Ветка default
1004           Вызывает check(false)
1008   Иначе
1010     Вызывает Reload->Reset()
1013 Записывает в GTriggerReload значение false
```

<a id="sym-992951"></a>

## FLiveCodingModule::ShowNotification

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1017 · function

```
void FLiveCodingModule::ShowNotification(bool Success,const FText & Title,const FText * SubText)
```

AST · строки 1017–1030

```
1019 Объявляет — FNotificationInfo Info(Title);
1020 Записывает в Info.ExpireDuration значение 5.0f
1021 Записывает в Info.bUseSuccessFailIcons значение true
1022 Если (SubText)
1024   Записывает в Info.SubText значение *SubText
1026 Если (TSharedPtr<SNotificationItem> CompileNotification = FSlateNotificationManager::Get().AddNotification(Info))
1028   Вызывает CompileNotification->SetCompletionState(Success ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
```

<a id="sym-992952"></a>

## FLiveCodingModule::GetOnPatchCompleteDelegate

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1033 · function

```
ILiveCodingModule::FOnPatchCompleteDelegate & FLiveCodingModule::GetOnPatchCompleteDelegate()
```

Границы Ctags · строки 1033–1036

```
1035 Возвращает OnPatchCompleteDelegate
```

<a id="sym-992953"></a>

## FLiveCodingModule::StartLiveCodingAsync

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1038 · function

```
void FLiveCodingModule::StartLiveCodingAsync(ELiveCodingStartupMode StartupMode)
```

AST · строки 1038–1060

```
1041 Если (!SetupConsolePath())
1043   Записывает в State значение EState::NotRunning
1044   Завершает вызов без значения
1047 Если (IsRunningCommandlet())
1049   Вызывает StartLiveCoding(StartupMode)
1051 Иначе
1053   Объявляет — auto Task = [this, StartupMode]() { StartLiveCoding(StartupMode); };
1058   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(Task), TStatId())
```

<a id="sym-992954"></a>

## FLiveCodingModule::StartLiveCodingAsync::__anon8008e8ec0502

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1054 · function

```
FLiveCodingModule::StartLiveCodingAsync::__anon8008e8ec0502()
```

Лямбда AST · строки 1054–1056

```
1053 Захват лямбды — [this, StartupMode]
1055 Вызывает StartLiveCoding(StartupMode)
```

<a id="sym-992955"></a>

## FLiveCodingModule::SetupConsolePath

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1062 · function

```
bool FLiveCodingModule::SetupConsolePath()
```

AST · строки 1062–1094

```
1065 Записывает в GLiveCodingConsolePath значение ConsolePathVariable->GetString()
1066 Если (!FPaths::FileExists(GLiveCodingConsolePath))
1069   Объявляет — FString CodingConsolePathFromExecutable = FullEngineDirFromExecutable / DefaultConsolePath;
1070   Вызывает FPaths::CollapseRelativeDirectories(CodingConsolePathFromExecutable)
1071   Если (!FPaths::FileExists(CodingConsolePathFromExecutable))
1073     Объявляет — FFormatNamedArguments Args;
1074     Вызывает Args.Add(TEXT("Executable"), FText::FromString(GLiveCodingConsolePath))
1075     Объявляет — const static FText FormatString = LOCTEXT("LiveCodingMissingExecutable", "Unable to start live coding session. Missing executable '{Executable}'. Use the LiveCoding.ConsolePath console variable to modify.");
1076     Записывает в EnableErrorText значение FText::Format(FormatString, Args)
1077     Вызывает UE_LOGF(LogLiveCoding, Error, "Unable to start live coding session. Missing executable '%ls'. Use the LiveCoding.ConsolePath console variable to modify.", *GLiveCodingConsolePath)
1078     Возвращает false
1081   Записывает в GLiveCodingConsolePath значение CodingConsolePathFromExecutable
1084   Объявляет — const FString ExecutablePath = FPaths::GetPath(FPlatformProcess::ExecutablePath());
1085   Объявляет — FString SourceProjectFromExecutable = ExecutablePath / FPaths::GetProjectFilePath();
1086   Вызывает FPaths::NormalizeDirectoryName(SourceProjectFromExecutable)
1087   Вызывает FPaths::CollapseRelativeDirectories(SourceProjectFromExecutable)
1088   Если (SourceProjectFromExecutable.Len() > 0 && FPaths::FileExists(SourceProjectFromExecutable))
1090     Вызывает SourceProjectVariable->Set(*SourceProjectFromExecutable)
1093 Возвращает true
```

<a id="sym-992956"></a>

## FLiveCodingModule::StartLiveCoding

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1096 · function

```
bool FLiveCodingModule::StartLiveCoding(ELiveCodingStartupMode StartupMode)
```

AST · строки 1096–1252

```
1098 Записывает в EnableErrorText значение FText::GetEmpty()
1099 Если (!HasStarted())
1101   Записывает в State значение EState::Starting
1102   Если (StartupMode == ELiveCodingStartupMode::AutomaticButHidden)
1104     Записывает в GLiveCodingConsoleArguments значение L"-Hidden"
1106   Иначе
1108     Записывает в GLiveCodingConsoleArguments значение L""
1112   Если (!CanEnableForSession())
1114     Записывает в EnableErrorText значение LOCTEXT("NoLiveCodingCompileAfterHotReload", "Live Coding cannot be enabled while hot-reloaded modules are active. Please close the editor and build from your IDE before restarting.")
1115     Вызывает UE_LOGF(LogLiveCoding, Error, "Unable to start live coding session. Some modules have already been hot reloaded.")
1116     Записывает в State значение EState::NotRunning
1117     Возвращает false
1121   Объявляет — const FString SourceProject = SourceProjectVariable->GetString();
1122   Если (SourceProject.Len() > 0 && !FPaths::FileExists(SourceProject))
1124     Объявляет — FFormatNamedArguments Args;
1125     Вызывает Args.Add(TEXT("ProjectFile"), FText::FromString(SourceProject))
1126     Объявляет — const static FText FormatString = LOCTEXT("LiveCodingMissingProjectFile", "Unable to start live coding session. Unable to find source project file '{ProjectFile}'.");
1127     Записывает в EnableErrorText значение FText::Format(FormatString, Args)
1128     Вызывает UE_LOGF(LogLiveCoding, Error, "Unable to start live coding session. Unable to find source project file '%ls'.", *SourceProject)
1129     Записывает в State значение EState::NotRunning
1130     Возвращает false
1134   Объявляет — FString ExecutablePath = FPaths::ConvertRelativePathToFull(FPlatformProcess::ExecutablePath());
1136   Объявляет — FString MutexName = TEXT("Global\\LiveCoding_");
1137   Цикл — for (int Idx = 0; Idx < ExecutablePath.Len(); Idx++)
1139     Объявляет — TCHAR Character = ExecutablePath[Idx];
1140     Если (Character == '/' || Character == '\\' || Character == ':')
1142       Обновляет MutexName операцией += с '+'
1144     Иначе
1146       Обновляет MutexName операцией += с Character
1150   Записывает в GlobalMutex значение CreateMutex(NULL, FALSE, *MutexName)
1151   Если (!GlobalMutex)
1153     Записывает в State значение EState::NotRunning
1154     Возвращает false
1157   Вызывает UE_LOGF(LogLiveCoding, Display, "Starting LiveCoding")
1160   Вызывает LppUseExternalBuildSystem()
1162   Объявляет — const TCHAR* VfsPaths = BuildSettings::GetVfsPathsWide();
1163   Если (*VfsPaths)
1166     Объявляет — TStringBuilder<256> VfsEntry;
1168     Если (SourceProject.Len() > 0)
1170       Объявляет — const TCHAR* FirstSemi = FCString::Strchr(VfsPaths, ';');
1171       Объявляет — FString VfsRoot = FPaths::GetPath(FString(MakeStringView(VfsPaths, FirstSemi - VfsPaths)));
1172       Вызывает VfsEntry.Append(VfsRoot).AppendChar('/').Append(FPaths::GetBaseFilename(SourceProject)).AppendChar(';').Append(FPaths::GetPath(SourceProject))
1173       Ветка препроцессора — #if PLATFORM_WINDOWS
1174         Вызывает VfsEntry.ToString()
1175         Цикл — for (TCHAR* It=VfsEntry.GetData(); *It; ++It)
1176           Если (*It == '/')
1177             Записывает в *It значение '\\'
1179       Вызывает LppApplySettingString("Vfs", *VfsEntry)
1180       Вызывает VfsEntry.Reset()
1183     Объявляет — const TCHAR* LastSemi = VfsPaths;
1184     Цикл с условием — while (true)
1186       Объявляет — const TCHAR* FirstSemi = FCString::Strchr(LastSemi, ';');
1187       Если (!FirstSemi)
1188         Выходит из ближайшего цикла или switch — break;
1189       Объявляет — const TCHAR* SecondSemi = FCString::Strchr(FirstSemi + 1, ';');
1190       Если (!FirstSemi)
1191         Выходит из ближайшего цикла или switch — break;
1192       Вызывает VfsEntry.Append(LastSemi, SecondSemi - LastSemi)
1193       Вызывает LppApplySettingString("Vfs", *VfsEntry)
1194       Вызывает VfsEntry.Reset()
1195       Записывает в LastSemi значение SecondSemi + 1
1200   Объявляет — FString ProjectPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()).ToLower();
1201   Объявляет — FString ProcessGroup = FString::Printf(TEXT("UE_%s_0x%08x"), FApp::GetProjectName(), GetTypeHash(ProjectPath));
1203   Вызывает LppRegisterProcessGroup(TCHAR_TO_ANSI(*ProcessGroup))
1205   Вызывает SetBuildArguments()
1207   Ветка препроцессора — #if WITH_EDITOR
1208     Если (IsReinstancingEnabled())
1210       Вызывает LppSetReinstancingFlow(true)
1213     Если (GEditor != nullptr)
1215       Вызывает LppDisableCompileFinishNotification()
1219   Если (StartupMode == ELiveCodingStartupMode::Automatic)
1221     Вызывает ShowConsole(true)
1225   Записывает в State значение EState::RunningAndEnabled
1227   Объявляет — auto FinalizeStartup = [this]() { // Register a delegate to listen for new modules loaded from this point onwards ModulesChangedDelegateHandle = FModuleManager::Get().OnModulesChanged().AddRaw(this, &FLiveCodingModule::OnModulesChanged); bUpdateModulesInTick = true; FCoreDelegates::OnPreExit.AddLambda( [this]() { StopLiveCoding(); }); };
1241   Если (IsRunningCommandlet())
1243     Вызывает UpdateModules(true)
1244     Вызывает FinalizeStartup()
1246   Иначе
1248     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(FinalizeStartup), TStatId(), nullptr, ENamedThreads::GameThread)
1251 Возвращает true
```

<a id="sym-992957"></a>

## FLiveCodingModule::StartLiveCoding::__anon8008e8ec0602

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1228 · function

```
FLiveCodingModule::StartLiveCoding::__anon8008e8ec0602()
```

Лямбда AST · строки 1228–1238

```
1227 Захват лямбды — [this]
1230 Записывает в ModulesChangedDelegateHandle значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FLiveCodingModule::OnModulesChanged)
1232 Записывает в bUpdateModulesInTick значение true
1234 Вызывает FCoreDelegates::OnPreExit.AddLambda( [this]() { StopLiveCoding(); })
```

<a id="sym-992958"></a>

## FLiveCodingModule::StartLiveCoding::__anon8008e8ec0602::__anon8008e8ec0702

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1235 · function

```
FLiveCodingModule::StartLiveCoding::__anon8008e8ec0602::__anon8008e8ec0702()
```

Лямбда AST · строки 1235–1237

```
1234 Захват лямбды — [this]
1236 Вызывает StopLiveCoding()
```

<a id="sym-992959"></a>

## FLiveCodingModule::StopLiveCoding

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1254 · function

```
void FLiveCodingModule::StopLiveCoding()
```

AST · строки 1254–1279

```
1256 Если (CallbackCookie)
1258   Вызывает LppShutdown()
1259   Вызывает FCoreDelegates::OnEndFrame.Remove(EndFrameDelegateHandle)
1261   Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
1262   Вызывает ConsoleManager.UnregisterConsoleObject(SourceProjectVariable)
1263   Вызывает ConsoleManager.UnregisterConsoleObject(ConsolePathVariable)
1264   Вызывает ConsoleManager.UnregisterConsoleObject(CompileCommand)
1265   Вызывает ConsoleManager.UnregisterConsoleObject(CompileSyncCommand)
1266   Вызывает ConsoleManager.UnregisterConsoleObject(EnableCommand)
1269   Объявляет — FNtDllFunction UnregisterFunc("LdrUnregisterDllNotification");
1270   Вызывает UnregisterFunc(CallbackCookie)
1271   Записывает в CallbackCookie значение nullptr
1274 Если (GlobalMutex)
1276   Вызывает ReleaseMutex(GlobalMutex)
1277   Записывает в GlobalMutex значение nullptr
```

<a id="sym-992960"></a>

## FLiveCodingModule::SetBuildArguments

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1281 · function

```
void FLiveCodingModule::SetBuildArguments()
```

AST · строки 1281–1304

```
1283 Объявляет — FScopeLock lock(&SetBuildArgumentsCs);
1286 Объявляет — FString KnownTargetName = FPlatformMisc::GetUBTTargetName();
1287 Если (KnownTargetName != LastKnownTargetName)
1289   Записывает в LastKnownTargetName значение KnownTargetName
1290   Объявляет — FString Arguments = FString::Printf(TEXT("%s %s %s"), *KnownTargetName, FPlatformMisc::GetUBTPlatform(), LexToString(FApp::GetBuildConfiguration()));
1295   Вызывает UE_LOGF(LogLiveCoding, Display, "LiveCodingConsole Arguments: %ls", *Arguments)
1297   Объявляет — FString SourceProject = SourceProjectVariable->GetString();
1298   Если (SourceProject.Len() > 0)
1300     Обновляет Arguments операцией += с FString::Printf(TEXT(" -Project=\"%s\""), *FPaths::ConvertRelativePathToFull(SourceProject))
1302   Вызывает LppSetBuildArguments(*Arguments)
```

<a id="sym-992961"></a>

## FLiveCodingModule::UpdateModules

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1306 · function

```
void FLiveCodingModule::UpdateModules(bool bAllowStarting)
```

AST · строки 1306–1405

```
1308 Если (HasStarted(bAllowStarting))
1311   Вызывает SetBuildArguments()
1313   Объявляет — TArray<ModuleChange> Changes;
1314   Объявляет — TArray<uintptr_t> Pages;
1315   Объявляет — FGraphEventRef Task;
1317   Объявляет — ReservePagesGlobalData& Global = GetReservePagesGlobalData();
1318   Объявляет — FScopeLock lock(&Global.ModuleChangeCs);
1319   Вызывает Swap(Changes, Global.ModuleChanges)
1320   Вызывает Swap(Pages, Global.ReservedPages)
1321   Записывает в Task значение Global.ReservePagesTaskRef
1322   Записывает в Global.LastReservePagesModuleCount значение 0
1325   Если (Task.IsValid())
1327     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(Task)
1330   Ветка препроцессора — #if IS_MONOLITHIC
1331     Объявляет — wchar_t FullFilePath[WINDOWS_MAX_PATH];
1332     Вызывает verify(GetModuleFileName(hInstance, FullFilePath, UE_ARRAY_COUNT(FullFilePath)))
1333     Вызывает LppEnableModule(FullFilePath)
1334     Ветка препроцессора — #else
1336       Объявляет — TSet<FName> PreloadedFileNames;
1338       Объявляет — FModuleManager& Manager = FModuleManager::Get();
1339       Перебор — for (FName ModuleName : Settings->PreloadNamedModules)
1341         Объявляет — TArray<FName> OutModules;
1342         Вызывает Manager.FindModules(*ModuleName.ToString(), OutModules)
1343         Перебор — for (FName OutModule : OutModules)
1345           Объявляет — FModuleStatus ModuleStatus;
1346           Если (Manager.QueryModule(OutModule, ModuleStatus))
1348             Если (!ModuleStatus.FilePath.IsEmpty())
1350               Вызывает PreloadedFileNames.Add(FName(FPaths::GetBaseFilename(ModuleStatus.FilePath, true)))
1357       Объявляет — TArray<FString> EnableModules;
1358       Объявляет — TArray<FString> LazyLoadModules;
1359       Перебор — for (const ModuleChange& Change : Changes)
1361         Если (Change.bLoaded)
1363           Вызывает ConfiguredModules.Add(Change.FullName)
1364           Объявляет — FString FullFilePath(Change.FullName.ToString());
1365           Если (ShouldPreloadModule(PreloadedFileNames, FullFilePath))
1367             Вызывает EnableModules.Add(FullFilePath)
1369           Иначе
1371             Вызывает LazyLoadModules.Add(FullFilePath)
1374         Иначе
1376           Вызывает ConfiguredModules.Remove(Change.FullName)
1380       Если (!EnableModules.IsEmpty() || !LazyLoadModules.IsEmpty())
1382         Объявляет — TArray<const TCHAR*> EnableModuleFileNames;
1383         Перебор — for (const FString& EnableModule : EnableModules)
1385           Вызывает EnableModuleFileNames.Add(*EnableModule)
1388         Объявляет — TArray<const TCHAR*> LazyLoadModuleFileNames;
1389         Перебор — for (const FString& LazyLoadModule : LazyLoadModules)
1391           Вызывает LazyLoadModuleFileNames.Add(*LazyLoadModule)
1395         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LppEnableModulesEx)
1396         Объявляет — void* LppEnableModulesExToken = LppEnableModulesEx( EnableModuleFileNames.GetData(), EnableModuleFileNames.Num(), LazyLoadModuleFileNames.GetData(), LazyLoadModuleFileNames.Num(), Pages.GetData(), Pages.Num());
1400         Вызывает LppPendingTokens.Add(LppEnableModulesExToken)
```

<a id="sym-992962"></a>

## FLiveCodingModule::GetReservePagesGlobalData

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1407 · function

```
FLiveCodingModule::ReservePagesGlobalData & FLiveCodingModule::GetReservePagesGlobalData()
```

Границы Ctags · строки 1407–1411

```
1409 Объявляет — static ReservePagesGlobalData Singleton;
1410 Возвращает Singleton
```

<a id="sym-992963"></a>

## FLiveCodingModule::ReservePagesTask

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1413 · function

```
void FLiveCodingModule::ReservePagesTask()
```

AST · строки 1413–1452

```
1415 Цикл — for (;;)
1417   Объявляет — ReservePagesGlobalData& Global = GetReservePagesGlobalData();
1418   Объявляет — TArray<ModuleChange> Changes;
1420   Объявляет — FScopeLock lock(&Global.ModuleChangeCs);
1421   Объявляет — uint32 NewModules = Global.ModuleChanges.Num() - Global.LastReservePagesModuleCount;
1422   Если (NewModules < NewModuleCountThreshhold)
1424     Записывает в Global.ReservePagesTaskRef значение FGraphEventRef()
1425     Завершает вызов без значения
1427   Вызывает Changes.Append(Global.ModuleChanges.GetData() + Global.LastReservePagesModuleCount, NewModules)
1428   Записывает в Global.LastReservePagesModuleCount значение Global.ModuleChanges.Num()
1431   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LiveCodingReservePages)
1433   Объявляет — TArray<uintptr_t> ModuleBases;
1434   Вызывает ModuleBases.Reserve(Changes.Num())
1435   Перебор — for (const ModuleChange& Change : Changes)
1437     Если (Change.bLoaded)
1439       Объявляет — HMODULE Handle = ::GetModuleHandle(*Change.FullName.ToString());
1440       Вызывает ModuleBases.Add(reinterpret_cast<uintptr_t>(Handle))
1444   Объявляет — TArray<uintptr_t> Pages;
1445   Вызывает ReservePages(Pages, ModuleBases, DefaultPadding, DefaultPageAlignment)
1448   Объявляет — FScopeLock lock(&Global.ModuleChangeCs);
1449   Вызывает Global.ReservedPages.Append(Pages)
```

<a id="sym-992964"></a>

## FLiveCodingModule::OnModulesChanged

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1455 · function

```
void FLiveCodingModule::OnModulesChanged(FName ModuleName,EModuleChangeReason Reason)
```

AST · строки 1455–1471

```
1457 Ветка препроцессора — #if !IS_MONOLITHIC
1458   Если (Reason == EModuleChangeReason::ModuleLoaded)
1461     Если (IsRunningCommandlet())
1463       Вызывает UpdateModules(false)
1465     Иначе
1467       Записывает в bUpdateModulesInTick значение true
```

<a id="sym-992965"></a>

## FLiveCodingModule::ShouldPreloadModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1473 · function

```
bool FLiveCodingModule::ShouldPreloadModule(const TSet<FName> & PreloadedFileNames,const FString & FullFilePath) const
```

AST · строки 1473–1523

```
1478 Объявляет — FString FileName = FPaths::GetBaseFilename(FullFilePath, true);
1479 Объявляет — FName Name(FileName, FNAME_Find);
1480 Если (Name != NAME_None && PreloadedFileNames.Contains(Name))
1482   Возвращает true
1486 Если (FullFilePath.StartsWith(FullProjectDir, ESearchCase::IgnoreCase))
1488   Если (Settings->bPreloadProjectModules == Settings->bPreloadProjectPluginModules)
1490     Возвращает Settings->bPreloadProjectModules
1493   Если (FullFilePath.StartsWith(FullProjectPluginsDir, ESearchCase::IgnoreCase))
1495     Возвращает Settings->bPreloadProjectPluginModules
1497   Иначе
1499     Возвращает Settings->bPreloadProjectModules
1502 Иначе
1504   Если (FApp::IsEngineInstalled())
1506     Возвращает false
1509   Если (Settings->bPreloadEngineModules == Settings->bPreloadEnginePluginModules)
1511     Возвращает Settings->bPreloadEngineModules
1514   Если (FullFilePath.StartsWith(FullEnginePluginsDir, ESearchCase::IgnoreCase))
1516     Возвращает Settings->bPreloadEnginePluginModules
1518   Иначе
1520     Возвращает Settings->bPreloadEngineModules
```

<a id="sym-992966"></a>

## FLiveCodingModule::BeginReload

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1525 · function

```
void FLiveCodingModule::BeginReload()
```

AST · строки 1525–1543

```
1527 Если (GLiveCodingModule != nullptr)
1529   Если (!GLiveCodingModule->Reload.IsValid())
1531     Записывает в GLiveCodingModule->bHasReinstancingOccurred значение false
1532     Записывает в GLiveCodingModule->bHasPatchBeenLoaded значение false
1533     Записывает в GPostCompileResult значение commands::PostCompileResult::Success
1534     Ветка препроцессора — #if WITH_EDITOR && WITH_LIVE_CODING
1535       Вызывает GLiveCodingModule->Reload.Reset(new FReload(EActiveReloadType::LiveCoding, TEXT("LIVECODING"), *GLog))
1536       Вызывает GLiveCodingModule->Reload->SetEnableReinstancing(GLiveCodingModule->IsReinstancingEnabled())
1537       Вызывает GLiveCodingModule->Reload->SetSendReloadCompleteNotification(false)
1538       Ветка препроцессора — #elif WITH_LIVE_CODING
1539         Вызывает GLiveCodingModule->Reload.Reset(new FNullReload(*GLiveCodingModule))
```

<a id="sym-992967"></a>

## FLiveCodingModule::IsReinstancingEnabled

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1545 · function

```
bool FLiveCodingModule::IsReinstancingEnabled() const
```

AST · строки 1545–1552

```
1547 Ветка препроцессора — #if WITH_EDITOR
1548   Возвращает Settings->bEnableReinstancing
1549   Ветка препроцессора — #else
1550     Возвращает false
```

<a id="sym-992968"></a>

## FLiveCodingModule::AutomaticallyCompileNewClasses

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1554 · function

```
bool FLiveCodingModule::AutomaticallyCompileNewClasses() const
```

AST · строки 1554–1557

```
1556 Возвращает Settings->bAutomaticallyCompileNewClasses
```

<a id="sym-992969"></a>

## FLiveCodingModule::OnDllNotification

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1559 · function

```
void FLiveCodingModule::OnDllNotification(unsigned int Reason,const void * DataPtr,void * Context)
```

AST · строки 1559–1590

```
1561 Объявляет — FLiveCodingModule* This = reinterpret_cast<FLiveCodingModule*>(Context);
1563 Операция — enum { LDR_DLL_NOTIFICATION_REASON_LOADED = 1, LDR_DLL_NOTIFICATION_REASON_UNLOADED = 2, }
1569 Операция — struct FNotificationData { uint32 Flags; const UNICODE_STRING& FullPath; const UNICODE_STRING& BaseName; UPTRINT Base; }
1576 Объявляет — const auto& Data = *(FNotificationData*)DataPtr;
1577 Объявляет — FString FullPath = FString::ConstructFromPtrSize(Data.FullPath.Buffer, Data.FullPath.Length / sizeof(Data.FullPath.Buffer[0]));
1578 Вызывает FPaths::NormalizeFilename(FullPath)
1580 Выбор ветви — switch (Reason)
1582   Ветка LDR_DLL_NOTIFICATION_REASON_LOADED
1583     Вызывает This->OnDllLoaded(FullPath)
1584     Выходит из ближайшего цикла или switch — break;
1586   Ветка LDR_DLL_NOTIFICATION_REASON_UNLOADED
1587     Вызывает This->OnDllUnloaded(FullPath)
1588     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-992970"></a>

## FLiveCodingModule::OnDllLoaded

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1592 · function

```
void FLiveCodingModule::OnDllLoaded(const FString & FullPath)
```

AST · строки 1592–1604

```
1594 Если (IsUEDll(FullPath))
1596   Объявляет — ReservePagesGlobalData& Global = GetReservePagesGlobalData();
1597   Объявляет — FScopeLock lock(&Global.ModuleChangeCs);
1598   Вызывает Global.ModuleChanges.Emplace(ModuleChange{ FName(FullPath), true })
1599   Если (!Global.ReservePagesTaskRef.IsValid() && Global.ModuleChanges.Num() - Global.LastReservePagesModuleCount >= NewModuleCountThreshhold)
1601     Записывает в Global.ReservePagesTaskRef значение FFunctionGraphTask::CreateAndDispatchWhenReady([this]() { ReservePagesTask(); })
```

<a id="sym-992971"></a>

## FLiveCodingModule::OnDllLoaded::__anon8008e8ec0902

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1601 · function

```
FLiveCodingModule::OnDllLoaded::__anon8008e8ec0902()
```

Лямбда AST · строки 1601–1601

```
1601 Захват лямбды — [this]
1601 Вызывает ReservePagesTask()
```

<a id="sym-992972"></a>

## FLiveCodingModule::OnDllUnloaded

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1606 · function

```
void FLiveCodingModule::OnDllUnloaded(const FString & FullPath)
```

AST · строки 1606–1614

```
1608 Если (IsUEDll(FullPath))
1610   Объявляет — ReservePagesGlobalData& Global = GetReservePagesGlobalData();
1611   Объявляет — FScopeLock lock(&Global.ModuleChangeCs);
1612   Вызывает Global.ModuleChanges.Emplace(ModuleChange{ FName(FullPath), false })
```

<a id="sym-992973"></a>

## FLiveCodingModule::IsUEDll

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1617 · function

```
bool FLiveCodingModule::IsUEDll(const FString & FullPath)
```

AST · строки 1617–1638

```
1620 Если (IsPatchDll(FullPath))
1622   Возвращает false
1626 Если (!FullPath.StartsWith(FullEngineDir, ESearchCase::IgnoreCase) && !FullPath.StartsWith(FullEnginePluginsDir, ESearchCase::IgnoreCase) && !FullPath.StartsWith(FullProjectDir, ESearchCase::IgnoreCase) && !FullPath.StartsWith(FullProjectPluginsDir, ESearchCase::IgnoreCase) && !FullPath.StartsWith(FullEngineDirFromExecutable, ESearchCase::IgnoreCase) && !FullPath.StartsWith(FullEnginePluginsDirFromExecutable, ESearchCase::IgnoreCase) && !FullPath.StartsWith(FullProjectDirFromExecutable, ESearchCase::IgnoreCase) && !FullPath.StartsWith(FullProjectPluginsDirFromExecutable, ESearchCase::IgnoreCase))
1635   Возвращает false
1637 Возвращает true
```

<a id="sym-992974"></a>

## FLiveCodingModule::IsPatchDll

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1640 · function

```
bool FLiveCodingModule::IsPatchDll(const FString & FullPath)
```

AST · строки 1640–1658

```
1643 Объявляет — FString Name = FPaths::GetBaseFilename(FullPath, true);
1644 Объявляет — FString Extension = FPaths::GetExtension(Name);
1645 Если (!Extension.StartsWith("patch_", ESearchCase::IgnoreCase))
1647   Возвращает false
1650 Цикл — for (int Index = 6; Index < Extension.Len(); ++Index)
1652   Если (!FChar::IsDigit(Extension[Index]))
1654     Возвращает false
1657 Возвращает true
```

<a id="sym-992975"></a>

## LiveCodingBeginPatch

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1661 · function

```
void LiveCodingBeginPatch()
```

AST · строки 1661–1666

```
1663 Записывает в GHasLoadedPatch значение true
1665 Вызывает FLiveCodingModule::BeginReload()
```

<a id="sym-992976"></a>

## LiveCodingEndCompile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1669 · function

```
void LiveCodingEndCompile()
```

Выполняет присваивание GIsCompileActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1669–1672

```
1671 Записывает в GIsCompileActive значение false
```

<a id="sym-992977"></a>

## LiveCodingPreCompile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1675 · function

```
void LiveCodingPreCompile()
```

AST · строки 1675–1683

```
1677 Вызывает UE_LOGF(LogLiveCoding, Display, "Starting Live Coding compile.")
1678 Записывает в GIsCompileActive значение true
1679 Если (GLiveCodingModule != nullptr)
1681   Вызывает GLiveCodingModule->BeginReload()
```

<a id="sym-992978"></a>

## LiveCodingPostCompile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1686 · function

```
void LiveCodingPostCompile(commands::PostCompileResult PostCompileResult)
```

AST · строки 1686–1690

```
1688 Записывает в GPostCompileResult значение PostCompileResult
1689 Записывает в GIsCompileActive значение false
```

<a id="sym-992979"></a>

## LiveCodingTriggerReload

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.cpp, строка 1693 · function

```
void LiveCodingTriggerReload()
```

Выполняет присваивание GTriggerReload из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1693–1696

```
1695 Записывает в GTriggerReload значение true
```

<a id="sym-992980"></a>

## FLiveCodingModule::FLiveCodingModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 33 · prototype

```
FLiveCodingModule::FLiveCodingModule()
```

[Разбор связанной реализации](symbols-0993.md#sym-992925)

<a id="sym-992981"></a>

## FLiveCodingModule::~FLiveCodingModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 34 · prototype

```
FLiveCodingModule::~FLiveCodingModule()
```

[Разбор связанной реализации](symbols-0993.md#sym-992926)

<a id="sym-992982"></a>

## FLiveCodingModule::StartupModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 37 · prototype

```
void FLiveCodingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0993.md#sym-992927)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-992983"></a>

## FLiveCodingModule::ShutdownModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 38 · prototype

```
void FLiveCodingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0993.md#sym-992930)

<a id="sym-992984"></a>

## FLiveCodingModule::EnableByDefault

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 41 · prototype

```
void FLiveCodingModule::EnableByDefault(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0993.md#sym-992931)

Комментарий исходника

```
ILiveCodingModule implementation
```

<a id="sym-992985"></a>

## FLiveCodingModule::IsEnabledByDefault

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 42 · prototype

```
bool FLiveCodingModule::IsEnabledByDefault() const
```

[Разбор связанной реализации](symbols-0993.md#sym-992932)

<a id="sym-992986"></a>

## FLiveCodingModule::EnableForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 43 · prototype

```
void FLiveCodingModule::EnableForSession(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0993.md#sym-992934)

<a id="sym-992987"></a>

## FLiveCodingModule::IsEnabledForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 44 · prototype

```
bool FLiveCodingModule::IsEnabledForSession() const
```

[Разбор связанной реализации](symbols-0993.md#sym-992937)

<a id="sym-992988"></a>

## FLiveCodingModule::GetEnableErrorText

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 45 · prototype

```
const FText & FLiveCodingModule::GetEnableErrorText() const
```

[Разбор связанной реализации](symbols-0993.md#sym-992938)

<a id="sym-992989"></a>

## FLiveCodingModule::AutomaticallyCompileNewClasses

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 46 · prototype

```
bool FLiveCodingModule::AutomaticallyCompileNewClasses() const
```

[Разбор связанной реализации](symbols-0993.md#sym-992968)

<a id="sym-992990"></a>

## FLiveCodingModule::CanEnableForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 47 · prototype

```
bool FLiveCodingModule::CanEnableForSession() const
```

[Разбор связанной реализации](symbols-0993.md#sym-992939)

<a id="sym-992991"></a>

## FLiveCodingModule::HasStarted

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 48 · prototype

```
bool FLiveCodingModule::HasStarted() const
```

[Разбор связанной реализации](symbols-0993.md#sym-992940)

<a id="sym-992992"></a>

## FLiveCodingModule::ShowConsole

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 49 · prototype

```
void FLiveCodingModule::ShowConsole()
```

[Разбор связанной реализации](symbols-0993.md#sym-992942)

<a id="sym-992993"></a>

## FLiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 50 · prototype

```
void FLiveCodingModule::Compile()
```

[Разбор связанной реализации](symbols-0993.md#sym-992945)

<a id="sym-992994"></a>

## FLiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 51 · prototype

```
bool FLiveCodingModule::Compile(ELiveCodingCompileFlags CompileFlags,ELiveCodingCompileResult * Result)
```

[Разбор связанной реализации](symbols-0993.md#sym-992947)

<a id="sym-992995"></a>

## FLiveCodingModule::IsCompiling

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 52 · prototype

```
bool FLiveCodingModule::IsCompiling() const
```

[Разбор связанной реализации](symbols-0993.md#sym-992948)

<a id="sym-992996"></a>

## FLiveCodingModule::Tick

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 53 · prototype

```
void FLiveCodingModule::Tick()
```

[Разбор связанной реализации](symbols-0993.md#sym-992949)

<a id="sym-992997"></a>

## FLiveCodingModule::GetOnPatchCompleteDelegate

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 54 · prototype

```
FOnPatchCompleteDelegate & FLiveCodingModule::GetOnPatchCompleteDelegate()
```

[Разбор связанной реализации](symbols-0993.md#sym-992952)

<a id="sym-992998"></a>

## FLiveCodingModule::BeginReload

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 56 · prototype

```
void FLiveCodingModule::BeginReload()
```

[Разбор связанной реализации](symbols-0993.md#sym-992966)

<a id="sym-992999"></a>

## FLiveCodingModule::AttemptSyncLivePatching

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 59 · prototype

```
void FLiveCodingModule::AttemptSyncLivePatching()
```

[Разбор связанной реализации](symbols-0993.md#sym-992950)

<a id="sym-993000"></a>

## FLiveCodingModule::OnDllNotification

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 60 · prototype

```
void FLiveCodingModule::OnDllNotification(unsigned int Reason,const void * DataPtr,void * Context)
```

[Разбор связанной реализации](symbols-0993.md#sym-992969)

