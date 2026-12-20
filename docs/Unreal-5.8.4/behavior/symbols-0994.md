# Записи 993001–994000

[По модулям](README.md) · [Предыдущий том](symbols-0993.md) · [Следующий том](symbols-0995.md)

<a id="sym-993001"></a>

## FLiveCodingModule::OnDllLoaded

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 61 · prototype

```
void FLiveCodingModule::OnDllLoaded(const FString & FullPath)
```

[Разбор связанной реализации](symbols-0993.md#sym-992970)

<a id="sym-993002"></a>

## FLiveCodingModule::OnDllUnloaded

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 62 · prototype

```
void FLiveCodingModule::OnDllUnloaded(const FString & FullPath)
```

[Разбор связанной реализации](symbols-0993.md#sym-992972)

<a id="sym-993003"></a>

## FLiveCodingModule::IsUEDll

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 63 · prototype

```
bool FLiveCodingModule::IsUEDll(const FString & FullPath)
```

[Разбор связанной реализации](symbols-0993.md#sym-992973)

<a id="sym-993004"></a>

## FLiveCodingModule::IsPatchDll

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 64 · prototype

```
bool FLiveCodingModule::IsPatchDll(const FString & FullPath)
```

[Разбор связанной реализации](symbols-0993.md#sym-992974)

<a id="sym-993005"></a>

## FLiveCodingModule::HideConsole

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 65 · prototype

```
void FLiveCodingModule::HideConsole()
```

[Разбор связанной реализации](symbols-0993.md#sym-992944)

<a id="sym-993006"></a>

## FLiveCodingModule::EnableConsoleCommand

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 66 · prototype

```
void FLiveCodingModule::EnableConsoleCommand(FOutputDevice & out)
```

[Разбор связанной реализации](symbols-0993.md#sym-992933)

<a id="sym-993007"></a>

## FLiveCodingModule::StartLiveCodingAsync

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 67 · prototype

```
void FLiveCodingModule::StartLiveCodingAsync(ELiveCodingStartupMode StartupMode)
```

[Разбор связанной реализации](symbols-0993.md#sym-992953)

<a id="sym-993008"></a>

## FLiveCodingModule::SetupConsolePath

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 68 · prototype

```
bool FLiveCodingModule::SetupConsolePath()
```

[Разбор связанной реализации](symbols-0993.md#sym-992955)

<a id="sym-993009"></a>

## FLiveCodingModule::StartLiveCoding

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 69 · prototype

```
bool FLiveCodingModule::StartLiveCoding(ELiveCodingStartupMode StartupMode)
```

[Разбор связанной реализации](symbols-0993.md#sym-992956)

<a id="sym-993010"></a>

## FLiveCodingModule::StopLiveCoding

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 70 · prototype

```
void FLiveCodingModule::StopLiveCoding()
```

[Разбор связанной реализации](symbols-0993.md#sym-992959)

<a id="sym-993011"></a>

## FLiveCodingModule::OnModulesChanged

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 71 · prototype

```
void FLiveCodingModule::OnModulesChanged(FName ModuleName,EModuleChangeReason Reason)
```

[Разбор связанной реализации](symbols-0993.md#sym-992964)

<a id="sym-993012"></a>

## FLiveCodingModule::UpdateModules

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 72 · prototype

```
void FLiveCodingModule::UpdateModules(bool bAllowStarting)
```

[Разбор связанной реализации](symbols-0993.md#sym-992961)

<a id="sym-993013"></a>

## FLiveCodingModule::ShouldPreloadModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 73 · prototype

```
bool FLiveCodingModule::ShouldPreloadModule(const TSet<FName> & PreloadedFileNames,const FString & FullFilePath) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992965)

<a id="sym-993014"></a>

## FLiveCodingModule::IsReinstancingEnabled

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 74 · prototype

```
bool FLiveCodingModule::IsReinstancingEnabled() const
```

[Разбор связанной реализации](symbols-0993.md#sym-992967)

<a id="sym-993015"></a>

## FLiveCodingModule::WaitForStartup

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 75 · prototype

```
void FLiveCodingModule::WaitForStartup()
```

[Разбор связанной реализации](symbols-0993.md#sym-992935)

<a id="sym-993016"></a>

## FLiveCodingModule::HasStarted

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 76 · prototype

```
bool FLiveCodingModule::HasStarted(bool bAllowStarting) const
```

[Разбор связанной реализации](symbols-0993.md#sym-992941)

<a id="sym-993017"></a>

## FLiveCodingModule::ShowConsole

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 77 · prototype

```
void FLiveCodingModule::ShowConsole(bool bAllowStarting)
```

[Разбор связанной реализации](symbols-0993.md#sym-992943)

<a id="sym-993018"></a>

## FLiveCodingModule::SetBuildArguments

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 78 · prototype

```
void FLiveCodingModule::SetBuildArguments()
```

[Разбор связанной реализации](symbols-0993.md#sym-992960)

<a id="sym-993019"></a>

## FLiveCodingModule::GetReservePagesGlobalData

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 93 · prototype

```
ReservePagesGlobalData & FLiveCodingModule::GetReservePagesGlobalData()
```

[Разбор связанной реализации](symbols-0993.md#sym-992962)

<a id="sym-993020"></a>

## FLiveCodingModule::ReservePagesTask

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 94 · prototype

```
void FLiveCodingModule::ReservePagesTask()
```

[Разбор связанной реализации](symbols-0993.md#sym-992963)

<a id="sym-993021"></a>

## FLiveCodingModule::ShowNotification

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule.h, строка 97 · prototype

```
void FLiveCodingModule::ShowNotification(bool Success,const FText & Title,const FText * SubText)
```

[Разбор связанной реализации](symbols-0993.md#sym-992951)

<a id="sym-993022"></a>

## IMPLEMENT_MODULE

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FLiveCodingModule,LiveCoding)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-993023"></a>

## PrecompileHook

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 22 · function

```
void PrecompileHook(lpp::LppPrecompileHookId,const wchar_t * const recompiledModulePath,unsigned int filesToCompileCount)
```

Передаёт управление UE_LOGF с аргументами LogLiveCoding, Display, "Compiling...". Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает UE_LOGF(LogLiveCoding, Display, "Compiling...")
```

<a id="sym-993024"></a>

## LPP_PRECOMPILE_HOOK

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 23 · prototype

```
LPP_PRECOMPILE_HOOK(PrecompileHook)
```

[Одноимённые определения макроса](macros.md#macro-1532)

<a id="sym-993025"></a>

## CompileSuccessHook

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 25 · function

```
void CompileSuccessHook(lpp::LppCompileSuccessHookId,const wchar_t * const recompiledModulePath,const wchar_t * const recompiledSourcePath)
```

Передаёт управление UE_LOGF с аргументами LogLiveCoding, Display, "Compile success!". Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает UE_LOGF(LogLiveCoding, Display, "Compile success!")
```

<a id="sym-993026"></a>

## LPP_COMPILE_SUCCESS_HOOK

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 26 · prototype

```
LPP_COMPILE_SUCCESS_HOOK(CompileSuccessHook)
```

[Одноимённые определения макроса](macros.md#macro-1531)

<a id="sym-993027"></a>

## CompileErrorHook

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 28 · function

```
void CompileErrorHook(lpp::LppCompileErrorHookId,const wchar_t * const recompiledModulePath,const wchar_t * const recompiledSourcePath,const wchar_t * const compilerOutput)
```

AST · строки 28–32

```
30 Вызывает UE_LOGF(LogLiveCoding, Display, "Compile error:")
31 Вызывает UE_LOGF(LogLiveCoding, Display, "%ls", WCHAR_TO_TCHAR(compilerOutput))
```

<a id="sym-993028"></a>

## LPP_COMPILE_ERROR_HOOK

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 33 · prototype

```
LPP_COMPILE_ERROR_HOOK(CompileErrorHook)
```

[Одноимённые определения макроса](macros.md#macro-1530)

<a id="sym-993029"></a>

## LinkStartHook

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 36 · function

```
void LinkStartHook(lpp::LppLinkStartHookId,const wchar_t * const recompiledModulePath)
```

Передаёт управление UE_LOGF с аргументами LogLiveCoding, Display, "Linking...". Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает UE_LOGF(LogLiveCoding, Display, "Linking...")
```

<a id="sym-993030"></a>

## LPP_LINK_START_HOOK

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 37 · prototype

```
LPP_LINK_START_HOOK(LinkStartHook)
```

Реализация для этой записи пока не установлена.

<a id="sym-993031"></a>

## LinkSuccessHook

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 39 · function

```
void LinkSuccessHook(lpp::LppLinkSuccessHookId,const wchar_t * const recompiledModulePath)
```

Передаёт управление UE_LOGF с аргументами LogLiveCoding, Display, "Link sucess!". Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает UE_LOGF(LogLiveCoding, Display, "Link sucess!")
```

<a id="sym-993032"></a>

## LPP_LINK_SUCCESS_HOOK

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 40 · prototype

```
LPP_LINK_SUCCESS_HOOK(LinkSuccessHook)
```

Реализация для этой записи пока не установлена.

<a id="sym-993033"></a>

## LinkErrorHook

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 42 · function

```
void LinkErrorHook(lpp::LppLinkErrorHookId,const wchar_t * const recompiledModulePath,const wchar_t * const linkerOutput)
```

AST · строки 42–46

```
44 Вызывает UE_LOGF(LogLiveCoding, Display, "Link error:")
45 Вызывает UE_LOGF(LogLiveCoding, Display, "%ls", WCHAR_TO_TCHAR(linkerOutput))
```

<a id="sym-993034"></a>

## LPP_LINK_ERROR_HOOK

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 47 · prototype

```
LPP_LINK_ERROR_HOOK(LinkErrorHook)
```

Реализация для этой записи пока не установлена.

<a id="sym-993035"></a>

## PrePatchHook

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 52 · function

```
void PrePatchHook(lpp::LppHotReloadPrepatchHookId,const wchar_t * const recompiledModulePath,const wchar_t * const * const modifiedFiles,unsigned int modifiedFilesCount,const wchar_t * const * const modifiedClassLayouts,unsigned int modifiedClassLayoutsCount)
```

Передаёт управление UE_LOGF с аргументами LogLiveCoding, Display, "Patching...". Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает UE_LOGF(LogLiveCoding, Display, "Patching...")
```

<a id="sym-993036"></a>

## LPP_HOTRELOAD_PREPATCH_HOOK

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 56 · prototype

```
LPP_HOTRELOAD_PREPATCH_HOOK(PrePatchHook)
```

Реализация для этой записи пока не установлена.

<a id="sym-993037"></a>

## PostPatchHook

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 58 · function

```
void PostPatchHook(lpp::LppHotReloadPostpatchHookId,const wchar_t * const recompiledModulePath,const wchar_t * const * const modifiedFiles,unsigned int modifiedFilesCount,const wchar_t * const * const modifiedClassLayouts,unsigned int modifiedClassLayoutsCount)
```

Передаёт управление UE_LOGF с аргументами LogLiveCoding, Display, "Patching done!". Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает UE_LOGF(LogLiveCoding, Display, "Patching done!")
```

<a id="sym-993038"></a>

## LPP_HOTRELOAD_POSTPATCH_HOOK

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 62 · prototype

```
LPP_HOTRELOAD_POSTPATCH_HOOK(PostPatchHook)
```

Реализация для этой записи пока не установлена.

<a id="sym-993039"></a>

## FLiveCodingModule::FLiveCodingModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 65 · function

```
FLiveCodingModule::FLiveCodingModule()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-993040"></a>

## FLiveCodingModule::~FLiveCodingModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 69 · function

```
FLiveCodingModule::~FLiveCodingModule()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-993041"></a>

## StartBroker

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 73 · function

```
uint32 StartBroker()
```

AST · строки 73–99

```
76 Объявляет — bool isBrokerRunning = false;
77 Объявляет — FPlatformProcess::FProcEnumerator ProcessEnumerator;
78 Цикл с условием — while (ProcessEnumerator.MoveNext())
80   Объявляет — const FString ProcessName = ProcessEnumerator.GetCurrent().GetName();
81   Если (ProcessName == TEXT("LPP_Broker.exe"))
83     Возвращает ProcessEnumerator.GetCurrent().GetPID()
87 Объявляет — FString LivePlusPlusPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/") / FPlatformProcess::GetBinariesSubdirectory() / TEXT("LivePlusPlus"));
89 Вызывает UE_LOGF(LogLiveCoding, Display, "Starting LiveCoding Broker.")
91 Объявляет — FString BrokerExe = LivePlusPlusPath / TEXT("LPP_Broker.exe");
92 Объявляет — uint32 ProcessId;
93 Если (FPlatformProcess::CreateProc(*BrokerExe, TEXT(""), true, true, true, &ProcessId, 0, NULL, NULL, NULL).IsValid())
95   Возвращает ProcessId
97 Вызывает UE_LOGF(LogLiveCoding, Error, "Failed to start broker '%ls'.", *BrokerExe)
98 Возвращает 0
```

<a id="sym-993042"></a>

## HookThread

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 101 · function

```
DWORD WINAPI HookThread(void * ModulePtr)
```

AST с фрагментами · строки 101–157

```
103 Объявляет — FLiveCodingModule& Module = *(FLiveCodingModule*)ModulePtr;
104 Объявляет — HANDLE HotKeyMutex = CreateMutexW(NULL, 0, L"Global\\LiveCodingHotKeyMutex");
105 Если (!HotKeyMutex)
107   Вызывает UE_LOGF(LogLiveCoding, Error, "CreateMutexW failed when setting up listener for hot key")
108   Возвращает 0
110 Операция — ON_SCOPE_EXIT{ CloseHandle(HotKeyMutex)
110 Записывает в HotKeyMutex значение NULL
```

<a id="sym-993043"></a>

## FLiveCodingModule::OnHotKeyPressed

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 159 · function

```
void FLiveCodingModule::OnHotKeyPressed(uint32 BrokerPid)
```

AST · строки 159–168

```
161 Записывает в LastSeenBrokerPid значение BrokerPid
162 Записывает в HotReloadRequested значение true
164 Если (!EndFrameDelegateHandle.IsValid())
166   Записывает в EndFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FLiveCodingModule::Tick)
```

<a id="sym-993044"></a>

## FLiveCodingModule::StartupModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 170 · function

```
void FLiveCodingModule::StartupModule()
```

AST · строки 170–175

```
172 Вызывает LLM_SCOPE_BYTAG(LiveCoding)
174 Записывает в ListenKeyPressThread значение CreateThread(NULL, 0, HookThread, this, 0, NULL)
```

<a id="sym-993045"></a>

## FLiveCodingModule::ShutdownModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 177 · function

```
void FLiveCodingModule::ShutdownModule()
```

AST · строки 177–195

```
179 Если (ListenKeyPressThread)
181   Вызывает PostThreadMessage(GetThreadId(ListenKeyPressThread), WM_QUIT, 0, 0)
182   Вызывает WaitForSingleObject(ListenKeyPressThread, INFINITE)
183   Вызывает CloseHandle(ListenKeyPressThread)
186 Вызывает FCoreDelegates::OnEndFrame.Remove(EndFrameDelegateHandle)
187 Записывает в EndFrameDelegateHandle значение {}
189 Если (Agent)
191   Вызывает lpp::LppDestroySynchronizedAgent(Agent)
192   Операция — delete Agent
193   Записывает в Agent значение nullptr
```

<a id="sym-993046"></a>

## FLiveCodingModule::EnableByDefault

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 197 · function

```
void FLiveCodingModule::EnableByDefault(bool bEnable)
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-993047"></a>

## FLiveCodingModule::IsEnabledByDefault

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 201 · function

```
bool FLiveCodingModule::IsEnabledByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–204

```
203 Возвращает true
```

<a id="sym-993048"></a>

## FLiveCodingModule::EnableForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 206 · function

```
void FLiveCodingModule::EnableForSession(bool bEnable)
```

AST · строки 206–208

```
207 Пустое тело функции.
```

<a id="sym-993049"></a>

## FLiveCodingModule::IsEnabledForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 210 · function

```
bool FLiveCodingModule::IsEnabledForSession() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 210–213

```
212 Возвращает true
```

<a id="sym-993050"></a>

## FLiveCodingModule::GetEnableErrorText

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 215 · function

```
const FText & FLiveCodingModule::GetEnableErrorText() const
```

Границы Ctags · строки 215–218

```
217 Возвращает EnableErrorText
```

<a id="sym-993051"></a>

## FLiveCodingModule::AutomaticallyCompileNewClasses

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 220 · function

```
bool FLiveCodingModule::AutomaticallyCompileNewClasses() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–223

```
222 Возвращает false
```

<a id="sym-993052"></a>

## FLiveCodingModule::CanEnableForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 225 · function

```
bool FLiveCodingModule::CanEnableForSession() const
```

AST · строки 225–235

```
227 Ветка препроцессора — #if !IS_MONOLITHIC
228   Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
229   Если (ModuleManager.HasAnyOverridenModuleFilename())
231     Возвращает false
234 Возвращает true
```

<a id="sym-993053"></a>

## FLiveCodingModule::HasStarted

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 237 · function

```
bool FLiveCodingModule::HasStarted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 237–240

```
239 Возвращает true
```

<a id="sym-993054"></a>

## FLiveCodingModule::ShowConsole

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 242 · function

```
void FLiveCodingModule::ShowConsole()
```

AST · строки 242–244

```
243 Пустое тело функции.
```

<a id="sym-993055"></a>

## FLiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 246 · function

```
void FLiveCodingModule::Compile()
```

AST · строки 246–248

```
247 Пустое тело функции.
```

<a id="sym-993056"></a>

## FLiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 250 · function

```
bool FLiveCodingModule::Compile(ELiveCodingCompileFlags CompileFlags,ELiveCodingCompileResult * Result)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 250–253

```
252 Возвращает false
```

<a id="sym-993057"></a>

## FLiveCodingModule::IsCompiling

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 255 · function

```
bool FLiveCodingModule::IsCompiling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 255–258

```
257 Возвращает false
```

<a id="sym-993058"></a>

## FLiveCodingModule::Tick

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 260 · function

```
void FLiveCodingModule::Tick()
```

AST · строки 260–289

```
262 Если (!CreateAgent())
264   Вызывает FCoreDelegates::OnEndFrame.Remove(EndFrameDelegateHandle)
265   Записывает в EndFrameDelegateHandle значение {}
266   Завершает вызов без значения
269 Если (HotReloadRequested && Agent->IsReady())
271   Записывает в HotReloadRequested значение false
272   Вызывает Agent->ScheduleReload()
276 Если (Agent->WantsReload(lpp::LPP_RELOAD_OPTION_SYNCHRONIZE_WITH_RELOAD))
280   Вызывает Agent->Reload(lpp::LPP_RELOAD_BEHAVIOUR_WAIT_UNTIL_CHANGES_ARE_APPLIED)
283 Если (Agent->WantsRestart())
287   Вызывает Agent->Restart(lpp::LPP_RESTART_BEHAVIOUR_INSTANT_TERMINATION, 0u, nullptr)
```

<a id="sym-993059"></a>

## FLiveCodingModule::GetOnPatchCompleteDelegate

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 291 · function

```
ILiveCodingModule::FOnPatchCompleteDelegate & FLiveCodingModule::GetOnPatchCompleteDelegate()
```

Границы Ctags · строки 291–294

```
293 Возвращает OnPatchCompleteDelegate
```

<a id="sym-993060"></a>

## FLiveCodingModule::CreateAgent

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.cpp, строка 296 · function

```
bool FLiveCodingModule::CreateAgent()
```

AST · строки 296–360

```
298 Если (Agent)
300   Если (AgentBrokerPid == LastSeenBrokerPid)
302     Возвращает true
305   Операция — delete Agent
306   Записывает в Agent значение nullptr
309 Записывает в AgentBrokerPid значение LastSeenBrokerPid
311 Объявляет — FString LivePlusPlusPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/") / FPlatformProcess::GetBinariesSubdirectory() / TEXT("LivePlusPlus"));
312 Объявляет — const TCHAR* VfsPaths = BuildSettings::GetVfsPathsWide();
314 Вызывает UE_LOGF(LogLiveCoding, Display, "Creating LiveCoding Agent.")
316 Объявляет — using namespace lpp;
317 Объявляет — LppLocalPreferences LocalPreferences = LppCreateDefaultLocalPreferences();
319 Объявляет — LppProjectPreferences ProjectPreferences = LppCreateDefaultProjectPreferences();
320 Записывает в ProjectPreferences.hotReload.sourcePathFilters значение ".gen.cpp"
321 Записывает в ProjectPreferences.compiler.removeShowIncludes значение true
322 Записывает в ProjectPreferences.compiler.removeSourceDependencies значение true
323 Записывает в ProjectPreferences.compiler.captureEnvironment значение false
324 Записывает в ProjectPreferences.linker.captureEnvironment значение false
325 Записывает в ProjectPreferences.exceptionHandler.isEnabled значение false
326 Записывает в ProjectPreferences.vfs.entries значение VfsPaths
328 Записывает в Agent значение new LppSynchronizedAgent(LppCreateSynchronizedAgentWithPreferences(&LocalPreferences, *LivePlusPlusPath, &ProjectPreferences))
330 Если (!LppIsValidSynchronizedAgent(Agent))
332   Операция — delete Agent
333   Записывает в Agent значение nullptr
334   Возвращает false
337 Ветка препроцессора — #if IS_MONOLITHIC
338   Вызывает Agent->EnableModule(FPlatformProcess::ExecutablePath(), lpp::LPP_MODULES_OPTION_ALL_IMPORT_MODULES, nullptr, nullptr)
339   Ветка препроцессора — #else
341     Объявляет — TArray<FModuleStatus> ModuleStatuses;
342     Объявляет — TArray<const TCHAR*> ModuleNames;
344     Вызывает FModuleManager::Get().QueryModules(ModuleStatuses)
345     Вызывает ModuleNames.Reserve(ModuleStatuses.Num())
347     Перебор — for (const FModuleStatus& ModuleStatus : ModuleStatuses)
349       Если (ModuleStatus.bIsLoaded)
351         Вызывает ModuleNames.Add(*ModuleStatus.FilePath)
355     Вызывает Agent->EnableModules(ModuleNames.GetData(), ModuleNames.Num(), lpp::LPP_MODULES_OPTION_ALL_IMPORT_MODULES, nullptr, nullptr)
356     Вызывает Agent->EnableAutomaticHandlingOfDynamicallyLoadedModules(nullptr, nullptr)
359 Возвращает true
```

<a id="sym-993061"></a>

## FLiveCodingModule::FLiveCodingModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 22 · prototype

```
FLiveCodingModule::FLiveCodingModule()
```

[Разбор связанной реализации](symbols-0994.md#sym-993039)

<a id="sym-993062"></a>

## FLiveCodingModule::~FLiveCodingModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 23 · prototype

```
FLiveCodingModule::~FLiveCodingModule()
```

[Разбор связанной реализации](symbols-0994.md#sym-993040)

<a id="sym-993063"></a>

## FLiveCodingModule::StartupModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 26 · prototype

```
void FLiveCodingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0994.md#sym-993044)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-993064"></a>

## FLiveCodingModule::ShutdownModule

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 27 · prototype

```
void FLiveCodingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0994.md#sym-993045)

<a id="sym-993065"></a>

## FLiveCodingModule::EnableByDefault

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 30 · prototype

```
void FLiveCodingModule::EnableByDefault(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0994.md#sym-993046)

Комментарий исходника

```
ILiveCodingModule implementation
```

<a id="sym-993066"></a>

## FLiveCodingModule::IsEnabledByDefault

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 31 · prototype

```
bool FLiveCodingModule::IsEnabledByDefault() const
```

[Разбор связанной реализации](symbols-0994.md#sym-993047)

<a id="sym-993067"></a>

## FLiveCodingModule::EnableForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 32 · prototype

```
void FLiveCodingModule::EnableForSession(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0994.md#sym-993048)

<a id="sym-993068"></a>

## FLiveCodingModule::IsEnabledForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 33 · prototype

```
bool FLiveCodingModule::IsEnabledForSession() const
```

[Разбор связанной реализации](symbols-0994.md#sym-993049)

<a id="sym-993069"></a>

## FLiveCodingModule::GetEnableErrorText

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 34 · prototype

```
const FText & FLiveCodingModule::GetEnableErrorText() const
```

[Разбор связанной реализации](symbols-0994.md#sym-993050)

<a id="sym-993070"></a>

## FLiveCodingModule::AutomaticallyCompileNewClasses

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 35 · prototype

```
bool FLiveCodingModule::AutomaticallyCompileNewClasses() const
```

[Разбор связанной реализации](symbols-0994.md#sym-993051)

<a id="sym-993071"></a>

## FLiveCodingModule::CanEnableForSession

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 36 · prototype

```
bool FLiveCodingModule::CanEnableForSession() const
```

[Разбор связанной реализации](symbols-0994.md#sym-993052)

<a id="sym-993072"></a>

## FLiveCodingModule::HasStarted

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 37 · prototype

```
bool FLiveCodingModule::HasStarted() const
```

[Разбор связанной реализации](symbols-0994.md#sym-993053)

<a id="sym-993073"></a>

## FLiveCodingModule::ShowConsole

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 38 · prototype

```
void FLiveCodingModule::ShowConsole()
```

[Разбор связанной реализации](symbols-0994.md#sym-993054)

<a id="sym-993074"></a>

## FLiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 39 · prototype

```
void FLiveCodingModule::Compile()
```

[Разбор связанной реализации](symbols-0994.md#sym-993055)

<a id="sym-993075"></a>

## FLiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 40 · prototype

```
bool FLiveCodingModule::Compile(ELiveCodingCompileFlags CompileFlags,ELiveCodingCompileResult * Result)
```

[Разбор связанной реализации](symbols-0994.md#sym-993056)

<a id="sym-993076"></a>

## FLiveCodingModule::IsCompiling

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 41 · prototype

```
bool FLiveCodingModule::IsCompiling() const
```

[Разбор связанной реализации](symbols-0994.md#sym-993057)

<a id="sym-993077"></a>

## FLiveCodingModule::Tick

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 42 · prototype

```
void FLiveCodingModule::Tick()
```

[Разбор связанной реализации](symbols-0994.md#sym-993058)

<a id="sym-993078"></a>

## FLiveCodingModule::GetOnPatchCompleteDelegate

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 43 · prototype

```
FOnPatchCompleteDelegate & FLiveCodingModule::GetOnPatchCompleteDelegate()
```

[Разбор связанной реализации](symbols-0994.md#sym-993059)

<a id="sym-993079"></a>

## FLiveCodingModule::OnHotKeyPressed

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 45 · prototype

```
void FLiveCodingModule::OnHotKeyPressed(uint32 BrokerPid)
```

[Разбор связанной реализации](symbols-0994.md#sym-993043)

<a id="sym-993080"></a>

## FLiveCodingModule::CreateAgent

Source/Developer/Windows/LiveCoding/Private/LiveCodingModule2.h, строка 47 · prototype

```
bool FLiveCodingModule::CreateAgent()
```

[Разбор связанной реализации](symbols-0994.md#sym-993060)

<a id="sym-993081"></a>

## ULiveCodingSettings::ULiveCodingSettings

Source/Developer/Windows/LiveCoding/Private/LiveCodingSettings.cpp, строка 8 · function

```
ULiveCodingSettings::ULiveCodingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–24

```
8 Инициализирует — : Super(ObjectInitializer)
10 Объявляет — FProperty* EngineModulesProperty = StaticClass()->FindPropertyByName("bPreloadEngineModules");
11 Вызывает check(EngineModulesProperty != nullptr)
13 Объявляет — FProperty* EnginePluginModulesProperty = StaticClass()->FindPropertyByName("bPreloadEnginePluginModules");
14 Вызывает check(EnginePluginModulesProperty != nullptr)
16 Если (FApp::IsEngineInstalled())
18   Вызывает EngineModulesProperty->ClearPropertyFlags(CPF_Edit)
19   Вызывает EnginePluginModulesProperty->ClearPropertyFlags(CPF_Edit)
22 Записывает в bPreloadProjectModules значение true
23 Записывает в bPreloadProjectPluginModules значение true
```

<a id="sym-993082"></a>

## ULiveCodingSettings::ULiveCodingSettings

Source/Developer/Windows/LiveCoding/Private/LiveCodingSettings.h, строка 50 · prototype

```
ULiveCodingSettings::ULiveCodingSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0994.md#sym-993081)

<a id="sym-993083"></a>

## ILiveCodingModule::EnableByDefault

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 38 · prototype

```
void ILiveCodingModule::EnableByDefault(bool bEnabled)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993084"></a>

## ILiveCodingModule::IsEnabledByDefault

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 39 · prototype

```
bool ILiveCodingModule::IsEnabledByDefault() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993085"></a>

## ILiveCodingModule::HasStarted

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 52 · prototype

```
bool ILiveCodingModule::HasStarted() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993086"></a>

## ILiveCodingModule::EnableForSession

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 53 · prototype

```
void ILiveCodingModule::EnableForSession(bool bEnabled)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993087"></a>

## ILiveCodingModule::IsEnabledForSession

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 54 · prototype

```
bool ILiveCodingModule::IsEnabledForSession() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993088"></a>

## ILiveCodingModule::CanEnableForSession

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 55 · prototype

```
bool ILiveCodingModule::CanEnableForSession() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993089"></a>

## ILiveCodingModule::GetEnableErrorText

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 57 · prototype

```
const FText & ILiveCodingModule::GetEnableErrorText() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993090"></a>

## ILiveCodingModule::AutomaticallyCompileNewClasses

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 58 · prototype

```
bool ILiveCodingModule::AutomaticallyCompileNewClasses() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993091"></a>

## ILiveCodingModule::ShowConsole

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 60 · prototype

```
void ILiveCodingModule::ShowConsole()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993092"></a>

## ILiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 61 · prototype

```
void ILiveCodingModule::Compile()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993093"></a>

## ILiveCodingModule::Compile

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 62 · prototype

```
bool ILiveCodingModule::Compile(ELiveCodingCompileFlags CompileFlags,ELiveCodingCompileResult * Result)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993094"></a>

## ILiveCodingModule::IsCompiling

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 63 · prototype

```
bool ILiveCodingModule::IsCompiling() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993095"></a>

## ILiveCodingModule::Tick

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 64 · prototype

```
void ILiveCodingModule::Tick()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993096"></a>

## ILiveCodingModule::DECLARE_MULTICAST_DELEGATE

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 66 · prototype

```
ILiveCodingModule::DECLARE_MULTICAST_DELEGATE(FOnPatchCompleteDelegate)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPatchCompleteDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-993097"></a>

## ILiveCodingModule::GetOnPatchCompleteDelegate

Source/Developer/Windows/LiveCoding/Public/ILiveCodingModule.h, строка 67 · prototype

```
FOnPatchCompleteDelegate & ILiveCodingModule::GetOnPatchCompleteDelegate()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-993098"></a>

## AllocatorStats::AllocatorStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.cpp, строка 18 · function

```
AllocatorStats::AllocatorStats(void)
```

AST · строки 18–22

```
19 Инициализирует — : m_allocationCount(0ull) , m_memorySize(0ull)
21 Пустое тело функции.
```

<a id="sym-993099"></a>

## AllocatorStats::RegisterAllocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.cpp, строка 25 · function

```
void AllocatorStats::RegisterAllocation(size_t size)
```

AST · строки 25–29

```
27 Вызывает ::InterlockedIncrement(&m_allocationCount)
28 Вызывает ::InterlockedAdd64(reinterpret_cast<volatile LONG64*>(&m_memorySize), static_cast<LONG64>(size))
```

<a id="sym-993100"></a>

## AllocatorStats::UnregisterAllocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.cpp, строка 32 · function

```
void AllocatorStats::UnregisterAllocation(size_t size)
```

AST · строки 32–36

```
34 Вызывает ::InterlockedDecrement(&m_allocationCount)
35 Вызывает ::InterlockedAdd64(reinterpret_cast<volatile LONG64*>(&m_memorySize), -static_cast<LONG64>(size))
```

<a id="sym-993101"></a>

## AllocatorStats::Merge

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.cpp, строка 39 · function

```
void AllocatorStats::Merge(const AllocatorStats & stats)
```

AST · строки 39–43

```
41 Вызывает ::InterlockedAdd64(reinterpret_cast<volatile LONG64*>(&m_allocationCount), static_cast<LONG64>(stats.m_allocationCount))
42 Вызывает ::InterlockedAdd64(reinterpret_cast<volatile LONG64*>(&m_memorySize), static_cast<LONG64>(stats.m_memorySize))
```

<a id="sym-993102"></a>

## AllocatorStats::Print

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.cpp, строка 46 · function

```
void AllocatorStats::Print(const char * name) const
```

AST с фрагментами · строки 46–53

```
48 Вызывает LC_LOG_TELEMETRY("Allocator \"%s\"", name)
50 Операция — LC_LOG_INDENT_TELEMETRY
51 Вызывает LC_LOG_TELEMETRY("Allocation count: %" PRId64, m_allocationCount)
52 Вызывает LC_LOG_TELEMETRY("Size: %" PRId64 " (%.3f KB, %.3f MB)", m_memorySize, m_memorySize / 1024.0f, m_memorySize / 1048576.0f)
```

<a id="sym-993103"></a>

## AllocatorStats::GetAllocationCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.cpp, строка 56 · function

```
uint64_t AllocatorStats::GetAllocationCount(void) const
```

AST · строки 56–59

```
58 Возвращает m_allocationCount
```

<a id="sym-993104"></a>

## AllocatorStats::GetMemorySize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.cpp, строка 62 · function

```
uint64_t AllocatorStats::GetMemorySize(void) const
```

AST · строки 62–65

```
64 Возвращает m_memorySize
```

<a id="sym-993105"></a>

## AllocatorStats::AllocatorStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.h, строка 16 · prototype

```
AllocatorStats::AllocatorStats(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993098)

<a id="sym-993106"></a>

## AllocatorStats::RegisterAllocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.h, строка 18 · prototype

```
void AllocatorStats::RegisterAllocation(size_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993099)

<a id="sym-993107"></a>

## AllocatorStats::UnregisterAllocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.h, строка 19 · prototype

```
void AllocatorStats::UnregisterAllocation(size_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993100)

<a id="sym-993108"></a>

## AllocatorStats::Merge

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.h, строка 21 · prototype

```
void AllocatorStats::Merge(const AllocatorStats & stats)
```

[Разбор связанной реализации](symbols-0994.md#sym-993101)

<a id="sym-993109"></a>

## AllocatorStats::Print

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.h, строка 23 · prototype

```
void AllocatorStats::Print(const char * name) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993102)

<a id="sym-993110"></a>

## AllocatorStats::GetAllocationCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.h, строка 25 · prototype

```
uint64_t AllocatorStats::GetAllocationCount(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993103)

<a id="sym-993111"></a>

## AllocatorStats::GetMemorySize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AllocatorStats.h, строка 26 · prototype

```
uint64_t AllocatorStats::GetMemorySize(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993104)

<a id="sym-993112"></a>

## memory::Destruct

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Allocators.h, строка 18 · function

```
void memory::Destruct(T * ptr)
```

AST · строки 18–24

```
20 Если (ptr)
22   Вызывает ptr->~T()
```

<a id="sym-993113"></a>

## memory::Free

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Allocators.h, строка 27 · function

```
void memory::Free(Allocator * allocator,T * ptr,size_t size)
```

Передаёт управление allocator->Free с аргументами ptr, size. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает allocator->Free(ptr, size)
```

<a id="sym-993114"></a>

## memory::Delete

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Allocators.h, строка 33 · function

```
void memory::Delete(Allocator * allocator,T * ptr,size_t size)
```

AST · строки 33–37

```
35 Вызывает Destruct(ptr)
36 Вызывает Free(allocator, ptr, size)
```

<a id="sym-993115"></a>

## __anon8c34b0440111::GenerateDatabasePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 38 · function

```
std::wstring __anon8c34b0440111::GenerateDatabasePath(const symbols::ObjPath & objPath)
```

AST · строки 38–45

```
40 Объявляет — std::wstring path = string::ToWideString(objPath.c_str());
41 Записывает в path значение Filesystem::RemoveExtension(path.c_str()).GetString()
42 Обновляет path операцией += с L".ldb"
44 Возвращает path
```

<a id="sym-993116"></a>

## __anon8c34b0440111::GenerateTimestamp

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 49 · function

```
uint64_t __anon8c34b0440111::GenerateTimestamp(const wchar_t * path)
```

AST · строки 49–53

```
51 Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(path);
52 Возвращает Filesystem::GetLastModificationTime(attributes)
```

<a id="sym-993117"></a>

## __anon8c34b0440111::GenerateDatabaseDependency

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 57 · function

```
Database::Dependency __anon8c34b0440111::GenerateDatabaseDependency(const ImmutableString & path)
```

AST · строки 57–60

```
59 Возвращает Database::Dependency { path.c_str(), GenerateTimestamp(string::ToWideString(path).c_str()) }
```

<a id="sym-993118"></a>

## __anon8c34b0440111::GenerateNormalizedDatabaseDependency

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 64 · function

```
Database::Dependency __anon8c34b0440111::GenerateNormalizedDatabaseDependency(const ImmutableString & path)
```

AST · строки 64–69

```
66 Объявляет — const std::wstring widePath = string::ToWideString(path);
67 Объявляет — const std::wstring normalizedPath = Filesystem::NormalizePath(widePath.c_str()).GetString();
68 Возвращает Database::Dependency { string::ToUtf8String(normalizedPath).c_str(), GenerateTimestamp(normalizedPath.c_str()) }
```

<a id="sym-993119"></a>

## __anon8c34b0440111::IsMainCompilandCpp

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 72 · function

```
bool __anon8c34b0440111::IsMainCompilandCpp(const std::wstring & normalizedDependencySrcPath,const std::wstring & objPath)
```

AST · строки 72–82

```
79 Объявляет — const std::wstring srcFile = string::ToUpper(Filesystem::RemoveExtension(Filesystem::GetFilename(normalizedDependencySrcPath.c_str()).GetString()).GetString());
80 Объявляет — const std::wstring objFile = string::ToUpper(Filesystem::RemoveExtension(Filesystem::GetFilename(objPath.c_str()).GetString()).GetString());
81 Возвращает string::Contains(objFile.c_str(), srcFile.c_str())
```

<a id="sym-993120"></a>

## __anon8c34b0440111::IsCppOrCFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 84 · function

```
bool __anon8c34b0440111::IsCppOrCFile(const std::wstring & normalizedLowercaseFilename)
```

AST · строки 84–98

```
86 Объявляет — const Filesystem::Path filenameExtension = Filesystem::GetExtension(normalizedLowercaseFilename.c_str());
87 Объявляет — const types::vector<std::wstring>& amalgamatedCppFileExtensions = appSettings::GetAmalgamatedCppFileExtensions();
89 Цикл — for (size_t i = 0u; i < amalgamatedCppFileExtensions.size(); ++i)
91   Если (string::Matches(filenameExtension.GetString(), amalgamatedCppFileExtensions[i].c_str()))
93     Возвращает true
97 Возвращает false
```

<a id="sym-993121"></a>

## __anon8c34b0440111::FindNumberOfCppFiles

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 100 · function

```
size_t __anon8c34b0440111::FindNumberOfCppFiles(const types::vector<std::wstring> & includeFiles)
```

AST · строки 100–117

```
102 Объявляет — size_t count = 0u;
104 Объявляет — const size_t fileCount = includeFiles.size();
105 Цикл — for (size_t i = 0u; i < fileCount; ++i)
107   Объявляет — const std::wstring wideFilename = includeFiles[i];
108   Объявляет — const std::wstring lowercaseFilename = string::ToLower(wideFilename);
109   Объявляет — const bool isCppOrCFile = IsCppOrCFile(lowercaseFilename);
110   Если (isCppOrCFile)
112     Операция — ++count
116 Возвращает count
```

<a id="sym-993122"></a>

## __anon8c34b0440111::AddFileDependency

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 119 · function

```
void __anon8c34b0440111::AddFileDependency(symbols::CompilandDB * compilandDb,const ImmutableString & changedSrcFile,const ImmutableString & recompiledObjFile,uint64_t srcFileLastModificationTime,uint64_t moduleLastModificationTime)
```

AST · строки 119–147

```
122 Объявляет — const auto& insertPair = compilandDb->dependencies.emplace(changedSrcFile, nullptr);
123 Объявляет — symbols::Dependency*& dependency = insertPair.first->second;
125 Если (insertPair.second)
128   Записывает в dependency значение LC_NEW(&g_dependencyAllocator, symbols::Dependency)
132   Если (srcFileLastModificationTime > moduleLastModificationTime)
134     Записывает в dependency->lastModification значение moduleLastModificationTime
135     Записывает в dependency->hadInitialChange значение true
137   Иначе
139     Записывает в dependency->lastModification значение srcFileLastModificationTime
140     Записывает в dependency->hadInitialChange значение false
142   Записывает в dependency->parentDirectory значение nullptr
146 Вызывает dependency->objPaths.push_back(recompiledObjFile)
```

<a id="sym-993123"></a>

## serializationToMemory::Write

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 154 · function

```
bool serializationToMemory::Write(const void * buffer,size_t size,GrowingMemoryBlock * dbInMemory)
```

Возвращает результат dbInMemory->Insert с аргументами buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает dbInMemory->Insert(buffer, size)
```

<a id="sym-993124"></a>

## serializationToMemory::Write

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 160 · function

```
bool serializationToMemory::Write(const T & value,GrowingMemoryBlock * dbInMemory)
```

AST · строки 160–163

```
162 Возвращает dbInMemory->Insert(&value, sizeof(T))
```

<a id="sym-993125"></a>

## serializationToMemory::Write

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 165 · function

```
bool serializationToMemory::Write(const ImmutableString & str,GrowingMemoryBlock * dbInMemory)
```

AST · строки 165–180

```
168 Объявляет — const uint32_t lengthWithoutNull = str.GetLength();
169 Если (!Write(lengthWithoutNull, dbInMemory))
171   Возвращает false
174 Если (!Write(str.c_str(), lengthWithoutNull, dbInMemory))
176   Возвращает false
179 Возвращает true
```

<a id="sym-993126"></a>

## serializationToMemory::Write

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 182 · function

```
bool serializationToMemory::Write(const std::string & str,GrowingMemoryBlock * dbInMemory)
```

AST · строки 182–197

```
185 Объявляет — const uint32_t lengthWithoutNull = static_cast<uint32_t>(str.length() * sizeof(char));
186 Если (!Write(lengthWithoutNull, dbInMemory))
188   Возвращает false
191 Если (!Write(str.c_str(), lengthWithoutNull, dbInMemory))
193   Возвращает false
196 Возвращает true
```

<a id="sym-993127"></a>

## serializationToMemory::Write

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 199 · function

```
bool serializationToMemory::Write(const std::wstring & str,GrowingMemoryBlock * dbInMemory)
```

AST · строки 199–214

```
202 Объявляет — const uint32_t lengthWithoutNull = static_cast<uint32_t>(str.length() * sizeof(wchar_t));
203 Если (!Write(lengthWithoutNull, dbInMemory))
205   Возвращает false
208 Если (!Write(str.c_str(), lengthWithoutNull, dbInMemory))
210   Возвращает false
213 Возвращает true
```

<a id="sym-993128"></a>

## serializationToMemory::Write

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 216 · function

```
bool serializationToMemory::Write(const Database::Dependency & dependency,GrowingMemoryBlock * dbInMemory)
```

AST · строки 216–229

```
218 Если (!Write(dependency.filename, dbInMemory))
220   Возвращает false
223 Если (!Write(dependency.timestamp, dbInMemory))
225   Возвращает false
228 Возвращает true
```

<a id="sym-993129"></a>

## serializationFromDisk::Read

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 243 · function

```
bool serializationFromDisk::Read(void * memory,size_t size,ReadBuffer * buffer)
```

AST · строки 243–256

```
246 Если (buffer->leftToRead < size)
248   Возвращает false
251 Вызывает memcpy(memory, buffer->data, size)
252 Записывает в buffer->data значение static_cast<const char*>(buffer->data) + size
253 Обновляет buffer->leftToRead операцией -= с size
255 Возвращает true
```

<a id="sym-993130"></a>

## serializationFromDisk::Read

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 259 · function

```
bool serializationFromDisk::Read(T & value,ReadBuffer * buffer)
```

AST · строки 259–262

```
261 Возвращает Read(&value, sizeof(T), buffer)
```

<a id="sym-993131"></a>

## serializationFromDisk::Read

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 264 · function

```
bool serializationFromDisk::Read(std::string & str,ReadBuffer * buffer)
```

AST · строки 264–276

```
267 Объявляет — uint32_t length = 0u;
268 Если (!Read(length, buffer))
270   Возвращает false
274 Вызывает str.resize(length + 1u, '\0')
275 Возвращает Read(&str[0], length, buffer)
```

<a id="sym-993132"></a>

## serializationFromDisk::Read

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 278 · function

```
bool serializationFromDisk::Read(Database::Dependency & dependency,ReadBuffer * buffer)
```

AST · строки 278–288

```
281 Если (!Read(dependency.filename, buffer))
283   Возвращает false
287 Возвращает Read(dependency.timestamp, buffer)
```

<a id="sym-993133"></a>

## serializationFromDisk::Compare

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 291 · function

```
bool serializationFromDisk::Compare(const void * memory,size_t size,ReadBuffer * buffer)
```

AST · строки 291–309

```
294 Если (buffer->leftToRead < size)
296   Возвращает false
299 Объявляет — const bool identical = (memcmp(memory, buffer->data, size) == 0);
300 Если (!identical)
302   Возвращает false
305 Записывает в buffer->data значение static_cast<const char*>(buffer->data) + size
306 Обновляет buffer->leftToRead операцией -= с size
308 Возвращает true
```

<a id="sym-993134"></a>

## serializationFromDisk::Compare

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 312 · function

```
bool serializationFromDisk::Compare(const T & value,ReadBuffer * buffer)
```

AST · строки 312–315

```
314 Возвращает Compare(&value, sizeof(T), buffer)
```

<a id="sym-993135"></a>

## serializationFromDisk::Compare

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 317 · function

```
bool serializationFromDisk::Compare(const ImmutableString & str,ReadBuffer * buffer)
```

AST · строки 317–328

```
320 Объявляет — const uint32_t length = str.GetLength();
321 Если (!Compare(length, buffer))
323   Возвращает false
327 Возвращает Compare(str.c_str(), length, buffer)
```

<a id="sym-993136"></a>

## serializationFromDisk::Compare

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 330 · function

```
bool serializationFromDisk::Compare(const std::string & str,ReadBuffer * buffer)
```

AST · строки 330–341

```
333 Объявляет — const uint32_t length = static_cast<uint32_t>(str.length() * sizeof(char));
334 Если (!Compare(length, buffer))
336   Возвращает false
340 Возвращает Compare(str.c_str(), length, buffer)
```

<a id="sym-993137"></a>

## serializationFromDisk::Compare

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 343 · function

```
bool serializationFromDisk::Compare(const std::wstring & str,ReadBuffer * buffer)
```

AST · строки 343–354

```
346 Объявляет — const uint32_t length = static_cast<uint32_t>(str.length() * sizeof(wchar_t));
347 Если (!Compare(length, buffer))
349   Возвращает false
353 Возвращает Compare(str.c_str(), length, buffer)
```

<a id="sym-993138"></a>

## serializationFromDisk::Compare

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 356 · function

```
bool serializationFromDisk::Compare(const Database::Dependency & dependency,ReadBuffer * buffer)
```

AST · строки 356–366

```
359 Если (!Compare(dependency.filename, buffer))
361   Возвращает false
365 Возвращает Compare(dependency.timestamp, buffer)
```

<a id="sym-993139"></a>

## amalgamation::IsPartOfAmalgamation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 370 · function

```
bool amalgamation::IsPartOfAmalgamation(const char * normalizedObjPath)
```

Возвращает результат string::Contains с аргументами normalizedObjPath, LPP_AMALGAMATION_PART. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает string::Contains(normalizedObjPath, LPP_AMALGAMATION_PART)
```

<a id="sym-993140"></a>

## amalgamation::IsPartOfAmalgamation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 376 · function

```
bool amalgamation::IsPartOfAmalgamation(const wchar_t * normalizedObjPath)
```

Возвращает результат string::Contains с аргументами normalizedObjPath, LPP_AMALGAMATION_PART_WIDE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает string::Contains(normalizedObjPath, LPP_AMALGAMATION_PART_WIDE)
```

<a id="sym-993141"></a>

## amalgamation::CreateObjPart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 382 · function

```
std::wstring amalgamation::CreateObjPart(const std::wstring & normalizedFilename)
```

AST · строки 382–389

```
384 Объявляет — std::wstring newObjPart(LPP_AMALGAMATION_PART_WIDE);
385 Обновляет newObjPart операцией += с Filesystem::RemoveExtension(Filesystem::GetFilename(normalizedFilename.c_str()).GetString()).GetString()
386 Обновляет newObjPart операцией += с L".obj"
388 Возвращает newObjPart
```

<a id="sym-993142"></a>

## amalgamation::CreateObjPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 392 · function

```
std::wstring amalgamation::CreateObjPath(const std::wstring & normalizedAmalgamatedObjPath,const std::wstring & objPart)
```

AST · строки 392–399

```
394 Объявляет — std::wstring newObjPath(normalizedAmalgamatedObjPath);
395 Записывает в newObjPath значение Filesystem::RemoveExtension(newObjPath.c_str()).GetString()
396 Обновляет newObjPath операцией += с objPart
398 Возвращает newObjPath
```

<a id="sym-993143"></a>

## amalgamation::SplitAmalgamatedCompilands

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 402 · function

```
void amalgamation::SplitAmalgamatedCompilands(unsigned int splitAmalgamatedFilesThreshold,symbols::CompilandDB * compilandDb,symbols::Compiland * compiland,const types::vector<std::wstring> & includeFiles,const wchar_t * diaCompilandPath,const std::wstring & compilandPath,FileAttributeCache & fileCache,bool generateLogs,symbols::TimeStamp moduleLastModificationTime)
```

AST с фрагментами · строки 402–644

```
413 Объявляет — const std::wstring normalizedCompilandPath = Filesystem::NormalizePath(compilandPath.c_str()).GetString();
414 Объявляет — const symbols::ObjPath objPath(string::ToUtf8String(normalizedCompilandPath));
416 Объявляет — const size_t fileCount = includeFiles.size();
418 Объявляет — const bool splitAmalgamatedFiles = (splitAmalgamatedFilesThreshold > 1u);
419 Объявляет — const size_t cppFileCount = splitAmalgamatedFiles ? FindNumberOfCppFiles(includeFiles) : 0u;
425 Объявляет — const bool isPartOfAmalgamation = amalgamation::IsPartOfAmalgamation(compilandPath.c_str());
426 Если ((!splitAmalgamatedFiles) || (isPartOfAmalgamation) || (cppFileCount < splitAmalgamatedFilesThreshold))
428   Вызывает LC_LOG_DEV("Single .cpp file compiland %s", objPath.c_str())
432   Если (splitAmalgamatedFiles)
435     Записывает в compiland->sourceFiles значение new symbols::CompilandSourceFiles
436     Вызывает compiland->sourceFiles->files.reserve(fileCount)
440   Цикл — for (size_t j = 0u; j < fileCount; ++j)
442     Объявляет — const std::wstring& normalizedFilename = includeFiles[j];
444     Если (Filesystem::GetDriveType(normalizedFilename.c_str()) == Filesystem::DriveType::OPTICAL)
446       Вызывает LC_LOG_DEV("Ignoring file %S on optical drive", normalizedFilename.c_str())
448     Иначе
450       Объявляет — const FileAttributeCache::Data& cacheData = fileCache.UpdateCacheData(normalizedFilename);
451       Если (cacheData.exists)
453         Если (generateLogs)
455           Вызывает LC_LOG_DEV("Dependency %S", normalizedFilename.c_str())
458         Объявляет — const ImmutableString& sourceFilePath = string::ToUtf8String(normalizedFilename);
459         Вызывает AddFileDependency(compilandDb, sourceFilePath, objPath, cacheData.lastModificationTime, moduleLastModificationTime)
461         Если (splitAmalgamatedFiles)
463           Вызывает compiland->sourceFiles->files.push_back(sourceFilePath)
466       Иначе
466         Если (generateLogs)
468           Вызывает LC_LOG_DEV("Missing dependency %S", normalizedFilename.c_str())
473   Вызывает compilandDb->compilands.insert(std::make_pair(objPath, compiland))
474   Вызывает compilandDb->compilandNameToObjOnDisk.emplace(string::ToUtf8String(diaCompilandPath), objPath)
476 Иначе
479   Вызывает LC_LOG_DEV("Amalgamated .cpp file compiland %s", objPath.c_str())
484   Записывает в compiland->type значение symbols::Compiland::Type::AMALGAMATION
485   Вызывает compilandDb->compilands.insert(std::make_pair(objPath, compiland))
486   Вызывает compilandDb->compilandNameToObjOnDisk.insert(std::make_pair(string::ToUtf8String(diaCompilandPath), objPath))
489   Цикл — for (size_t j = 0u; j < fileCount; ++j)
491     Объявляет — const std::wstring& normalizedFilename = includeFiles[j];
492     Объявляет — const std::wstring lowercaseFilename = string::ToLower(normalizedFilename);
494     Объявляет — const ImmutableString& sourceFilePath = string::ToUtf8String(normalizedFilename);
496     Если (IsCppOrCFile(normalizedFilename))
498       Если (IsMainCompilandCpp(normalizedFilename, compilandPath))
500         Вызывает LC_LOG_DEV("Main .cpp %S", normalizedFilename.c_str())
502         Если (Filesystem::GetDriveType(normalizedFilename.c_str()) == Filesystem::DriveType::OPTICAL)
504           Если (generateLogs)
506             Вызывает LC_LOG_DEV("Ignoring file %S on optical drive", normalizedFilename.c_str())
509         Иначе
511           Объявляет — const FileAttributeCache::Data& cacheData = fileCache.UpdateCacheData(normalizedFilename);
512           Если (cacheData.exists)
514             Если (generateLogs)
516               Вызывает LC_LOG_DEV("Dependency %S", normalizedFilename.c_str())
519             Вызывает AddFileDependency(compilandDb, sourceFilePath, objPath, cacheData.lastModificationTime, moduleLastModificationTime)
521           Иначе
521             Если (generateLogs)
523               Вызывает LC_LOG_DEV("Missing dependency %S", normalizedFilename.c_str())
527       Иначе
532         Вызывает LC_LOG_DEV("Included .cpp %S", normalizedFilename.c_str())
534         Если (Filesystem::GetDriveType(normalizedFilename.c_str()) == Filesystem::DriveType::OPTICAL)
536           Если (generateLogs)
538             Вызывает LC_LOG_DEV("Ignoring file %S on optical drive", normalizedFilename.c_str())
541         Иначе
543           Объявляет — const FileAttributeCache::Data& cacheData = fileCache.UpdateCacheData(normalizedFilename);
544           Если (cacheData.exists)
546             Если (generateLogs)
548               Вызывает LC_LOG_DEV("Dependency %S", normalizedFilename.c_str())
553             Объявляет — const std::wstring newObjPart = amalgamation::CreateObjPart(Filesystem::NormalizePath(normalizedFilename.c_str()).GetString());
554             Объявляет — const std::wstring newObjPath = amalgamation::CreateObjPath(compilandPath, newObjPart);
555             Объявляет — const std::wstring normalizedNewObjPath = Filesystem::NormalizePath(newObjPath.c_str()).GetString();
557             Вызывает AddFileDependency(compilandDb, sourceFilePath, string::ToUtf8String(normalizedNewObjPath), cacheData.lastModificationTime, moduleLastModificationTime)
565             Объявляет — const std::wstring& newCommandLine = string::Replace(string::ToWideString(compiland->commandLine), L".obj", newObjPart);
567             Объявляет — symbols::Compiland* newCompiland = LC_NEW(&g_compilandAllocator, symbols::Compiland)
569             Операция — string::ToUtf8String(newObjPath), string::ToUtf8String(normalizedFilename), compiland->pdbPath, compiland->compilerPath, string::ToUtf8String(newCommandLine), compiland->workingDirectory, objPath, // .obj of the amalgamation nullptr, // file indices // note that for the purpose of disambiguating symbols in COFF files, // we treat these files as being the amalgamated file. // symbols originally coming from amalgamated files need to have the same // name as symbols from individual files. compiland->uniqueId, symbols::Compiland::Type::PART_OF_AMALGAMATION, // type of file compiland->isPartOfLibrary, // isPartOfLibrary false
589             Вызывает compilandDb->compilands.insert(std::make_pair(string::ToUtf8String(normalizedNewObjPath), newCompiland))
593             Объявляет — const auto& insertPair = compilandDb->amalgamatedCompilands.emplace(objPath, nullptr);
594             Объявляет — symbols::AmalgamatedCompiland*& amalgamatedCompiland = insertPair.first->second;
596             Если (insertPair.second)
599               Записывает в amalgamatedCompiland значение LC_NEW(&g_amalgamatedCompilandAllocator, symbols::AmalgamatedCompiland)
600               Записывает в amalgamatedCompiland->isSplit значение false
604             Вызывает amalgamatedCompiland->singleParts.push_back(string::ToUtf8String(normalizedNewObjPath))
607             Вложенное определение — else if (generateLogs)
614       Операция — else { // this is a header file. add it as regular dependency for the main amalgamated .obj file if (Filesystem::GetDriveType(normalizedFilename.c_str()) == Filesystem::DriveType::OPTICAL) { if (generateLogs) { LC_LOG_DEV("Ignoring file %S on optical drive", normalizedFilename.c_str()); } } else { const FileAttributeCache::Data& cacheData = fileCache.UpdateCacheData(normalizedFilename); if (cacheData.exists) { if (generateLogs) { LC_LOG_DEV("Dependency %S", normalizedFilename.c_str()); } AddFileDependency(compilandDb, sourceFilePath, objPath, cacheData.lastModificationTime, moduleLastModificationTime); } else if (generateLogs) { LC_LOG_DEV("Missing dependency %S", normalizedFilename.c_str()); } } }
```

<a id="sym-993144"></a>

## amalgamation::ReadAndCompareDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 647 · function

```
bool amalgamation::ReadAndCompareDatabase(const symbols::ObjPath & objPath,const std::wstring & compilerPath,const symbols::Compiland * compiland,const std::wstring & additionalCompilerOptions)
```

AST · строки 647–778

```
651 Объявляет — const Filesystem::PathAttributes& objAttributes = Filesystem::GetAttributes(string::ToWideString(objPath).c_str());
652 Если (!Filesystem::DoesExist(objAttributes))
654   Возвращает false
658 Объявляет — const std::wstring databasePath = GenerateDatabasePath(objPath);
659 Объявляет — const Filesystem::PathAttributes& fileAttributes = Filesystem::GetAttributes(databasePath.c_str());
660 Если (!Filesystem::DoesExist(fileAttributes))
662   Возвращает false
665 Объявляет — const uint64_t bytesLeftToRead = Filesystem::GetSize(fileAttributes);
666 Если (bytesLeftToRead == 0u)
668   Вызывает LC_LOG_DEV("Failed to retrieve size of database file %S", databasePath.c_str())
669   Возвращает false
672 Объявляет — Filesystem::MemoryMappedFile* memoryFile = Filesystem::OpenMemoryMappedFile(databasePath.c_str(), Filesystem::OpenMode::READ);
673 Если (!memoryFile)
676   Возвращает false
680 Объявляет — serializationFromDisk::ReadBuffer readBuffer { Filesystem::GetMemoryMappedFileData(memoryFile), bytesLeftToRead };
681 Если (!serializationFromDisk::Compare(Database::MAGIC_NUMBER, &readBuffer))
683   Вызывает LC_LOG_DEV("Wrong magic number in database file %S", databasePath.c_str())
685   Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
686   Возвращает false
689 Если (!serializationFromDisk::Compare(Database::VERSION, &readBuffer))
691   Вызывает LC_LOG_DEV("Version has changed in database file %S", databasePath.c_str())
693   Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
694   Возвращает false
697 Если (!serializationFromDisk::Compare(compilerPath, &readBuffer))
699   Вызывает LC_LOG_DEV("Compiler path has changed in database file %S", databasePath.c_str())
701   Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
702   Возвращает false
705 Если (!serializationFromDisk::Compare(GenerateTimestamp(compilerPath.c_str()), &readBuffer))
707   Вызывает LC_LOG_DEV("Compiler timestamp has changed in database file %S", databasePath.c_str())
709   Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
710   Возвращает false
713 Если (!serializationFromDisk::Compare(compiland->commandLine, &readBuffer))
715   Вызывает LC_LOG_DEV("Compiland compiler options have changed in database file %S", databasePath.c_str())
717   Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
718   Возвращает false
721 Если (!serializationFromDisk::Compare(additionalCompilerOptions, &readBuffer))
723   Вызывает LC_LOG_DEV("Additional compiler options have changed in database file %S", databasePath.c_str())
725   Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
726   Возвращает false
729 Если (!serializationFromDisk::Compare(GenerateNormalizedDatabaseDependency(compiland->srcPath), &readBuffer))
731   Вызывает LC_LOG_DEV("Source file has changed in database file %S", databasePath.c_str())
733   Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
734   Возвращает false
743 Объявляет — uint32_t count = 0u;
744 Если (!serializationFromDisk::Read(count, &readBuffer))
746   Вызывает LC_LOG_DEV("Failed to read dependency count in database file %S", databasePath.c_str())
748   Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
749   Возвращает false
752 Цикл — for (uint32_t i = 0u; i < count; ++i)
754   Объявляет — Database::Dependency dependency = {};
755   Если (!serializationFromDisk::Read(dependency, &readBuffer))
757     Вызывает LC_LOG_DEV("Failed to read dependency in database file %S", databasePath.c_str())
759     Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
760     Возвращает false
764   Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(string::ToWideString(dependency.filename).c_str());
765   Если (Filesystem::GetLastModificationTime(attributes) != dependency.timestamp)
767     Вызывает LC_LOG_DEV("Dependency has changed in database file %S", databasePath.c_str())
769     Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
770     Возвращает false
776 Вызывает Filesystem::CloseMemoryMappedFile(memoryFile)
777 Возвращает true
```

<a id="sym-993145"></a>

## amalgamation::WriteDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 781 · function

```
void amalgamation::WriteDatabase(const symbols::ObjPath & objPath,const std::wstring & compilerPath,const symbols::Compiland * compiland,const std::wstring & additionalCompilerOptions)
```

AST · строки 781–869

```
786 Объявляет — GrowingMemoryBlock dbInMemory(1u * 1024u * 1024u);
787 Если (!serializationToMemory::Write(Database::MAGIC_NUMBER, &dbInMemory))
789   Вызывает LC_LOG_DEV("Failed to serialize database for compiland %s", objPath.c_str())
790   Завершает вызов без значения
793 Если (!serializationToMemory::Write(Database::VERSION, &dbInMemory))
795   Вызывает LC_LOG_DEV("Failed to serialize database for compiland %s", objPath.c_str())
796   Завершает вызов без значения
799 Если (!serializationToMemory::Write(compilerPath, &dbInMemory))
801   Вызывает LC_LOG_DEV("Failed to serialize database for compiland %s", objPath.c_str())
802   Завершает вызов без значения
805 Если (!serializationToMemory::Write(GenerateTimestamp(compilerPath.c_str()), &dbInMemory))
807   Вызывает LC_LOG_DEV("Failed to serialize database for compiland %s", objPath.c_str())
808   Завершает вызов без значения
811 Если (!serializationToMemory::Write(compiland->commandLine, &dbInMemory))
813   Вызывает LC_LOG_DEV("Failed to serialize database for compiland %s", objPath.c_str())
814   Завершает вызов без значения
817 Если (!serializationToMemory::Write(additionalCompilerOptions, &dbInMemory))
819   Вызывает LC_LOG_DEV("Failed to serialize database for compiland %s", objPath.c_str())
820   Завершает вызов без значения
824 Если (!serializationToMemory::Write(GenerateNormalizedDatabaseDependency(compiland->srcPath), &dbInMemory))
826   Вызывает LC_LOG_DEV("Failed to serialize database for compiland %s", objPath.c_str())
827   Завершает вызов без значения
832 Объявляет — const bool hasDependencies = (compiland->sourceFiles != nullptr);
833 Объявляет — const uint32_t count = hasDependencies ? static_cast<uint32_t>(compiland->sourceFiles->files.size()) : 0u;
837 Если (!serializationToMemory::Write(count, &dbInMemory))
839   Вызывает LC_LOG_DEV("Failed to serialize database for compiland %s", objPath.c_str())
840   Завершает вызов без значения
843 Если (hasDependencies)
845   Объявляет — const types::vector<ImmutableString>& sourceFiles = compiland->sourceFiles->files;
846   Цикл — for (uint32_t i = 0u; i < count; ++i)
848     Объявляет — const ImmutableString& sourcePath = sourceFiles[i];
849     Если (!serializationToMemory::Write(GenerateDatabaseDependency(sourcePath), &dbInMemory))
851       Вызывает LC_LOG_DEV("Failed to serialize database for compiland %s", objPath.c_str())
852       Завершает вызов без значения
858 Объявляет — const std::wstring databasePath = GenerateDatabasePath(objPath);
859 Объявляет — std::wstring tempDatabasePath = databasePath;
860 Обновляет tempDatabasePath операцией += с L".tmp"
862 Если (!Filesystem::CreateFileWithData(tempDatabasePath.c_str(), dbInMemory.GetData(), dbInMemory.GetSize()))
864   Вызывает LC_LOG_DEV("Failed to write database for compiland %s", objPath.c_str())
865   Завершает вызов без значения
868 Вызывает Filesystem::Move(tempDatabasePath.c_str(), databasePath.c_str())
```

<a id="sym-993146"></a>

## amalgamation::DeleteDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.cpp, строка 872 · function

```
void amalgamation::DeleteDatabase(const symbols::ObjPath & objPath)
```

AST · строки 872–876

```
874 Объявляет — const std::wstring& databasePath = GenerateDatabasePath(objPath);
875 Вызывает Filesystem::DeleteIfExists(databasePath.c_str())
```

<a id="sym-993147"></a>

## amalgamation::IsPartOfAmalgamation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.h, строка 17 · prototype

```
bool amalgamation::IsPartOfAmalgamation(const char * normalizedObjPath)
```

[Разбор связанной реализации](symbols-0994.md#sym-993139)

<a id="sym-993148"></a>

## amalgamation::IsPartOfAmalgamation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.h, строка 18 · prototype

```
bool amalgamation::IsPartOfAmalgamation(const wchar_t * normalizedObjPath)
```

[Разбор связанной реализации](symbols-0994.md#sym-993140)

<a id="sym-993149"></a>

## amalgamation::CreateObjPart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.h, строка 22 · prototype

```
std::wstring amalgamation::CreateObjPart(const std::wstring & normalizedFilename)
```

[Разбор связанной реализации](symbols-0994.md#sym-993141)

Комментарий исходника

```
creates part of the .obj file for .cpp files that are part of an amalgamation, e.g.
turns C:\AbsoluteDir\SourceFile.cpp into .lpp_part.SourceFile.obj
```

<a id="sym-993150"></a>

## amalgamation::CreateObjPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.h, строка 26 · prototype

```
std::wstring amalgamation::CreateObjPath(const std::wstring & normalizedAmalgamatedObjPath,const std::wstring & objPart)
```

[Разбор связанной реализации](symbols-0994.md#sym-993142)

Комментарий исходника

```
creates a full .obj path for single .obj files that are part of an amalgamation, e.g.
turns C:\AbsoluteDir\Amalgamated.obj into C:\AbsoluteDir\Amalgamated.lpp_part.SourceFile.obj
```

<a id="sym-993151"></a>

## amalgamation::SplitAmalgamatedCompilands

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.h, строка 29 · prototype

```
void amalgamation::SplitAmalgamatedCompilands(unsigned int splitAmalgamatedFilesThreshold,symbols::CompilandDB * compilandDb,symbols::Compiland * compiland,const types::vector<std::wstring> & includeFiles,const wchar_t * diaCompilandPath,const std::wstring & compilandPath,FileAttributeCache & fileCache,bool generateLogs,symbols::TimeStamp moduleLastModificationTime)
```

[Разбор связанной реализации](symbols-0994.md#sym-993143)

<a id="sym-993152"></a>

## amalgamation::ReadAndCompareDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.h, строка 44 · prototype

```
bool amalgamation::ReadAndCompareDatabase(const symbols::ObjPath & objPath,const std::wstring & compilerPath,const symbols::Compiland * compiland,const std::wstring & additionalCompilerOptions)
```

[Разбор связанной реализации](symbols-0994.md#sym-993144)

Комментарий исходника

```
reads a database from disk and compares it against the compiland's data.
returns true if the database was read correctly and no change was detected.
```

<a id="sym-993153"></a>

## amalgamation::WriteDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.h, строка 47 · prototype

```
void amalgamation::WriteDatabase(const symbols::ObjPath & objPath,const std::wstring & compilerPath,const symbols::Compiland * compiland,const std::wstring & additionalCompilerOptions)
```

[Разбор связанной реализации](symbols-0994.md#sym-993145)

Комментарий исходника

```
writes a compiland's dependency database to disk
```

<a id="sym-993154"></a>

## amalgamation::DeleteDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Amalgamation.h, строка 50 · prototype

```
void amalgamation::DeleteDatabase(const symbols::ObjPath & objPath)
```

[Разбор связанной реализации](symbols-0994.md#sym-993146)

Комментарий исходника

```
deletes a compiland's dependency database from disk
```

<a id="sym-993155"></a>

## __anon6765aa6b0111::DeterminePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 47 · function

```
std::wstring __anon6765aa6b0111::DeterminePath(const SettingString * setting,const wchar_t * const type,const wchar_t * const vs2017Path,const wchar_t * const vs2015AndEarlierPath,const wchar_t * exeName)
```

AST · строки 47–119

```
50 Объявляет — std::wstring path;
51 Объявляет — const bool isRelativePath = Filesystem::IsRelativePath(setting->GetValue());
52 Если (isRelativePath)
54   Записывает в path значение Filesystem::GetDirectory(Process::Current::GetImagePath().GetString()).GetString()
55   Обновляет path операцией += с L"\\"
56   Обновляет path операцией += с setting->GetValue()
58 Иначе
60   Записывает в path значение setting->GetValue()
63 Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(path.c_str());
64 Если (!Filesystem::DoesExist(attributes))
66   Если (path.length() != 0u)
68     Вызывает LC_ERROR_USER("Cannot determine %S at path %S", type, path.c_str())
70   Возвращает path
73 Если (!Filesystem::IsDirectory(attributes))
77   Возвращает path
81 Объявляет — const types::vector<Filesystem::Path>& files = Filesystem::EnumerateFiles(path.c_str());
84 Объявляет — const size_t count = files.size();
85 Цикл — for (size_t i = 0u; i < count; ++i)
87   Объявляет — Filesystem::Path originalPath;
88   Записывает в originalPath значение path.c_str()
89   Обновляет originalPath операцией += с L"\\"
90   Обновляет originalPath операцией += с files[i]
92   Объявляет — const Filesystem::Path lowerCaseFilename = originalPath.ToLower();
93   Если (string::Contains(lowerCaseFilename.GetString(), vs2017Path))
97     Объявляет — const Filesystem::Path filenameOnly = Filesystem::GetFilename(lowerCaseFilename.GetString());
98     Если (string::Matches(filenameOnly.GetString(), exeName))
100       Вызывает LC_SUCCESS_USER("Found %S at path %S", type, originalPath.GetString())
101       Возвращает std::wstring(originalPath.GetString())
104   Иначе
104     Если (string::Contains(lowerCaseFilename.GetString(), vs2015AndEarlierPath))
108       Объявляет — const Filesystem::Path filenameOnly = Filesystem::GetFilename(lowerCaseFilename.GetString());
109       Если (string::Matches(filenameOnly.GetString(), exeName))
111         Вызывает LC_SUCCESS_USER("Found %S at path %S", type, originalPath.GetString())
112         Возвращает std::wstring(originalPath.GetString())
117 Вызывает LC_ERROR_USER("Could not find %S while recursing directory %S", exeName, path.c_str())
118 Возвращает path
```

<a id="sym-993156"></a>

## __anon6765aa6b0111::ApplySetting

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 123 · function

```
SettingType * __anon6765aa6b0111::ApplySetting(SettingType * settings[],unsigned int settingsCount,const char * const settingName,T value)
```

AST · строки 123–145

```
125 Объявляет — const std::wstring wideSettingName(string::ToWideString(settingName));
127 Цикл — for (unsigned int i = 0u; i < settingsCount; ++i)
129   Объявляет — const wchar_t* name = settings[i]->GetName();
130   Если (string::Matches(name, wideSettingName.c_str()))
133     Вызывает settings[i]->SetValue(value)
140     Возвращает settings[i]
144 Возвращает nullptr
```

<a id="sym-993157"></a>

## appSettings::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 149 · function

```
void appSettings::Startup(const wchar_t * group)
```

AST · строки 149–522

```
152 Вызывает ::SHCreateDirectoryExW(NULL, GetLppDirectory().c_str(), NULL)
153 Вызывает ::SHCreateDirectoryExW(NULL, GetSymbolsDirectory().c_str(), NULL)
155 Записывает в g_initialWindowMode значение new SettingInt ( group, L"initial_window_mode", L"Initial window mode", L"Specifies how Live++ is launched", SW_SHOWNORMAL )
164 Записывает в g_initialWindowModeProxy значение new SettingIntProxy(g_initialWindowMode)
165 Вызывает (*g_initialWindowModeProxy) .AddMapping(L"Normal", SW_SHOWNORMAL) .AddMapping(L"Minimized", SW_SHOWMINIMIZED) .AddMapping(L"Maximized", SW_SHOWMAXIMIZED)
170 Записывает в g_showFullPathInTitle значение new SettingBool ( group, L"show_full_path_in_title", L"Show full path in title", L"Specifies whether the full path will be shown in the window title", false )
179 Записывает в g_showPathFirstInTitle значение new SettingBool ( group, L"show_path_first_in_title", L"Show path first in title", L"Specifies whether the path will be shown first in the window title", false )
188 Записывает в g_receiveFocusOnRecompile значение new SettingInt ( group, L"receive_focus_on_recompile", L"Receive focus on re-compile", L"Specifies when Live++ should receive focus", FocusOnRecompile::ON_SHORTCUT )
197 Записывает в g_receiveFocusOnRecompileProxy значение new SettingIntProxy(g_receiveFocusOnRecompile)
198 Вызывает (*g_receiveFocusOnRecompileProxy) .AddMapping(L"On error", FocusOnRecompile::ON_ERROR) .AddMapping(L"On success", FocusOnRecompile::ON_SUCCESS) .AddMapping(L"On shortcut", FocusOnRecompile::ON_SHORTCUT) .AddMapping(L"Never", FocusOnRecompile::NEVER)
204 Записывает в g_showNotificationOnRecompile значение new SettingBool ( group, L"show_notification_on_recompile", L"Show notifications on re-compile", L"Specifies whether Live++ shows notifications when compiling", true )
213 Записывает в g_clearLogOnRecompile значение new SettingBool ( group, L"clear_log_on_recompile", L"Clear log on re-compile", L"Specifies whether Live++ clears the log when compiling", false )
222 Записывает в g_minimizeOnClose значение new SettingBool ( group, L"minimize_to_tray_on_close", L"Minimize to tray on close", L"Specifies whether Live++ should be minimized into the system tray when being closed", false )
231 Записывает в g_keepTrayIcon значение new SettingBool ( group, L"keep_system_tray_icon", L"Keep system tray icon", L"Specifies whether the Live++ icon should stay in the system tray", false )
240 Записывает в g_playSoundOnSuccess значение new SettingString ( group, L"sound_on_success", L"Play sound on success", L"Specifies a .WAV to play on successful re-compiles", L"" )
249 Записывает в g_playSoundOnError значение new SettingString ( group, L"sound_on_error", L"Play sound on error", L"Specifies a .WAV to play on failed re-compiles", L"" )
258 Записывает в g_compileShortcut значение new SettingShortcut ( group, L"compile_shortcut", L"Compile shortcut", L"Shortcut that triggers a re-compile", 0x37A // Ctrl+Alt+F11 )
267 Записывает в g_prewarmTimeout значение new SettingInt ( group, L"prewarm_timeout", L"Prewarm timeout", L"Timeout in milliseconds when prewarming compiler/linker environments", 10000 )
276 Записывает в g_showUndecoratedNames значение new SettingBool ( group, L"show_undecorated_symbol_names", L"Show undecorated symbol names", L"Specifies whether output will show undecorated symbol names", false )
285 Записывает в g_showTimestamps значение new SettingBool ( group, L"show_timestamps", L"Show timestamps", L"Specifies whether output will show timestamps", false )
294 Записывает в g_wordWrapOutput значение new SettingBool ( group, L"enable_word_wrap_output", L"Enable word wrap for output", L"Specifies whether output will be word-wrapped", false )
303 Записывает в g_enableDevLog значение new SettingBool ( group, L"enable_dev_output", L"Enable Dev output", L"Specifies whether development logs will be generated", false )
312 Записывает в g_enableTelemetryLog значение new SettingBool ( group, L"enable_telemetry_output", L"Enable Telemetry output", L"Specifies whether telemetry logs will be generated", false )
321 Записывает в g_enableDevLogCompilands значение new SettingBool ( group, L"enable_dev_compiland_output", L"Enable Dev compiland output", L"Specifies whether dev logs for compiland info will be generated", false )
330 Записывает в g_compilerPath значение new SettingString ( group, L"override_compiler_path", L"Override compiler path", L"Overrides the compiler path found in the PDB", L"" )
339 Записывает в g_useCompilerOverrideAsFallback значение new SettingBool ( group, L"override_compiler_path_as_fallback", L"Override compiler path only as fallback", L"Specifies whether Live++ uses the override compiler path only as fallback", false )
348 Записывает в g_useCompilerEnvironment значение new SettingBool ( group, L"use_compiler_environment", L"Use compiler environment", L"Specifies whether Live++ tries to find and use the compiler environment", true )
357 Записывает в g_compilerOptions значение new SettingString ( group, L"additional_compiler_options", L"Additional compiler options", L"Additional compiler options passed to the compiler when creating a patch", L"" )
366 Записывает в g_compilerForcePchPdbs значение new SettingBool ( group, L"compiler_force_pch_pdbs", L"Force use of PCH PDBs", L"Forces Live++ to make each translation unit use the same PDB as the corresponding precompiled header when re-compiling", false )
375 Записывает в g_linkerPath значение new SettingString ( group, L"override_linker_path", L"Override linker path", L"Overrides the linker path found in the PDB", L"" )
384 Записывает в g_useLinkerOverrideAsFallback значение new SettingBool ( group, L"override_linker_path_as_fallback", L"Override linker path only as fallback", L"Specifies whether Live++ uses the override linker path only as fallback", false )
393 Записывает в g_useLinkerEnvironment значение new SettingBool ( group, L"use_linker_environment", L"Use linker environment", L"Specifies whether Live++ tries to find and use the linker environment", true )
402 Записывает в g_linkerOptions значение new SettingString ( group, L"additional_linker_options", L"Additional linker options", L"Additional linker options passed to the linker when creating a patch", L"" )
411 Записывает в g_continuousCompilationEnabled значение new SettingBool ( group, L"continuous_compilation_enabled", L"Enable continuous compilation", L"Specifies whether continuous compilation is enabled", false )
420 Записывает в g_continuousCompilationPath значение new SettingString ( group, L"continuous_compilation_path", L"Directory to watch", L"Directory to watch for changes when using continuous compilation", L"" )
429 Записывает в g_continuousCompilationTimeout значение new SettingInt ( group, L"continuous_compilation_timeout", L"Timeout (ms)", L"Timeout in milliseconds used when waiting for changes", 100 )
438 Записывает в g_virtualDriveLetter значение new SettingString ( group, L"virtual_drive_letter", L"Virtual drive letter", L"Drive letter of the virtual drive to use, e.g. Z:", L"" )
447 Записывает в g_virtualDrivePath значение new SettingString ( group, L"virtual_drive_path", L"Virtual drive path", L"Path to map to the virtual drive, e.g. C:\\MyPath", L"" )
456 Записывает в g_installCompiledPatchesMultiProcess значение new SettingBool ( group, L"install_compiled_patches_multi_process", L"Install compiled patches", L"Specifies whether compiled patches are installed into launched processes belonging to an existing process group", // BEGIN EPIC MOD - changing default for restart functionality true // END EPIC MOD )
467 Записывает в g_amalgamationSplitIntoSingleParts значение new SettingBool ( group, L"amalgamation_split_into_single_parts", L"Split into single parts", L"Specifies whether amalgamated/unity files are automatically split into single files", // BEGIN EPIC MOD true // END EPIC MOD )
478 Записывает в g_amalgamationSplitMinCppCount значение new SettingInt ( group, L"amalgamation_split_min_cpp_count", L"Split threshold", L"Minimum number of .cpp files that must be included in an amalgamated/unity file before it is split", 3 )
487 Записывает в g_amalgamationCppFileExtensions значение new SettingString ( group, L"amalgamation_cpp_file_extensions", L"C/C++ file extensions", L"File extensions treated as C/C++ files when splitting amalgamated/unity files", L".cpp;.c;.cc;.c++;.cp;.cxx" )
496 Записывает в g_ue4EnableNatVisSupport значение new SettingBool ( group, L"ue4_enable_natvis_support", L"Enable NatVis support", L"Specifies whether NatVis visualizers are supported by linking with a special helper library", false )
505 Записывает в g_fastBuildDatabasePath значение new SettingString ( group, L"fastbuild_database_path", L"FASTBuild database path", L"Path to the FASTBuild database to gather dependencies from", L"" )
514 Записывает в g_fastBuildDllName значение new SettingString ( group, L"fastbuild_dll_name", L"FASTBuild DLL name", L"Name of the DLL used to load FASTBuild databases", L"LPP_FASTBuild_1_01.dll" )
```

<a id="sym-993158"></a>

## appSettings::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 525 · function

```
void appSettings::Shutdown(void)
```

AST · строки 525–578

```
527 Операция — delete g_initialWindowMode
528 Операция — delete g_initialWindowModeProxy
529 Операция — delete g_showFullPathInTitle
530 Операция — delete g_showPathFirstInTitle
532 Операция — delete g_receiveFocusOnRecompile
533 Операция — delete g_receiveFocusOnRecompileProxy
534 Операция — delete g_showNotificationOnRecompile
535 Операция — delete g_clearLogOnRecompile
536 Операция — delete g_minimizeOnClose
537 Операция — delete g_keepTrayIcon
538 Операция — delete g_playSoundOnSuccess
539 Операция — delete g_playSoundOnError
540 Операция — delete g_compileShortcut
541 Операция — delete g_prewarmTimeout
543 Операция — delete g_showUndecoratedNames
544 Операция — delete g_showTimestamps
545 Операция — delete g_wordWrapOutput
546 Операция — delete g_enableDevLog
547 Операция — delete g_enableTelemetryLog
548 Операция — delete g_enableDevLogCompilands
550 Операция — delete g_compilerPath
551 Операция — delete g_useCompilerOverrideAsFallback
552 Операция — delete g_useCompilerEnvironment
553 Операция — delete g_compilerOptions
554 Операция — delete g_compilerForcePchPdbs
556 Операция — delete g_linkerPath
557 Операция — delete g_useLinkerOverrideAsFallback
558 Операция — delete g_useLinkerEnvironment
559 Операция — delete g_linkerOptions
561 Операция — delete g_continuousCompilationEnabled
562 Операция — delete g_continuousCompilationPath
563 Операция — delete g_continuousCompilationTimeout
565 Операция — delete g_virtualDriveLetter
566 Операция — delete g_virtualDrivePath
568 Операция — delete g_installCompiledPatchesMultiProcess
570 Операция — delete g_amalgamationSplitIntoSingleParts
571 Операция — delete g_amalgamationSplitMinCppCount
572 Операция — delete g_amalgamationCppFileExtensions
574 Операция — delete g_ue4EnableNatVisSupport
576 Операция — delete g_fastBuildDatabasePath
577 Операция — delete g_fastBuildDllName
```

<a id="sym-993159"></a>

## appSettings::GetLppDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 581 · function

```
std::wstring appSettings::GetLppDirectory(void)
```

AST · строки 581–592

```
583 Объявляет — wchar_t* knownPath = nullptr;
584 Вызывает ::SHGetKnownFolderPath(FOLDERID_LocalAppData, 0u, NULL, &knownPath)
586 Объявляет — std::wstring directory(knownPath);
587 Обновляет directory операцией += с L"\\Live++"
589 Вызывает ::CoTaskMemFree(knownPath)
591 Возвращает directory
```

<a id="sym-993160"></a>

## appSettings::GetSymbolsDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 595 · function

```
std::wstring appSettings::GetSymbolsDirectory(void)
```

AST · строки 595–601

```
597 Объявляет — std::wstring directory(GetLppDirectory());
598 Обновляет directory операцией += с L"\\Symbols"
600 Возвращает directory
```

<a id="sym-993161"></a>

## appSettings::GetUserSettingsPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 604 · function

```
std::wstring appSettings::GetUserSettingsPath(void)
```

AST · строки 604–616

```
607 Объявляет — std::wstring iniPath(GetLppDirectory());
609 Ветка препроцессора — #if LC_64_BIT
610   Обновляет iniPath операцией += с L"\\LPP_x64.ini"
611   Ветка препроцессора — #else
612     Обновляет iniPath операцией += с L"\\LPP_x86.ini"
615 Возвращает Filesystem::NormalizePath(iniPath.c_str()).GetString()
```

<a id="sym-993162"></a>

## appSettings::GetProjectSettingsPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 619 · function

```
std::wstring appSettings::GetProjectSettingsPath(void)
```

AST · строки 619–632

```
622 Объявляет — const std::wstring& imagePath = Process::Current::GetImagePath().GetString();
623 Объявляет — std::wstring iniPath(Filesystem::GetDirectory(imagePath.c_str()).GetString());
625 Ветка препроцессора — #if LC_64_BIT
626   Обновляет iniPath операцией += с L"\\LPP_x64.ini"
627   Ветка препроцессора — #else
628     Обновляет iniPath операцией += с L"\\LPP_x86.ini"
631 Возвращает Filesystem::NormalizePath(iniPath.c_str()).GetString()
```

<a id="sym-993163"></a>

## appSettings::GetCompilerPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 635 · function

```
std::wstring appSettings::GetCompilerPath(void)
```

AST · строки 635–638

```
637 Возвращает g_cachedCompilerPath
```

<a id="sym-993164"></a>

## appSettings::GetLinkerPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 641 · function

```
std::wstring appSettings::GetLinkerPath(void)
```

AST · строки 641–644

```
643 Возвращает g_cachedLinkerPath
```

<a id="sym-993165"></a>

## appSettings::GetAmalgamatedCppFileExtensions

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 647 · function

```
const types::vector<std::wstring> & appSettings::GetAmalgamatedCppFileExtensions(void)
```

Границы Ctags · строки 647–650

```
649 Возвращает g_cachedAmalgamatedCppFileExtensions
```

<a id="sym-993166"></a>

## appSettings::UpdateCompilerPathCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 653 · function

```
void appSettings::UpdateCompilerPathCache(void)
```

AST · строки 653–656

```
655 Записывает в g_cachedCompilerPath значение DeterminePath(g_compilerPath, L"compiler", VS2017_COMPILER_PATH, VS2015_AND_EARLIER_COMPILER_PATH, COMPILER_EXE)
```

<a id="sym-993167"></a>

## appSettings::UpdateLinkerPathCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 659 · function

```
void appSettings::UpdateLinkerPathCache(void)
```

AST · строки 659–662

```
661 Записывает в g_cachedLinkerPath значение DeterminePath(g_linkerPath, L"linker", VS2017_LINKER_PATH, VS2015_AND_EARLIER_LINKER_PATH, LINKER_EXE)
```

<a id="sym-993168"></a>

## appSettings::UpdatePathCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 665 · function

```
void appSettings::UpdatePathCache(void)
```

AST · строки 665–669

```
667 Вызывает UpdateCompilerPathCache()
668 Вызывает UpdateLinkerPathCache()
```

<a id="sym-993169"></a>

## appSettings::UpdateAmalgamatedCppFileExtensions

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 672 · function

```
void appSettings::UpdateAmalgamatedCppFileExtensions(void)
```

AST · строки 672–690

```
674 Вызывает g_cachedAmalgamatedCppFileExtensions.clear()
675 Вызывает g_cachedAmalgamatedCppFileExtensions.reserve(16u)
677 Объявляет — const wchar_t DELIMITER = L';';
678 Объявляет — const std::wstring extensions = g_amalgamationCppFileExtensions->GetValue();
679 Объявляет — size_t start = extensions.find_first_not_of(DELIMITER);
680 Объявляет — size_t end = start;
682 Цикл с условием — while (start != std::string::npos)
686   Записывает в end значение extensions.find(DELIMITER, start)
687   Вызывает g_cachedAmalgamatedCppFileExtensions.push_back(extensions.substr(start, end - start))
688   Записывает в start значение extensions.find_first_not_of(DELIMITER, end)
```

<a id="sym-993170"></a>

## appSettings::ApplySettingBool

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 693 · function

```
void appSettings::ApplySettingBool(const char * const settingName,bool value)
```

AST · строки 693–726

```
695 Объявляет — const unsigned int COUNT = 21u;
696 Объявляет — SettingBool* settings[COUNT] = { g_showFullPathInTitle, g_showPathFirstInTitle, g_showNotificationOnRecompile, g_clearLogOnRecompile, g_minimizeOnClose, g_keepTrayIcon, g_showUndecoratedNames, g_showTimestamps, g_wordWrapOutput, g_enableDevLog, g_enableTelemetryLog, g_enableDevLogCompilands, g_useCompilerOverrideAsFallback, g_useCompilerEnvironment, g_compilerForcePchPdbs, g_useLinkerOverrideAsFallback, g_useLinkerEnvironment, g_continuousCompilationEnabled, g_installCompiledPatchesMultiProcess, g_amalgamationSplitIntoSingleParts, g_ue4EnableNatVisSupport };
721 Объявляет — const SettingBool* setting = ApplySetting(settings, COUNT, settingName, value);
722 Если (!setting)
724   Вызывает LC_ERROR_USER("Cannot apply value for bool setting %s", settingName)
```

<a id="sym-993171"></a>

## appSettings::ApplySettingInt

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 729 · function

```
void appSettings::ApplySettingInt(const char * const settingName,int value)
```

AST · строки 729–768

```
733 Объявляет — const unsigned int COUNT = 5u;
734 Объявляет — SettingInt* settings[COUNT] = { g_initialWindowMode, g_receiveFocusOnRecompile, g_continuousCompilationTimeout, g_prewarmTimeout, g_amalgamationSplitMinCppCount };
743 Объявляет — const SettingInt* setting = ApplySetting(settings, COUNT, settingName, value);
744 Если (setting)
746   Завершает вызов без значения
752 Объявляет — const std::wstring wideSettingName(string::ToWideString(settingName));
753 Объявляет — const wchar_t* name = g_compileShortcut->GetName();
754 Если (string::Matches(name, wideSettingName.c_str()))
757   Вызывает g_compileShortcut->SetValue(value)
763   Завершает вызов без значения
767 Вызывает LC_ERROR_USER("Cannot apply value for int setting %s", settingName)
```

<a id="sym-993172"></a>

## appSettings::ApplySettingString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.cpp, строка 771 · function

```
void appSettings::ApplySettingString(const char * const settingName,const wchar_t * const value)
```

AST · строки 771–852

```
775 Объявляет — const unsigned int COUNT = 12u;
776 Объявляет — SettingString* settings[COUNT] = { g_playSoundOnSuccess, g_playSoundOnError, g_compilerPath, g_compilerOptions, g_linkerPath, g_linkerOptions, g_continuousCompilationPath, g_virtualDriveLetter, g_virtualDrivePath, g_amalgamationCppFileExtensions, g_fastBuildDatabasePath, g_fastBuildDllName };
793 Если (strcmp(settingName, "Vfs") == 0)
795   Объявляет — const wchar_t* semi = wcschr(value, ';');
796   Объявляет — Filesystem::Path virtualPath(value, semi - value);
797   Вызывает Filesystem::AddVfsEntry(virtualPath.GetString(), semi + 1)
798   Завершает вызов без значения
802 Объявляет — const SettingString* setting = ApplySetting(settings, COUNT, settingName, value);
803 Если (setting)
806   Если (setting == g_compilerPath)
808     Вызывает UpdateCompilerPathCache()
810   Иначе
810     Если (setting == g_linkerPath)
812       Вызывает UpdateLinkerPathCache()
816     Иначе
816       Если (setting == g_amalgamationCppFileExtensions)
818         Вызывает UpdateAmalgamatedCppFileExtensions()
821   Завершает вызов без значения
827 Объявляет — const unsigned int COUNT = 2u;
828 Объявляет — SettingIntProxy* settings[COUNT] = { g_initialWindowModeProxy, g_receiveFocusOnRecompileProxy };
834 Цикл — for (unsigned int i = 0u; i < COUNT; ++i)
836   Объявляет — const int mappedValue = settings[i]->MapStringToInt(value);
837   Если (mappedValue != -1)
840     Вызывает settings[i]->GetSetting()->SetValue(mappedValue)
846     Завершает вызов без значения
851 Вызывает LC_ERROR_USER("Cannot apply value for string setting %s", settingName)
```

<a id="sym-993173"></a>

## appSettings::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 26 · prototype

```
void appSettings::Startup(const wchar_t * group)
```

[Разбор связанной реализации](symbols-0994.md#sym-993157)

<a id="sym-993174"></a>

## appSettings::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 27 · prototype

```
void appSettings::Shutdown(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993158)

<a id="sym-993175"></a>

## appSettings::GetLppDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 30 · prototype

```
std::wstring appSettings::GetLppDirectory(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993159)

Комментарий исходника

```
returns a directory where Live++-related files are saved, e.g. %LocalAppData%\Live++
```

<a id="sym-993176"></a>

## appSettings::GetSymbolsDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 33 · prototype

```
std::wstring appSettings::GetSymbolsDirectory(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993160)

Комментарий исходника

```
returns a path where symbols can be stored
```

<a id="sym-993177"></a>

## appSettings::GetUserSettingsPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 36 · prototype

```
std::wstring appSettings::GetUserSettingsPath(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993161)

Комментарий исходника

```
returns a path where user settings can be stored
```

<a id="sym-993178"></a>

## appSettings::GetProjectSettingsPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 39 · prototype

```
std::wstring appSettings::GetProjectSettingsPath(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993162)

Комментарий исходника

```
returns a path where project settings can be stored
```

<a id="sym-993179"></a>

## appSettings::GetCompilerPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 42 · prototype

```
std::wstring appSettings::GetCompilerPath(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993163)

Комментарий исходника

```
returns the overridden compiler path
```

<a id="sym-993180"></a>

## appSettings::GetLinkerPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 45 · prototype

```
std::wstring appSettings::GetLinkerPath(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993164)

Комментарий исходника

```
returns the overridden linker path
```

<a id="sym-993181"></a>

## appSettings::GetAmalgamatedCppFileExtensions

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 48 · prototype

```
const types::vector<std::wstring> & appSettings::GetAmalgamatedCppFileExtensions(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993165)

Комментарий исходника

```
returns an array of file extensions to treat as C++ files when splitting amalgamated files
```

<a id="sym-993182"></a>

## appSettings::UpdateCompilerPathCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 50 · prototype

```
void appSettings::UpdateCompilerPathCache(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993166)

<a id="sym-993183"></a>

## appSettings::UpdateLinkerPathCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 51 · prototype

```
void appSettings::UpdateLinkerPathCache(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993167)

<a id="sym-993184"></a>

## appSettings::UpdatePathCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 52 · prototype

```
void appSettings::UpdatePathCache(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993168)

<a id="sym-993185"></a>

## appSettings::UpdateAmalgamatedCppFileExtensions

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 54 · prototype

```
void appSettings::UpdateAmalgamatedCppFileExtensions(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993169)

<a id="sym-993186"></a>

## appSettings::ApplySettingBool

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 57 · prototype

```
void appSettings::ApplySettingBool(const char * const settingName,bool value)
```

[Разбор связанной реализации](symbols-0994.md#sym-993170)

Комментарий исходника

```
apply a new value to any of the boolean settings
```

<a id="sym-993187"></a>

## appSettings::ApplySettingInt

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 60 · prototype

```
void appSettings::ApplySettingInt(const char * const settingName,int value)
```

[Разбор связанной реализации](symbols-0994.md#sym-993171)

Комментарий исходника

```
apply a new value to any of the int settings
```

<a id="sym-993188"></a>

## appSettings::ApplySettingString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_AppSettings.h, строка 63 · prototype

```
void appSettings::ApplySettingString(const char * const settingName,const wchar_t * const value)
```

[Разбор связанной реализации](symbols-0994.md#sym-993172)

Комментарий исходника

```
apply a new value to any of the string settings
```

<a id="sym-993189"></a>

## __anon739695970111::MakeSizedInstructionWithOffset

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.cpp, строка 86 · function

```
Assembler::SizedInstruction<INSTRUCTION_SIZE> __anon739695970111::MakeSizedInstructionWithOffset(const Opcode & opcode,Offset offset)
```

AST · строки 86–96

```
88 Объявляет — Assembler::SizedInstruction<INSTRUCTION_SIZE> instruction;
89 Вызывает memcpy(instruction.machineCode, opcode, sizeof(Opcode))
92 Объявляет — const Offset offsetRelativeToNextInstruction = static_cast<Offset>(offset - INSTRUCTION_SIZE);
93 Вызывает memcpy(instruction.machineCode + sizeof(Opcode), &offsetRelativeToNextInstruction, sizeof(Offset))
95 Возвращает instruction
```

<a id="sym-993190"></a>

## Assembler::MakeNOP

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.cpp, строка 100 · function

```
Assembler::Instruction Assembler::MakeNOP(uint8_t size)
```

AST · строки 100–111

```
102 Вызывает LC_ASSERT(size != 0u, "Invalid NOP length.")
103 Вызывает LC_ASSERT(size <= Instruction::MAXIMUM_LENGTH, "Exceeded maximum length of instruction.")
105 Объявляет — Instruction instruction;
106 Записывает в instruction.size значение size
108 Вызывает memcpy(instruction.machineCode, SIZE_TO_NOP_OPCODE[size], size)
110 Возвращает instruction
```

<a id="sym-993191"></a>

## Assembler::MakeRET

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.cpp, строка 114 · function

```
Assembler::SizedInstruction<Assembler::InstructionSize::RET> Assembler::MakeRET(void)
```

AST · строки 114–120

```
116 Объявляет — Assembler::SizedInstruction<Assembler::InstructionSize::RET> instruction;
117 Вызывает memcpy(instruction.machineCode, Opcode::RET, sizeof(Opcode::RET))
119 Возвращает instruction
```

<a id="sym-993192"></a>

## Assembler::MakeJMP8Relative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.cpp, строка 123 · function

```
Assembler::SizedInstruction<Assembler::InstructionSize::JMP_REL8> Assembler::MakeJMP8Relative(int8_t displacement)
```

Возвращает результат MakeSizedInstructionWithOffset с аргументами Opcode::JMP_REL8, displacement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает MakeSizedInstructionWithOffset(Opcode::JMP_REL8, displacement)
```

<a id="sym-993193"></a>

## Assembler::MakeJMP32Relative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.cpp, строка 129 · function

```
Assembler::SizedInstruction<Assembler::InstructionSize::JMP_REL32> Assembler::MakeJMP32Relative(int32_t displacement)
```

Возвращает результат MakeSizedInstructionWithOffset с аргументами Opcode::JMP_REL32, displacement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает MakeSizedInstructionWithOffset(Opcode::JMP_REL32, displacement)
```

<a id="sym-993194"></a>

## Assembler::MakeJMP32IndirectRIPRelative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.cpp, строка 135 · function

```
Assembler::SizedInstruction<Assembler::InstructionSize::JMP_INDIRECT_RIP32> Assembler::MakeJMP32IndirectRIPRelative(int32_t ripOffset)
```

Возвращает результат MakeSizedInstructionWithOffset с аргументами Opcode::JMP_INDIRECT_RIP32, ripOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает MakeSizedInstructionWithOffset(Opcode::JMP_INDIRECT_RIP32, ripOffset)
```

<a id="sym-993195"></a>

## Assembler::MakeCALL32IndirectRIPRelative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.cpp, строка 141 · function

```
Assembler::SizedInstruction<Assembler::InstructionSize::CALL_INDIRECT_RIP32> Assembler::MakeCALL32IndirectRIPRelative(int32_t ripOffset)
```

Возвращает результат MakeSizedInstructionWithOffset с аргументами Opcode::CALL_INDIRECT_RIP32, ripOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает MakeSizedInstructionWithOffset(Opcode::CALL_INDIRECT_RIP32, ripOffset)
```

<a id="sym-993196"></a>

## Assembler::MakeMOVLoadTCB

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.cpp, строка 147 · function

```
Assembler::SizedInstruction<Assembler::InstructionSize::MOV_RAX_TCB> Assembler::MakeMOVLoadTCB(void)
```

AST · строки 147–153

```
149 Объявляет — Assembler::SizedInstruction<Assembler::InstructionSize::MOV_RAX_TCB> instruction;
150 Вызывает memcpy(instruction.machineCode, Opcode::MOV_RAX_TCB, sizeof(Opcode::MOV_RAX_TCB))
152 Возвращает instruction
```

<a id="sym-993197"></a>

## Assembler::MakeADD32IndirectRIPRelative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.cpp, строка 156 · function

```
Assembler::SizedInstruction<Assembler::InstructionSize::ADD_RAX_INDIRECT_RIP32> Assembler::MakeADD32IndirectRIPRelative(int32_t ripOffset)
```

Возвращает результат MakeSizedInstructionWithOffset с аргументами Opcode::ADD_RAX_INDIRECT_RIP32, ripOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает MakeSizedInstructionWithOffset(Opcode::ADD_RAX_INDIRECT_RIP32, ripOffset)
```

<a id="sym-993198"></a>

## Assembler::MakeNOP

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.h, строка 96 · prototype

```
Instruction Assembler::MakeNOP(uint8_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993190)

Комментарий исходника

```
Generates a NOP instruction of a certain size, making use of multi-byte NOPs.
```

<a id="sym-993199"></a>

## Assembler::MakeRET

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.h, строка 99 · prototype

```
SizedInstruction<InstructionSize::RET> Assembler::MakeRET(void)
```

Комментарий исходника

```
Generates a RET instruction.
```

<a id="sym-993200"></a>

## Assembler::MakeJMP8Relative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.h, строка 102 · prototype

```
SizedInstruction<InstructionSize::JMP_REL8> Assembler::MakeJMP8Relative(int8_t displacement)
```

Комментарий исходника

```
Generates a short jump using an 8-bit displacement.
```

<a id="sym-993201"></a>

## Assembler::MakeJMP32Relative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.h, строка 105 · prototype

```
SizedInstruction<InstructionSize::JMP_REL32> Assembler::MakeJMP32Relative(int32_t displacement)
```

Комментарий исходника

```
Generates a near jump using a 32-bit displacement.
```

<a id="sym-993202"></a>

## Assembler::MakeJMP32IndirectRIPRelative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.h, строка 108 · prototype

```
SizedInstruction<InstructionSize::JMP_INDIRECT_RIP32> Assembler::MakeJMP32IndirectRIPRelative(int32_t ripOffset)
```

Комментарий исходника

```
Generates an indirect RIP-relative near jump using a 32-bit offset.
```

<a id="sym-993203"></a>

## Assembler::MakeCALL32IndirectRIPRelative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.h, строка 111 · prototype

```
SizedInstruction<InstructionSize::CALL_INDIRECT_RIP32> Assembler::MakeCALL32IndirectRIPRelative(int32_t ripOffset)
```

Комментарий исходника

```
Generates an indirect RIP-relative near call using a 32-bit offset.
```

<a id="sym-993204"></a>

## Assembler::MakeMOVLoadTCB

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.h, строка 114 · prototype

```
SizedInstruction<InstructionSize::MOV_RAX_TCB> Assembler::MakeMOVLoadTCB(void)
```

Комментарий исходника

```
Generates a MOV that loads the address of the thread control block into RAX.
```

<a id="sym-993205"></a>

## Assembler::MakeADD32IndirectRIPRelative

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Assembler.h, строка 117 · prototype

```
SizedInstruction<InstructionSize::ADD_RAX_INDIRECT_RIP32> Assembler::MakeADD32IndirectRIPRelative(int32_t ripOffset)
```

Комментарий исходника

```
Generates an indirect RIP-relative ADD using a 32-bit offset.
```

<a id="sym-993206"></a>

## __anon782a72500111::COMMessageFilter::~COMMessageFilter

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 28 · function

```
__anon782a72500111::COMMessageFilter::~COMMessageFilter(void)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-993207"></a>

## __anon782a72500111::COMMessageFilter::QueryInterface

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 30 · function

```
HRESULT STDMETHODCALLTYPE __anon782a72500111::COMMessageFilter::QueryInterface(REFIID riid,_COM_Outptr_ void __RPC_FAR * __RPC_FAR * ppvObject)
```

AST · строки 30–51

```
35 Если (!ppvObject)
37   Возвращает E_INVALIDARG
40 Записывает в *ppvObject значение NULL
41 Если (riid == IID_IUnknown || riid == IID_IMessageFilter)
44   Записывает в *ppvObject значение this
45   Вызывает AddRef()
47   Возвращает NOERROR
50 Возвращает E_NOINTERFACE
```

<a id="sym-993208"></a>

## __anon782a72500111::COMMessageFilter::AddRef

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 53 · function

```
ULONG STDMETHODCALLTYPE __anon782a72500111::COMMessageFilter::AddRef(void)
```

AST · строки 53–57

```
55 Вызывает ::InterlockedIncrement(&m_refCount)
56 Возвращает m_refCount
```

<a id="sym-993209"></a>

## __anon782a72500111::COMMessageFilter::Release

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 59 · function

```
ULONG STDMETHODCALLTYPE __anon782a72500111::COMMessageFilter::Release(void)
```

AST · строки 59–69

```
62 Объявляет — ULONG refCount = ::InterlockedDecrement(&m_refCount);
63 Если (0 == m_refCount)
65   Операция — delete this
68 Возвращает refCount
```

<a id="sym-993210"></a>

## __anon782a72500111::COMMessageFilter::HandleInComingCall

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 72 · function

```
DWORD STDMETHODCALLTYPE __anon782a72500111::COMMessageFilter::HandleInComingCall(_In_ DWORD dwCallType,_In_ HTASK htaskCaller,_In_ DWORD dwTickCount,_In_opt_ LPINTERFACEINFO lpInterfaceInfo)
```

AST · строки 72–88

```
82 Вызывает LC_UNUSED(dwCallType)
83 Вызывает LC_UNUSED(htaskCaller)
84 Вызывает LC_UNUSED(dwTickCount)
85 Вызывает LC_UNUSED(lpInterfaceInfo)
87 Возвращает SERVERCALL_ISHANDLED
```

<a id="sym-993211"></a>

## __anon782a72500111::COMMessageFilter::RetryRejectedCall

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 91 · function

```
DWORD STDMETHODCALLTYPE __anon782a72500111::COMMessageFilter::RetryRejectedCall(_In_ HTASK htaskCallee,_In_ DWORD dwTickCount,_In_ DWORD dwRejectType)
```

AST · строки 91–110

```
99 Вызывает LC_UNUSED(htaskCallee)
100 Вызывает LC_UNUSED(dwTickCount)
102 Если (dwRejectType == SERVERCALL_RETRYLATER)
105   Возвращает 99
109 Возвращает static_cast<DWORD>(-1)
```

<a id="sym-993212"></a>

## __anon782a72500111::COMMessageFilter::MessagePending

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 112 · function

```
DWORD STDMETHODCALLTYPE __anon782a72500111::COMMessageFilter::MessagePending(_In_ HTASK htaskCallee,_In_ DWORD dwTickCount,_In_ DWORD dwPendingType)
```

AST · строки 112–125

```
120 Вызывает LC_UNUSED(htaskCallee)
121 Вызывает LC_UNUSED(dwTickCount)
122 Вызывает LC_UNUSED(dwPendingType)
124 Возвращает PENDINGMSG_WAITDEFPROCESS
```

<a id="sym-993213"></a>

## COMThread::COMThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 133 · function

```
COMThread::COMThread(void)
```

AST · строки 133–142

```
134 Инициализирует — : m_function() , m_functionAvailableEvent(nullptr, Event::Type::AUTO_RESET) , m_functionFinishedExecutingEvent(nullptr, Event::Type::AUTO_RESET) , m_leaveThreadEvent(nullptr, Event::Type::AUTO_RESET) , m_internalThread(nullptr)
141 Записывает в m_internalThread значение Thread::CreateFromMemberFunction("Live++ COM", 65536u, this, &COMThread::ThreadFunction)
```

<a id="sym-993214"></a>

## COMThread::~COMThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 145 · function

```
COMThread::~COMThread(void)
```

AST · строки 145–153

```
148 Вызывает m_leaveThreadEvent.Signal()
149 Вызывает m_functionAvailableEvent.Signal()
151 Вызывает Thread::Join(m_internalThread)
152 Вызывает Thread::Close(m_internalThread)
```

<a id="sym-993215"></a>

## COMThread::ThreadFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.cpp, строка 156 · function

```
Thread::ReturnValue COMThread::ThreadFunction(void)
```

AST · строки 156–194

```
158 Объявляет — const HRESULT result = ::CoInitialize(NULL);
159 Если (result != S_OK)
161   Вызывает LC_ERROR_DEV("Could not initialize COM. Error: 0x%X", result)
164 Цикл — for (;;)
167   Вызывает m_functionAvailableEvent.Wait()
170   Если (m_leaveThreadEvent.TryWait())
172     Вызывает m_functionFinishedExecutingEvent.Signal()
173     Выходит из ближайшего цикла или switch — break;
179   Объявляет — COMMessageFilter* messageFilter = new COMMessageFilter;
180   Объявляет — IMessageFilter* oldFilter = nullptr;
181   Вызывает ::CoRegisterMessageFilter(messageFilter, &oldFilter)
183   Вызывает (*m_function.function)(m_function.context, m_function.returnValueAddr)
185   Вызывает ::CoRegisterMessageFilter(oldFilter, nullptr)
188   Вызывает m_functionFinishedExecutingEvent.Signal()
191 Вызывает ::CoUninitialize()
193 Возвращает Thread::ReturnValue(0u)
```

<a id="sym-993216"></a>

## COMThread::COMThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.h, строка 28 · prototype

```
COMThread::COMThread(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993213)

<a id="sym-993217"></a>

## COMThread::~COMThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.h, строка 29 · prototype

```
COMThread::~COMThread(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993214)

<a id="sym-993218"></a>

## COMThread::CallInThread

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.h, строка 34 · function

```
std::invoke_result_t<F,Args...> COMThread::CallInThread(F ptrToFunction,Args &&...args)
```

AST · строки 34–76

```
38 Операция — typedef std::invoke_result_t<F, Args...> ReturnValue;
45 Объявляет — auto captureLambda = [ptrToFunction, args...]() { return (*ptrToFunction)(args...); };
51 Операция — typedef decltype(captureLambda) CaptureLambdaType;
58 Объявляет — ReturnValue result = {};
59 Записывает в m_function.function значение [](void* captureLambda, void* returnValueAddr) { CaptureLambdaType* realCaptureLambda = static_cast<CaptureLambdaType*>(captureLambda); ReturnValue* realReturnValueAddr = static_cast<ReturnValue*>(returnValueAddr); *realReturnValueAddr = (*realCaptureLambda)(); }
66 Записывает в m_function.context значение &captureLambda
67 Записывает в m_function.returnValueAddr значение &result
70 Вызывает m_functionAvailableEvent.Signal()
73 Вызывает m_functionFinishedExecutingEvent.Wait()
75 Возвращает result
```

<a id="sym-993219"></a>

## COMThread::CallInThread::__anon765ac7750102

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.h, строка 46 · function

```
COMThread::CallInThread::__anon765ac7750102()
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [ptrToFunction, args...]
47 Возвращает (*ptrToFunction)(args...)
```

<a id="sym-993220"></a>

## COMThread::CallInThread::__anon765ac7750202

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.h, строка 60 · function

```
COMThread::CallInThread::__anon765ac7750202(void* captureLambda, void* returnValueAddr)
```

Лямбда AST · строки 60–64

```
59 Захват лямбды — []
61 Объявляет — CaptureLambdaType* realCaptureLambda = static_cast<CaptureLambdaType*>(captureLambda);
62 Объявляет — ReturnValue* realReturnValueAddr = static_cast<ReturnValue*>(returnValueAddr);
63 Записывает в *realReturnValueAddr значение (*realCaptureLambda)()
```

<a id="sym-993221"></a>

## COMThread::ThreadFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_COMThread.h, строка 79 · prototype

```
Thread::ReturnValue COMThread::ThreadFunction(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993215)

<a id="sym-993222"></a>

## ChangeNotification::ChangeNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.cpp, строка 15 · function

```
ChangeNotification::ChangeNotification(void)
```

AST · строки 15–18

```
16 Инициализирует — : m_handle(INVALID_HANDLE_VALUE)
17 Пустое тело функции.
```

<a id="sym-993223"></a>

## ChangeNotification::~ChangeNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.cpp, строка 21 · function

```
ChangeNotification::~ChangeNotification(void)
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Destroy()
```

<a id="sym-993224"></a>

## ChangeNotification::Create

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.cpp, строка 27 · function

```
void ChangeNotification::Create(const wchar_t * path)
```

AST · строки 27–39

```
30 Объявляет — Filesystem::Path temp;
31 Записывает в path значение Filesystem::Devirtualize(path, temp)
32 Записывает в m_handle значение ::FindFirstChangeNotificationW(path, Windows::TRUE, FILE_NOTIFY_CHANGE_LAST_WRITE)
34 Если (m_handle == INVALID_HANDLE_VALUE)
36   Объявляет — const DWORD error = ::GetLastError();
37   Вызывает LC_ERROR_USER("Cannot create change notification for path %S. Error: 0x%X", path, error)
```

<a id="sym-993225"></a>

## ChangeNotification::Destroy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.cpp, строка 42 · function

```
void ChangeNotification::Destroy(void)
```

AST · строки 42–49

```
44 Если (m_handle != INVALID_HANDLE_VALUE)
46   Вызывает ::FindCloseChangeNotification(m_handle)
47   Записывает в m_handle значение INVALID_HANDLE_VALUE
```

<a id="sym-993226"></a>

## ChangeNotification::Check

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.cpp, строка 52 · function

```
bool ChangeNotification::Check(unsigned int timeoutMs)
```

AST · строки 52–72

```
54 Если (m_handle == INVALID_HANDLE_VALUE)
57   Возвращает false
62 Объявляет — bool hasChange = WaitForNotification(0u);
63 Объявляет — const bool hadAtLeastOneChange = hasChange;
65 Цикл с условием — while (hasChange)
67   Вызывает ::FindNextChangeNotification(m_handle)
68   Записывает в hasChange значение WaitForNotification(timeoutMs)
71 Возвращает hadAtLeastOneChange
```

<a id="sym-993227"></a>

## ChangeNotification::CheckOnce

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.cpp, строка 75 · function

```
bool ChangeNotification::CheckOnce(void)
```

AST · строки 75–86

```
77 Если (m_handle == INVALID_HANDLE_VALUE)
80   Возвращает false
84 Объявляет — const bool hasChange = WaitForNotification(0u);
85 Возвращает hasChange
```

<a id="sym-993228"></a>

## ChangeNotification::CheckNext

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.cpp, строка 89 · function

```
void ChangeNotification::CheckNext(unsigned int timeoutMs)
```

AST · строки 89–97

```
91 Объявляет — bool hasChange = true;
92 Цикл с условием — while (hasChange)
94   Вызывает ::FindNextChangeNotification(m_handle)
95   Записывает в hasChange значение WaitForNotification(timeoutMs)
```

<a id="sym-993229"></a>

## ChangeNotification::WaitForNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.cpp, строка 100 · function

```
bool ChangeNotification::WaitForNotification(unsigned int timeoutMs)
```

AST · строки 100–111

```
102 Объявляет — const DWORD waitStatus = ::WaitForSingleObject(m_handle, timeoutMs);
103 Выбор ветви — switch (waitStatus)
105   Ветка WAIT_OBJECT_0
106     Возвращает true
108   Ветка default
109     Возвращает false
```

<a id="sym-993230"></a>

## ChangeNotification::ChangeNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.h, строка 15 · prototype

```
ChangeNotification::ChangeNotification(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993222)

<a id="sym-993231"></a>

## ChangeNotification::~ChangeNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.h, строка 16 · prototype

```
ChangeNotification::~ChangeNotification(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993223)

<a id="sym-993232"></a>

## ChangeNotification::Create

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.h, строка 18 · prototype

```
void ChangeNotification::Create(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993224)

<a id="sym-993233"></a>

## ChangeNotification::Destroy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.h, строка 19 · prototype

```
void ChangeNotification::Destroy(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993225)

<a id="sym-993234"></a>

## ChangeNotification::Check

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.h, строка 21 · prototype

```
bool ChangeNotification::Check(unsigned int timeoutMs)
```

[Разбор связанной реализации](symbols-0994.md#sym-993226)

<a id="sym-993235"></a>

## ChangeNotification::CheckOnce

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.h, строка 22 · prototype

```
bool ChangeNotification::CheckOnce(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993227)

<a id="sym-993236"></a>

## ChangeNotification::CheckNext

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.h, строка 23 · prototype

```
void ChangeNotification::CheckNext(unsigned int timeoutMs)
```

[Разбор связанной реализации](symbols-0994.md#sym-993228)

<a id="sym-993237"></a>

## ChangeNotification::WaitForNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ChangeNotification.h, строка 26 · prototype

```
bool ChangeNotification::WaitForNotification(unsigned int timeoutMs)
```

[Разбор связанной реализации](symbols-0994.md#sym-993229)

<a id="sym-993238"></a>

## CodeCave::CodeCave

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CodeCave.cpp, строка 13 · function

```
CodeCave::CodeCave(Process::Handle processHandle,Process::Id processId,Thread::Id commandThreadId,const void * jumpToSelf)
```

AST · строки 13–21

```
14 Инициализирует — : m_processHandle(processHandle) , m_processId(processId) , m_commandThreadId(commandThreadId) , m_jumpToSelf(jumpToSelf) , m_perThreadData()
20 Вызывает m_perThreadData.reserve(128u)
```

<a id="sym-993239"></a>

## CodeCave::Install

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CodeCave.cpp, строка 24 · function

```
void CodeCave::Install(void)
```

AST · строки 24–61

```
26 Вызывает Process::Suspend(m_processHandle)
29 Объявляет — const std::vector<Thread::Id>& threadIds = Process::EnumerateThreads(m_processId);
31 Объявляет — const size_t threadCount = threadIds.size();
32 Вызывает m_perThreadData.resize(threadCount)
38 Цикл — for (size_t i = 0u; i < threadCount; ++i)
40   Объявляет — const Thread::Id id = threadIds[i];
41   Записывает в m_perThreadData[i].id значение id
43   Если (id == m_commandThreadId)
46     Переходит к следующей итерации — continue;
49   Объявляет — Thread::Handle threadHandle = Thread::Open(id);
50   Объявляет — Thread::Context context = Thread::GetContext(threadHandle);
51   Записывает в m_perThreadData[i].priority значение Thread::GetPriority(threadHandle)
52   Записывает в m_perThreadData[i].originalIp значение Thread::ReadInstructionPointer(&context)
53   Вызывает Thread::SetPriority(threadHandle, THREAD_PRIORITY_IDLE)
54   Вызывает Thread::WriteInstructionPointer(&context, m_jumpToSelf)
55   Вызывает Thread::SetContext(threadHandle, &context)
56   Вызывает Thread::Close(threadHandle)
60 Вызывает Process::Resume(m_processHandle)
```

<a id="sym-993240"></a>

## CodeCave::Uninstall

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CodeCave.cpp, строка 64 · function

```
void CodeCave::Uninstall(void)
```

AST · строки 64–96

```
66 Вызывает Process::Suspend(m_processHandle)
69 Объявляет — const size_t threadCount = m_perThreadData.size();
70 Цикл — for (size_t i = 0u; i < threadCount; ++i)
72   Объявляет — const Thread::Id id = m_perThreadData[i].id;
73   Если (id == m_commandThreadId)
76     Переходит к следующей итерации — continue;
79   Объявляет — Thread::Handle threadHandle = Thread::Open(id);
80   Объявляет — Thread::Context context = Thread::GetContext(threadHandle);
81   Объявляет — const void* currentIp = Thread::ReadInstructionPointer(&context);
86   Если (currentIp == m_jumpToSelf)
88     Вызывает Thread::SetPriority(threadHandle, m_perThreadData[i].priority)
89     Вызывает Thread::WriteInstructionPointer(&context, m_perThreadData[i].originalIp)
90     Вызывает Thread::SetContext(threadHandle, &context)
92   Вызывает Thread::Close(threadHandle)
95 Вызывает Process::Resume(m_processHandle)
```

<a id="sym-993241"></a>

## CodeCave::CodeCave

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CodeCave.h, строка 22 · prototype

```
CodeCave::CodeCave(Process::Handle processHandle,Process::Id processId,Thread::Id commandThreadId,const void * jumpToSelf)
```

[Разбор связанной реализации](symbols-0994.md#sym-993238)

Комментарий исходника

```
the jump-to-self code needs to be available in the address space of the given process
```

<a id="sym-993242"></a>

## CodeCave::Install

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CodeCave.h, строка 24 · prototype

```
void CodeCave::Install(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993239)

<a id="sym-993243"></a>

## CodeCave::Uninstall

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CodeCave.h, строка 25 · prototype

```
void CodeCave::Uninstall(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993240)

<a id="sym-993244"></a>

## coff::OpenObj

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 40 · function

```
ObjFile * coff::OpenObj(const wchar_t * filename)
```

AST · строки 40–52

```
43 Объявляет — Filesystem::Path temp;
44 Записывает в filename значение Filesystem::Devirtualize(filename, temp)
47 Объявляет — ObjFile* objFile = LC_NEW(&g_objFileAllocator, ObjFile);
48 Записывает в objFile->filename значение string::ToUtf8String(filename)
49 Записывает в objFile->memoryFile значение Filesystem::OpenMemoryMappedFile(filename, Filesystem::OpenMode::READ, true)
51 Возвращает objFile
```

<a id="sym-993245"></a>

## coff::CloseObj

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 55 · function

```
void coff::CloseObj(ObjFile * & objFile)
```

AST · строки 55–61

```
57 Вызывает Filesystem::CloseMemoryMappedFile(objFile->memoryFile)
59 Вызывает LC_DELETE(&g_objFileAllocator, objFile, sizeof(ObjFile))
60 Записывает в objFile значение nullptr
```

<a id="sym-993246"></a>

## coff::FindSymbolShortNameLength

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 64 · function

```
size_t coff::FindSymbolShortNameLength(const char * shortName)
```

AST · строки 64–74

```
66 Объявляет — size_t length = 0u;
67 Цикл с условием — while ((shortName[length] != '\0') && (length < 8u))
70   Операция — ++length
73 Возвращает length
```

<a id="sym-993247"></a>

## coff::GetSymbolShortName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 77 · function

```
ImmutableString coff::GetSymbolShortName(const BYTE * shortName)
```

AST · строки 77–81

```
79 Объявляет — const char* str = reinterpret_cast<const char*>(shortName);
80 Возвращает ImmutableString(str, FindSymbolShortNameLength(str))
```

<a id="sym-993248"></a>

## coff::DisambiguateStaticSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 84 · function

```
ImmutableString coff::DisambiguateStaticSymbolName(const char * name,size_t nameLength,uint32_t uniqueCoffId,uint16_t uniqueCounter)
```

AST · строки 84–138

```
89 Объявляет — const size_t frontLength = nameLength;
90 Объявляет — const size_t uniqueIdLength = 8u;
92 Объявляет — const bool needsCounter = (uniqueCounter != 0u);
93 Объявляет — const size_t length = needsCounter ? frontLength + 1u + uniqueIdLength + 1u + 4u // unlikely case, add a unique counter to the name of the symbol : frontLength + 1u + uniqueIdLength + 1u;
97 Объявляет — char* temp = static_cast<char*>(_alloca(length));
98 Объявляет — char* finalName = temp;
100 Вызывает memcpy(temp, name, frontLength)
101 Если (needsCounter)
103   Записывает в temp[frontLength + 0u] значение "0123456789ABCDEF"[(uniqueCounter >> 12u) & 0x0F]
104   Записывает в temp[frontLength + 1u] значение "0123456789ABCDEF"[(uniqueCounter >> 8u) & 0x0F]
105   Записывает в temp[frontLength + 2u] значение "0123456789ABCDEF"[(uniqueCounter >> 4u) & 0x0F]
106   Записывает в temp[frontLength + 3u] значение "0123456789ABCDEF"[(uniqueCounter >> 0u) & 0x0F]
107   Обновляет temp операцией += с 4u
110 Записывает в temp[frontLength] значение COFF_SUFFIX
113 Объявляет — bool wasValueWritten = false;
114 Обновляет temp операцией += с frontLength + 1u
115 Цикл — for (unsigned int i = 0u; i < 8u; ++i)
117   Объявляет — const uint32_t shift = (7u - i) * 4u;
118   Объявляет — const uint32_t index = (uniqueCoffId >> shift) & 0x0F;
123   Если (wasValueWritten)
125     Операция — ++temp
127   Записывает в *temp значение "0123456789ABCDEF"[index]
129   Если (index != 0u)
131     Записывает в wasValueWritten значение true
135 Записывает в temp[1] значение '\0'
137 Возвращает ImmutableString(finalName)
```

<a id="sym-993249"></a>

## coff::GetSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 142 · function

```
ImmutableString coff::GetSymbolName(const char * stringTable,const T * symbol)
```

AST · строки 142–161

```
151 Если (symbol->N.Name.Short != 0)
154   Возвращает GetSymbolShortName(symbol->N.ShortName)
156 Иначе
159   Возвращает ImmutableString(stringTable + symbol->N.Name.Long)
```

<a id="sym-993250"></a>

## coff::GetSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 165 · function

```
ImmutableString coff::GetSymbolName(const char * stringTable,const T * symbol,uint32_t uniqueId,uint16_t uniqueCounter)
```

AST · строки 165–201

```
179 Объявляет — const bool isStatic = (symbol->StorageClass == IMAGE_SYM_CLASS_STATIC);
180 Если (symbol->N.Name.Short != 0)
183   Если (isStatic)
185     Объявляет — const char* str = reinterpret_cast<const char*>(symbol->N.ShortName);
186     Возвращает DisambiguateStaticSymbolName(str, FindSymbolShortNameLength(str), uniqueId, uniqueCounter)
188   Иначе
190     Возвращает GetSymbolShortName(symbol->N.ShortName)
193 Иначе
196   Объявляет — const char* str = stringTable + symbol->N.Name.Long;
197   Возвращает isStatic ? DisambiguateStaticSymbolName(str, strlen(str), uniqueId, uniqueCounter) : ImmutableString(str)
```

<a id="sym-993251"></a>

## coff::GetSectionName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 204 · function

```
ImmutableString coff::GetSectionName(const char * stringTable,const IMAGE_SECTION_HEADER * section)
```

AST · строки 204–230

```
215 Если (section->Name[0] == '/')
218   Объявляет — unsigned int offset = 0;
219   Объявляет — const int convertedCount = sscanf_s(reinterpret_cast<const char*>(&section->Name[1]), "%u", &offset);
220   Если (convertedCount > 0)
222     Возвращает ImmutableString(stringTable + offset)
229 Возвращает GetSymbolShortName(section->Name)
```

<a id="sym-993252"></a>

## coff::SortSymbolByAscendingRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 233 · function

```
bool coff::SortSymbolByAscendingRVA(const Symbol * lhs,const Symbol * rhs)
```

Результат определяет оператор < для левого операнда lhs->rva и правого операнда rhs->rva.

AST · строки 233–236

```
235 Возвращает lhs->rva < rhs->rva
```

<a id="sym-993253"></a>

## coff::DetermineDataSymbolType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 240 · function

```
coff::SymbolType::Enum coff::DetermineDataSymbolType(const T * symbol)
```

AST · строки 240–255

```
242 Вызывает LC_ASSERT(!coffDetail::IsFunctionSymbol(symbol), "Symbol must be a data symbol")
244 Если (symbol->StorageClass == IMAGE_SYM_CLASS_EXTERNAL)
246   Возвращает coff::SymbolType::EXTERNAL_DATA
249 Если ((symbol->StorageClass == IMAGE_SYM_CLASS_STATIC) || (symbol->Value == 0u))
251   Возвращает coff::SymbolType::STATIC_DATA
254 Возвращает coff::SymbolType::UNKNOWN_DATA
```

<a id="sym-993254"></a>

## coff::DetermineFunctionSymbolType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 259 · function

```
coff::SymbolType::Enum coff::DetermineFunctionSymbolType(const T * symbol)
```

AST · строки 259–274

```
261 Вызывает LC_ASSERT(coffDetail::IsFunctionSymbol(symbol), "Symbol must be a function symbol")
263 Если (symbol->StorageClass == IMAGE_SYM_CLASS_EXTERNAL)
265   Возвращает coff::SymbolType::EXTERNAL_FUNCTION
268 Если (symbol->StorageClass == IMAGE_SYM_CLASS_STATIC)
270   Возвращает coff::SymbolType::STATIC_FUNCTION
273 Возвращает coff::SymbolType::UNKNOWN_FUNCTION
```

<a id="sym-993255"></a>

## coff::DetermineSymbolType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 278 · function

```
coff::SymbolType::Enum coff::DetermineSymbolType(const T * symbol)
```

AST · строки 278–281

```
280 Возвращает coffDetail::IsFunctionSymbol(symbol) ? DetermineFunctionSymbolType(symbol) : DetermineDataSymbolType(symbol)
```

<a id="sym-993256"></a>

## coff::ReadRaw

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 285 · function

```
RawCoffType * coff::ReadRaw(ObjFile * file,uint32_t uniqueId)
```

AST · строки 285–463

```
287 Операция — using CoffHeader = typename coffDetail::CoffType::TypeMap<Type>::HeaderType;
288 Операция — using CoffSymbol = typename coffDetail::CoffType::TypeMap<Type>::SymbolType;
289 Операция — using CoffAuxSymbol = typename coffDetail::CoffType::TypeMap<Type>::AuxSymbolType;
291 Объявляет — RawCoffType* rawCoff = new RawCoffType;
292 Записывает в rawCoff->size значение Filesystem::GetMemoryMappedSize(file->memoryFile)
293 Записывает в rawCoff->type значение RawCoffType::TYPE
295 Объявляет — const void* objFileBase = Filesystem::GetMemoryMappedFileData(file->memoryFile);
298 Объявляет — const CoffHeader* rawCoffHeader = pointer::As<const CoffHeader*>(objFileBase);
299 Записывает в rawCoff->header значение *rawCoffHeader
302 Объявляет — const IMAGE_SECTION_HEADER* rawSectionHeaders = coffDetail::GetSectionHeader<CoffHeader>(objFileBase);
303 Объявляет — const uint32_t sectionCount = coffDetail::GetNumberOfSections<CoffHeader>(objFileBase);
304 Вызывает rawCoff->sections.reserve(sectionCount)
305 Цикл — for (uint32_t i = 0u; i < sectionCount; ++i)
307   Объявляет — const IMAGE_SECTION_HEADER* rawSection = rawSectionHeaders + i;
309   Объявляет — RawSection section;
313   Записывает в section.header значение *rawSection
317   Если (rawSection->PointerToRawData != 0u)
320     Объявляет — const DWORD rawDataSize = rawSection->SizeOfRawData;
321     Записывает в section.data значение LC_ALLOC(&g_rawCoffAllocator, rawDataSize, 8u)
322     Вызывает memcpy(section.data, pointer::Offset<const void*>(objFileBase, rawSection->PointerToRawData), rawDataSize)
327   Объявляет — const IMAGE_RELOCATION* rawRelocations = pointer::Offset<const IMAGE_RELOCATION*>(objFileBase, rawSection->PointerToRelocations);
328   Объявляет — const size_t count = coffDetail::GetRelocationCount(objFileBase, rawSection);
331   Объявляет — const size_t startRelocation = (count > 0xFFFFu) ? 1u : 0u;
332   Вызывает section.relocations.reserve(count - startRelocation)
333   Цикл — for (size_t j = 0u; j < count - startRelocation; ++j)
335     Вызывает section.relocations.push_back(rawRelocations[j + startRelocation])
341   Объявляет — const IMAGE_LINENUMBER* rawLineNumbers = pointer::Offset<const IMAGE_LINENUMBER*>(objFileBase, rawSection->PointerToLinenumbers);
342   Объявляет — const size_t count = rawSection->NumberOfLinenumbers;
343   Вызывает section.lineNumbers.reserve(count)
344   Цикл — for (size_t j = 0u; j < count; ++j)
346     Вызывает section.lineNumbers.push_back(rawLineNumbers[j])
350   Вызывает rawCoff->sections.emplace_back(std::move(section))
354 Объявляет — const void* rawSymbolTable = coffDetail::GetSymbolTable<CoffHeader>(objFileBase);
355 Объявляет — const uint32_t symbolCount = coffDetail::GetNumberOfSymbols<CoffHeader>(objFileBase);
356 Вызывает rawCoff->symbols.reserve(symbolCount)
357 Цикл — for (uint32_t i = 0u; i < symbolCount; ++i)
359   Объявляет — const CoffSymbol* rawSymbol = coffDetail::GetSymbol<CoffSymbol>(rawSymbolTable, i);
360   Вызывает rawCoff->symbols.push_back(*rawSymbol)
364 Объявляет — const char* rawStringTable = coffDetail::GetStringTable<CoffSymbol>(rawSymbolTable, symbolCount);
367 Записывает в rawCoff->rawStringTable.size значение *pointer::As<const uint32_t*>(rawStringTable)
368 Записывает в rawCoff->rawStringTable.data значение static_cast<char*>(LC_ALLOC(&g_rawCoffAllocator, rawCoff->rawStringTable.size, 8u))
369 Вызывает memcpy(rawCoff->rawStringTable.data, rawStringTable, rawCoff->rawStringTable.size)
373 Вызывает rawCoff->stringTable.resize(symbolCount)
375 Объявляет — types::StringMap<uint16_t> uniqueStaticDataSymbols;
376 Вызывает uniqueStaticDataSymbols.reserve(16u)
378 Цикл — for (uint32_t i = 0u; i < symbolCount; ++i)
380   Объявляет — const CoffSymbol* symbol = coffDetail::GetSymbol<CoffSymbol>(rawSymbolTable, i);
382   Если (coffDetail::IsAbsoluteSymbol(symbol))
384     Переходит к следующей итерации — continue;
386   Иначе
386     Если (coffDetail::IsDebugSymbol(symbol))
388       Переходит к следующей итерации — continue;
390     Иначе
390       Если (coffDetail::IsSectionSymbol(symbol))
392         Переходит к следующей итерации — continue;
395   Объявляет — const SymbolType::Enum type = DetermineSymbolType(symbol);
396   Записывает в rawCoff->stringTable[i] значение GetSymbolName(rawStringTable, symbol, uniqueId, 0u)
397   Объявляет — const ImmutableString& name = rawCoff->stringTable[i];
399   Если (type == SymbolType::STATIC_DATA)
402     Объявляет — auto insertIterator = uniqueStaticDataSymbols.emplace(name, static_cast<uint16_t>(0u));
403     Если (insertIterator.second == false)
411       Операция — ++insertIterator.first->second
412       Записывает в rawCoff->stringTable[i] значение GetSymbolName(rawStringTable, symbol, uniqueId, insertIterator.first->second)
420 Цикл — for (uint32_t i = 0u; i < symbolCount; ++i)
422   Объявляет — const CoffSymbol* symbol = coffDetail::GetSymbol<CoffSymbol>(rawSymbolTable, i);
425   Если (coffDetail::IsAbsoluteSymbol(symbol))
428   Иначе
428     Если (coffDetail::IsDebugSymbol(symbol))
431     Иначе
431       Если (coffDetail::IsUndefinedSymbol(symbol))
434       Иначе
434         Если (coffDetail::IsSectionSymbol(symbol))
437           Объявляет — const uint32_t symbolSectionIndex = coffDetail::GetSectionIndex(symbol);
438           Объявляет — RawSection& section = rawCoff->sections[symbolSectionIndex];
439           Если (coffDetail::IsComdatSection(&section.header))
443             Если (symbol->NumberOfAuxSymbols == 1u)
445               Объявляет — const CoffAuxSymbol* auxSymbol = coffDetail::GetSymbol<CoffAuxSymbol>(rawSymbolTable, i + 1u);
446               Объявляет — const uint8_t selection = auxSymbol->Section.Selection;
447               Если (selection == IMAGE_COMDAT_SELECT_ASSOCIATIVE)
449                 Объявляет — const uint32_t associatedSectionIndex = coffDetail::GetAssociatedComdatSectionIndex<CoffAuxSymbol>(auxSymbol);
450                 Вызывает rawCoff->associatedComdatSections[associatedSectionIndex].push_back(symbolSectionIndex)
452               Иначе
452                 Если (selection == IMAGE_COMDAT_SELECT_ANY)
454                   Записывает в section.isSelectAnyComdat значение true
462 Возвращает rawCoff
```

<a id="sym-993257"></a>

## coff::ReadRaw

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 466 · function

```
RawCoff * coff::ReadRaw(ObjFile * file,uint32_t uniqueId)
```

AST · строки 466–479

```
468 Объявляет — const coffDetail::CoffType::Enum type = coffDetail::GetCoffType(Filesystem::GetMemoryMappedFileData(file->memoryFile));
469 Если (type == coffDetail::CoffType::COFF)
471   Возвращает ReadRaw<RawCoffRegular, coffDetail::CoffType::COFF>(file, uniqueId)
473 Иначе
473   Если (type == coffDetail::CoffType::BIGOBJ)
475     Возвращает ReadRaw<RawCoffBigObj, coffDetail::CoffType::BIGOBJ>(file, uniqueId)
478 Возвращает nullptr
```

<a id="sym-993258"></a>

## coff::WriteRaw

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 483 · function

```
void coff::WriteRaw(const wchar_t * filename,const RawCoffType * rawCoff,SymbolRemovalStrategy::Enum removalStrategy)
```

AST с фрагментами · строки 483–639

```
485 Операция — using CoffHeader = typename coffDetail::CoffType::TypeMap<Type>::HeaderType;
486 Операция — using CoffSymbol = typename coffDetail::CoffType::TypeMap<Type>::SymbolType;
503 Объявляет — memoryStream::Writer outputData(static_cast<size_t>(rawCoff->size));
504 Объявляет — CoffHeader coffHeader(rawCoff->header);
507 Операция — typedef decltype(CoffHeader::NumberOfSections) SectionCountType;
508 Записывает в coffHeader.NumberOfSections значение static_cast<SectionCountType>(rawCoff->sections.size())
510 Записывает в coffHeader.NumberOfSymbols значение static_cast<DWORD>(rawCoff->symbols.size())
511 Записывает в coffHeader.PointerToSymbolTable значение static_cast<DWORD>(sizeof(CoffHeader) + rawCoff->sections.size() * sizeof(IMAGE_SECTION_HEADER))
513 Вызывает outputData.Write(coffHeader)
514 Объявляет — const size_t baseOffset = sizeof(CoffHeader) + rawCoff->sections.size() * sizeof(IMAGE_SECTION_HEADER) + rawCoff->symbols.size() * sizeof(CoffSymbol) + rawCoff->rawStringTable.size;
520 Объявляет — size_t fileOffset = baseOffset;
521 Цикл — for (size_t i = 0u; i < rawCoff->sections.size(); ++i)
523   Объявляет — const RawSection& section(rawCoff->sections[i]);
524   Объявляет — IMAGE_SECTION_HEADER sectionHeader(rawCoff->sections[i].header);
525   Если (sectionHeader.PointerToRawData != 0u)
528     Записывает в sectionHeader.PointerToRawData значение static_cast<DWORD>(fileOffset)
529     Обновляет fileOffset операцией += с sectionHeader.SizeOfRawData
532   Если (section.relocations.size() == 0u)
534     Записывает в sectionHeader.PointerToRelocations значение 0u
535     Записывает в sectionHeader.NumberOfRelocations значение 0u
537   Иначе
539     Записывает в sectionHeader.PointerToRelocations значение static_cast<DWORD>(fileOffset)
541     Объявляет — size_t relocationCount = section.relocations.size();
542     Если (relocationCount >= 0xFFFFu)
546       Записывает в sectionHeader.NumberOfRelocations значение 0xFFFFu
547       Обновляет sectionHeader.Characteristics операцией |= с IMAGE_SCN_LNK_NRELOC_OVFL
548       Операция — ++relocationCount
550     Иначе
552       Записывает в sectionHeader.NumberOfRelocations значение static_cast<WORD>(relocationCount)
555     Обновляет fileOffset операцией += с relocationCount * sizeof(IMAGE_RELOCATION)
558   Если (section.lineNumbers.size() == 0u)
560     Записывает в sectionHeader.PointerToLinenumbers значение 0u
562   Иначе
564     Записывает в sectionHeader.PointerToLinenumbers значение static_cast<DWORD>(fileOffset)
565     Обновляет fileOffset операцией += с section.lineNumbers.size() * sizeof(IMAGE_LINENUMBER)
567   Записывает в sectionHeader.NumberOfLinenumbers значение static_cast<WORD>(section.lineNumbers.size())
569   Вызывает outputData.Write(sectionHeader)
572 Цикл — for (size_t i = 0u; i < rawCoff->symbols.size(); ++i)
574   Вызывает outputData.Write(rawCoff->symbols[i])
577 Вызывает outputData.Write(rawCoff->rawStringTable.data, rawCoff->rawStringTable.size)
579 Цикл — for (size_t i = 0u; i < rawCoff->sections.size(); ++i)
581   Объявляет — const RawSection& section = rawCoff->sections[i];
582   Если (section.header.PointerToRawData != 0u)
584     Вызывает outputData.Write(section.data, section.header.SizeOfRawData)
587   Объявляет — const size_t relocationCount = section.relocations.size();
588   Если (relocationCount >= 0xFFFFu)
592     Объявляет — IMAGE_RELOCATION dummyRelocation = {};
593     Записывает в dummyRelocation.RelocCount значение static_cast<DWORD>(relocationCount)
594     Вызывает outputData.Write(dummyRelocation)
597   Если (removalStrategy == SymbolRemovalStrategy::Enum::MSVC_COMPATIBLE)
599     Цикл — for (size_t j = 0u; j < relocationCount; ++j)
601       Объявляет — const IMAGE_RELOCATION& relocation = section.relocations[j];
602       Вызывает outputData.Write(relocation)
605   Иначе
605     Если (removalStrategy == SymbolRemovalStrategy::Enum::LLD_COMPATIBLE)
610       Цикл — for (size_t j = 0u; j < relocationCount; ++j)
612         Объявляет — IMAGE_RELOCATION relocation = section.relocations[j];
613         Если (relocation.Type == Relocation::Type::SECTION_RELATIVE)
616           Если (!coffDetail::IsDiscardableSection(&section.header))
619             Если (IsRemovedSymbol(rawCoff, relocation.SymbolTableIndex, removalStrategy))
623               Записывает в relocation.Type значение Relocation::Type::RVA_32
628         Вызывает outputData.Write(relocation)
632   Цикл — for (size_t j = 0u; j < section.lineNumbers.size(); ++j)
634     Вызывает outputData.Write(section.lineNumbers[j])
638 Вызывает Filesystem::CreateFileWithData(filename, outputData.GetData(), outputData.GetSize())
```

<a id="sym-993259"></a>

## coff::WriteRaw

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 642 · function

```
void coff::WriteRaw(const wchar_t * filename,const RawCoff * rawCoff,SymbolRemovalStrategy::Enum removalStrategy)
```

AST · строки 642–652

```
644 Если (rawCoff->type == RawCoffRegular::TYPE)
646   Вызывает WriteRaw<coffDetail::CoffType::Enum::COFF>(filename, static_cast<const RawCoffRegular*>(rawCoff), removalStrategy)
648 Иначе
648   Если (rawCoff->type == RawCoffBigObj::TYPE)
650     Вызывает WriteRaw<coffDetail::CoffType::Enum::BIGOBJ>(filename, static_cast<const RawCoffBigObj*>(rawCoff), removalStrategy)
```

<a id="sym-993260"></a>

## coff::DestroyRaw

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 656 · function

```
void coff::DestroyRaw(RawCoffType * rawCoff)
```

AST · строки 656–667

```
658 Цикл — for (size_t i = 0u; i < rawCoff->sections.size(); ++i)
660   Объявляет — const RawSection& section = rawCoff->sections[i];
661   Вызывает LC_FREE(&g_rawCoffAllocator, section.data, section.header.SizeOfRawData)
664 Вызывает LC_FREE(&g_rawCoffAllocator, rawCoff->rawStringTable.data, rawCoff->rawStringTable.size)
666 Операция — delete rawCoff
```

<a id="sym-993261"></a>

## coff::DestroyRaw

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 670 · function

```
void coff::DestroyRaw(RawCoff * rawCoff)
```

AST · строки 670–680

```
672 Если (rawCoff->type == RawCoffRegular::TYPE)
674   Вызывает DestroyRaw(static_cast<RawCoffRegular*>(rawCoff))
676 Иначе
676   Если (rawCoff->type == RawCoffBigObj::TYPE)
678     Вызывает DestroyRaw(static_cast<RawCoffBigObj*>(rawCoff))
```

<a id="sym-993262"></a>

## coff::GetSymbolCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 683 · function

```
size_t coff::GetSymbolCount(const RawCoff * rawCoff)
```

AST · строки 683–695

```
685 Если (rawCoff->type == RawCoffRegular::TYPE)
687   Возвращает static_cast<const RawCoffRegular*>(rawCoff)->symbols.size()
689 Иначе
689   Если (rawCoff->type == RawCoffBigObj::TYPE)
691     Возвращает static_cast<const RawCoffBigObj*>(rawCoff)->symbols.size()
694 Возвращает 0u
```

<a id="sym-993263"></a>

## coff::GetSectionCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 698 · function

```
size_t coff::GetSectionCount(const RawCoff * rawCoff)
```

Возвращает результат rawCoff->sections.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает rawCoff->sections.size()
```

<a id="sym-993264"></a>

## coff::GetAuxSymbolCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 704 · function

```
size_t coff::GetAuxSymbolCount(const RawCoff * rawCoff,size_t symbolIndex)
```

AST · строки 704–718

```
706 Если (rawCoff->type == RawCoffRegular::TYPE)
708   Объявляет — const auto& symbol = static_cast<const RawCoffRegular*>(rawCoff)->symbols[symbolIndex];
709   Возвращает symbol.NumberOfAuxSymbols
711 Иначе
711   Если (rawCoff->type == RawCoffBigObj::TYPE)
713     Объявляет — const auto& symbol = static_cast<const RawCoffBigObj*>(rawCoff)->symbols[symbolIndex];
714     Возвращает symbol.NumberOfAuxSymbols
717 Возвращает 0u
```

<a id="sym-993265"></a>

## coff::GetSymbolType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 721 · function

```
SymbolType::Enum coff::GetSymbolType(const RawCoff * rawCoff,size_t index)
```

AST · строки 721–735

```
723 Если (rawCoff->type == RawCoffRegular::TYPE)
725   Объявляет — const auto& symbol = static_cast<const RawCoffRegular*>(rawCoff)->symbols[index];
726   Возвращает DetermineSymbolType(&symbol)
728 Иначе
728   Если (rawCoff->type == RawCoffBigObj::TYPE)
730     Объявляет — const auto& symbol = static_cast<const RawCoffBigObj*>(rawCoff)->symbols[index];
731     Возвращает DetermineSymbolType(&symbol)
734 Возвращает SymbolType::UNKNOWN_FUNCTION
```

<a id="sym-993266"></a>

## coff::GetSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 738 · function

```
const ImmutableString & coff::GetSymbolName(const RawCoff * rawCoff,size_t index)
```

Возвращает результат индексирования rawCoff->stringTable значением index. Проверка допустимости индекса внутри оператора [] зависит от типа rawCoff->stringTable.

Границы Ctags · строки 738–741

```
740 Возвращает rawCoff->stringTable[index]
```

<a id="sym-993267"></a>

## coff::GetSectionName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 744 · function

```
ImmutableString coff::GetSectionName(const RawCoff * rawCoff,size_t index)
```

AST · строки 744–748

```
746 Объявляет — const IMAGE_SECTION_HEADER* header = &rawCoff->sections[index].header;
747 Возвращает GetSectionName(rawCoff->rawStringTable.data, header)
```

<a id="sym-993268"></a>

## coff::GetSymbolSectionIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 751 · function

```
uint32_t coff::GetSymbolSectionIndex(const RawCoff * rawCoff,size_t index)
```

AST · строки 751–765

```
753 Если (rawCoff->type == RawCoffRegular::TYPE)
755   Объявляет — const auto& symbol = static_cast<const RawCoffRegular*>(rawCoff)->symbols[index];
756   Возвращает coffDetail::GetSectionIndex(&symbol)
758 Иначе
758   Если (rawCoff->type == RawCoffBigObj::TYPE)
760     Объявляет — const auto& symbol = static_cast<const RawCoffBigObj*>(rawCoff)->symbols[index];
761     Возвращает coffDetail::GetSectionIndex(&symbol)
764 Возвращает 0u
```

<a id="sym-993269"></a>

## coff::IsAbsoluteSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 768 · function

```
bool coff::IsAbsoluteSymbol(const RawCoff * rawCoff,size_t index)
```

AST · строки 768–782

```
770 Если (rawCoff->type == RawCoffRegular::TYPE)
772   Объявляет — const auto& symbol = static_cast<const RawCoffRegular*>(rawCoff)->symbols[index];
773   Возвращает coffDetail::IsAbsoluteSymbol(&symbol)
775 Иначе
775   Если (rawCoff->type == RawCoffBigObj::TYPE)
777     Объявляет — const auto& symbol = static_cast<const RawCoffBigObj*>(rawCoff)->symbols[index];
778     Возвращает coffDetail::IsAbsoluteSymbol(&symbol)
781 Возвращает false
```

<a id="sym-993270"></a>

## coff::IsDebugSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 785 · function

```
bool coff::IsDebugSymbol(const RawCoff * rawCoff,size_t index)
```

AST · строки 785–799

```
787 Если (rawCoff->type == RawCoffRegular::TYPE)
789   Объявляет — const auto& symbol = static_cast<const RawCoffRegular*>(rawCoff)->symbols[index];
790   Возвращает coffDetail::IsDebugSymbol(&symbol)
792 Иначе
792   Если (rawCoff->type == RawCoffBigObj::TYPE)
794     Объявляет — const auto& symbol = static_cast<const RawCoffBigObj*>(rawCoff)->symbols[index];
795     Возвращает coffDetail::IsDebugSymbol(&symbol)
798 Возвращает false
```

<a id="sym-993271"></a>

## coff::IsSectionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 802 · function

```
bool coff::IsSectionSymbol(const RawCoff * rawCoff,size_t index)
```

AST · строки 802–816

```
804 Если (rawCoff->type == RawCoffRegular::TYPE)
806   Объявляет — const auto& symbol = static_cast<const RawCoffRegular*>(rawCoff)->symbols[index];
807   Возвращает coffDetail::IsSectionSymbol(&symbol)
809 Иначе
809   Если (rawCoff->type == RawCoffBigObj::TYPE)
811     Объявляет — const auto& symbol = static_cast<const RawCoffBigObj*>(rawCoff)->symbols[index];
812     Возвращает coffDetail::IsSectionSymbol(&symbol)
815 Возвращает false
```

<a id="sym-993272"></a>

## coff::IsUndefinedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 819 · function

```
bool coff::IsUndefinedSymbol(const RawCoff * rawCoff,size_t index)
```

AST · строки 819–833

```
821 Если (rawCoff->type == RawCoffRegular::TYPE)
823   Объявляет — const auto& symbol = static_cast<const RawCoffRegular*>(rawCoff)->symbols[index];
824   Возвращает coffDetail::IsUndefinedSymbol(&symbol)
826 Иначе
826   Если (rawCoff->type == RawCoffBigObj::TYPE)
828     Объявляет — const auto& symbol = static_cast<const RawCoffBigObj*>(rawCoff)->symbols[index];
829     Возвращает coffDetail::IsUndefinedSymbol(&symbol)
832 Возвращает false
```

<a id="sym-993273"></a>

## coff::IsRemovedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 836 · function

```
bool coff::IsRemovedSymbol(const RawCoff * rawCoff,size_t index,SymbolRemovalStrategy::Enum removalStrategy)
```

AST · строки 836–850

```
838 Если (rawCoff->type == RawCoffRegular::TYPE)
840   Объявляет — const auto& symbol = static_cast<const RawCoffRegular*>(rawCoff)->symbols[index];
841   Возвращает ((symbol.Type == IMAGE_SYM_TYPE_NULL) && (symbol.StorageClass == IMAGE_SYM_CLASS_NULL) && (symbol.SectionNumber == removalStrategy))
843 Иначе
843   Если (rawCoff->type == RawCoffBigObj::TYPE)
845     Объявляет — const auto& symbol = static_cast<const RawCoffBigObj*>(rawCoff)->symbols[index];
846     Возвращает ((symbol.Type == IMAGE_SYM_TYPE_NULL) && (symbol.StorageClass == IMAGE_SYM_CLASS_NULL) && (symbol.SectionNumber == removalStrategy))
849 Возвращает false
```

<a id="sym-993274"></a>

## coff::IsSelectAnyComdatSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 853 · function

```
bool coff::IsSelectAnyComdatSection(const RawCoff * rawCoff,size_t sectionIndex)
```

AST · строки 853–856

```
855 Возвращает (rawCoff->sections[sectionIndex].isSelectAnyComdat)
```

<a id="sym-993275"></a>

## coff::TokenizeLinkerDirectives

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 859 · function

```
types::vector<std::string> coff::TokenizeLinkerDirectives(const char * sectionData,size_t size)
```

AST · строки 859–882

```
861 Объявляет — types::vector<std::string> directives;
865 Объявляет — const char* start = sectionData;
866 Цикл — for (size_t i = 0u; i < size; ++i)
869   Если (sectionData[i] == ' ')
871     Если (sectionData + i > start)
873       Объявляет — std::string directive(start, sectionData + i);
874       Вызывает directives.emplace_back(directive)
877     Записывает в start значение sectionData + i + 1u
881 Возвращает directives
```

<a id="sym-993276"></a>

## coff::ExtractLinkerDirectives

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 886 · function

```
types::vector<std::string> coff::ExtractLinkerDirectives(const ObjFile * objFile)
```

AST · строки 886–906

```
888 Операция — using CoffHeader = typename coffDetail::CoffType::TypeMap<Type>::HeaderType;
890 Объявляет — const void* objFileBase = Filesystem::GetMemoryMappedFileData(objFile->memoryFile);
892 Объявляет — const uint32_t sectionCount = coffDetail::GetNumberOfSections<CoffHeader>(objFileBase);
893 Объявляет — const IMAGE_SECTION_HEADER* sectionHeader = coffDetail::GetSectionHeader<CoffHeader>(objFileBase);
895 Цикл — for (unsigned int i = 0u; i < sectionCount; ++i)
897   Объявляет — const IMAGE_SECTION_HEADER* section = sectionHeader + i;
898   Если (coffDetail::IsDirectiveSection(section))
900     Объявляет — const char* rawData = pointer::Offset<const char*>(objFileBase, section->PointerToRawData);
901     Возвращает TokenizeLinkerDirectives(rawData, section->SizeOfRawData)
905 Возвращает types::vector<std::string>()
```

<a id="sym-993277"></a>

## coff::ExtractLinkerDirectives

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 909 · function

```
types::vector<std::string> coff::ExtractLinkerDirectives(const ObjFile * file)
```

AST · строки 909–922

```
911 Объявляет — const coffDetail::CoffType::Enum type = coffDetail::GetCoffType(Filesystem::GetMemoryMappedFileData(file->memoryFile));
912 Если (type == coffDetail::CoffType::COFF)
914   Возвращает ExtractLinkerDirectives<coffDetail::CoffType::COFF>(file)
916 Иначе
916   Если (type == coffDetail::CoffType::BIGOBJ)
918     Возвращает ExtractLinkerDirectives<coffDetail::CoffType::BIGOBJ>(file)
921 Возвращает types::vector<std::string>()
```

<a id="sym-993278"></a>

## coff::ExtractLinkerDirectives

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 925 · function

```
types::vector<std::string> coff::ExtractLinkerDirectives(const RawCoff * rawCoff)
```

AST · строки 925–938

```
927 Объявляет — const size_t sectionCount = rawCoff->sections.size();
928 Цикл — for (size_t i = 0u; i < sectionCount; ++i)
930   Объявляет — const RawSection& section = rawCoff->sections[i];
931   Если (coffDetail::IsDirectiveSection(&section.header))
933     Возвращает TokenizeLinkerDirectives(static_cast<const char*>(section.data), section.header.SizeOfRawData)
937 Возвращает types::vector<std::string>()
```

<a id="sym-993279"></a>

## coff::ReplaceLinkerDirectives

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 941 · function

```
void coff::ReplaceLinkerDirectives(RawCoff * rawCoff,const types::vector<std::string> & directives)
```

AST · строки 941–969

```
943 Объявляет — const size_t sectionCount = rawCoff->sections.size();
944 Цикл — for (size_t i = 0u; i < sectionCount; ++i)
946   Объявляет — RawSection& section = rawCoff->sections[i];
947   Если (coffDetail::IsDirectiveSection(&section.header))
949     Объявляет — std::string newDirectives;
950     Вызывает newDirectives.reserve(1024u)
953     Объявляет — const size_t count = directives.size();
954     Цикл — for (size_t j = 0u; j < count; ++j)
956       Обновляет newDirectives операцией += с directives[j]
957       Обновляет newDirectives операцией += с ' '
960     Вызывает LC_FREE(&g_rawCoffAllocator, section.data, section.header.SizeOfRawData)
961     Записывает в section.header.SizeOfRawData значение static_cast<DWORD>(newDirectives.length())
962     Записывает в section.data значение LC_ALLOC(&g_rawCoffAllocator, newDirectives.length(), 8u)
963     Вызывает memcpy(section.data, newDirectives.data(), newDirectives.length())
966     Завершает вызов без значения
```

<a id="sym-993280"></a>

## coff::PatchFunctionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 973 · function

```
void coff::PatchFunctionSymbol(RawCoffType * rawCoff,size_t symbolIndex,uint32_t sectionIndex)
```

AST · строки 973–980

```
975 Вызывает LC_LOG_DEV("Patching function symbol %d (%s)", symbolIndex, rawCoff->stringTable[symbolIndex].c_str())
977 Объявляет — coff::RawSection& section = rawCoff->sections[sectionIndex];
978 Объявляет — uint8_t* code = static_cast<uint8_t*>(section.data);
979 Записывает в code[0] значение Assembler::Opcode::RET[0]
```

<a id="sym-993281"></a>

## coff::PatchFunctionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 983 · function

```
void coff::PatchFunctionSymbol(RawCoff * rawCoff,size_t symbolIndex,uint32_t sectionIndex)
```

AST · строки 983–993

```
985 Если (rawCoff->type == RawCoffRegular::TYPE)
987   Вызывает PatchFunctionSymbol(static_cast<RawCoffRegular*>(rawCoff), symbolIndex, sectionIndex)
989 Иначе
989   Если (rawCoff->type == RawCoffBigObj::TYPE)
991     Вызывает PatchFunctionSymbol(static_cast<RawCoffBigObj*>(rawCoff), symbolIndex, sectionIndex)
```

<a id="sym-993282"></a>

## coff::RemoveSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 997 · function

```
void coff::RemoveSymbol(RawCoffType * rawCoff,size_t symbolIndex,SymbolRemovalStrategy::Enum removalStrategy)
```

AST · строки 997–1016

```
999 Вызывает LC_LOG_DEV("Removing symbol %d (%s)", symbolIndex, rawCoff->stringTable[symbolIndex].c_str())
1001 Объявляет — auto& symbol = rawCoff->symbols[symbolIndex];
1002 Записывает в symbol.Type значение IMAGE_SYM_TYPE_NULL
1003 Записывает в symbol.StorageClass значение IMAGE_SYM_CLASS_NULL
1011 Записывает в symbol.SectionNumber значение removalStrategy
1012 Записывает в symbol.Value значение 0u
1015 Вызывает memcpy(symbol.N.ShortName, "&", 2u)
```

<a id="sym-993283"></a>

## coff::RemoveSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1019 · function

```
void coff::RemoveSymbol(RawCoff * rawCoff,size_t symbolIndex,SymbolRemovalStrategy::Enum removalStrategy)
```

AST · строки 1019–1029

```
1021 Если (rawCoff->type == RawCoffRegular::TYPE)
1023   Вызывает RemoveSymbol(static_cast<RawCoffRegular*>(rawCoff), symbolIndex, removalStrategy)
1025 Иначе
1025   Если (rawCoff->type == RawCoffBigObj::TYPE)
1027     Вызывает RemoveSymbol(static_cast<RawCoffBigObj*>(rawCoff), symbolIndex, removalStrategy)
```

<a id="sym-993284"></a>

## coff::RemoveRelocations

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1032 · function

```
void coff::RemoveRelocations(RawCoff * rawCoff,size_t symbolIndex)
```

AST · строки 1032–1052

```
1034 Вызывает LC_LOG_DEV("Removing relocations pointing to symbol %d (%s)", symbolIndex, rawCoff->stringTable[symbolIndex].c_str())
1036 Цикл — for (size_t i = 0u; i < rawCoff->sections.size(); ++i)
1038   Объявляет — RawSection& section = rawCoff->sections[i];
1039   Цикл — for (auto it = section.relocations.begin(); it != section.relocations.end(); /*nothing*/)
1041     Объявляет — const IMAGE_RELOCATION& relocation = *it;
1042     Если (relocation.SymbolTableIndex == symbolIndex)
1044       Записывает в it значение section.relocations.erase(it)
1046     Иначе
1048       Операция — ++it
```

<a id="sym-993285"></a>

## coff::RemoveSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1055 · function

```
void coff::RemoveSection(RawCoff * rawCoff,size_t sectionIndex)
```

AST · строки 1055–1080

```
1057 Вызывает LC_LOG_DEV("Removing section %d (%s)", sectionIndex, GetSectionName(rawCoff->rawStringTable.data, &rawCoff->sections[sectionIndex].header).c_str())
1062 Объявляет — RawSection& section = rawCoff->sections[sectionIndex];
1063 Вызывает LC_FREE(&g_rawCoffAllocator, section.data, section.header.SizeOfRawData)
1064 Записывает в section.header.SizeOfRawData значение 0u
1065 Записывает в section.header.PointerToRawData значение 0u
1066 Записывает в section.data значение nullptr
1067 Записывает в section.header.NumberOfRelocations значение 0u
1068 Записывает в section.header.PointerToRelocations значение 0u
1069 Вызывает section.relocations.clear()
1070 Записывает в section.header.NumberOfLinenumbers значение 0u
1071 Записывает в section.header.PointerToLinenumbers значение 0u
1072 Вызывает section.lineNumbers.clear()
1076 Вызывает memcpy(section.header.Name, ".remove", 8u)
1077 Записывает в section.header.Characteristics значение IMAGE_SCN_LNK_REMOVE | IMAGE_SCN_MEM_DISCARDABLE
1079 Записывает в section.wasRemoved значение true
```

<a id="sym-993286"></a>

## coff::RemoveAssociatedComdatSections

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1083 · function

```
void coff::RemoveAssociatedComdatSections(RawCoff * rawCoff,size_t sectionIndex)
```

AST · строки 1083–1094

```
1085 Вызывает LC_LOG_DEV("Removing COMDAT sections associated with section %d", sectionIndex)
1086 Операция — LC_LOG_INDENT_DEV
1088 Объявляет — const types::vector<uint32_t>& associatedSections = rawCoff->associatedComdatSections[static_cast<uint32_t>(sectionIndex)];
1089 Объявляет — const size_t count = associatedSections.size();
1090 Цикл — for (size_t i = 0u; i < count; ++i)
1092   Вызывает RemoveSection(rawCoff, associatedSections[i])
```

<a id="sym-993287"></a>

## coff::GatherDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1098 · function

```
CoffDB * coff::GatherDatabase(ObjFile * objFile,uint32_t uniqueId)
```

AST с фрагментами · строки 1098–1482

```
1100 Операция — using CoffHeader = typename coffDetail::CoffType::TypeMap<Type>::HeaderType;
1101 Операция — using CoffSymbol = typename coffDetail::CoffType::TypeMap<Type>::SymbolType;
1102 Операция — using CoffAuxSymbol = typename coffDetail::CoffType::TypeMap<Type>::AuxSymbolType;
1104 Объявляет — CoffDB* coffDb = new CoffDB;
1105 Записывает в coffDb->symbolAllocator значение new PoolAllocator<PoolAllocatorSingleThreadPolicy>("COFF symbols", sizeof(coff::Symbol), alignof(coff::Symbol), 8192u)
1106 Записывает в coffDb->relocationAllocator значение new PoolAllocator<PoolAllocatorSingleThreadPolicy>("Relocations", sizeof(coff::Relocation), alignof(coff::Relocation), 8192u)
1108 Объявляет — const void* objFileBase = Filesystem::GetMemoryMappedFileData(objFile->memoryFile);
1110 Объявляет — const uint32_t sectionCount = coffDetail::GetNumberOfSections<CoffHeader>(objFileBase);
1111 Объявляет — const uint32_t symbolCount = coffDetail::GetNumberOfSymbols<CoffHeader>(objFileBase);
1112 Объявляет — const IMAGE_SECTION_HEADER* sectionHeader = coffDetail::GetSectionHeader<CoffHeader>(objFileBase);
1113 Объявляет — const void* symbolTable = coffDetail::GetSymbolTable<CoffHeader>(objFileBase);
1114 Объявляет — const char* stringTable = coffDetail::GetStringTable<CoffSymbol>(symbolTable, symbolCount);
1117 Вызывает coffDb->sections.resize(sectionCount)
1118 Вызывает coffDb->stringTable.resize(symbolCount)
1119 Вызывает coffDb->symbols.reserve(symbolCount)
1122 Объявляет — types::vector<types::vector<Symbol*>> symbolsForSection;
1123 Вызывает symbolsForSection.resize(sectionCount)
1128 Объявляет — types::vector<uint32_t> lutSectionIndexToCrtSection;
1129 Вызывает lutSectionIndexToCrtSection.resize(sectionCount, INVALID_CRT_SECTION)
1131 Цикл — for (unsigned int i = 0u; i < sectionCount; ++i)
1133   Объявляет — const IMAGE_SECTION_HEADER* section = sectionHeader + i;
1135   Объявляет — Section& s = coffDb->sections[i];
1136   Записывает в s.name значение GetSectionName(stringTable, section)
1137   Записывает в s.rawDataSize значение section->SizeOfRawData
1138   Записывает в s.rawDataRva значение section->PointerToRawData
1139   Записывает в s.characteristics значение section->Characteristics
1140   Записывает в s.comdatSelection значение 0u
1143   Если (string::Contains(s.name.c_str(), ".CRT$"))
1146     Записывает в lutSectionIndexToCrtSection[i] значение static_cast<uint32_t>(coffDb->crtSections.size())
1148     Объявляет — const CrtSection crtSection { s.name, section->SizeOfRawData, section->PointerToRawData, {} };
1149     Вызывает coffDb->crtSections.push_back(crtSection)
1155   Объявляет — const unsigned int relocationCount = coffDetail::GetRelocationCount(objFileBase, section);
1156   Вызывает symbolsForSection[i].reserve(relocationCount)
1175 Объявляет — types::StringMap<uint16_t> uniqueStaticDataSymbols;
1176 Вызывает uniqueStaticDataSymbols.reserve(16u)
1178 Цикл — for (unsigned int i = 0u; i < symbolCount; ++i)
1180   Объявляет — const CoffSymbol* symbol = coffDetail::GetSymbol<CoffSymbol>(symbolTable, i);
1183   Если (coffDetail::IsAbsoluteSymbol(symbol))
1186   Иначе
1186     Если (coffDetail::IsDebugSymbol(symbol))
1189     Иначе
1189       Если (coffDetail::IsUndefinedSymbol(symbol))
1191         Записывает в coffDb->stringTable[i] значение GetSymbolName(stringTable, symbol, uniqueId, 0u)
1193       Иначе
1193         Если (coffDetail::IsSectionSymbol(symbol))
1196           Объявляет — const uint32_t sectionIndex = coffDetail::GetSectionIndex(symbol);
1197           Объявляет — const IMAGE_SECTION_HEADER* section = sectionHeader + sectionIndex;
1199           Если (coffDetail::IsComdatSection(section))
1203             Если (symbol->NumberOfAuxSymbols == 1u)
1205               Объявляет — const CoffAuxSymbol* auxSymbol = coffDetail::GetSymbol<CoffAuxSymbol>(symbolTable, i + 1u);
1206               Записывает в coffDb->sections[sectionIndex].comdatSelection значение auxSymbol->Section.Selection
1210           Записывает в coffDb->stringTable[i] значение GetSectionName(stringTable, section)
1212         Иначе
1215           Записывает в coffDb->stringTable[i] значение GetSymbolName(stringTable, symbol, uniqueId, 0u)
1216           Объявляет — const ImmutableString& name = coffDb->stringTable[i];
1221           Если (!coffDetail::IsLabelSymbol(symbol) && IsInterestingSymbol(name))
1223             Объявляет — const uint32_t sectionIndex = coffDetail::GetSectionIndex(symbol);
1224             Объявляет — const IMAGE_SECTION_HEADER* section = sectionHeader + sectionIndex;
1225             Объявляет — const uint32_t rva = section->PointerToRawData + symbol->Value;
1226             Объявляет — const SymbolType::Enum type = DetermineSymbolType(symbol);
1228             Объявляет — Symbol* newSymbol = LC_NEW(coffDb->symbolAllocator, Symbol) { i, rva, sectionIndex, type, {} };
1229             Вызывает newSymbol->relocations.reserve(32u)
1230             Вызывает coffDb->symbols.push_back(newSymbol)
1233             Объявляет — const uint32_t crtSectionIndex = lutSectionIndexToCrtSection[sectionIndex];
1234             Если (crtSectionIndex != INVALID_CRT_SECTION)
1236               Объявляет — CrtSection& crtSection = coffDb->crtSections[crtSectionIndex];
1237               Вызывает crtSection.symbols.push_back(newSymbol)
1240             Если (type == SymbolType::STATIC_DATA)
1243               Объявляет — auto insertIterator = uniqueStaticDataSymbols.emplace(name, static_cast<uint16_t>(0u));
1244               Если (insertIterator.second == false)
1249                 Объявляет — const ImmutableString& symbolName = GetSymbolName(stringTable, symbol);
1250                 Если (!string::Matches(symbolName.c_str(), "__guard_fids__"))
1255                   Если (!coffDetail::IsComdatSection(section))
1257                     Если (!string::StartsWith(symbolName.c_str(), "$unwind$??__F") && !string::StartsWith(symbolName.c_str(), "$pdata$??__F"))
1260                       Вызывает LC_WARNING_USER("Non-unique symbol %s found in COFF file %s. Do not change the order of these variables while live coding, or consider upgrading to a newer compiler (VS 2015 or later)", symbolName.c_str(), objFile->filename.c_str())
1263                     Иначе
1265                       Вызывает LC_LOG_USER("Non-unique at-exit symbol %s found in COFF file %s. These sometimes appear in debug builds", symbolName.c_str(), objFile->filename.c_str())
1277                 Операция — ++insertIterator.first->second
1278                 Записывает в coffDb->stringTable[i] значение GetSymbolName(stringTable, symbol, uniqueId, insertIterator.first->second)
1282             Вызывает symbolsForSection[sectionIndex].push_back(newSymbol)
1287   Объявляет — const BYTE auxSymbolCount = symbol->NumberOfAuxSymbols;
1288   Обновляет i операцией += с auxSymbolCount
1293 Цикл — for (unsigned int i = 0u; i < sectionCount; ++i)
1295   Объявляет — const IMAGE_SECTION_HEADER* section = sectionHeader + i;
1299   Если (coffDetail::IsDiscardableSection(section))
1301     Переходит к следующей итерации — continue;
1303   Если (!coffDetail::IsPartOfImage(section))
1305     Переходит к следующей итерации — continue;
1308   Объявляет — const unsigned int relocationCount = coffDetail::GetRelocationCount(objFileBase, section);
1309   Объявляет — const IMAGE_RELOCATION* relocations = pointer::Offset<const IMAGE_RELOCATION*>(objFileBase, section->PointerToRelocations);
1311   Объявляет — const types::vector<Symbol*>& symbolsForCurrentSection = symbolsForSection[i];
1312   Если (symbolsForCurrentSection.size() == 0u)
1315     Переходит к следующей итерации — continue;
1319   Вызывает std::sort(symbolsForSection[i].begin(), symbolsForSection[i].end(), &SortSymbolByAscendingRVA)
1320   Объявляет — unsigned int currentSymbolIndex = 0u;
1323   Объявляет — const unsigned int startRelocation = (relocationCount > 0xFFFFu) ? 1u : 0u;
1324   Цикл — for (unsigned int j = 0u; j < relocationCount - startRelocation; ++j)
1326     Объявляет — const IMAGE_RELOCATION* relocation = relocations + j + startRelocation;
1329     Если (coffDetail::IsDebugRelocation(relocation))
1331       Переходит к следующей итерации — continue;
1334     Объявляет — const CoffSymbol* symbol = coffDetail::GetSymbol<CoffSymbol>(symbolTable, relocation->SymbolTableIndex);
1335     Объявляет — const ImmutableString& dstSymbolName = coffDb->stringTable[relocation->SymbolTableIndex];
1338     Если (!IsInterestingSymbol(dstSymbolName))
1340       Переходит к следующей итерации — continue;
1342     Иначе
1342       Если (symbols::IsRttiObjectLocator(dstSymbolName))
1360         Переходит к следующей итерации — continue;
1363     Объявляет — const DWORD relocationRva = section->PointerToRawData + relocation->VirtualAddress;
1368     Цикл с условием — while (currentSymbolIndex < symbolsForCurrentSection.size() - 1u)
1370       Объявляет — const uint32_t nextIndex = currentSymbolIndex + 1u;
1371       Объявляет — const uint32_t nextSymbolRva = symbolsForCurrentSection[nextIndex]->rva;
1372       Если (relocationRva < nextSymbolRva)
1375         Выходит из ближайшего цикла или switch — break;
1379       Записывает в currentSymbolIndex значение nextIndex
1382     Объявляет — Symbol* srcSymbol = symbolsForCurrentSection[currentSymbolIndex];
1383     Если (relocationRva < srcSymbol->rva)
1385       Вызывает LC_ERROR_DEV("Cannot find symbol that contains relocation at 0x%X for destination symbol %s in file %s", relocationRva, dstSymbolName.c_str(), objFile->filename.c_str())
1386       Переходит к следующей итерации — continue;
1390     Объявляет — const uint32_t srcRva = relocationRva - srcSymbol->rva;
1392     Объявляет — const int32_t sectionIndex = symbol->SectionNumber - 1;
1393     Выбор ветви — switch (relocation->Type)
1395       Ветка Relocation::Type::SECTION_RELATIVE
1396       Ветка Relocation::Type::RELATIVE
1397       Ветка Relocation::Type::VA_32
1398       Ветка Relocation::Type::RVA_32
1400       Ветка препроцессора — #if LC_64_BIT
1401         Ветка Relocation::Type::RELATIVE_OFFSET_1
1402         Ветка Relocation::Type::RELATIVE_OFFSET_2
1403         Ветка Relocation::Type::RELATIVE_OFFSET_3
1404         Ветка Relocation::Type::RELATIVE_OFFSET_4
1405         Ветка Relocation::Type::RELATIVE_OFFSET_5
1408       Объявляет — const uint32_t* relocationAddress = pointer::Offset<const uint32_t*>(objFileBase, relocationRva);
1409       Объявляет — const uint32_t destinationOffset = *relocationAddress;
1410       Объявляет — Relocation* newRelocation = LC_NEW(coffDb->relocationAllocator, Relocation)
1412       Операция — relocation->SymbolTableIndex, srcRva, destinationOffset, sectionIndex, static_cast<Relocation::Type::Enum>(relocation->Type), srcSymbol->type, DetermineSymbolType(symbol), coffDetail::IsSectionSymbol(symbol)
1421       Вызывает srcSymbol->relocations.emplace_back(newRelocation)
1423       Выходит из ближайшего цикла или switch — break;
1425       Ветка препроцессора — #if LC_64_BIT
1426         Ветка Relocation::Type::VA_64
1428           Объявляет — const uint64_t* relocationAddress = pointer::Offset<const uint64_t*>(objFileBase, relocationRva);
1432           Объявляет — const uint64_t destinationOffset = *relocationAddress;
1433           Объявляет — Relocation* newRelocation = LC_NEW(coffDb->relocationAllocator, Relocation)
1435           Операция — relocation->SymbolTableIndex, srcRva, static_cast<uint32_t>(destinationOffset), sectionIndex, static_cast<Relocation::Type::Enum>(relocation->Type), srcSymbol->type, DetermineSymbolType(symbol), coffDetail::IsSectionSymbol(symbol)
1443           Операция — ;
1444           Вызывает srcSymbol->relocations.emplace_back(newRelocation)
1446           Выходит из ближайшего цикла или switch — break;
1449       Ветка default
1450         Вызывает LC_ERROR_DEV("Unknown relocation %d", relocation->Type)
1451         Выходит из ближайшего цикла или switch — break;
1452       Операция — ;
1458 Вызывает coffDb->symbols.shrink_to_fit()
1460 Вызывает coffDb->indexToSymbol.resize(symbolCount)
1462 Объявляет — const size_t count = coffDb->symbols.size();
1463 Цикл — for (size_t i = 0u; i < count; ++i)
1465   Объявляет — Symbol* symbol = coffDb->symbols[i];
1466   Вызывает symbol->relocations.shrink_to_fit()
1468   Записывает в coffDb->indexToSymbol[symbol->nameIndex] значение symbol
1474 Объявляет — const size_t count = coffDb->crtSections.size();
1475 Цикл — for (size_t i = 0u; i < count; ++i)
1477   Вызывает std::sort(coffDb->crtSections[i].symbols.begin(), coffDb->crtSections[i].symbols.end(), &SortSymbolByAscendingRVA)
1481 Возвращает coffDb
```

<a id="sym-993288"></a>

## coff::GatherDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1485 · function

```
CoffDB * coff::GatherDatabase(ObjFile * file,uint32_t uniqueId)
```

AST · строки 1485–1498

```
1487 Объявляет — const coffDetail::CoffType::Enum type = coffDetail::GetCoffType(Filesystem::GetMemoryMappedFileData(file->memoryFile));
1488 Если (type == coffDetail::CoffType::COFF)
1490   Возвращает GatherDatabase<coffDetail::CoffType::COFF>(file, uniqueId)
1492 Иначе
1492   Если (type == coffDetail::CoffType::BIGOBJ)
1494     Возвращает GatherDatabase<coffDetail::CoffType::BIGOBJ>(file, uniqueId)
1497 Возвращает nullptr
```

<a id="sym-993289"></a>

## coff::DestroyDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1501 · function

```
void coff::DestroyDatabase(CoffDB * db)
```

AST · строки 1501–1521

```
1503 Объявляет — const size_t count = db->symbols.size();
1504 Цикл — for (size_t i = 0u; i < count; ++i)
1506   Объявляет — Symbol* symbol = db->symbols[i];
1507   Объявляет — const size_t relocationCount = symbol->relocations.size();
1508   Цикл — for (size_t j = 0u; j < relocationCount; ++j)
1510     Объявляет — Relocation* relocation = symbol->relocations[j];
1511     Вызывает LC_DELETE(db->relocationAllocator, relocation, sizeof(Relocation))
1514   Вызывает LC_DELETE(db->symbolAllocator, symbol, sizeof(Symbol))
1517 Операция — delete db->symbolAllocator
1518 Операция — delete db->relocationAllocator
1520 Операция — delete db
```

<a id="sym-993290"></a>

## coff::GatherUnresolvedSymbolDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1525 · function

```
UnresolvedSymbolDB * coff::GatherUnresolvedSymbolDatabase(ObjFile * objFile,uint32_t uniqueId)
```

AST · строки 1525–1569

```
1527 Операция — using CoffHeader = typename coffDetail::CoffType::TypeMap<Type>::HeaderType;
1528 Операция — using CoffSymbol = typename coffDetail::CoffType::TypeMap<Type>::SymbolType;
1530 Объявляет — UnresolvedSymbolDB* symbolDb = new UnresolvedSymbolDB;
1532 Объявляет — const void* objFileBase = Filesystem::GetMemoryMappedFileData(objFile->memoryFile);
1534 Объявляет — const uint32_t symbolCount = coffDetail::GetNumberOfSymbols<CoffHeader>(objFileBase);
1535 Объявляет — const void* symbolTable = coffDetail::GetSymbolTable<CoffHeader>(objFileBase);
1536 Объявляет — const char* stringTable = coffDetail::GetStringTable<CoffSymbol>(symbolTable, symbolCount);
1539 Вызывает symbolDb->symbols.reserve(symbolCount)
1540 Вызывает symbolDb->symbolIndex.reserve(symbolCount)
1542 Цикл — for (uint32_t i = 0u; i < symbolCount; ++i)
1544   Объявляет — const CoffSymbol* symbol = coffDetail::GetSymbol<CoffSymbol>(symbolTable, i);
1547   Если (coffDetail::IsAbsoluteSymbol(symbol))
1550   Иначе
1550     Если (coffDetail::IsDebugSymbol(symbol))
1553     Иначе
1553       Если (coffDetail::IsUndefinedSymbol(symbol))
1555         Объявляет — ImmutableString name = GetSymbolName(stringTable, symbol, uniqueId, 0u);
1556         Вызывает symbolDb->symbols.emplace_back(std::move(name))
1557         Вызывает symbolDb->symbolIndex.emplace_back(i)
1559       Иначе
1559         Если (coffDetail::IsSectionSymbol(symbol))
1564   Объявляет — const BYTE auxSymbolCount = symbol->NumberOfAuxSymbols;
1565   Обновляет i операцией += с auxSymbolCount
1568 Возвращает symbolDb
```

<a id="sym-993291"></a>

## coff::GatherUnresolvedSymbolDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1572 · function

```
UnresolvedSymbolDB * coff::GatherUnresolvedSymbolDatabase(ObjFile * file,uint32_t uniqueId)
```

AST · строки 1572–1585

```
1574 Объявляет — const coffDetail::CoffType::Enum type = coffDetail::GetCoffType(Filesystem::GetMemoryMappedFileData(file->memoryFile));
1575 Если (type == coffDetail::CoffType::COFF)
1577   Возвращает GatherUnresolvedSymbolDatabase<coffDetail::CoffType::COFF>(file, uniqueId)
1579 Иначе
1579   Если (type == coffDetail::CoffType::BIGOBJ)
1581     Возвращает GatherUnresolvedSymbolDatabase<coffDetail::CoffType::BIGOBJ>(file, uniqueId)
1584 Возвращает nullptr
```

<a id="sym-993292"></a>

## coff::DestroyDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1588 · function

```
void coff::DestroyDatabase(UnresolvedSymbolDB * db)
```

AST · строки 1588–1591

```
1590 Операция — delete db
```

<a id="sym-993293"></a>

## coff::GatherExternalSymbolDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1595 · function

```
ExternalSymbolDB * coff::GatherExternalSymbolDatabase(ObjFile * objFile,uint32_t uniqueId)
```

AST · строки 1595–1647

```
1597 Операция — using CoffHeader = typename coffDetail::CoffType::TypeMap<Type>::HeaderType;
1598 Операция — using CoffSymbol = typename coffDetail::CoffType::TypeMap<Type>::SymbolType;
1600 Объявляет — ExternalSymbolDB* symbolDb = new ExternalSymbolDB;
1602 Объявляет — const void* objFileBase = Filesystem::GetMemoryMappedFileData(objFile->memoryFile);
1604 Объявляет — const uint32_t symbolCount = coffDetail::GetNumberOfSymbols<CoffHeader>(objFileBase);
1605 Объявляет — const void* symbolTable = coffDetail::GetSymbolTable<CoffHeader>(objFileBase);
1606 Объявляет — const char* stringTable = coffDetail::GetStringTable<CoffSymbol>(symbolTable, symbolCount);
1609 Вызывает symbolDb->symbols.reserve(symbolCount)
1610 Вызывает symbolDb->types.reserve(symbolCount)
1612 Цикл — for (uint32_t i = 0u; i < symbolCount; ++i)
1614   Объявляет — const CoffSymbol* symbol = coffDetail::GetSymbol<CoffSymbol>(symbolTable, i);
1617   Если (coffDetail::IsAbsoluteSymbol(symbol))
1620   Иначе
1620     Если (coffDetail::IsDebugSymbol(symbol))
1623     Иначе
1623       Если (coffDetail::IsUndefinedSymbol(symbol))
1626       Иначе
1626         Если (coffDetail::IsSectionSymbol(symbol))
1629         Иначе
1631           Объявляет — const SymbolType::Enum type = DetermineSymbolType(symbol);
1632           Если ((type == SymbolType::EXTERNAL_DATA) || (type == SymbolType::EXTERNAL_FUNCTION))
1635             Объявляет — ImmutableString name = GetSymbolName(stringTable, symbol, uniqueId, 0u);
1636             Вызывает symbolDb->symbols.emplace_back(std::move(name))
1637             Вызывает symbolDb->types.emplace_back(type)
1642   Объявляет — const BYTE auxSymbolCount = symbol->NumberOfAuxSymbols;
1643   Обновляет i операцией += с auxSymbolCount
1646 Возвращает symbolDb
```

<a id="sym-993294"></a>

## coff::GatherExternalSymbolDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1650 · function

```
ExternalSymbolDB * coff::GatherExternalSymbolDatabase(ObjFile * file,uint32_t uniqueId)
```

AST · строки 1650–1663

```
1652 Объявляет — const coffDetail::CoffType::Enum type = coffDetail::GetCoffType(Filesystem::GetMemoryMappedFileData(file->memoryFile));
1653 Если (type == coffDetail::CoffType::COFF)
1655   Возвращает GatherExternalSymbolDatabase<coffDetail::CoffType::COFF>(file, uniqueId)
1657 Иначе
1657   Если (type == coffDetail::CoffType::BIGOBJ)
1659     Возвращает GatherExternalSymbolDatabase<coffDetail::CoffType::BIGOBJ>(file, uniqueId)
1662 Возвращает nullptr
```

<a id="sym-993295"></a>

## coff::DestroyDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1666 · function

```
void coff::DestroyDatabase(ExternalSymbolDB * db)
```

AST · строки 1666–1669

```
1668 Операция — delete db
```

<a id="sym-993296"></a>

## coff::GetIndexCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1672 · function

```
size_t coff::GetIndexCount(const CoffDB * coffDb)
```

Возвращает результат coffDb->indexToSymbol.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1672–1675

```
1674 Возвращает coffDb->indexToSymbol.size()
```

<a id="sym-993297"></a>

## coff::GetSymbolByIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1678 · function

```
const Symbol * coff::GetSymbolByIndex(const CoffDB * coffDb,size_t index)
```

Возвращает результат индексирования coffDb->indexToSymbol значением index. Проверка допустимости индекса внутри оператора [] зависит от типа coffDb->indexToSymbol.

AST · строки 1678–1681

```
1680 Возвращает coffDb->indexToSymbol[index]
```

<a id="sym-993298"></a>

## coff::GetSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1684 · function

```
const ImmutableString & coff::GetSymbolName(const CoffDB * coffDb,const Symbol * symbol)
```

Возвращает результат индексирования coffDb->stringTable значением symbol->nameIndex. Проверка допустимости индекса внутри оператора [] зависит от типа coffDb->stringTable.

Границы Ctags · строки 1684–1687

```
1686 Возвращает coffDb->stringTable[symbol->nameIndex]
```

<a id="sym-993299"></a>

## coff::GetRelocationDstSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1690 · function

```
const ImmutableString & coff::GetRelocationDstSymbolName(const CoffDB * coffDb,const Relocation * relocation)
```

Возвращает результат индексирования coffDb->stringTable значением relocation->dstSymbolNameIndex. Проверка допустимости индекса внутри оператора [] зависит от типа coffDb->stringTable.

Границы Ctags · строки 1690–1693

```
1692 Возвращает coffDb->stringTable[relocation->dstSymbolNameIndex]
```

<a id="sym-993300"></a>

## coff::GetUnresolvedSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1696 · function

```
const ImmutableString & coff::GetUnresolvedSymbolName(const CoffDB * coffDb,size_t unresolvedSymbolIndex)
```

Возвращает результат индексирования coffDb->stringTable значением unresolvedSymbolIndex. Проверка допустимости индекса внутри оператора [] зависит от типа coffDb->stringTable.

Границы Ctags · строки 1696–1699

```
1698 Возвращает coffDb->stringTable[unresolvedSymbolIndex]
```

<a id="sym-993301"></a>

## coff::GetRelocationSrcSymbolType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1702 · function

```
SymbolType::Enum coff::GetRelocationSrcSymbolType(const Relocation * relocation)
```

AST · строки 1702–1705

```
1704 Возвращает relocation->srcSymbolType
```

<a id="sym-993302"></a>

## coff::GetRelocationDstSymbolType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1708 · function

```
SymbolType::Enum coff::GetRelocationDstSymbolType(const Relocation * relocation)
```

AST · строки 1708–1711

```
1710 Возвращает relocation->dstSymbolType
```

<a id="sym-993303"></a>

## coff::FindCrtSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1714 · function

```
const CrtSection * coff::FindCrtSection(const CoffDB * coffDb,const ImmutableString & sectionName,uint32_t sectionSize)
```

AST · строки 1714–1740

```
1716 Объявляет — const CrtSection* foundSection = nullptr;
1718 Объявляет — const size_t count = coffDb->crtSections.size();
1719 Цикл — for (size_t i = 0u; i < count; ++i)
1721   Объявляет — const CrtSection* section = &coffDb->crtSections[i];
1722   Если (section->rawDataSize != sectionSize)
1724     Переходит к следующей итерации — continue;
1726   Иначе
1726     Если (section->name != sectionName)
1728       Переходит к следующей итерации — continue;
1730     Иначе
1730       Если (foundSection)
1733         Возвращает nullptr
1736   Записывает в foundSection значение section
1739 Возвращает foundSection
```

<a id="sym-993304"></a>

## coff::FindMatchingCrtSections

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1743 · function

```
std::vector<const CrtSection * > coff::FindMatchingCrtSections(const CoffDB * coffDb,const ImmutableString & sectionName,uint32_t sectionSize)
```

AST · строки 1743–1765

```
1745 Объявляет — std::vector<const CrtSection*> result;
1746 Вызывает result.reserve(4u)
1748 Объявляет — const size_t count = coffDb->crtSections.size();
1749 Цикл — for (size_t i = 0u; i < count; ++i)
1751   Объявляет — const CrtSection* section = &coffDb->crtSections[i];
1752   Если (section->rawDataSize != sectionSize)
1754     Переходит к следующей итерации — continue;
1756   Иначе
1756     Если (section->name != sectionName)
1758       Переходит к следующей итерации — continue;
1761   Вызывает result.push_back(section)
1764 Возвращает result
```

<a id="sym-993305"></a>

## coff::FindCoffSuffix

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1768 · function

```
uint32_t coff::FindCoffSuffix(const ImmutableString & symbolName)
```

Возвращает результат symbolName.Find с аргументами COFF_SUFFIX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1768–1771

```
1770 Возвращает symbolName.Find(COFF_SUFFIX)
```

<a id="sym-993306"></a>

## coff::GetRelocationDestinationSectionCharacteristics

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1774 · function

```
uint32_t coff::GetRelocationDestinationSectionCharacteristics(const coff::CoffDB * coffDb,const coff::Relocation * relocation)
```

AST · строки 1774–1784

```
1776 Если (relocation->dstSectionIndex < 0)
1778   Возвращает 0u
1781 Объявляет — const uint32_t index = static_cast<uint32_t>(relocation->dstSectionIndex);
1782 Объявляет — const coff::Section& section = coffDb->sections[index];
1783 Возвращает section.characteristics
```

<a id="sym-993307"></a>

## coff::GetBaseAddress

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1787 · function

```
const void * coff::GetBaseAddress(const ObjFile * file)
```

Возвращает результат Filesystem::GetMemoryMappedFileData с аргументами file->memoryFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1787–1790

```
1789 Возвращает Filesystem::GetMemoryMappedFileData(file->memoryFile)
```

<a id="sym-993308"></a>

## coff::IsFunctionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1793 · function

```
bool coff::IsFunctionSymbol(SymbolType::Enum type)
```

AST · строки 1793–1819

```
1795 Выбор ветви — switch (type)
1797   Ветка SymbolType::EXTERNAL_DATA
1798     Возвращает false
1800   Ветка SymbolType::EXTERNAL_FUNCTION
1801     Возвращает true
1803   Ветка SymbolType::STATIC_DATA
1804     Возвращает false
1806   Ветка SymbolType::STATIC_FUNCTION
1807     Возвращает true
1809   Ветка SymbolType::UNKNOWN_DATA
1810     Возвращает false
1812   Ветка SymbolType::UNKNOWN_FUNCTION
1813     Возвращает true
1815   Ветка default
1816     Вызывает LC_ERROR_DEV("Unexpected SymbolType value %d", type)
1817     Возвращает false
```

<a id="sym-993309"></a>

## coff::GetCoffSuffix

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1822 · function

```
char coff::GetCoffSuffix(void)
```

AST · строки 1822–1825

```
1824 Возвращает COFF_SUFFIX
```

<a id="sym-993310"></a>

## coff::GetWideCoffSuffix

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1828 · function

```
wchar_t coff::GetWideCoffSuffix(void)
```

AST · строки 1828–1831

```
1830 Возвращает COFF_SUFFIX_WIDE
```

<a id="sym-993311"></a>

## coff::GetTlsSectionName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1834 · function

```
const ImmutableString & coff::GetTlsSectionName(void)
```

Границы Ctags · строки 1834–1837

```
1836 Возвращает TLS_SECTION
```

<a id="sym-993312"></a>

## coff::IsInterestingSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1840 · function

```
bool coff::IsInterestingSymbol(const ImmutableString & name)
```

AST · строки 1840–1856

```
1842 Если (symbols::IsStringLiteral(name))
1844   Возвращает false
1846 Иначе
1846   Если (symbols::IsFloatingPointSseAvxConstant(name))
1848     Возвращает false
1850   Иначе
1850     Если (symbols::IsLineNumber(name))
1852       Возвращает false
1855 Возвращает true
```

<a id="sym-993313"></a>

## coff::IsMSVCJustMyCodeSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.cpp, строка 1859 · function

```
bool coff::IsMSVCJustMyCodeSection(const char * sectionName)
```

Возвращает результат string::Matches с аргументами sectionName, ".msvcjmc". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1859–1862

```
1861 Возвращает string::Matches(sectionName, ".msvcjmc")
```

<a id="sym-993314"></a>

## coff::ObjFile::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 32 · prototype

```
coff::ObjFile::LC_DISABLE_ASSIGNMENT(ObjFile)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993315"></a>

## coff::Relocation::Type::ToString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 127 · function

```
const char * coff::Relocation::Type::ToString(Enum value)
```

AST · строки 127–149

```
129 Выбор ветви — switch (value)
131   Ветка Type::RELATIVE
131     Возвращает "RELATIVE"
132   Ветка Type::SECTION_RELATIVE
132     Возвращает "SECTION_RELATIVE"
133   Ветка Type::VA_32
133     Возвращает "VA_32"
134   Ветка Type::RVA_32
134     Возвращает "RVA_32"
136   Ветка препроцессора — #if LC_64_BIT
137     Ветка Type::RELATIVE_OFFSET_1
137       Возвращает "RELATIVE_OFFSET_1"
138     Ветка Type::RELATIVE_OFFSET_2
138       Возвращает "RELATIVE_OFFSET_2"
139     Ветка Type::RELATIVE_OFFSET_3
139       Возвращает "RELATIVE_OFFSET_3"
140     Ветка Type::RELATIVE_OFFSET_4
140       Возвращает "RELATIVE_OFFSET_4"
141     Ветка Type::RELATIVE_OFFSET_5
141       Возвращает "RELATIVE_OFFSET_5"
142     Ветка Type::VA_64
142       Возвращает "VA_64"
145   Ветка Type::UNKNOWN
145     Возвращает "UNKNOWN"
148 Возвращает "Invalid type"
```

<a id="sym-993316"></a>

## coff::Relocation::Type::GetByteDistance

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 152 · function

```
uint32_t coff::Relocation::Type::GetByteDistance(Enum type)
```

AST · строки 152–186

```
154 Выбор ветви — switch (type)
156   Ветка Type::RELATIVE
157     Возвращает 0u
159   Ветка препроцессора — #if LC_64_BIT
160     Ветка Type::RELATIVE_OFFSET_1
161       Возвращает 1u
163     Ветка Type::RELATIVE_OFFSET_2
164       Возвращает 2u
166     Ветка Type::RELATIVE_OFFSET_3
167       Возвращает 3u
169     Ветка Type::RELATIVE_OFFSET_4
170       Возвращает 4u
172     Ветка Type::RELATIVE_OFFSET_5
173       Возвращает 5u
175     Ветка Type::VA_64
177   Ветка Type::SECTION_RELATIVE
178   Ветка Type::VA_32
179   Ветка Type::RVA_32
180   Ветка Type::UNKNOWN
181     Выходит из ближайшего цикла или switch — break;
184 Вызывает LC_ERROR_DEV("Unexpected relocation type %s (%d)", ToString(type), type)
185 Возвращает 0u
```

<a id="sym-993317"></a>

## coff::Section::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 217 · prototype

```
coff::Section::LC_DISABLE_ASSIGNMENT(Section)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993318"></a>

## coff::CrtSection::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 227 · prototype

```
coff::CrtSection::LC_DISABLE_ASSIGNMENT(CrtSection)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993319"></a>

## coff::LibEntry::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 259 · prototype

```
coff::LibEntry::LC_DISABLE_ASSIGNMENT(LibEntry)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993320"></a>

## coff::RawSection::RawSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 285 · function

```
coff::RawSection::RawSection(void)
```

AST · строки 285–293

```
286 Инициализирует — : header() , data(nullptr) , relocations() , lineNumbers() , wasRemoved(false) , isSelectAnyComdat(false)
292 Пустое тело функции.
```

<a id="sym-993321"></a>

## coff::RawSection::RawSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 296 · function

```
coff::RawSection::RawSection(RawSection && other)
```

AST · строки 296–305

```
297 Инициализирует — : header(std::move(other.header)) , data(std::move(other.data)) , relocations(std::move(other.relocations)) , lineNumbers(std::move(other.lineNumbers)) , wasRemoved(std::move(other.wasRemoved)) , isSelectAnyComdat(std::move(other.isSelectAnyComdat))
304 Записывает в other.data значение nullptr
```

<a id="sym-993322"></a>

## coff::RawSection::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 307 · prototype

```
coff::RawSection::LC_DISABLE_COPY(RawSection)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-993323"></a>

## coff::RawSection::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 308 · prototype

```
coff::RawSection::LC_DISABLE_ASSIGNMENT(RawSection)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993324"></a>

## coff::RawSection::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 309 · prototype

```
coff::RawSection::LC_DISABLE_MOVE_ASSIGNMENT(RawSection)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-993325"></a>

## coff::OpenObj

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 359 · prototype

```
ObjFile * coff::OpenObj(const wchar_t * filename)
```

[Разбор связанной реализации](symbols-0994.md#sym-993244)

Комментарий исходника

```
LIFETIME
```

<a id="sym-993326"></a>

## coff::CloseObj

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 360 · prototype

```
void coff::CloseObj(ObjFile * & file)
```

[Разбор связанной реализации](symbols-0994.md#sym-993245)

<a id="sym-993327"></a>

## coff::ReadRaw

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 364 · prototype

```
RawCoff * coff::ReadRaw(ObjFile * file,uint32_t uniqueId)
```

[Разбор связанной реализации](symbols-0994.md#sym-993257)

Комментарий исходника

```
UPDATE
```

<a id="sym-993328"></a>

## coff::WriteRaw

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 365 · prototype

```
void coff::WriteRaw(const wchar_t * filename,const RawCoff * rawCoff,SymbolRemovalStrategy::Enum removalStrategy)
```

[Разбор связанной реализации](symbols-0994.md#sym-993259)

<a id="sym-993329"></a>

## coff::DestroyRaw

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 366 · prototype

```
void coff::DestroyRaw(RawCoff * rawCoff)
```

[Разбор связанной реализации](symbols-0994.md#sym-993261)

<a id="sym-993330"></a>

## coff::GetSymbolCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 369 · prototype

```
size_t coff::GetSymbolCount(const RawCoff * rawCoff)
```

[Разбор связанной реализации](symbols-0994.md#sym-993262)

<a id="sym-993331"></a>

## coff::GetSectionCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 370 · prototype

```
size_t coff::GetSectionCount(const RawCoff * rawCoff)
```

[Разбор связанной реализации](symbols-0994.md#sym-993263)

<a id="sym-993332"></a>

## coff::GetAuxSymbolCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 372 · prototype

```
size_t coff::GetAuxSymbolCount(const RawCoff * rawCoff,size_t symbolIndex)
```

[Разбор связанной реализации](symbols-0994.md#sym-993264)

<a id="sym-993333"></a>

## coff::GetSymbolType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 373 · prototype

```
SymbolType::Enum coff::GetSymbolType(const RawCoff * rawCoff,size_t index)
```

[Разбор связанной реализации](symbols-0994.md#sym-993265)

<a id="sym-993334"></a>

## coff::GetSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 374 · prototype

```
const ImmutableString & coff::GetSymbolName(const RawCoff * rawCoff,size_t index)
```

[Разбор связанной реализации](symbols-0994.md#sym-993266)

<a id="sym-993335"></a>

## coff::GetSectionName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 375 · prototype

```
ImmutableString coff::GetSectionName(const RawCoff * rawCoff,size_t index)
```

[Разбор связанной реализации](symbols-0994.md#sym-993267)

<a id="sym-993336"></a>

## coff::GetSymbolSectionIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 376 · prototype

```
uint32_t coff::GetSymbolSectionIndex(const RawCoff * rawCoff,size_t index)
```

[Разбор связанной реализации](symbols-0994.md#sym-993268)

<a id="sym-993337"></a>

## coff::IsAbsoluteSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 378 · prototype

```
bool coff::IsAbsoluteSymbol(const RawCoff * rawCoff,size_t index)
```

[Разбор связанной реализации](symbols-0994.md#sym-993269)

<a id="sym-993338"></a>

## coff::IsDebugSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 379 · prototype

```
bool coff::IsDebugSymbol(const RawCoff * rawCoff,size_t index)
```

[Разбор связанной реализации](symbols-0994.md#sym-993270)

<a id="sym-993339"></a>

## coff::IsSectionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 380 · prototype

```
bool coff::IsSectionSymbol(const RawCoff * rawCoff,size_t index)
```

[Разбор связанной реализации](symbols-0994.md#sym-993271)

<a id="sym-993340"></a>

## coff::IsUndefinedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 381 · prototype

```
bool coff::IsUndefinedSymbol(const RawCoff * rawCoff,size_t index)
```

[Разбор связанной реализации](symbols-0994.md#sym-993272)

<a id="sym-993341"></a>

## coff::IsRemovedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 382 · prototype

```
bool coff::IsRemovedSymbol(const RawCoff * rawCoff,size_t index,SymbolRemovalStrategy::Enum removalStrategy)
```

[Разбор связанной реализации](symbols-0994.md#sym-993273)

<a id="sym-993342"></a>

## coff::IsSelectAnyComdatSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 384 · prototype

```
bool coff::IsSelectAnyComdatSection(const RawCoff * rawCoff,size_t sectionIndex)
```

[Разбор связанной реализации](symbols-0994.md#sym-993274)

<a id="sym-993343"></a>

## coff::ExtractLinkerDirectives

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 388 · prototype

```
types::vector<std::string> coff::ExtractLinkerDirectives(const ObjFile * file)
```

[Разбор связанной реализации](symbols-0994.md#sym-993277)

Комментарий исходника

```
extracts directives from a COFF file
```

<a id="sym-993344"></a>

## coff::ExtractLinkerDirectives

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 391 · prototype

```
types::vector<std::string> coff::ExtractLinkerDirectives(const RawCoff * rawCoff)
```

[Разбор связанной реализации](symbols-0994.md#sym-993278)

Комментарий исходника

```
extracts directives from a raw COFF file
```

<a id="sym-993345"></a>

## coff::ReplaceLinkerDirectives

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 394 · prototype

```
void coff::ReplaceLinkerDirectives(RawCoff * rawCoff,const types::vector<std::string> & directives)
```

[Разбор связанной реализации](symbols-0994.md#sym-993279)

Комментарий исходника

```
replaces linker directives in the raw COFF file
```

<a id="sym-993346"></a>

## coff::PatchFunctionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 398 · prototype

```
void coff::PatchFunctionSymbol(RawCoff * rawCoff,size_t symbolIndex,uint32_t sectionIndex)
```

[Разбор связанной реализации](symbols-0994.md#sym-993281)

Комментарий исходника

```
patches a function symbol to return immediately
```

<a id="sym-993347"></a>

## coff::RemoveSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 401 · prototype

```
void coff::RemoveSymbol(RawCoff * rawCoff,size_t symbolIndex,SymbolRemovalStrategy::Enum removalStrategy)
```

[Разбор связанной реализации](symbols-0994.md#sym-993283)

Комментарий исходника

```
removes a symbol
```

<a id="sym-993348"></a>

## coff::RemoveRelocations

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 404 · prototype

```
void coff::RemoveRelocations(RawCoff * rawCoff,size_t symbolIndex)
```

[Разбор связанной реализации](symbols-0994.md#sym-993284)

Комментарий исходника

```
remove all relocations to the symbol with the given index
```

<a id="sym-993349"></a>

## coff::RemoveSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 407 · prototype

```
void coff::RemoveSection(RawCoff * rawCoff,size_t sectionIndex)
```

[Разбор связанной реализации](symbols-0994.md#sym-993285)

Комментарий исходника

```
removes a section with the given index
```

<a id="sym-993350"></a>

## coff::RemoveAssociatedComdatSections

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 412 · prototype

```
void coff::RemoveAssociatedComdatSections(RawCoff * rawCoff,size_t sectionIndex)
```

[Разбор связанной реализации](symbols-0994.md#sym-993286)

Комментарий исходника

```
removes all COMDAT sections that have the given section index as their associated section.
(e.g. a COMDAT section with associative section 0x5 only needs to become part of the image if
section 5 is also part of the image).
```

<a id="sym-993351"></a>

## coff::GatherUnresolvedSymbolDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 416 · prototype

```
UnresolvedSymbolDB * coff::GatherUnresolvedSymbolDatabase(ObjFile * file,uint32_t uniqueId)
```

[Разбор связанной реализации](symbols-0994.md#sym-993291)

Комментарий исходника

```
unique ID must uniquely identify this ObjFile. each obj file with a unique name must have a unique ID
```

<a id="sym-993352"></a>

## coff::DestroyDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 417 · prototype

```
void coff::DestroyDatabase(UnresolvedSymbolDB * db)
```

[Разбор связанной реализации](symbols-0994.md#sym-993292)

<a id="sym-993353"></a>

## coff::GatherExternalSymbolDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 420 · prototype

```
ExternalSymbolDB * coff::GatherExternalSymbolDatabase(ObjFile * file,uint32_t uniqueId)
```

[Разбор связанной реализации](symbols-0994.md#sym-993294)

Комментарий исходника

```
unique ID must uniquely identify this ObjFile. each obj file with a unique name must have a unique ID
```

<a id="sym-993354"></a>

## coff::DestroyDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 421 · prototype

```
void coff::DestroyDatabase(ExternalSymbolDB * db)
```

[Разбор связанной реализации](symbols-0994.md#sym-993295)

<a id="sym-993355"></a>

## coff::GatherDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 425 · prototype

```
CoffDB * coff::GatherDatabase(ObjFile * file,uint32_t uniqueId)
```

[Разбор связанной реализации](symbols-0994.md#sym-993288)

Комментарий исходника

```
unique ID must uniquely identify this ObjFile. each obj file with a unique name must have a unique ID
```

<a id="sym-993356"></a>

## coff::DestroyDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 426 · prototype

```
void coff::DestroyDatabase(CoffDB * db)
```

[Разбор связанной реализации](symbols-0994.md#sym-993289)

<a id="sym-993357"></a>

## coff::GetIndexCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 429 · prototype

```
size_t coff::GetIndexCount(const CoffDB * coffDb)
```

[Разбор связанной реализации](symbols-0994.md#sym-993296)

<a id="sym-993358"></a>

## coff::GetSymbolByIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 430 · prototype

```
const Symbol * coff::GetSymbolByIndex(const CoffDB * coffDb,size_t index)
```

[Разбор связанной реализации](symbols-0994.md#sym-993297)

<a id="sym-993359"></a>

## coff::GetSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 432 · prototype

```
const ImmutableString & coff::GetSymbolName(const CoffDB * coffDb,const Symbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993298)

<a id="sym-993360"></a>

## coff::GetRelocationDstSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 433 · prototype

```
const ImmutableString & coff::GetRelocationDstSymbolName(const CoffDB * coffDb,const Relocation * relocation)
```

[Разбор связанной реализации](symbols-0994.md#sym-993299)

<a id="sym-993361"></a>

## coff::GetUnresolvedSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 434 · prototype

```
const ImmutableString & coff::GetUnresolvedSymbolName(const CoffDB * coffDb,size_t unresolvedSymbolIndex)
```

[Разбор связанной реализации](symbols-0994.md#sym-993300)

<a id="sym-993362"></a>

## coff::GetRelocationSrcSymbolType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 436 · prototype

```
SymbolType::Enum coff::GetRelocationSrcSymbolType(const Relocation * relocation)
```

[Разбор связанной реализации](symbols-0994.md#sym-993301)

<a id="sym-993363"></a>

## coff::GetRelocationDstSymbolType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 437 · prototype

```
SymbolType::Enum coff::GetRelocationDstSymbolType(const Relocation * relocation)
```

[Разбор связанной реализации](symbols-0994.md#sym-993302)

<a id="sym-993364"></a>

## coff::FindCrtSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 441 · prototype

```
const CrtSection * coff::FindCrtSection(const CoffDB * coffDb,const ImmutableString & sectionName,uint32_t sectionSize)
```

[Разбор связанной реализации](symbols-0994.md#sym-993303)

Комментарий исходника

```
finds a CRT section with the given name and size. returns nullptr if not found or ambiguous
```

<a id="sym-993365"></a>

## coff::FindMatchingCrtSections

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 444 · prototype

```
std::vector<const CrtSection * > coff::FindMatchingCrtSections(const CoffDB * coffDb,const ImmutableString & sectionName,uint32_t sectionSize)
```

[Разбор связанной реализации](symbols-0994.md#sym-993304)

Комментарий исходника

```
finds all matching CRT sections
```

<a id="sym-993366"></a>

## coff::FindCoffSuffix

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 447 · prototype

```
uint32_t coff::FindCoffSuffix(const ImmutableString & symbolName)
```

[Разбор связанной реализации](symbols-0994.md#sym-993305)

<a id="sym-993367"></a>

## coff::GetRelocationDestinationSectionCharacteristics

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 451 · prototype

```
uint32_t coff::GetRelocationDestinationSectionCharacteristics(const coff::CoffDB * coffDb,const coff::Relocation * relocation)
```

[Разбор связанной реализации](symbols-0994.md#sym-993306)

Комментарий исходника

```
returns 0 if the relocation destination section is invalid
```

<a id="sym-993368"></a>

## coff::GetBaseAddress

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 455 · prototype

```
const void * coff::GetBaseAddress(const ObjFile * file)
```

[Разбор связанной реализации](symbols-0994.md#sym-993307)

Комментарий исходника

```
ACCESS
```

<a id="sym-993369"></a>

## coff::IsFunctionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 457 · prototype

```
bool coff::IsFunctionSymbol(SymbolType::Enum type)
```

[Разбор связанной реализации](symbols-0994.md#sym-993308)

<a id="sym-993370"></a>

## coff::GetCoffSuffix

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 459 · prototype

```
char coff::GetCoffSuffix(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993309)

<a id="sym-993371"></a>

## coff::GetWideCoffSuffix

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 460 · prototype

```
wchar_t coff::GetWideCoffSuffix(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993310)

<a id="sym-993372"></a>

## coff::GetTlsSectionName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 462 · prototype

```
const ImmutableString & coff::GetTlsSectionName(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993311)

<a id="sym-993373"></a>

## coff::IsInterestingSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 465 · prototype

```
bool coff::IsInterestingSymbol(const ImmutableString & name)
```

[Разбор связанной реализации](symbols-0994.md#sym-993312)

<a id="sym-993374"></a>

## coff::IsMSVCJustMyCodeSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Coff.h, строка 466 · prototype

```
bool coff::IsMSVCJustMyCodeSection(const char * sectionName)
```

[Разбор связанной реализации](symbols-0994.md#sym-993313)

<a id="sym-993375"></a>

## Destroy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.cpp, строка 13 · function

```
void Destroy(T * &)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-993376"></a>

## Destroy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.cpp, строка 16 · function

```
void Destroy(coff::CoffDB * & database)
```

Передаёт управление coff::DestroyDatabase с аргументами database. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает coff::DestroyDatabase(database)
```

<a id="sym-993377"></a>

## Destroy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.cpp, строка 22 · function

```
void Destroy(coff::ExternalSymbolDB * & database)
```

Передаёт управление coff::DestroyDatabase с аргументами database. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает coff::DestroyDatabase(database)
```

<a id="sym-993378"></a>

## CoffCache::CoffCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.cpp, строка 28 · function

```
CoffCache::CoffCache(void)
```

Передаёт управление m_cache.reserve с аргументами 4096u. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает m_cache.reserve(4096u)
```

<a id="sym-993379"></a>

## CoffCache::~CoffCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.cpp, строка 35 · function

```
CoffCache::~CoffCache(void)
```

AST · строки 35–42

```
37 Цикл — for (auto it = m_cache.begin(); it != m_cache.end(); ++it)
39   Объявляет — T* database = it->second;
40   Вызывает Destroy(database)
```

<a id="sym-993380"></a>

## CoffCache::Update

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.cpp, строка 46 · function

```
void CoffCache::Update(const ImmutableString & coffIdentifier,T * database)
```

AST · строки 46–62

```
48 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
52 Объявляет — const std::pair<typename Cache::iterator, bool>& insertPair = m_cache.emplace(coffIdentifier, nullptr);
53 Объявляет — T*& data = insertPair.first->second;
55 Если (!insertPair.second)
58   Вызывает Destroy(data)
61 Записывает в data значение database
```

<a id="sym-993381"></a>

## CoffCache::Lookup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.cpp, строка 66 · function

```
const T * CoffCache::Lookup(const ImmutableString & coffIdentifier) const
```

AST · строки 66–77

```
68 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
70 Объявляет — const auto it = m_cache.find(coffIdentifier);
71 Если (it != m_cache.end())
73   Возвращает it->second
76 Возвращает nullptr
```

<a id="sym-993382"></a>

## CoffCache::Contains

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.cpp, строка 81 · function

```
bool CoffCache::Contains(const ImmutableString & coffIdentifier) const
```

AST · строки 81–85

```
83 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
84 Возвращает (m_cache.find(coffIdentifier) != m_cache.end())
```

<a id="sym-993383"></a>

## CoffCache::CoffCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.h, строка 18 · prototype

```
CoffCache::CoffCache(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993378)

<a id="sym-993384"></a>

## CoffCache::~CoffCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.h, строка 19 · prototype

```
CoffCache::~CoffCache(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993379)

<a id="sym-993385"></a>

## CoffCache::Update

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.h, строка 24 · prototype

```
void CoffCache::Update(const ImmutableString & coffIdentifier,T * database)
```

[Разбор связанной реализации](symbols-0994.md#sym-993380)

Комментарий исходника

```
updates an entry in the cache. if it already exists, the existing one will be deleted.
takes ownership over the database.
thread-safe.
```

<a id="sym-993386"></a>

## CoffCache::Lookup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.h, строка 27 · prototype

```
const T * CoffCache::Lookup(const ImmutableString & coffIdentifier) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993381)

Комментарий исходника

```
returns a database associated with a certain COFF id.
```

<a id="sym-993387"></a>

## CoffCache::Contains

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffCache.h, строка 29 · prototype

```
bool CoffCache::Contains(const ImmutableString & coffIdentifier) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993382)

<a id="sym-993388"></a>

## coffDetail::GetCoffType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.cpp, строка 27 · function

```
CoffType::Enum coffDetail::GetCoffType(const void * imageBase)
```

AST · строки 27–87

```
31 Объявляет — const IMAGE_DOS_HEADER* dosHeader = pointer::As<const IMAGE_DOS_HEADER*>(imageBase);
32 Если (dosHeader->e_magic == IMAGE_DOS_SIGNATURE)
34   Вызывает LC_ERROR_DEV("Unhandled DOS image in COFF file")
35   Возвращает CoffType::UNKNOWN
41 Объявляет — const IMPORT_OBJECT_HEADER* importHeader = pointer::As<const IMPORT_OBJECT_HEADER*>(imageBase);
42 Если ((importHeader->Sig1 == IMAGE_FILE_MACHINE_UNKNOWN) && (importHeader->Sig2 == IMPORT_OBJECT_HDR_SIG2))
46   Объявляет — const ANON_OBJECT_HEADER_BIGOBJ* bigobjHeader = pointer::As<const ANON_OBJECT_HEADER_BIGOBJ*>(imageBase);
47   Если ((bigobjHeader->Version >= 2u) && memcmp(&bigobjHeader->ClassID, BIGOBJ_MAGIC_UUID, sizeof(BIGOBJ_MAGIC_UUID)) == 0)
50     Если (bigobjHeader->Machine != EXPECTED_MACHINE)
52       Вызывает LC_ERROR_DEV("Unknown machine in COFF file")
53       Возвращает CoffType::UNKNOWN
56     Возвращает CoffType::BIGOBJ
58   Иначе
61     Если (importHeader->Machine != EXPECTED_MACHINE)
63       Вызывает LC_ERROR_DEV("Unknown machine in COFF file")
64       Возвращает CoffType::UNKNOWN
67     Возвращает CoffType::IMPORT_LIBRARY
72 Объявляет — const IMAGE_FILE_HEADER* imageHeader = pointer::As<const IMAGE_FILE_HEADER*>(imageBase);
73 Если (imageHeader->SizeOfOptionalHeader != 0u)
75   Вызывает LC_ERROR_DEV("Unknown COFF file format")
76   Возвращает CoffType::UNKNOWN
80 Если (imageHeader->Machine != EXPECTED_MACHINE)
82   Вызывает LC_ERROR_DEV("Unknown machine in COFF file")
83   Возвращает CoffType::UNKNOWN
86 Возвращает CoffType::COFF
```

<a id="sym-993389"></a>

## coffDetail::GetRelocationCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.cpp, строка 90 · function

```
unsigned int coffDetail::GetRelocationCount(const void * imageBase,const IMAGE_SECTION_HEADER * section)
```

AST · строки 90–112

```
92 Объявляет — const DWORD relocationCount = section->NumberOfRelocations;
104 Объявляет — const bool hasOverflow = ((section->Characteristics & IMAGE_SCN_LNK_NRELOC_OVFL) != 0u);
105 Если ((relocationCount == 0xFFFF) && hasOverflow)
107   Объявляет — const IMAGE_RELOCATION* firstRelocation = pointer::Offset<const IMAGE_RELOCATION*>(imageBase, section->PointerToRelocations);
108   Возвращает firstRelocation->RelocCount
111 Возвращает relocationCount
```

<a id="sym-993390"></a>

## coffDetail::GetCoffType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 50 · prototype

```
CoffType::Enum coffDetail::GetCoffType(const void * imageBase)
```

[Разбор связанной реализации](symbols-0994.md#sym-993388)

<a id="sym-993391"></a>

## coffDetail::GetRelocationCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 53 · prototype

```
unsigned int coffDetail::GetRelocationCount(const void * imageBase,const IMAGE_SECTION_HEADER * section)
```

[Разбор связанной реализации](symbols-0994.md#sym-993389)

Комментарий исходника

```
returns the number of relocations
```

<a id="sym-993392"></a>

## coffDetail::GetSectionIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 57 · function

```
uint32_t coffDetail::GetSectionIndex(const SymbolType * symbol)
```

AST · строки 57–70

```
66 Операция — typedef typename std::make_unsigned<decltype(symbol->SectionNumber)>::type UnsignedSectionNumberType;
68 Объявляет — const uint32_t sectionIndex = static_cast<uint32_t>(static_cast<UnsignedSectionNumberType>(symbol->SectionNumber) - 1u);
69 Возвращает sectionIndex
```

<a id="sym-993393"></a>

## coffDetail::GetAssociatedComdatSectionIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 75 · prototype

```
uint32_t coffDetail::GetAssociatedComdatSectionIndex(const AuxSymbolType * symbol)
```

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-993394"></a>

## coffDetail::GetAssociatedComdatSectionIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 79 · function

```
uint32_t coffDetail::GetAssociatedComdatSectionIndex(const IMAGE_AUX_SYMBOL * symbol)
```

AST · строки 79–84

```
81 Операция — typedef std::make_unsigned<decltype(symbol->Section.Number)>::type UnsignedSectionNumberType;
82 Объявляет — const uint32_t sectionIndex = static_cast<uint32_t>(static_cast<UnsignedSectionNumberType>(symbol->Section.Number) - 1u);
83 Возвращает sectionIndex
```

<a id="sym-993395"></a>

## coffDetail::GetAssociatedComdatSectionIndex

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 87 · function

```
uint32_t coffDetail::GetAssociatedComdatSectionIndex(const IMAGE_AUX_SYMBOL_EX * symbol)
```

AST · строки 87–98

```
89 Операция — typedef std::make_unsigned<decltype(symbol->Section.Number)>::type UnsignedSectionNumberType;
90 Операция — typedef std::make_unsigned<decltype(symbol->Section.HighNumber)>::type UnsignedHighSectionNumberType;
92 Объявляет — const uint32_t sectionIndex = static_cast<uint32_t>(static_cast<UnsignedSectionNumberType>(symbol->Section.Number) - 1u);
95 Объявляет — const uint32_t highSectionIndex = static_cast<uint32_t>(static_cast<UnsignedHighSectionNumberType>(symbol->Section.HighNumber));
97 Возвращает (highSectionIndex << 16u) | sectionIndex
```

<a id="sym-993396"></a>

## coffDetail::IsFunctionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 102 · function

```
bool coffDetail::IsFunctionSymbol(const SymbolType * symbol)
```

Возвращает результат ISFCN с аргументами symbol->Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает ISFCN(symbol->Type)
```

<a id="sym-993397"></a>

## coffDetail::IsUndefinedSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 125 · function

```
bool coffDetail::IsUndefinedSymbol(const SymbolType * symbol)
```

AST · строки 125–128

```
127 Возвращает (symbol->SectionNumber == IMAGE_SYM_UNDEFINED)
```

<a id="sym-993398"></a>

## coffDetail::IsAbsoluteSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 131 · function

```
bool coffDetail::IsAbsoluteSymbol(const SymbolType * symbol)
```

AST · строки 131–134

```
133 Возвращает (symbol->SectionNumber == IMAGE_SYM_ABSOLUTE)
```

<a id="sym-993399"></a>

## coffDetail::IsDebugSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 137 · function

```
bool coffDetail::IsDebugSymbol(const SymbolType * symbol)
```

AST · строки 137–140

```
139 Возвращает (symbol->SectionNumber == IMAGE_SYM_DEBUG)
```

<a id="sym-993400"></a>

## coffDetail::IsSectionSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 144 · function

```
bool coffDetail::IsSectionSymbol(const SymbolType * symbol)
```

AST · строки 144–165

```
151 Если (symbol->NumberOfAuxSymbols > 0u)
158   Если ((symbol->StorageClass == IMAGE_SYM_CLASS_STATIC) && (symbol->Value == 0u))
160     Возвращает true
164 Возвращает false
```

<a id="sym-993401"></a>

## coffDetail::IsLabelSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 169 · function

```
bool coffDetail::IsLabelSymbol(const SymbolType * symbol)
```

AST · строки 169–181

```
171 Если (symbol->StorageClass == IMAGE_SYM_CLASS_LABEL)
173   Возвращает true
175 Иначе
175   Если (symbol->StorageClass == IMAGE_SYM_CLASS_UNDEFINED_LABEL)
177     Возвращает true
180 Возвращает false
```

<a id="sym-993402"></a>

## coffDetail::IsDebugRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 187 · function

```
bool coffDetail::IsDebugRelocation(const IMAGE_RELOCATION * relocation)
```

AST · строки 187–194

```
189 Ветка препроцессора — #if LC_64_BIT
190   Возвращает (relocation->Type == IMAGE_REL_AMD64_SECTION)
191   Ветка препроцессора — #else
192     Возвращает (relocation->Type == IMAGE_REL_I386_SECTION)
```

<a id="sym-993403"></a>

## coffDetail::IsDiscardableSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 200 · function

```
bool coffDetail::IsDiscardableSection(const IMAGE_SECTION_HEADER * section)
```

AST · строки 200–203

```
202 Возвращает (section->Characteristics & IMAGE_SCN_MEM_DISCARDABLE) != 0u
```

<a id="sym-993404"></a>

## coffDetail::IsPartOfImage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 205 · function

```
bool coffDetail::IsPartOfImage(const IMAGE_SECTION_HEADER * section)
```

AST · строки 205–209

```
208 Возвращает (section->Characteristics & IMAGE_SCN_LNK_REMOVE) == 0u
```

<a id="sym-993405"></a>

## coffDetail::IsComdatSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 211 · function

```
bool coffDetail::IsComdatSection(const IMAGE_SECTION_HEADER * section)
```

AST · строки 211–214

```
213 Возвращает (section->Characteristics & IMAGE_SCN_LNK_COMDAT) != 0u
```

<a id="sym-993406"></a>

## coffDetail::IsDirectiveSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 216 · function

```
bool coffDetail::IsDirectiveSection(const IMAGE_SECTION_HEADER * section)
```

AST · строки 216–221

```
220 Возвращает (section->Characteristics & IMAGE_SCN_LNK_INFO) != 0u
```

<a id="sym-993407"></a>

## coffDetail::IsCodeSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 223 · function

```
bool coffDetail::IsCodeSection(uint32_t characteristics)
```

AST · строки 223–226

```
225 Возвращает (characteristics & IMAGE_SCN_MEM_EXECUTE) != 0u
```

<a id="sym-993408"></a>

## coffDetail::IsReadSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 228 · function

```
bool coffDetail::IsReadSection(uint32_t characteristics)
```

AST · строки 228–231

```
230 Возвращает (characteristics & IMAGE_SCN_MEM_READ) != 0u
```

<a id="sym-993409"></a>

## coffDetail::IsWriteSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 233 · function

```
bool coffDetail::IsWriteSection(uint32_t characteristics)
```

AST · строки 233–236

```
235 Возвращает (characteristics & IMAGE_SCN_MEM_WRITE) != 0u
```

<a id="sym-993410"></a>

## coffDetail::GetNumberOfSections

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 240 · function

```
uint32_t coffDetail::GetNumberOfSections(const void * imageBase)
```

AST · строки 240–244

```
242 Объявляет — const HeaderType* header = pointer::As<const HeaderType*>(imageBase);
243 Возвращает header->NumberOfSections
```

<a id="sym-993411"></a>

## coffDetail::GetNumberOfSymbols

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 248 · function

```
uint32_t coffDetail::GetNumberOfSymbols(const void * imageBase)
```

AST · строки 248–252

```
250 Объявляет — const HeaderType* header = pointer::As<const HeaderType*>(imageBase);
251 Возвращает header->NumberOfSymbols
```

<a id="sym-993412"></a>

## coffDetail::GetSectionHeader

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 256 · function

```
const IMAGE_SECTION_HEADER * coffDetail::GetSectionHeader(const void * imageBase)
```

AST · строки 256–259

```
258 Возвращает pointer::Offset<const IMAGE_SECTION_HEADER*>(imageBase, sizeof(HeaderType))
```

<a id="sym-993413"></a>

## coffDetail::GetSymbolTable

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 263 · function

```
const void * coffDetail::GetSymbolTable(const void * imageBase)
```

AST · строки 263–267

```
265 Объявляет — const HeaderType* header = pointer::As<const HeaderType*>(imageBase);
266 Возвращает pointer::Offset<const void*>(imageBase, header->PointerToSymbolTable)
```

<a id="sym-993414"></a>

## coffDetail::GetStringTable

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 271 · function

```
const char * coffDetail::GetStringTable(const void * symbolTable,uint32_t symbolCount)
```

AST · строки 271–275

```
274 Возвращает pointer::Offset<const char*>(symbolTable, sizeof(SymbolType)*symbolCount)
```

<a id="sym-993415"></a>

## coffDetail::GetSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 279 · function

```
const SymbolType * coffDetail::GetSymbol(const void * symbolTable,size_t index)
```

AST · строки 279–282

```
281 Возвращает pointer::Offset<const SymbolType*>(symbolTable, index * sizeof(SymbolType))
```

<a id="sym-993416"></a>

## coffDetail::GetArchiveMemberSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 286 · function

```
uint32_t coffDetail::GetArchiveMemberSize(const IMAGE_ARCHIVE_MEMBER_HEADER * header)
```

AST с фрагментами · строки 286–294

```
290 Объявляет — uint32_t size = 0u;
291 Вызывает sscanf_s(reinterpret_cast<const char*>(header->Size), "%" SCNu32, &size)
293 Возвращает size
```

<a id="sym-993417"></a>

## coffDetail::PadArchiveMemberSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CoffDetail.h, строка 297 · function

```
uint32_t coffDetail::PadArchiveMemberSize(uint32_t size)
```

AST · строки 297–302

```
301 Возвращает size + (size & 1u)
```

<a id="sym-993418"></a>

## __anon4bb42dd40111::CompilerEnvironmentCache::CompilerEnvironmentCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 29 · function

```
__anon4bb42dd40111::CompilerEnvironmentCache::CompilerEnvironmentCache(void)
```

AST · строки 29–32

```
30 Инициализирует — : m_cache(16u)
31 Пустое тело функции.
```

<a id="sym-993419"></a>

## __anon4bb42dd40111::CompilerEnvironmentCache::~CompilerEnvironmentCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 34 · function

```
__anon4bb42dd40111::CompilerEnvironmentCache::~CompilerEnvironmentCache(void)
```

AST · строки 34–41

```
36 Цикл — for (auto it = m_cache.begin(); it != m_cache.end(); ++it)
38   Объявляет — Process::Environment env = it->second;
39   Вызывает Process::DestroyEnvironment(env)
```

<a id="sym-993420"></a>

## __anon4bb42dd40111::CompilerEnvironmentCache::Insert

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 43 · function

```
void __anon4bb42dd40111::CompilerEnvironmentCache::Insert(const wchar_t * key,const Process::Environment & value)
```

AST · строки 43–56

```
46 Объявляет — auto it = m_cache.find(key);
47 Если (it != m_cache.end())
49   Вызывает Process::DestroyEnvironment(it->second)
50   Записывает в it->second значение value
51   Завершает вызов без значения
55 Записывает в m_cache[key] значение value
```

<a id="sym-993421"></a>

## __anon4bb42dd40111::CompilerEnvironmentCache::Fetch

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 58 · function

```
Process::Environment __anon4bb42dd40111::CompilerEnvironmentCache::Fetch(const wchar_t * key)
```

AST · строки 58–67

```
60 Объявляет — const auto it = m_cache.find(key);
61 Если (it != m_cache.end())
63   Возвращает it->second
66 Возвращает Process::Environment { 0u, nullptr }
```

<a id="sym-993422"></a>

## __anon4bb42dd40111::DetermineRelativePathToVcvarsFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 78 · function

```
std::vector<const wchar_t * > __anon4bb42dd40111::DetermineRelativePathToVcvarsFile(const wchar_t * absolutePathToCompilerExe)
```

AST · строки 78–137

```
81 Объявляет — std::vector<const wchar_t*> paths;
82 Вызывает paths.reserve(5u)
86 Объявляет — wchar_t lowercaseAbsolutePathToCompilerExe[MAX_PATH] = {};
87 Вызывает wcscpy_s(lowercaseAbsolutePathToCompilerExe, absolutePathToCompilerExe)
88 Вызывает _wcslwr_s(lowercaseAbsolutePathToCompilerExe)
91 Если (string::Contains(lowercaseAbsolutePathToCompilerExe, L"bin\\hostx86\\x86"))
93   Вызывает paths.push_back(L"\\..\\..\\..\\..\\..\\..\\Auxiliary\\Build\\vcvars32.bat")
95 Иначе
95   Если (string::Contains(lowercaseAbsolutePathToCompilerExe, L"bin\\hostx86\\x64"))
97     Вызывает paths.push_back(L"\\..\\..\\..\\..\\..\\..\\Auxiliary\\Build\\vcvarsx86_amd64.bat")
99   Иначе
99     Если (string::Contains(lowercaseAbsolutePathToCompilerExe, L"bin\\hostx64\\x64"))
101       Вызывает paths.push_back(L"\\..\\..\\..\\..\\..\\..\\Auxiliary\\Build\\vcvars64.bat")
103     Иначе
103       Если (string::Contains(lowercaseAbsolutePathToCompilerExe, L"bin\\hostx64\\x86"))
105         Вызывает paths.push_back(L"\\..\\..\\..\\..\\..\\..\\Auxiliary\\Build\\vcvarsamd64_x86.bat")
109       Иначе
109         Если (string::Contains(lowercaseAbsolutePathToCompilerExe, L"vc\\bin\\amd64_x86"))
111           Вызывает paths.push_back(L"\\vcvarsamd64_x86.bat")
113         Иначе
113           Если (string::Contains(lowercaseAbsolutePathToCompilerExe, L"vc\\bin\\x86_amd64"))
115             Вызывает paths.push_back(L"\\vcvarsx86_amd64.bat")
117           Иначе
117             Если (string::Contains(lowercaseAbsolutePathToCompilerExe, L"vc\\bin\\amd64"))
119               Вызывает paths.push_back(L"\\vcvars64.bat")
121             Иначе
121               Если (string::Contains(lowercaseAbsolutePathToCompilerExe, L"vc\\bin"))
123                 Вызывает paths.push_back(L"\\vcvars32.bat")
128               Иначе
130                 Вызывает paths.push_back(L"\\vcvars64.bat")
131                 Вызывает paths.push_back(L"\\vcvarsamd64_x86.bat")
132                 Вызывает paths.push_back(L"\\vcvarsx86_amd64.bat")
133                 Вызывает paths.push_back(L"\\vcvars32.bat")
136 Возвращает paths
```

<a id="sym-993423"></a>

## compiler::CreateEnvironmentCacheEntry

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 141 · function

```
Process::Environment compiler::CreateEnvironmentCacheEntry(const wchar_t * absolutePathToCompilerExe)
```

AST · строки 141–302

```
143 Вызывает LC_LOG_DEV("Creating environment cache entry for %S", absolutePathToCompilerExe)
148 Объявляет — const Filesystem::Path toolFilename = Filesystem::GetFilename(absolutePathToCompilerExe);
151 Если (string::Matches(toolFilename.GetString(), L"clang.exe"))
153   Возвращает Process::Environment { 0u, nullptr }
155 Иначе
155   Если (string::Matches(toolFilename.GetString(), L"clang++.exe"))
157     Возвращает Process::Environment { 0u, nullptr }
159   Иначе
159     Если (string::Matches(toolFilename.GetString(), L"clang-cl.exe"))
161       Возвращает Process::Environment { 0u, nullptr }
163     Иначе
163       Если (string::Matches(toolFilename.GetString(), L"clang-cpp.exe"))
165         Возвращает Process::Environment { 0u, nullptr }
167       Иначе
167         Если (string::Matches(toolFilename.GetString(), L"verse-clang-cl.exe"))
169           Возвращает Process::Environment { 0u, nullptr }
173         Иначе
173           Если (string::Matches(toolFilename.GetString(), L"lld.exe"))
175             Возвращает Process::Environment { 0u, nullptr }
177           Иначе
177             Если (string::Matches(toolFilename.GetString(), L"lld-link.exe"))
179               Возвращает Process::Environment { 0u, nullptr }
181             Иначе
181               Если (string::Matches(toolFilename.GetString(), L"ld.lld.exe"))
183                 Возвращает Process::Environment { 0u, nullptr }
185               Иначе
185                 Если (string::Matches(toolFilename.GetString(), L"ld64.lld.exe"))
187                   Возвращает Process::Environment { 0u, nullptr }
191 Объявляет — const double timeout = static_cast<double>(appSettings::g_prewarmTimeout->GetValue()) / 1000.0;
192 Объявляет — const std::wstring path = Filesystem::GetDirectory(absolutePathToCompilerExe).GetString();
195 Объявляет — const std::vector<const wchar_t*>& relativePathsToVcvarsFile = DetermineRelativePathToVcvarsFile(absolutePathToCompilerExe);
196 Цикл — for (size_t i = 0u; i < relativePathsToVcvarsFile.size(); ++i)
198   Объявляет — std::wstring pathToVcvars(path);
199   Обновляет pathToVcvars операцией += с relativePathsToVcvarsFile[i]
201   Вызывает LC_LOG_DEV("Trying vcvars*.bat at %S", pathToVcvars.c_str())
203   Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(pathToVcvars.c_str());
204   Если (Filesystem::DoesExist(attributes))
214     Объявляет — const std::wstring& cmdPath = environment::GetVariable(L"COMSPEC", L"cmd");
215     Объявляет — std::wstring commandLine(L"/c \"call \"");
216     Обновляет commandLine операцией += с pathToVcvars
220     Обновляет commandLine операцией += с L"\" & call set LPP_TOOLCHAIN_EXIT_CODE=%^ERRORLEVEL% & call pause \""
222     Объявляет — Process::Context* vcvarsProcess = Process::Spawn(cmdPath.c_str(), nullptr, commandLine.c_str(), nullptr, Process::SpawnFlags::NO_WINDOW);
226     Объявляет — const uint64_t startTimestamp = timeStamp::Get();
227     Объявляет — bool shownWarning = false;
229     Объявляет — Process::Environment environment = {};
230     Объявляет — const wchar_t* toolchainExitCodeStr = nullptr;
231     Цикл — for (;;)
234       Вызывает Process::Suspend(vcvarsProcess)
235       Записывает в environment значение Process::CreateEnvironment(vcvarsProcess)
236       Вызывает Process::Resume(vcvarsProcess)
238       Если (environment.data)
240         Записывает в toolchainExitCodeStr значение string::Find(static_cast<const wchar_t*>(environment.data), environment.size / sizeof(wchar_t), L"LPP_TOOLCHAIN_EXIT_CODE", wcslen(L"LPP_TOOLCHAIN_EXIT_CODE"))
241         Если (toolchainExitCodeStr)
243           Объявляет — const wchar_t* exitCodeStr = toolchainExitCodeStr + wcslen(L"LPP_TOOLCHAIN_EXIT_CODE") + 1u;
244           Если (*exitCodeStr != '%')
247             Выходит из ближайшего цикла или switch — break;
253       Вызывает Process::DestroyEnvironment(environment)
254       Вызывает Thread::Current::SleepMilliSeconds(20u)
259       Объявляет — const uint64_t delta = timeStamp::Get() - startTimestamp;
260       Если ((timeStamp::ToSeconds(delta) >= 5.0) && (!shownWarning))
262         Вызывает LC_WARNING_USER("Prewarming compiler/linker environment for %S is taking suspiciously long.", pathToVcvars.c_str())
263         Записывает в shownWarning значение true
267       Если (timeStamp::ToSeconds(delta) >= timeout)
269         Вызывает LC_WARNING_USER("Prewarming compiler/linker environment for %S took too long and was aborted.", pathToVcvars.c_str())
270         Возвращает Process::Environment { 0u, nullptr }
276     Объявляет — CriticalSection::ScopedLock lock(&g_compilerCacheCS);
277     Вызывает g_compilerEnvironmentCache.Insert(absolutePathToCompilerExe, environment)
282     Объявляет — const unsigned int toolchainExitCode = string::StringToInt<unsigned int>(toolchainExitCodeStr + wcslen(L"LPP_TOOLCHAIN_EXIT_CODE") + 1u);
283     Если (toolchainExitCode != 0u)
285       Вызывает LC_WARNING_USER("Prewarming environment cache for %S failed with exit code %u", pathToVcvars.c_str(), toolchainExitCode)
289     Вызывает Process::Terminate(vcvarsProcess)
290     Вызывает Process::Destroy(vcvarsProcess)
292     Возвращает environment
294   Иначе
296     Вызывает LC_LOG_DEV("%S does not exist", pathToVcvars.c_str())
300 Вызывает LC_WARNING_USER("Cannot determine vcvars*.bat environment for compiler/linker %S", absolutePathToCompilerExe)
301 Возвращает Process::Environment { 0u, nullptr }
```

<a id="sym-993424"></a>

## compiler::GetEnvironmentFromCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 305 · function

```
Process::Environment compiler::GetEnvironmentFromCache(const wchar_t * absolutePathToCompilerExe)
```

AST · строки 305–309

```
307 Объявляет — CriticalSection::ScopedLock lock(&g_compilerCacheCS);
308 Возвращает g_compilerEnvironmentCache.Fetch(absolutePathToCompilerExe)
```

<a id="sym-993425"></a>

## compiler::UpdateEnvironmentCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 312 · function

```
Process::Environment compiler::UpdateEnvironmentCache(const wchar_t * absolutePathToCompilerExe)
```

AST · строки 312–321

```
314 Объявляет — Process::Environment environment = GetEnvironmentFromCache(absolutePathToCompilerExe);
315 Если (environment.data)
317   Возвращает environment
320 Возвращает CreateEnvironmentCacheEntry(absolutePathToCompilerExe)
```

<a id="sym-993426"></a>

## compiler::DetermineCompilerType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 324 · function

```
compiler::CompilerType::Enum compiler::DetermineCompilerType(const wchar_t * compilerPath)
```

AST · строки 324–346

```
327 Объявляет — const std::wstring lowerCaseCompilerPath = string::ToLower(Filesystem::GetFilename(compilerPath).GetString());
328 Если (string::Contains(lowerCaseCompilerPath.c_str(), L"clang"))
330   Возвращает CompilerType::CLANG
332 Иначе
332   Если (string::Contains(lowerCaseCompilerPath.c_str(), L"clang++"))
334     Возвращает CompilerType::CLANG
336   Иначе
336     Если (string::Contains(lowerCaseCompilerPath.c_str(), L"clang-cl"))
338       Возвращает CompilerType::CLANG
340     Иначе
340       Если (string::Contains(lowerCaseCompilerPath.c_str(), L"clang-cpp"))
342         Возвращает CompilerType::CLANG
345 Возвращает CompilerType::CL
```

<a id="sym-993427"></a>

## compiler::DetermineLinkerType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 349 · function

```
compiler::LinkerType::Enum compiler::DetermineLinkerType(const wchar_t * linkerPath)
```

AST · строки 349–371

```
352 Объявляет — const std::wstring lowerCaseLinkerPath = string::ToLower(Filesystem::GetFilename(linkerPath).GetString());
353 Если (string::Contains(lowerCaseLinkerPath.c_str(), L"lld"))
355   Возвращает LinkerType::LLD
357 Иначе
357   Если (string::Contains(lowerCaseLinkerPath.c_str(), L"lld-link"))
359     Возвращает LinkerType::LLD
361   Иначе
361     Если (string::Contains(lowerCaseLinkerPath.c_str(), L"ld.lld"))
363       Возвращает LinkerType::LLD
365     Иначе
365       Если (string::Contains(lowerCaseLinkerPath.c_str(), L"ld64.lld"))
367         Возвращает LinkerType::LLD
370 Возвращает LinkerType::LINK
```

<a id="sym-993428"></a>

## compiler::AddEnvironmentToCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.cpp, строка 374 · function

```
void compiler::AddEnvironmentToCache(const wchar_t * absolutePathToCompilerExe,Process::Environment * environment)
```

AST · строки 374–378

```
376 Объявляет — CriticalSection::ScopedLock lock(&g_compilerCacheCS);
377 Вызывает g_compilerEnvironmentCache.Insert(absolutePathToCompilerExe, *environment)
```

<a id="sym-993429"></a>

## compiler::CreateEnvironmentCacheEntry

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.h, строка 17 · prototype

```
Process::Environment compiler::CreateEnvironmentCacheEntry(const wchar_t * absolutePathToCompilerExe)
```

[Разбор связанной реализации](symbols-0994.md#sym-993423)

Комментарий исходника

```
creates a new entry in the cache for the given compiler .exe, and returns it
```

<a id="sym-993430"></a>

## compiler::GetEnvironmentFromCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.h, строка 21 · prototype

```
Process::Environment compiler::GetEnvironmentFromCache(const wchar_t * absolutePathToCompilerExe)
```

[Разбор связанной реализации](symbols-0994.md#sym-993424)

Комментарий исходника

```
gets the environment for a given compiler .exe from the cache.
returns nullptr if the environment is not yet in the cache.
```

<a id="sym-993431"></a>

## compiler::UpdateEnvironmentCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.h, строка 25 · prototype

```
Process::Environment compiler::UpdateEnvironmentCache(const wchar_t * absolutePathToCompilerExe)
```

[Разбор связанной реализации](symbols-0994.md#sym-993425)

Комментарий исходника

```
helper function that either creates a new entry in the cache if none exists yet,
or returns the one found in the cache.
```

<a id="sym-993432"></a>

## compiler::AddEnvironmentToCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.h, строка 28 · prototype

```
void compiler::AddEnvironmentToCache(const wchar_t * absolutePathToCompilerExe,Process::Environment * environment)
```

[Разбор связанной реализации](symbols-0994.md#sym-993428)

Комментарий исходника

```
BEGIN EPIC MOD - Allow overriding environment block for tools
```

<a id="sym-993433"></a>

## compiler::DetermineCompilerType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.h, строка 49 · prototype

```
CompilerType::Enum compiler::DetermineCompilerType(const wchar_t * compilerPath)
```

[Разбор связанной реализации](symbols-0994.md#sym-993426)

<a id="sym-993434"></a>

## compiler::DetermineLinkerType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Compiler.h, строка 51 · prototype

```
LinkerType::Enum compiler::DetermineLinkerType(const wchar_t * linkerPath)
```

[Разбор связанной реализации](symbols-0994.md#sym-993427)

<a id="sym-993435"></a>

## compilerOptions::CreatesPrecompiledHeader

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.cpp, строка 12 · function

```
bool compilerOptions::CreatesPrecompiledHeader(const char * options)
```

Возвращает результат string::Contains с аргументами options, "-Yc". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает string::Contains(options, "-Yc")
```

<a id="sym-993436"></a>

## compilerOptions::UsesPrecompiledHeader

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.cpp, строка 18 · function

```
bool compilerOptions::UsesPrecompiledHeader(const char * options)
```

Возвращает результат string::Contains с аргументами options, "-Yu". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает string::Contains(options, "-Yu")
```

<a id="sym-993437"></a>

## compilerOptions::GetPrecompiledHeaderPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.cpp, строка 24 · function

```
std::string compilerOptions::GetPrecompiledHeaderPath(const char * options)
```

AST · строки 24–46

```
26 Объявляет — const char* position = string::Find(options, "-Fp");
27 Если (position)
30   Объявляет — const char* pathBegin = position + 3u;
31   Если (pathBegin[0] == '"')
34     Объявляет — const char* pathEnd = string::Find(pathBegin + 1u, "\"");
35     Возвращает std::string(pathBegin + 1u, pathEnd)
37   Иначе
40     Объявляет — const char* pathEnd = string::Find(pathBegin, " ");
41     Возвращает std::string(pathBegin, pathEnd)
45 Возвращает std::string()
```

<a id="sym-993438"></a>

## compilerOptions::UsesC7DebugFormat

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.cpp, строка 49 · function

```
bool compilerOptions::UsesC7DebugFormat(const char * options)
```

Возвращает результат string::Contains с аргументами options, "-Z7". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает string::Contains(options, "-Z7")
```

<a id="sym-993439"></a>

## compilerOptions::UsesMinimalRebuild

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.cpp, строка 55 · function

```
bool compilerOptions::UsesMinimalRebuild(const char * options)
```

AST · строки 55–63

```
57 Если (string::Contains(options, "-Gm-"))
59   Возвращает false
62 Возвращает string::Contains(options, "-Gm")
```

<a id="sym-993440"></a>

## compilerOptions::CreatesPrecompiledHeader

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.h, строка 14 · prototype

```
bool compilerOptions::CreatesPrecompiledHeader(const char * options)
```

[Разбор связанной реализации](symbols-0994.md#sym-993435)

<a id="sym-993441"></a>

## compilerOptions::UsesPrecompiledHeader

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.h, строка 15 · prototype

```
bool compilerOptions::UsesPrecompiledHeader(const char * options)
```

[Разбор связанной реализации](symbols-0994.md#sym-993436)

<a id="sym-993442"></a>

## compilerOptions::GetPrecompiledHeaderPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.h, строка 16 · prototype

```
std::string compilerOptions::GetPrecompiledHeaderPath(const char * options)
```

[Разбор связанной реализации](symbols-0994.md#sym-993437)

<a id="sym-993443"></a>

## compilerOptions::UsesC7DebugFormat

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.h, строка 18 · prototype

```
bool compilerOptions::UsesC7DebugFormat(const char * options)
```

[Разбор связанной реализации](symbols-0994.md#sym-993438)

<a id="sym-993444"></a>

## compilerOptions::UsesMinimalRebuild

Source/Developer/Windows/LiveCodingServer/Private/External/LC_CompilerOptions.h, строка 19 · prototype

```
bool compilerOptions::UsesMinimalRebuild(const char * options)
```

[Разбор связанной реализации](symbols-0994.md#sym-993439)

<a id="sym-993445"></a>

## dia::SymbolName::SymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.cpp, строка 11 · function

```
dia::SymbolName::SymbolName(BSTR str)
```

Границы Ctags · строки 11–14

```
13 Пустое тело функции.
```

<a id="sym-993446"></a>

## dia::SymbolName::~SymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.cpp, строка 17 · function

```
dia::SymbolName::~SymbolName(void)
```

Границы Ctags · строки 17–23

```
19 Если (m_name)
21   Вызывает ::SysFreeString(m_name)
```

<a id="sym-993447"></a>

## dia::SymbolName::SymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.cpp, строка 26 · function

```
dia::SymbolName::SymbolName(SymbolName && other)
```

Выполняет присваивание other.m_name из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 26–30

```
29 Записывает в other.m_name значение nullptr
```

<a id="sym-993448"></a>

## dia::SymbolName::SymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.h, строка 21 · prototype

```
dia::SymbolName::SymbolName(BSTR str)
```

[Разбор связанной реализации](symbols-0994.md#sym-993445)

<a id="sym-993449"></a>

## dia::SymbolName::~SymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.h, строка 22 · prototype

```
dia::SymbolName::~SymbolName(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993446)

<a id="sym-993450"></a>

## dia::SymbolName::SymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.h, строка 25 · prototype

```
dia::SymbolName::SymbolName(SymbolName && other)
```

[Разбор связанной реализации](symbols-0994.md#sym-993447)

Комментарий исходника

```
symbol names can only be moved, never be copied
```

<a id="sym-993451"></a>

## dia::SymbolName::GetString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.h, строка 27 · function

```
const wchar_t * dia::SymbolName::GetString(void) const
```

AST · строки 27–30

```
29 Возвращает m_name
```

<a id="sym-993452"></a>

## dia::SymbolName::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.h, строка 35 · prototype

```
dia::SymbolName::LC_DISABLE_COPY(SymbolName)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-993453"></a>

## dia::SymbolName::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.h, строка 36 · prototype

```
dia::SymbolName::LC_DISABLE_ASSIGNMENT(SymbolName)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993454"></a>

## dia::SymbolName::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaSymbolName.h, строка 37 · prototype

```
dia::SymbolName::LC_DISABLE_MOVE_ASSIGNMENT(SymbolName)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-993455"></a>

## detail::FindEnumerator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 14 · function

```
T * detail::FindEnumerator(IDiaSession * session)
```

AST · строки 14–41

```
16 Объявляет — IDiaEnumTables* enumTables = nullptr;
17 Если (session->getEnumTables(&enumTables) != S_OK)
19   Возвращает nullptr
22 Объявляет — T* enumerator = nullptr;
23 Объявляет — IDiaTable* table = nullptr;
24 Объявляет — ULONG fetchedCount = 0ul;
25 Цикл с условием — while ((enumTables->Next(1, &table, &fetchedCount) == S_OK) && (fetchedCount == 1ul))
28   Объявляет — const HRESULT hr = table->QueryInterface(__uuidof(T), reinterpret_cast<void**>(&enumerator));
29   Вызывает table->Release()
31   Если (hr == S_OK)
34     Выходит из ближайшего цикла или switch — break;
38 Вызывает enumTables->Release()
40 Возвращает enumerator
```

<a id="sym-993456"></a>

## detail::FetchFromEnumerator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 45 · function

```
void detail::FetchFromEnumerator(T * enumerator,types::vector<S * > * symbols)
```

AST · строки 45–55

```
47 Вызывает symbols->reserve(32u)
49 Объявляет — ULONG symbolsFetched = 0u;
50 Объявляет — S* symbol = nullptr;
51 Цикл с условием — while ((enumerator->Next(1u, &symbol, &symbolsFetched) == S_OK) && (symbolsFetched == 1u))
53   Вызывает symbols->push_back(symbol)
```

<a id="sym-993457"></a>

## dia::GetSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 59 · function

```
dia::SymbolName dia::GetSymbolName(IDiaSymbol * symbol)
```

AST · строки 59–69

```
61 Объявляет — BSTR str = {};
62 Объявляет — const HRESULT hr = symbol->get_name(&str);
63 Если (hr != S_OK)
65   Записывает в str значение ::SysAllocString(L"")
68 Возвращает SymbolName(str)
```

<a id="sym-993458"></a>

## dia::GetSymbolUndecoratedName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 72 · function

```
dia::SymbolName dia::GetSymbolUndecoratedName(IDiaSymbol * symbol)
```

AST · строки 72–82

```
74 Объявляет — BSTR str = {};
75 Объявляет — const HRESULT hr = symbol->get_undecoratedName(&str);
76 Если (hr != S_OK)
78   Записывает в str значение ::SysAllocString(L"")
81 Возвращает SymbolName(str)
```

<a id="sym-993459"></a>

## dia::GetSymbolLibraryName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 85 · function

```
dia::SymbolName dia::GetSymbolLibraryName(IDiaSymbol * symbol)
```

AST · строки 85–95

```
87 Объявляет — BSTR str = {};
88 Объявляет — const HRESULT hr = symbol->get_libraryName(&str);
89 Если (hr != S_OK)
91   Записывает в str значение ::SysAllocString(L"")
94 Возвращает SymbolName(str)
```

<a id="sym-993460"></a>

## dia::GetSymbolFilename

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 98 · function

```
dia::SymbolName dia::GetSymbolFilename(IDiaSourceFile * symbol)
```

AST · строки 98–108

```
100 Объявляет — BSTR str = {};
101 Объявляет — const HRESULT hr = symbol->get_fileName(&str);
102 Если (hr != S_OK)
104   Записывает в str значение ::SysAllocString(L"")
107 Возвращает SymbolName(str)
```

<a id="sym-993461"></a>

## dia::GetSymbolEnvironmentOption

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 111 · function

```
dia::Variant dia::GetSymbolEnvironmentOption(IDiaSymbol * environment)
```

Возвращает результат Variant с аргументами environment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Variant(environment)
```

<a id="sym-993462"></a>

## dia::GetSymbolRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 117 · function

```
uint32_t dia::GetSymbolRVA(IDiaSymbol * symbol)
```

AST · строки 117–123

```
119 Объявляет — DWORD rva = 0u;
120 Вызывает symbol->get_relativeVirtualAddress(&rva)
122 Возвращает rva
```

<a id="sym-993463"></a>

## dia::GetSymbolSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 126 · function

```
uint32_t dia::GetSymbolSize(IDiaSymbol * symbol)
```

AST · строки 126–132

```
128 Объявляет — ULONGLONG result = 0ull;
129 Вызывает symbol->get_length(&result)
131 Возвращает static_cast<uint32_t>(result)
```

<a id="sym-993464"></a>

## dia::GetSymbolOffset

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 135 · function

```
uint32_t dia::GetSymbolOffset(IDiaSymbol * symbol)
```

AST · строки 135–141

```
137 Объявляет — LONG result = 0;
138 Вызывает symbol->get_offset(&result)
140 Возвращает static_cast<uint32_t>(result)
```

<a id="sym-993465"></a>

## dia::IsFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 144 · function

```
bool dia::IsFunction(IDiaSymbol * symbol)
```

AST · строки 144–154

```
147 Объявляет — BOOL isFunction = Windows::FALSE;
149 Вызывает symbol->get_function(&isFunction)
152 Возвращает (isFunction != Windows::FALSE)
```

<a id="sym-993466"></a>

## dia::GetTypeSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 157 · function

```
IDiaSymbol * dia::GetTypeSymbol(IDiaSymbol * symbol)
```

AST · строки 157–163

```
159 Объявляет — IDiaSymbol* typeSymbol = nullptr;
160 Вызывает symbol->get_type(&typeSymbol)
162 Возвращает typeSymbol
```

<a id="sym-993467"></a>

## dia::GetParent

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 166 · function

```
IDiaSymbol * dia::GetParent(IDiaSymbol * symbol)
```

AST · строки 166–172

```
168 Объявляет — IDiaSymbol* parent = nullptr;
169 Вызывает symbol->get_lexicalParent(&parent)
171 Возвращает parent
```

<a id="sym-993468"></a>

## dia::GetSymbolById

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 175 · function

```
IDiaSymbol * dia::GetSymbolById(IDiaSession * session,uint32_t id)
```

AST · строки 175–181

```
177 Объявляет — IDiaSymbol* symbol = nullptr;
178 Вызывает session->symbolById(id, &symbol)
180 Возвращает symbol
```

<a id="sym-993469"></a>

## dia::WasCompiledWithLTCG

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 184 · function

```
bool dia::WasCompiledWithLTCG(IDiaSymbol * compilandDetail)
```

AST · строки 184–192

```
187 Объявляет — BOOL isLTCG = Windows::FALSE;
189 Вызывает compilandDetail->get_isLTCG(&isLTCG)
191 Возвращает (isLTCG != 0)
```

<a id="sym-993470"></a>

## dia::WasCompiledWithHotpatch

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 195 · function

```
bool dia::WasCompiledWithHotpatch(IDiaSymbol * compilandDetail)
```

AST · строки 195–203

```
198 Объявляет — BOOL isHotpatch = Windows::FALSE;
200 Вызывает compilandDetail->get_isHotpatchable(&isHotpatch)
202 Возвращает (isHotpatch != 0)
```

<a id="sym-993471"></a>

## dia::GatherChildSymbols

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 206 · function

```
types::vector<IDiaSymbol * > dia::GatherChildSymbols(IDiaSymbol * parent,enum SymTagEnum symTag)
```

AST · строки 206–218

```
208 Объявляет — types::vector<IDiaSymbol*> symbols;
210 Объявляет — IDiaEnumSymbols* enumSymbols = nullptr;
211 Если (parent->findChildren(symTag, NULL, nsNone, &enumSymbols) == S_OK)
213   Вызывает detail::FetchFromEnumerator(enumSymbols, &symbols)
214   Вызывает enumSymbols->Release()
217 Возвращает symbols
```

<a id="sym-993472"></a>

## dia::GatherCompilandFiles

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 221 · function

```
types::vector<IDiaSourceFile * > dia::GatherCompilandFiles(IDiaSession * session,IDiaSymbol * compiland)
```

AST · строки 221–233

```
223 Объявляет — types::vector<IDiaSourceFile*> symbols;
225 Объявляет — IDiaEnumSourceFiles* enumFiles = nullptr;
226 Если (session->findFile(compiland, NULL, nsNone, &enumFiles) == S_OK)
228   Вызывает detail::FetchFromEnumerator(enumFiles, &symbols)
229   Вызывает enumFiles->Release()
232 Возвращает symbols
```

<a id="sym-993473"></a>

## dia::FindSectionContributionsEnumerator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 236 · function

```
IDiaEnumSectionContribs * dia::FindSectionContributionsEnumerator(IDiaSession * session)
```

AST · строки 236–239

```
238 Возвращает detail::FindEnumerator<IDiaEnumSectionContribs>(session)
```

<a id="sym-993474"></a>

## dia::FindSymbolByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 242 · function

```
IDiaSymbol * dia::FindSymbolByRVA(IDiaSession * session,uint32_t rva)
```

AST · строки 242–261

```
244 Объявляет — IDiaSymbol* diaSymbol = nullptr;
246 Объявляет — long displacement = 0;
247 Объявляет — const HRESULT hr = session->findSymbolByRVAEx(rva, SymTagNull, &diaSymbol, &displacement);
249 Если ((hr == S_OK) && (displacement == 0))
252   Возвращает diaSymbol
255 Если (diaSymbol)
257   Вызывает diaSymbol->Release()
260 Возвращает nullptr
```

<a id="sym-993475"></a>

## dia::FindFunctionByRva

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 264 · function

```
IDiaSymbol * dia::FindFunctionByRva(IDiaSession * session,uint32_t rva)
```

AST · строки 264–284

```
266 Объявляет — IDiaSymbol* diaSymbol = nullptr;
268 Объявляет — long displacement = 0;
273 Объявляет — const enum SymTagEnum tagsToTry[3] = { SymTagFunction, SymTagPublicSymbol, SymTagNull };
274 Цикл — for (unsigned int i = 0u; i < 3u; ++i)
276   Объявляет — const HRESULT hr = session->findSymbolByRVAEx(rva, tagsToTry[i], &diaSymbol, &displacement);
277   Если (hr == S_OK)
279     Возвращает diaSymbol
283 Возвращает nullptr
```

<a id="sym-993476"></a>

## dia::FindLabelByRva

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 287 · function

```
IDiaSymbol * dia::FindLabelByRva(IDiaSession * session,uint32_t rva)
```

AST · строки 287–306

```
289 Объявляет — IDiaSymbol* diaSymbol = nullptr;
291 Объявляет — long displacement = 0;
292 Объявляет — const HRESULT hr = session->findSymbolByRVAEx(rva, SymTagLabel, &diaSymbol, &displacement);
294 Если ((hr == S_OK) && (displacement == 0))
297   Возвращает diaSymbol
300 Если (diaSymbol)
302   Вызывает diaSymbol->Release()
305 Возвращает nullptr
```

<a id="sym-993477"></a>

## dia::FindLineNumberByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 309 · function

```
uint32_t dia::FindLineNumberByRVA(IDiaSession * session,uint32_t rva)
```

AST · строки 309–339

```
311 Объявляет — IDiaEnumLineNumbers* enumLineNumbers = nullptr;
314 Объявляет — const HRESULT hr = session->findLinesByRVA(rva, 16u, &enumLineNumbers);
315 Если ((hr == S_OK) && (enumLineNumbers))
317   Объявляет — IDiaLineNumber* line = nullptr;
318   Объявляет — DWORD fetchedCount = 0u;
319   Если (SUCCEEDED(enumLineNumbers->Next(1, &line, &fetchedCount)) && (fetchedCount == 1))
321     Объявляет — DWORD lineNumber = 0u;
322     Вызывает line->get_lineNumber(&lineNumber)
324     Вызывает line->Release()
325     Вызывает enumLineNumbers->Release()
327     Возвращает lineNumber
330   Вызывает enumLineNumbers->Release()
333 Если (enumLineNumbers)
335   Вызывает enumLineNumbers->Release()
338 Возвращает 0u
```

<a id="sym-993478"></a>

## dia::FindSourceFileByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.cpp, строка 342 · function

```
dia::SymbolName dia::FindSourceFileByRVA(IDiaSession * session,uint32_t rva)
```

AST · строки 342–380

```
344 Объявляет — IDiaEnumLineNumbers* enumLineNumbers = nullptr;
347 Объявляет — const HRESULT hr = session->findLinesByRVA(rva, 16u, &enumLineNumbers);
348 Если ((hr == S_OK) && (enumLineNumbers))
350   Объявляет — IDiaLineNumber* line = nullptr;
351   Объявляет — DWORD fetchedCount = 0u;
352   Если (SUCCEEDED(enumLineNumbers->Next(1, &line, &fetchedCount)) && (fetchedCount == 1))
354     Объявляет — IDiaSourceFile* sourceFile = nullptr;
355     Вызывает line->get_sourceFile(&sourceFile)
357     Если (sourceFile)
359       Объявляет — dia::SymbolName filename = dia::GetSymbolFilename(sourceFile);
361       Вызывает sourceFile->Release()
362       Вызывает line->Release()
363       Вызывает enumLineNumbers->Release()
365       Возвращает filename
368     Вызывает line->Release()
371   Вызывает enumLineNumbers->Release()
374 Если (enumLineNumbers)
376   Вызывает enumLineNumbers->Release()
379 Возвращает SymbolName(nullptr)
```

<a id="sym-993479"></a>

## dia::GetSymbolName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 19 · prototype

```
SymbolName dia::GetSymbolName(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993457)

<a id="sym-993480"></a>

## dia::GetSymbolUndecoratedName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 20 · prototype

```
SymbolName dia::GetSymbolUndecoratedName(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993458)

<a id="sym-993481"></a>

## dia::GetSymbolLibraryName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 21 · prototype

```
SymbolName dia::GetSymbolLibraryName(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993459)

<a id="sym-993482"></a>

## dia::GetSymbolFilename

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 22 · prototype

```
SymbolName dia::GetSymbolFilename(IDiaSourceFile * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993460)

<a id="sym-993483"></a>

## dia::GetSymbolEnvironmentOption

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 24 · prototype

```
Variant dia::GetSymbolEnvironmentOption(IDiaSymbol * environment)
```

[Разбор связанной реализации](symbols-0994.md#sym-993461)

<a id="sym-993484"></a>

## dia::GetSymbolRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 26 · prototype

```
uint32_t dia::GetSymbolRVA(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993462)

<a id="sym-993485"></a>

## dia::GetSymbolSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 27 · prototype

```
uint32_t dia::GetSymbolSize(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993463)

<a id="sym-993486"></a>

## dia::GetSymbolOffset

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 28 · prototype

```
uint32_t dia::GetSymbolOffset(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993464)

<a id="sym-993487"></a>

## dia::IsFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 30 · prototype

```
bool dia::IsFunction(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993465)

<a id="sym-993488"></a>

## dia::GetTypeSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 32 · prototype

```
IDiaSymbol * dia::GetTypeSymbol(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993466)

<a id="sym-993489"></a>

## dia::GetParent

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 33 · prototype

```
IDiaSymbol * dia::GetParent(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993467)

<a id="sym-993490"></a>

## dia::GetSymbolById

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 34 · prototype

```
IDiaSymbol * dia::GetSymbolById(IDiaSession * session,uint32_t id)
```

[Разбор связанной реализации](symbols-0994.md#sym-993468)

<a id="sym-993491"></a>

## dia::WasCompiledWithLTCG

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 36 · prototype

```
bool dia::WasCompiledWithLTCG(IDiaSymbol * compilandDetail)
```

[Разбор связанной реализации](symbols-0994.md#sym-993469)

<a id="sym-993492"></a>

## dia::WasCompiledWithHotpatch

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 37 · prototype

```
bool dia::WasCompiledWithHotpatch(IDiaSymbol * compilandDetail)
```

[Разбор связанной реализации](symbols-0994.md#sym-993470)

<a id="sym-993493"></a>

## dia::GatherChildSymbols

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 39 · prototype

```
types::vector<IDiaSymbol * > dia::GatherChildSymbols(IDiaSymbol * parent,enum SymTagEnum symTag)
```

[Разбор связанной реализации](symbols-0994.md#sym-993471)

<a id="sym-993494"></a>

## dia::GatherCompilandFiles

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 40 · prototype

```
types::vector<IDiaSourceFile * > dia::GatherCompilandFiles(IDiaSession * session,IDiaSymbol * compiland)
```

[Разбор связанной реализации](symbols-0994.md#sym-993472)

<a id="sym-993495"></a>

## dia::FindSectionContributionsEnumerator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 42 · prototype

```
IDiaEnumSectionContribs * dia::FindSectionContributionsEnumerator(IDiaSession * session)
```

[Разбор связанной реализации](symbols-0994.md#sym-993473)

<a id="sym-993496"></a>

## dia::FindSymbolByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 43 · prototype

```
IDiaSymbol * dia::FindSymbolByRVA(IDiaSession * session,uint32_t rva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993474)

<a id="sym-993497"></a>

## dia::FindFunctionByRva

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 44 · prototype

```
IDiaSymbol * dia::FindFunctionByRva(IDiaSession * session,uint32_t rva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993475)

<a id="sym-993498"></a>

## dia::FindLabelByRva

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 45 · prototype

```
IDiaSymbol * dia::FindLabelByRva(IDiaSession * session,uint32_t rva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993476)

<a id="sym-993499"></a>

## dia::FindLineNumberByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 47 · prototype

```
uint32_t dia::FindLineNumberByRVA(IDiaSession * session,uint32_t rva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993477)

<a id="sym-993500"></a>

## dia::FindSourceFileByRVA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaUtil.h, строка 48 · prototype

```
SymbolName dia::FindSourceFileByRVA(IDiaSession * session,uint32_t rva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993478)

<a id="sym-993501"></a>

## dia::Variant::Variant

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.cpp, строка 13 · function

```
dia::Variant::Variant(IDiaSymbol * symbol)
```

Границы Ctags · строки 13–29

```
19 Записывает в m_var.vt значение VT_EMPTY
21 Если (symbol->get_value(&m_var) == S_OK)
24   Если (m_var.vt == VT_BSTR)
26     Записывает в m_str значение m_var.bstrVal
```

<a id="sym-993502"></a>

## dia::Variant::~Variant

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.cpp, строка 32 · function

```
dia::Variant::~Variant(void)
```

Границы Ctags · строки 32–38

```
34 Если (m_str)
36   Вызывает ::VariantClear(&m_var)
```

<a id="sym-993503"></a>

## dia::Variant::Variant

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.cpp, строка 41 · function

```
dia::Variant::Variant(Variant && other)
```

Выполняет присваивание other.m_str из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 41–46

```
45 Записывает в other.m_str значение nullptr
```

<a id="sym-993504"></a>

## dia::Variant::Variant

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.h, строка 21 · prototype

```
dia::Variant::Variant(IDiaSymbol * symbol)
```

[Разбор связанной реализации](symbols-0994.md#sym-993501)

<a id="sym-993505"></a>

## dia::Variant::~Variant

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.h, строка 22 · prototype

```
dia::Variant::~Variant(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993502)

<a id="sym-993506"></a>

## dia::Variant::Variant

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.h, строка 25 · prototype

```
dia::Variant::Variant(Variant && other)
```

[Разбор связанной реализации](symbols-0994.md#sym-993503)

Комментарий исходника

```
variants can only be moved, never be copied
```

<a id="sym-993507"></a>

## dia::Variant::GetString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.h, строка 27 · function

```
const wchar_t * dia::Variant::GetString(void) const
```

AST · строки 27–30

```
29 Возвращает m_str
```

<a id="sym-993508"></a>

## dia::Variant::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.h, строка 36 · prototype

```
dia::Variant::LC_DISABLE_COPY(Variant)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-993509"></a>

## dia::Variant::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.h, строка 37 · prototype

```
dia::Variant::LC_DISABLE_ASSIGNMENT(Variant)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993510"></a>

## dia::Variant::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DiaVariant.h, строка 38 · prototype

```
dia::Variant::LC_DISABLE_MOVE_ASSIGNMENT(Variant)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-993511"></a>

## DirectoryCache::DirectoryCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.cpp, строка 13 · function

```
DirectoryCache::DirectoryCache(size_t expectedDirectoryCount)
```

Передаёт управление m_directories.reserve с аргументами expectedDirectoryCount. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает m_directories.reserve(expectedDirectoryCount)
```

<a id="sym-993512"></a>

## DirectoryCache::~DirectoryCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.cpp, строка 19 · function

```
DirectoryCache::~DirectoryCache(void)
```

AST · строки 19–28

```
21 Перебор — for (auto it : m_directories)
23   Объявляет — Directory* dir = it.second;
24   Вызывает dir->changeNotification.Destroy()
26   Вызывает LC_FREE(&g_directoryAllocator, dir, sizeof(Directory))
```

<a id="sym-993513"></a>

## DirectoryCache::AddDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.cpp, строка 31 · function

```
DirectoryCache::Directory * DirectoryCache::AddDirectory(const std::wstring & directory)
```

AST · строки 31–44

```
33 Объявляет — const auto& insertPair = m_directories.emplace(directory, nullptr);
34 Объявляет — Directory*& changeDirectory = insertPair.first->second;
35 Если (insertPair.second)
38   Записывает в changeDirectory значение LC_NEW(&g_directoryAllocator, Directory)
39   Вызывает changeDirectory->changeNotification.Create(directory.c_str())
40   Записывает в changeDirectory->hadChange значение false
43 Возвращает changeDirectory
```

<a id="sym-993514"></a>

## DirectoryCache::PrimeNotifications

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.cpp, строка 47 · function

```
void DirectoryCache::PrimeNotifications(void)
```

AST · строки 47–56

```
49 Перебор — for (auto it : m_directories)
51   Объявляет — Directory* dir = it.second;
54   Обновляет dir->hadChange операцией |= с dir->changeNotification.Check(0u)
```

<a id="sym-993515"></a>

## DirectoryCache::RestartNotifications

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.cpp, строка 59 · function

```
void DirectoryCache::RestartNotifications(void)
```

AST · строки 59–66

```
61 Перебор — for (auto it : m_directories)
63   Объявляет — Directory* dir = it.second;
64   Записывает в dir->hadChange значение false
```

<a id="sym-993516"></a>

## DirectoryCache::DirectoryCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.h, строка 23 · prototype

```
DirectoryCache::DirectoryCache(size_t expectedDirectoryCount)
```

[Разбор связанной реализации](symbols-0994.md#sym-993511)

<a id="sym-993517"></a>

## DirectoryCache::~DirectoryCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.h, строка 24 · prototype

```
DirectoryCache::~DirectoryCache(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993512)

<a id="sym-993518"></a>

## DirectoryCache::AddDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.h, строка 26 · prototype

```
Directory * DirectoryCache::AddDirectory(const std::wstring & directory)
```

[Разбор связанной реализации](symbols-0994.md#sym-993513)

<a id="sym-993519"></a>

## DirectoryCache::PrimeNotifications

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.h, строка 27 · prototype

```
void DirectoryCache::PrimeNotifications(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993514)

<a id="sym-993520"></a>

## DirectoryCache::RestartNotifications

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DirectoryCache.h, строка 28 · prototype

```
void DirectoryCache::RestartNotifications(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993515)

<a id="sym-993521"></a>

## __anon19d57bf70111::DisassembleInstruction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Disassembler.cpp, строка 20 · function

```
_DInst __anon19d57bf70111::DisassembleInstruction(const uint8_t * instructions,uint64_t address)
```

AST · строки 20–52

```
22 Объявляет — _CodeInfo codeInfo = {};
23 Записывает в codeInfo.code значение instructions
24 Записывает в codeInfo.codeLen значение Disassembler::Stream::Instruction::MAXIMUM_LENGTH
25 Записывает в codeInfo.codeOffset значение address
27 Ветка препроцессора — #if LC_64_BIT
28   Записывает в codeInfo.dt значение Decode64Bits
29   Ветка препроцессора — #else
30     Записывает в codeInfo.dt значение Decode32Bits
33 Объявляет — _DInst result = {};
34 Объявляет — unsigned int instructionCount = 0u;
35 Вызывает distorm_decompose(&codeInfo, &result, 1u, &instructionCount)
37 Если (instructionCount == 0u)
40   Вызывает LC_ERROR_DEV("Could not disassemble instruction at 0x%p", address)
41   Возвращает result
44 Если (result.flags == FLAG_NOT_DECODABLE)
47   Вызывает LC_ERROR_DEV("Could not decode instruction at 0x%p", address)
48   Возвращает result
51 Возвращает result
```

<a id="sym-993522"></a>

## Disassembler::FindInstructionSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Disassembler.cpp, строка 56 · function

```
uint8_t Disassembler::FindInstructionSize(Process::Handle processHandle,const void * address)
```

AST · строки 56–63

```
58 Объявляет — uint8_t code[Stream::Instruction::MAXIMUM_LENGTH] = {};
59 Вызывает Process::ReadProcessMemory(processHandle, address, code, Stream::Instruction::MAXIMUM_LENGTH)
61 Объявляет — const _DInst& instruction = DisassembleInstruction(code, pointer::AsInteger<uint64_t>(address));
62 Возвращает instruction.size
```

<a id="sym-993523"></a>

## Disassembler::IsMOV

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Disassembler.cpp, строка 66 · function

```
bool Disassembler::IsMOV(uint16_t opcode)
```

AST · строки 66–69

```
68 Возвращает (opcode == I_MOV)
```

<a id="sym-993524"></a>

## Disassembler::IsLEA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Disassembler.cpp, строка 72 · function

```
bool Disassembler::IsLEA(uint16_t opcode)
```

AST · строки 72–75

```
74 Возвращает (opcode == I_LEA)
```

<a id="sym-993525"></a>

## Disassembler::FindInstructionSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Disassembler.h, строка 16 · prototype

```
uint8_t Disassembler::FindInstructionSize(Process::Handle processHandle,const void * address)
```

[Разбор связанной реализации](symbols-0994.md#sym-993522)

Комментарий исходника

```
Returns the size of the first instruction found at the given address.
```

<a id="sym-993526"></a>

## Disassembler::IsMOV

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Disassembler.h, строка 19 · prototype

```
bool Disassembler::IsMOV(uint16_t opcode)
```

[Разбор связанной реализации](symbols-0994.md#sym-993523)

Комментарий исходника

```
Returns whether the given instruction opcode is a MOV of any kind.
```

<a id="sym-993527"></a>

## Disassembler::IsLEA

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Disassembler.h, строка 22 · prototype

```
bool Disassembler::IsLEA(uint16_t opcode)
```

[Разбор связанной реализации](symbols-0994.md#sym-993524)

Комментарий исходника

```
Returns whether the given instruction opcode is a LEA of any kind.
```

<a id="sym-993528"></a>

## DuplexPipeServer::Create

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DuplexPipeServer.cpp, строка 19 · function

```
bool DuplexPipeServer::Create(const wchar_t * name)
```

AST · строки 19–39

```
21 Записывает в m_pipe значение ::CreateNamedPipe( name, PIPE_ACCESS_DUPLEX, PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT, PIPE_UNLIMITED_INSTANCES, PIPE_BUFFER_SIZE, PIPE_BUFFER_SIZE, 0u, NULL)
31 Если (m_pipe == INVALID_HANDLE_VALUE)
33   Объявляет — const DWORD error = ::GetLastError();
34   Вызывает LC_ERROR_USER("Error 0x%X while trying to create named pipe", error)
35   Возвращает false
38 Возвращает true
```

<a id="sym-993529"></a>

## DuplexPipeServer::WaitForClient

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DuplexPipeServer.cpp, строка 42 · function

```
bool DuplexPipeServer::WaitForClient(void)
```

AST · строки 42–59

```
44 Объявляет — const BOOL connected = ::ConnectNamedPipe(m_pipe, NULL);
45 Если (!connected)
48   Объявляет — const DWORD error = ::GetLastError();
51   Если (error != ERROR_PIPE_CONNECTED)
53     Вызывает LC_ERROR_USER("Error 0x%X while waiting for client to connect to named pipe", error)
54     Возвращает false
58 Возвращает true
```

<a id="sym-993530"></a>

## DuplexPipeServer::Disconnect

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DuplexPipeServer.cpp, строка 62 · function

```
void DuplexPipeServer::Disconnect(void)
```

AST · строки 62–66

```
64 Вызывает ::FlushFileBuffers(m_pipe)
65 Вызывает ::DisconnectNamedPipe(m_pipe)
```

<a id="sym-993531"></a>

## DuplexPipeServer::Create

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DuplexPipeServer.h, строка 16 · prototype

```
bool DuplexPipeServer::Create(const wchar_t * name)
```

[Разбор связанной реализации](symbols-0994.md#sym-993528)

<a id="sym-993532"></a>

## DuplexPipeServer::WaitForClient

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DuplexPipeServer.h, строка 17 · prototype

```
bool DuplexPipeServer::WaitForClient(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993529)

<a id="sym-993533"></a>

## DuplexPipeServer::Disconnect

Source/Developer/Windows/LiveCodingServer/Private/External/LC_DuplexPipeServer.h, строка 18 · prototype

```
void DuplexPipeServer::Disconnect(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993530)

<a id="sym-993534"></a>

## ExecutablePatcher::ExecutablePatcher

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.cpp, строка 41 · function

```
ExecutablePatcher::ExecutablePatcher(executable::Image * image,executable::ImageSectionDB * imageSections)
```

AST · строки 41–49

```
43 Вызывает LC_ASSERT(image, "Invalid image.")
45 Объявляет — const uint32_t entryPointRva = executable::GetEntryPointRva(image);
46 Объявляет — const uint32_t entryPointFileOffset = executable::RvaToFileOffset(imageSections, entryPointRva);
48 Вызывает executable::ReadFromFileOffset(image, entryPointFileOffset, m_originalCode, INJECTED_CODE_SIZE)
```

<a id="sym-993535"></a>

## ExecutablePatcher::ExecutablePatcher

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.cpp, строка 52 · function

```
ExecutablePatcher::ExecutablePatcher(const uint8_t * entryPointCode)
```

Передаёт управление memcpy с аргументами m_originalCode, entryPointCode, INJECTED_CODE_SIZE. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает memcpy(m_originalCode, entryPointCode, INJECTED_CODE_SIZE)
```

<a id="sym-993536"></a>

## ExecutablePatcher::DisableEntryPointInImage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.cpp, строка 58 · function

```
uint32_t ExecutablePatcher::DisableEntryPointInImage(executable::Image * image,executable::ImageSectionDB * imageSections)
```

AST · строки 58–68

```
60 Вызывает LC_ASSERT(image, "Invalid image.")
62 Объявляет — const uint32_t entryPointRva = executable::GetEntryPointRva(image);
63 Объявляет — const uint32_t entryPointFileOffset = executable::RvaToFileOffset(imageSections, entryPointRva);
65 Вызывает executable::WriteToFileOffset(image, entryPointFileOffset, PATCH, INJECTED_CODE_SIZE)
67 Возвращает entryPointRva
```

<a id="sym-993537"></a>

## ExecutablePatcher::DisableEntryPoint

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.cpp, строка 71 · function

```
void ExecutablePatcher::DisableEntryPoint(Process::Handle processHandle,void * moduleBase,uint32_t entryPointRva)
```

AST · строки 71–78

```
73 Цикл — for (size_t i = 0u; i < INJECTED_CODE_SIZE; ++i)
75   Объявляет — uint8_t* address = pointer::Offset<uint8_t*>(moduleBase, entryPointRva + i);
76   Вызывает Process::WriteProcessMemory(processHandle, address, PATCH[i])
```

<a id="sym-993538"></a>

## ExecutablePatcher::RestoreEntryPoint

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.cpp, строка 81 · function

```
void ExecutablePatcher::RestoreEntryPoint(Process::Handle processHandle,void * moduleBase,uint32_t entryPointRva)
```

AST · строки 81–88

```
83 Цикл — for (size_t i = 0u; i < INJECTED_CODE_SIZE; ++i)
85   Объявляет — uint8_t* address = pointer::Offset<uint8_t*>(moduleBase, entryPointRva + i);
86   Вызывает Process::WriteProcessMemory(processHandle, address, m_originalCode[i])
```

<a id="sym-993539"></a>

## ExecutablePatcher::ExecutablePatcher

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.h, строка 24 · prototype

```
ExecutablePatcher::ExecutablePatcher(executable::Image * image,executable::ImageSectionDB * imageSections)
```

[Разбор связанной реализации](symbols-0994.md#sym-993534)

Комментарий исходника

```
reads the original entry point code from the executable
```

<a id="sym-993540"></a>

## ExecutablePatcher::ExecutablePatcher

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.h, строка 27 · prototype

```
ExecutablePatcher::ExecutablePatcher(const uint8_t * entryPointCode)
```

[Разбор связанной реализации](symbols-0994.md#sym-993535)

Комментарий исходника

```
uses the given entry point code
```

<a id="sym-993541"></a>

## ExecutablePatcher::DisableEntryPointInImage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.h, строка 31 · prototype

```
uint32_t ExecutablePatcher::DisableEntryPointInImage(executable::Image * image,executable::ImageSectionDB * imageSections)
```

[Разбор связанной реализации](symbols-0994.md#sym-993536)

Комментарий исходника

```
disables the entry point directly in the image file, and returns the RVA of the entry point
```

<a id="sym-993542"></a>

## ExecutablePatcher::DisableEntryPoint

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.h, строка 34 · prototype

```
void ExecutablePatcher::DisableEntryPoint(Process::Handle processHandle,void * moduleBase,uint32_t entryPointRva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993537)

Комментарий исходника

```
disables the entry point in memory
```

<a id="sym-993543"></a>

## ExecutablePatcher::RestoreEntryPoint

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.h, строка 37 · prototype

```
void ExecutablePatcher::RestoreEntryPoint(Process::Handle processHandle,void * moduleBase,uint32_t entryPointRva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993538)

Комментарий исходника

```
restores the entry point of a loaded image that previously had its entry point disabled
```

<a id="sym-993544"></a>

## ExecutablePatcher::GetEntryPointCode

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ExecutablePatcher.h, строка 40 · function

```
const uint8_t * ExecutablePatcher::GetEntryPointCode(void) const
```

AST · строки 40–43

```
42 Возвращает m_originalCode
```

<a id="sym-993545"></a>

## FileAttributeCache::FileAttributeCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FileAttributeCache.cpp, строка 12 · function

```
FileAttributeCache::FileAttributeCache(void)
```

Передаёт управление m_data.reserve с аргументами 128u * 1024u. Сам вызов записан как отдельная инструкция.

AST · строки 12–16

```
15 Вызывает m_data.reserve(128u * 1024u)
```

<a id="sym-993546"></a>

## FileAttributeCache::UpdateCacheData

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FileAttributeCache.cpp, строка 19 · function

```
FileAttributeCache::Data FileAttributeCache::UpdateCacheData(const std::wstring & path)
```

AST · строки 19–35

```
23 Объявляет — const std::pair<Cache::iterator, bool>& optional = m_data.emplace(path, Data{});
25 Объявляет — Data& data = optional.first->second;
26 Если (optional.second)
29   Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(path.c_str());
30   Записывает в data.exists значение Filesystem::DoesExist(attributes)
31   Записывает в data.lastModificationTime значение Filesystem::GetLastModificationTime(attributes)
34 Возвращает data
```

<a id="sym-993547"></a>

## FileAttributeCache::GetEntryCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FileAttributeCache.cpp, строка 38 · function

```
size_t FileAttributeCache::GetEntryCount(void) const
```

Возвращает результат m_data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает m_data.size()
```

<a id="sym-993548"></a>

## FileAttributeCache::Hasher::operator ()

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FileAttributeCache.h, строка 18 · function

```
size_t FileAttributeCache::Hasher::operator ()(const std::wstring & key) const
```

AST · строки 18–21

```
20 Возвращает Hashing::Hash32(key.c_str(), key.length() * sizeof(wchar_t), 0u)
```

<a id="sym-993549"></a>

## FileAttributeCache::FileAttributeCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FileAttributeCache.h, строка 31 · prototype

```
FileAttributeCache::FileAttributeCache(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993545)

<a id="sym-993550"></a>

## FileAttributeCache::UpdateCacheData

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FileAttributeCache.h, строка 32 · prototype

```
Data FileAttributeCache::UpdateCacheData(const std::wstring & path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993546)

<a id="sym-993551"></a>

## FileAttributeCache::GetEntryCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FileAttributeCache.h, строка 34 · prototype

```
size_t FileAttributeCache::GetEntryCount(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993547)

<a id="sym-993552"></a>

## detail::NormalizedFilenameCache::Hasher::operator ()

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 31 · function

```
size_t detail::NormalizedFilenameCache::Hasher::operator ()(const std::wstring & key) const
```

AST · строки 31–34

```
33 Возвращает Hashing::Hash32(key.c_str(), key.length() * sizeof(wchar_t), 0u)
```

<a id="sym-993553"></a>

## detail::NormalizedFilenameCache::NormalizedFilenameCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 38 · function

```
detail::NormalizedFilenameCache::NormalizedFilenameCache(void)
```

AST · строки 38–44

```
39 Инициализирует — : m_data() , m_cs()
43 Вызывает m_data.reserve(128u * 1024u)
```

<a id="sym-993554"></a>

## detail::NormalizedFilenameCache::UpdateCacheData

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 46 · function

```
Filesystem::Path detail::NormalizedFilenameCache::UpdateCacheData(const wchar_t * path)
```

AST · строки 46–82

```
48 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
52 Объявляет — const std::pair<typename Cache::iterator, bool>& optional = m_data.emplace(std::wstring(path), std::wstring());
53 Объявляет — std::wstring& data = optional.first->second;
55 Если (optional.second)
60   Объявляет — Filesystem::Path temp;
61   Записывает в path значение Filesystem::Devirtualize(path, temp)
64   Объявляет — HANDLE file = ::CreateFileW(path, FILE_READ_ATTRIBUTES | STANDARD_RIGHTS_READ, FILE_SHARE_READ, 0, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, 0);
65   Если (file != INVALID_HANDLE_VALUE)
67     Объявляет — wchar_t buffer[Filesystem::Path::CAPACITY] = {};
68     Вызывает ::GetFinalPathNameByHandleW(file, buffer, Filesystem::Path::CAPACITY, 0u)
69     Вызывает ::CloseHandle(file)
73     Вызывает data.assign(buffer + 4u)
75   Иначе
77     Вызывает data.assign(path)
81 Возвращает Filesystem::Path(data.c_str())
```

<a id="sym-993555"></a>

## Filesystem::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 100 · function

```
void Filesystem::Startup(void)
```

AST · строки 100–148

```
102 Записывает в g_normalizedFilenameCache значение new detail::NormalizedFilenameCache
105 Объявляет — char root[4u] = { 'a', ':', '\\', '\0' };
106 Цикл — for (char drive = 'a'; drive <= 'z'; ++drive)
108   Объявляет — const int index = drive - 'a';
110   Записывает в root[0] значение drive
111   Объявляет — const UINT driveType = ::GetDriveTypeA(root);
113   Выбор ветви — switch (driveType)
115     Ветка DRIVE_UNKNOWN
116       Записывает в g_driveTypeCache[index] значение DriveType::UNKNOWN
117       Выходит из ближайшего цикла или switch — break;
119     Ветка DRIVE_NO_ROOT_DIR
120       Записывает в g_driveTypeCache[index] значение DriveType::UNKNOWN
121       Выходит из ближайшего цикла или switch — break;
123     Ветка DRIVE_REMOVABLE
124       Записывает в g_driveTypeCache[index] значение DriveType::REMOVABLE
125       Выходит из ближайшего цикла или switch — break;
127     Ветка DRIVE_FIXED
128       Записывает в g_driveTypeCache[index] значение DriveType::FIXED
129       Выходит из ближайшего цикла или switch — break;
131     Ветка DRIVE_REMOTE
132       Записывает в g_driveTypeCache[index] значение DriveType::REMOTE
133       Выходит из ближайшего цикла или switch — break;
135     Ветка DRIVE_CDROM
136       Записывает в g_driveTypeCache[index] значение DriveType::OPTICAL
137       Выходит из ближайшего цикла или switch — break;
139     Ветка DRIVE_RAMDISK
140       Записывает в g_driveTypeCache[index] значение DriveType::RAMDISK
141       Выходит из ближайшего цикла или switch — break;
143     Ветка default
144       Записывает в g_driveTypeCache[index] значение DriveType::UNKNOWN
145       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-993556"></a>

## Filesystem::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 151 · function

```
void Filesystem::Shutdown(void)
```

AST · строки 151–154

```
153 Операция — delete g_normalizedFilenameCache
```

<a id="sym-993557"></a>

## Filesystem::GetDriveType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 157 · function

```
Filesystem::DriveType::Enum Filesystem::GetDriveType(const wchar_t * path)
```

AST · строки 157–170

```
159 Объявляет — const wchar_t driveLetter = path[0];
160 Если ((driveLetter >= L'a') && (driveLetter <= L'z'))
162   Возвращает g_driveTypeCache[driveLetter - L'a']
164 Иначе
164   Если ((driveLetter >= L'A') && (driveLetter <= L'Z'))
166     Возвращает g_driveTypeCache[driveLetter - L'A']
169 Возвращает DriveType::UNKNOWN
```

<a id="sym-993558"></a>

## Filesystem::GetAttributes

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 173 · function

```
Filesystem::PathAttributes Filesystem::GetAttributes(const wchar_t * path)
```

AST · строки 173–194

```
176 Объявляет — Path temp;
177 Записывает в path значение Devirtualize(path, temp)
180 Объявляет — ::WIN32_FILE_ATTRIBUTE_DATA attributes = {};
181 Записывает в attributes.dwFileAttributes значение INVALID_FILE_ATTRIBUTES
183 Вызывает ::GetFileAttributesExW(path, GetFileExInfoStandard, &attributes)
185 Объявляет — ::ULARGE_INTEGER fileSize = {};
186 Записывает в fileSize.LowPart значение attributes.nFileSizeLow
187 Записывает в fileSize.HighPart значение attributes.nFileSizeHigh
189 Объявляет — ::ULARGE_INTEGER lastModificationTime = {};
190 Записывает в lastModificationTime.LowPart значение attributes.ftLastWriteTime.dwLowDateTime
191 Записывает в lastModificationTime.HighPart значение attributes.ftLastWriteTime.dwHighDateTime
193 Возвращает PathAttributes { fileSize.QuadPart, lastModificationTime.QuadPart, attributes.dwFileAttributes }
```

<a id="sym-993559"></a>

## Filesystem::GetSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 197 · function

```
uint64_t Filesystem::GetSize(const PathAttributes & attributes)
```

AST · строки 197–200

```
199 Возвращает attributes.size
```

<a id="sym-993560"></a>

## Filesystem::GetLastModificationTime

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 203 · function

```
uint64_t Filesystem::GetLastModificationTime(const PathAttributes & attributes)
```

AST · строки 203–206

```
205 Возвращает attributes.lastModificationTime
```

<a id="sym-993561"></a>

## Filesystem::DoesExist

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 209 · function

```
bool Filesystem::DoesExist(const PathAttributes & attributes)
```

AST · строки 209–212

```
211 Возвращает (attributes.flags != INVALID_FILE_ATTRIBUTES)
```

<a id="sym-993562"></a>

## Filesystem::IsDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 215 · function

```
bool Filesystem::IsDirectory(const PathAttributes & attributes)
```

AST · строки 215–223

```
217 Если (!DoesExist(attributes))
219   Возвращает false
222 Возвращает (attributes.flags & FILE_ATTRIBUTE_DIRECTORY)
```

<a id="sym-993563"></a>

## Filesystem::IsRelativePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 226 · function

```
bool Filesystem::IsRelativePath(const wchar_t * path)
```

AST · строки 226–237

```
229 Если (path[0] == L'\0')
231   Возвращает false
235 Возвращает (::PathIsRelativeW(path) != Windows::FALSE)
```

<a id="sym-993564"></a>

## Filesystem::Copy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 240 · function

```
void Filesystem::Copy(const wchar_t * srcPath,const wchar_t * destPath)
```

AST · строки 240–253

```
243 Объявляет — Path srcTemp;
244 Записывает в srcPath значение Devirtualize(srcPath, srcTemp)
245 Объявляет — Path destTemp;
246 Записывает в destPath значение Devirtualize(destPath, destTemp)
247 Объявляет — const BOOL success = ::CopyFileW(srcPath, destPath, Windows::FALSE);
248 Если (success == Windows::FALSE)
251   Вызывает LC_ERROR_USER("Failed to copy file from %S to %S. Error: 0x%X", srcPath, destPath, ::GetLastError())
```

<a id="sym-993565"></a>

## Filesystem::Move

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 256 · function

```
void Filesystem::Move(const wchar_t * srcPath,const wchar_t * destPath)
```

AST · строки 256–272

```
259 Объявляет — Path srcTemp;
260 Записывает в srcPath значение Devirtualize(srcPath, srcTemp)
261 Объявляет — Path destTemp;
262 Записывает в destPath значение Devirtualize(destPath, destTemp)
265 Объявляет — const BOOL success = ::MoveFileExW(srcPath, destPath, MOVEFILE_COPY_ALLOWED | MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH);
267 Если (success == Windows::FALSE)
270   Вызывает LC_ERROR_USER("Failed to move file from %S to %S. Error: 0x%X", srcPath, destPath, ::GetLastError())
```

<a id="sym-993566"></a>

## Filesystem::Delete

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 275 · function

```
void Filesystem::Delete(const wchar_t * path)
```

AST · строки 275–289

```
278 Объявляет — Path temp;
279 Записывает в path значение Devirtualize(path, temp)
282 Объявляет — const BOOL success = ::DeleteFileW(path);
284 Если (success == Windows::FALSE)
287   Вызывает LC_ERROR_USER("Failed to delete file %S. Error: 0x%X", path, ::GetLastError())
```

<a id="sym-993567"></a>

## Filesystem::DeleteIfExists

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 292 · function

```
bool Filesystem::DeleteIfExists(const wchar_t * path)
```

AST · строки 292–303

```
295 Объявляет — Path temp;
296 Записывает в path значение Devirtualize(path, temp)
299 Объявляет — const BOOL success = ::DeleteFileW(path);
301 Возвращает (success != Windows::FALSE)
```

<a id="sym-993568"></a>

## Filesystem::GenerateTempFilename

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 306 · function

```
Filesystem::Path Filesystem::GenerateTempFilename(void)
```

AST · строки 306–316

```
308 Объявляет — wchar_t path[Filesystem::Path::CAPACITY] = {};
309 Вызывает ::GetTempPathW(Filesystem::Path::CAPACITY, path)
311 Объявляет — wchar_t filename[Filesystem::Path::CAPACITY] = {};
312 Объявляет — wchar_t prefix[1] = { '\0' };
313 Вызывает ::GetTempFileNameW(path, prefix, 0u, filename)
315 Возвращает Path(filename)
```

<a id="sym-993569"></a>

## Filesystem::GetDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 319 · function

```
Filesystem::Path Filesystem::GetDirectory(const wchar_t * path)
```

AST · строки 319–338

```
321 Объявляет — unsigned int lastFoundIndex = 0u;
322 Объявляет — unsigned int index = 0u;
323 Цикл — for (/*nothing*/; path[index] != '\0'; ++index)
325   Если (path[index] == '\\')
327     Записывает в lastFoundIndex значение index
331 Если (lastFoundIndex == 0u)
334   Возвращает Path(path)
337 Возвращает Path(path, lastFoundIndex)
```

<a id="sym-993570"></a>

## Filesystem::GetFilename

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 341 · function

```
Filesystem::Path Filesystem::GetFilename(const wchar_t * path)
```

AST · строки 341–360

```
343 Объявляет — unsigned int lastFoundIndex = 0u;
344 Объявляет — unsigned int index = 0u;
345 Цикл — for (/*nothing*/; path[index] != '\0'; ++index)
347   Если (path[index] == '\\')
349     Записывает в lastFoundIndex значение index
353 Если (lastFoundIndex == 0u)
356   Возвращает Path(path)
359 Возвращает Path(path + lastFoundIndex + 1u, index - lastFoundIndex - 1u)
```

<a id="sym-993571"></a>

## Filesystem::GetExtension

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 363 · function

```
Filesystem::Path Filesystem::GetExtension(const wchar_t * path)
```

AST · строки 363–382

```
365 Объявляет — unsigned int lastFoundIndex = 0u;
366 Объявляет — unsigned int index = 0u;
367 Цикл — for (/*nothing*/; path[index] != '\0'; ++index)
369   Если (path[index] == '.')
371     Записывает в lastFoundIndex значение index
375 Если (lastFoundIndex == 0u)
378   Возвращает Path()
381 Возвращает Path(path + lastFoundIndex, index - lastFoundIndex)
```

<a id="sym-993572"></a>

## Filesystem::RemoveExtension

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 385 · function

```
Filesystem::Path Filesystem::RemoveExtension(const wchar_t * path)
```

AST · строки 385–404

```
387 Объявляет — unsigned int lastFoundIndex = 0u;
388 Объявляет — unsigned int index = 0u;
389 Цикл — for (/*nothing*/; path[index] != '\0'; ++index)
391   Если (path[index] == '.')
393     Записывает в lastFoundIndex значение index
397 Если (lastFoundIndex == 0u)
400   Возвращает Path(path)
403 Возвращает Path(path, lastFoundIndex)
```

<a id="sym-993573"></a>

## Filesystem::NormalizePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 407 · function

```
Filesystem::Path Filesystem::NormalizePath(const wchar_t * path)
```

Возвращает результат g_normalizedFilenameCache->UpdateCacheData с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–411

```
410 Возвращает g_normalizedFilenameCache->UpdateCacheData(path)
```

<a id="sym-993574"></a>

## Filesystem::NormalizePathWithoutResolvingLinks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 414 · function

```
Filesystem::Path Filesystem::NormalizePathWithoutResolvingLinks(const wchar_t * path)
```

AST · строки 414–436

```
417 Объявляет — wchar_t shortPath[Filesystem::Path::CAPACITY] = {};
419 Объявляет — const DWORD charsWritten = ::GetShortPathNameW(path, shortPath, Filesystem::Path::CAPACITY);
420 Если (charsWritten == 0u)
422   Возвращает Path(path)
426 Объявляет — wchar_t longPath[Filesystem::Path::CAPACITY] = {};
428 Объявляет — const DWORD charsWritten = ::GetLongPathNameW(shortPath, longPath, Filesystem::Path::CAPACITY);
429 Если (charsWritten == 0u)
431   Возвращает Path(path)
435 Возвращает Path(longPath)
```

<a id="sym-993575"></a>

## Filesystem::CreateFileWithData

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 439 · function

```
bool Filesystem::CreateFileWithData(const wchar_t * path,const void * data,size_t size)
```

AST · строки 439–458

```
442 Объявляет — Path temp;
443 Записывает в path значение Devirtualize(path, temp)
446 Объявляет — HANDLE file = ::CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
447 Если (file == INVALID_HANDLE_VALUE)
449   Вызывает LC_ERROR_USER("Cannot open file %S for writing. Error: 0x%X", path, ::GetLastError())
450   Возвращает false
453 Объявляет — DWORD bytesWritten = 0u;
454 Вызывает ::WriteFile(file, data, static_cast<DWORD>(size), &bytesWritten, NULL)
455 Вызывает ::CloseHandle(file)
457 Возвращает true
```

<a id="sym-993576"></a>

## Filesystem::EnumerateFiles

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.cpp, строка 461 · function

```
types::vector<Filesystem::Path> Filesystem::EnumerateFiles(const wchar_t * directory)
```

AST · строки 461–529

```
463 Объявляет — types::vector<Path> foundFiles;
464 Вызывает foundFiles.reserve(1024u)
466 Объявляет — HANDLE fileHandle = INVALID_HANDLE_VALUE;
467 Объявляет — WIN32_FIND_DATAW findData = {};
469 Объявляет — types::vector<Path> directories;
470 Вызывает directories.reserve(1024u)
471 Вызывает directories.push_back(Path())
473 Объявляет — Path findPath;
474 Объявляет — Path foundPath;
476 Цикл с условием — while (!directories.empty())
478   Объявляет — Path subDirectoryOnly = directories.back();
479   Вызывает directories.pop_back()
481   Записывает в findPath значение directory
482   Обновляет findPath операцией += с L"\\"
483   Обновляет findPath операцией += с subDirectoryOnly
484   Обновляет findPath операцией += с L"*"
486   Записывает в fileHandle значение ::FindFirstFileExW(findPath.GetString(), FindExInfoBasic, &findData, FindExSearchNameMatch, NULL, FIND_FIRST_EX_LARGE_FETCH)
487   Если (fileHandle == INVALID_HANDLE_VALUE)
489     Возвращает foundFiles
492   Тело цикла — do
495     Объявляет — const bool isDot = (findData.cFileName[0] == L'.') && (findData.cFileName[1] == L'\0');
496     Объявляет — const bool isDotDot = (findData.cFileName[0] == L'.') && (findData.cFileName[1] == L'.') && (findData.cFileName[2] == L'\0');
497     Если ((!isDot) && (!isDotDot))
499       Записывает в foundPath значение subDirectoryOnly
500       Обновляет foundPath операцией += с findData.cFileName
502       Если (findData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)
504         Обновляет foundPath операцией += с L"\\"
506         Вызывает directories.push_back(foundPath)
508       Иначе
510         Вызывает foundFiles.push_back(foundPath)
492   Условие продолжения — (::FindNextFile(fileHandle, &findData) != 0)
516   Объявляет — const DWORD lastError = GetLastError();
517   Если (lastError != ERROR_NO_MORE_FILES)
519     Вызывает LC_ERROR_USER("Could not enumerate files in directory %S. Error: %d", directory, lastError)
521     Вызывает ::FindClose(fileHandle)
522     Возвращает foundFiles
525   Вызывает ::FindClose(fileHandle)
528 Возвращает foundFiles
```

<a id="sym-993577"></a>

## Filesystem::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 17 · prototype

```
void Filesystem::Startup(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993555)

<a id="sym-993578"></a>

## Filesystem::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 18 · prototype

```
void Filesystem::Shutdown(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993556)

<a id="sym-993579"></a>

## Filesystem::GetDriveType

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 21 · prototype

```
DriveType::Enum Filesystem::GetDriveType(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993557)

Комментарий исходника

```
Returns the type of a drive. Drive letters can be both lower-case or upper-case.
```

<a id="sym-993580"></a>

## Filesystem::GetAttributes

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 24 · prototype

```
PathAttributes Filesystem::GetAttributes(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993558)

Комментарий исходника

```
Retrieves a path's attributes. The given path can point to any file or directory in the file system.
```

<a id="sym-993581"></a>

## Filesystem::GetSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 27 · prototype

```
uint64_t Filesystem::GetSize(const PathAttributes & attributes)
```

[Разбор связанной реализации](symbols-0994.md#sym-993559)

Комментарий исходника

```
Returns the size of the file or directory that corresponds to the given attributes.
```

<a id="sym-993582"></a>

## Filesystem::GetLastModificationTime

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 30 · prototype

```
uint64_t Filesystem::GetLastModificationTime(const PathAttributes & attributes)
```

[Разбор связанной реализации](symbols-0994.md#sym-993560)

Комментарий исходника

```
Returns the last modification time for any path's attributes.
```

<a id="sym-993583"></a>

## Filesystem::DoesExist

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 33 · prototype

```
bool Filesystem::DoesExist(const PathAttributes & attributes)
```

[Разбор связанной реализации](symbols-0994.md#sym-993561)

Комментарий исходника

```
Returns whether a path exists.
```

<a id="sym-993584"></a>

## Filesystem::IsDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 36 · prototype

```
bool Filesystem::IsDirectory(const PathAttributes & attributes)
```

[Разбор связанной реализации](symbols-0994.md#sym-993562)

Комментарий исходника

```
Returns whether given attributes correspond to a directory.
```

<a id="sym-993585"></a>

## Filesystem::IsRelativePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 39 · prototype

```
bool Filesystem::IsRelativePath(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993563)

Комментарий исходника

```
Returns whether the given path is a relative path.
```

<a id="sym-993586"></a>

## Filesystem::Copy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 42 · prototype

```
void Filesystem::Copy(const wchar_t * srcPath,const wchar_t * destPath)
```

[Разбор связанной реализации](symbols-0994.md#sym-993564)

Комментарий исходника

```
Copies a file from source to destination.
```

<a id="sym-993587"></a>

## Filesystem::Move

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 45 · prototype

```
void Filesystem::Move(const wchar_t * currentPath,const wchar_t * movedToPath)
```

[Разбор связанной реализации](symbols-0994.md#sym-993565)

Комментарий исходника

```
Moves a file from source to destination.
```

<a id="sym-993588"></a>

## Filesystem::Delete

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 48 · prototype

```
void Filesystem::Delete(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993566)

Комментарий исходника

```
Deletes a file, reports an error if the file cannot be deleted.
```

<a id="sym-993589"></a>

## Filesystem::DeleteIfExists

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 51 · prototype

```
bool Filesystem::DeleteIfExists(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993567)

Комментарий исходника

```
Deletes a file only if it exists, without reporting an error.
```

<a id="sym-993590"></a>

## Filesystem::GenerateTempFilename

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 55 · prototype

```
Path Filesystem::GenerateTempFilename(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993568)

Комментарий исходника

```
Creates a unique, temporary absolute filename, e.g. C:\Users\JohnDoe\AppData\Local\Temp\ABCD.tmp
```

<a id="sym-993591"></a>

## Filesystem::GetDirectory

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 58 · prototype

```
Path Filesystem::GetDirectory(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993569)

Комментарий исходника

```
Returns the directory part of a given path, e.g. GetDirectory("C:\Directory\File.txt") returns "C:\Directory".
```

<a id="sym-993592"></a>

## Filesystem::GetFilename

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 61 · prototype

```
Path Filesystem::GetFilename(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993570)

Комментарий исходника

```
Returns the file part of a given path, e.g. GetFilename("C:\Directory\File.txt") returns "File.txt".
```

<a id="sym-993593"></a>

## Filesystem::GetExtension

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 64 · prototype

```
Path Filesystem::GetExtension(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993571)

Комментарий исходника

```
Returns the extension part of a given path, e.g. GetExtension("C:\Directory\File.txt") returns ".txt".
```

<a id="sym-993594"></a>

## Filesystem::RemoveExtension

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 67 · prototype

```
Path Filesystem::RemoveExtension(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993572)

Комментарий исходника

```
Returns the given path without any file extensions, e.g. RemoveExtension("C:\Directory\File.internal.txt") returns "C:\Directory\File".
```

<a id="sym-993595"></a>

## Filesystem::NormalizePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 70 · prototype

```
Path Filesystem::NormalizePath(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993573)

Комментарий исходника

```
Canonicalizes/normalizes any given path.
```

<a id="sym-993596"></a>

## Filesystem::NormalizePathWithoutResolvingLinks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 74 · prototype

```
Path Filesystem::NormalizePathWithoutResolvingLinks(const wchar_t * path)
```

[Разбор связанной реализации](symbols-0994.md#sym-993574)

Комментарий исходника

```
Canonicalizes/normalizes any given path without resolving any symbolic links/virtual drives.
NOTE: This is not cached internally and should only be used for cosmetic purposes.
```

<a id="sym-993597"></a>

## Filesystem::CreateFileWithData

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 78 · prototype

```
bool Filesystem::CreateFileWithData(const wchar_t * path,const void * data,size_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993575)

Комментарий исходника

```
Creates a file, storing the given data.
```

<a id="sym-993598"></a>

## Filesystem::EnumerateFiles

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Filesystem.h, строка 82 · prototype

```
types::vector<Path> Filesystem::EnumerateFiles(const wchar_t * directory)
```

Комментарий исходника

```
Recursively enumerates all files in a directory.
Returns an array of filenames relative to the given directory, e.g. file1.txt, file2.txt, dir\file.txt, dir\subDir\file.txt.
```

<a id="sym-993599"></a>

## __anoncfd932260111::AreBytesAvailableForPatching

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.cpp, строка 36 · function

```
bool __anoncfd932260111::AreBytesAvailableForPatching(Process::Handle processHandle,const void * address)
```

AST · строки 36–51

```
39 Объявляет — uint8_t memory[N] = {};
40 Вызывает Process::ReadProcessMemory(processHandle, address, memory, N)
42 Цикл — for (size_t i = 0u; i < N; ++i)
44   Если ((memory[i] != 0xCC) && (memory[i] != 0x0))
46     Возвращает false
50 Возвращает true
```

<a id="sym-993600"></a>

## functions::PatchFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.cpp, строка 55 · function

```
functions::Record functions::PatchFunction(char * originalAddress,char * patchAddress,uint32_t functionRva,uint32_t patchFunctionRva,const symbols::ThunkDB * thunkDb,const symbols::Contribution * contribution,Process::Handle processHandle,void * moduleBase,uint16_t moduleIndex,types::unordered_set<const void * > & patchedAddresses,const types::vector<const void * > & threadIPs,Process::Id processId,const char * functionName)
```

AST · строки 55–234

```
74 Объявляет — Record record = { thunkDb, functionRva, patchFunctionRva, moduleIndex, 0u };
87 Объявляет — unsigned int patchTechniqueUsed = PatchTechnique::HOTPATCH_INDIRECTION;
88 Объявляет — size_t wholeInstructionSize = 0u;
91 Объявляет — bool installedPatchToILT = false;
92 Объявляет — const types::vector<uint32_t>& thunkTableEntries = symbols::FindThunkTableEntriesByRVA(thunkDb, functionRva);
93 Если (thunkTableEntries.size() != 0u)
98   Перебор — for (auto thunkRva : thunkTableEntries)
100     Вызывает LC_LOG_DEV("Patching ILT 0x%X of function %s at 0x%p (0x%X) (PID: %d)", thunkRva, functionName, moduleBase, functionRva, +processId)
102     Объявляет — void* incrementalLinkingThunk = pointer::Offset<char*>(moduleBase, thunkRva);
103     Вызывает patch::InstallRelativeNearJump(processHandle, incrementalLinkingThunk, patchAddress)
106   Записывает в installedPatchToILT значение true
111 Если (contribution && contribution->size >= 5u)
115   Цикл с условием — while (wholeInstructionSize < 5u)
117     Объявляет — const uint8_t instructionSize = Disassembler::FindInstructionSize(processHandle, originalAddress + wholeInstructionSize);
118     Если (instructionSize == 0u)
121       Вызывает LC_ERROR_DEV("Failed to disassemble code for function %s at 0x%p (0x%X) (PID: %d)", functionName, moduleBase, functionRva, +processId)
122       Вызывает Process::DumpMemory(processHandle, originalAddress, contribution->size)
123       Выходит из ближайшего цикла или switch — break;
126     Обновляет wholeInstructionSize операцией += с instructionSize
130   Если (wholeInstructionSize >= 5u)
132     Записывает в record.directJumpInstructionSize значение static_cast<uint8_t>(wholeInstructionSize)
136     Объявляет — bool anyThreadInside = false;
137     Объявляет — const size_t threadCount = threadIPs.size();
138     Цикл — for (size_t t = 0u; t < threadCount; ++t)
140       Объявляет — const void* instructionPointer = threadIPs[t];
141       Если ((instructionPointer >= originalAddress) && (instructionPointer < originalAddress + wholeInstructionSize))
143         Записывает в anyThreadInside значение true
144         Выходит из ближайшего цикла или switch — break;
148     Если (!anyThreadInside)
151       Записывает в patchTechniqueUsed значение PatchTechnique::DIRECT_RELATIVE_JUMP
157 Если (patchTechniqueUsed == PatchTechnique::DIRECT_RELATIVE_JUMP)
159   Вызывает LC_LOG_DEV("Patching function %s directly at 0x%p (0x%X) (PID: %d)", functionName, moduleBase, functionRva, +processId)
161   Вызывает patch::InstallRelativeNearJump(processHandle, originalAddress, patchAddress)
164   Если (wholeInstructionSize > 5u)
167     Вызывает Process::WriteProcessMemory(processHandle, originalAddress + 5u, INT3_PADDING, wholeInstructionSize - 5u)
170 Иначе
170   Если (patchTechniqueUsed == PatchTechnique::HOTPATCH_INDIRECTION)
172     Объявляет — const uint8_t instructionSize = Disassembler::FindInstructionSize(processHandle, originalAddress);
173     Если (instructionSize >= 2u)
178       Объявляет — const bool isAvailable = AreBytesAvailableForPatching<5u>(processHandle, originalAddress - 5u);
179       Объявляет — const bool installedPatch = (patchedAddresses.find(originalAddress - 5u) != patchedAddresses.end());
180       Если (isAvailable || installedPatch)
182         Вызывает LC_LOG_DEV("Hot-patching function %s at 0x%p (0x%X) (PID: %d)", functionName, moduleBase, functionRva, +processId)
185         Вызывает patch::InstallRelativeNearJump(processHandle, originalAddress - 5u, patchAddress)
190         Вызывает Process::MakePagesExecutable(processHandle, originalAddress - 5u, 5u)
194         Вызывает patch::InstallRelativeShortJump(processHandle, originalAddress, originalAddress - 5u)
196         Вызывает patchedAddresses.insert(originalAddress - 5u)
198       Иначе
202         Если (!installedPatchToILT)
204           Если (appSettings::g_showUndecoratedNames->GetValue())
206             Вызывает LC_WARNING_USER("Not enough space near function '%s' at 0x%X to install patch (PID: %d). Changes to this function will not be observable.", nameMangling::UndecorateSymbol(functionName, 0u).c_str(), originalAddress, +processId)
208           Иначе
210             Вызывает LC_WARNING_USER("Not enough space near function '%s' at 0x%X to install patch (PID: %d). Changes to this function will not be observable.", functionName, originalAddress, +processId)
215     Иначе
219       Если (!installedPatchToILT)
221         Если (appSettings::g_showUndecoratedNames->GetValue())
223           Вызывает LC_WARNING_USER("Instruction in function '%s' at 0x%X is too short to install patch (PID: %d). Changes to this function will not be observable.", nameMangling::UndecorateSymbol(functionName, 0u).c_str(), originalAddress, +processId)
225         Иначе
227           Вызывает LC_WARNING_USER("Instruction in function '%s' at 0x%X is too short to install patch (PID: %d). Changes to this function will not be observable.", functionName, originalAddress, +processId)
233 Возвращает record
```

<a id="sym-993601"></a>

## functions::PatchFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.cpp, строка 237 · function

```
void functions::PatchFunction(const Record & record,Process::Handle processHandle,void * processModuleBases[],void * newModuleBase,types::unordered_set<const void * > & patchedAddresses,const types::vector<const void * > & threadIPs)
```

AST · строки 237–341

```
247 Объявляет — void* originalModuleBase = processModuleBases[record.patchIndex];
248 Если (!originalModuleBase)
250   Завершает вызов без значения
253 Объявляет — char* originalAddress = pointer::Offset<char*>(originalModuleBase, record.functionRva);
254 Объявляет — char* patchAddress = pointer::Offset<char*>(newModuleBase, record.patchFunctionRva);
256 Объявляет — unsigned int patchTechniqueUsed = PatchTechnique::HOTPATCH_INDIRECTION;
257 Объявляет — size_t wholeInstructionSize = 0u;
260 Объявляет — bool installedPatchToILT = false;
261 Объявляет — const types::vector<uint32_t>& thunkTableEntries = symbols::FindThunkTableEntriesByRVA(record.thunkDb, record.functionRva);
262 Если (thunkTableEntries.size() != 0u)
267   Перебор — for (auto thunkRva : thunkTableEntries)
269     Объявляет — void* incrementalLinkingThunk = pointer::Offset<char*>(originalModuleBase, thunkRva);
270     Вызывает patch::InstallRelativeNearJump(processHandle, incrementalLinkingThunk, patchAddress)
273   Записывает в installedPatchToILT значение true
278 Если (record.directJumpInstructionSize >= 5u)
282   Объявляет — bool anyThreadInside = false;
283   Объявляет — const size_t threadCount = threadIPs.size();
284   Цикл — for (size_t t = 0u; t < threadCount; ++t)
286     Объявляет — const void* instructionPointer = threadIPs[t];
287     Если ((instructionPointer >= originalAddress) && (instructionPointer < originalAddress + wholeInstructionSize))
289       Записывает в anyThreadInside значение true
290       Выходит из ближайшего цикла или switch — break;
294   Если (!anyThreadInside)
297     Записывает в patchTechniqueUsed значение PatchTechnique::DIRECT_RELATIVE_JUMP
302 Если (patchTechniqueUsed == PatchTechnique::DIRECT_RELATIVE_JUMP)
304   Вызывает patch::InstallRelativeNearJump(processHandle, originalAddress, patchAddress)
307   Если (record.directJumpInstructionSize > 5u)
310     Вызывает Process::WriteProcessMemory(processHandle, originalAddress + 5u, INT3_PADDING, record.directJumpInstructionSize - 5u)
313 Иначе
313   Если (patchTechniqueUsed == PatchTechnique::HOTPATCH_INDIRECTION)
315     Объявляет — const uint8_t instructionSize = Disassembler::FindInstructionSize(processHandle, originalAddress);
316     Если (instructionSize >= 2u)
321       Объявляет — const bool isAvailable = AreBytesAvailableForPatching<5u>(processHandle, originalAddress - 5u);
322       Объявляет — const bool installedPatch = (patchedAddresses.find(originalAddress - 5u) != patchedAddresses.end());
323       Если (isAvailable || installedPatch)
326         Вызывает patch::InstallRelativeNearJump(processHandle, originalAddress - 5u, patchAddress)
331         Вызывает Process::MakePagesExecutable(processHandle, originalAddress - 5u, 5u)
335         Вызывает patch::InstallRelativeShortJump(processHandle, originalAddress, originalAddress - 5u)
337         Вызывает patchedAddresses.insert(originalAddress - 5u)
```

<a id="sym-993602"></a>

## functions::PatchLibraryFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.cpp, строка 344 · function

```
functions::LibraryRecord functions::PatchLibraryFunction(char * srcAddress,char * destAddress,uint32_t srcRva,uint32_t destRva,const symbols::Contribution * contribution,Process::Handle processHandle,uint16_t moduleIndex)
```

AST · строки 344–400

```
355 Объявляет — LibraryRecord record = { srcRva, destRva, moduleIndex, 0u };
369 Объявляет — size_t wholeInstructionSize = 0u;
370 Цикл с условием — while (wholeInstructionSize < 5u)
372   Объявляет — const uint8_t instructionSize = Disassembler::FindInstructionSize(processHandle, srcAddress + wholeInstructionSize);
373   Если (instructionSize == 0u)
376     Вызывает Process::DumpMemory(processHandle, srcAddress, contribution->size)
377     Выходит из ближайшего цикла или switch — break;
380   Обновляет wholeInstructionSize операцией += с instructionSize
384 Если (wholeInstructionSize >= 5u)
386   Записывает в record.wholeInstructionSize значение static_cast<uint16_t>(wholeInstructionSize)
389   Вызывает patch::InstallRelativeNearJump(processHandle, srcAddress, destAddress)
392   Если (wholeInstructionSize > 5u)
395     Вызывает Process::WriteProcessMemory(processHandle, srcAddress + 5u, INT3_PADDING, wholeInstructionSize - 5u)
399 Возвращает record
```

<a id="sym-993603"></a>

## functions::PatchLibraryFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.cpp, строка 403 · function

```
void functions::PatchLibraryFunction(const LibraryRecord & record,Process::Handle processHandle,void * processModuleBases[],void * newModuleBase)
```

AST · строки 403–432

```
411 Объявляет — void* originalModuleBase = processModuleBases[record.patchIndex];
412 Если (!originalModuleBase)
414   Завершает вызов без значения
417 Объявляет — char* srcAddress = pointer::Offset<char*>(newModuleBase, record.srcRva);
418 Объявляет — char* destAddress = pointer::Offset<char*>(originalModuleBase, record.destRva);
420 Если (record.wholeInstructionSize >= 5u)
423   Вызывает patch::InstallRelativeNearJump(processHandle, srcAddress, destAddress)
426   Если (record.wholeInstructionSize > 5u)
429     Вызывает Process::WriteProcessMemory(processHandle, srcAddress + 5u, INT3_PADDING, record.wholeInstructionSize - 5u)
```

<a id="sym-993604"></a>

## functions::IsValidRecord

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.cpp, строка 435 · function

```
bool functions::IsValidRecord(const Record & record)
```

AST · строки 435–438

```
437 Возвращает (record.thunkDb != nullptr)
```

<a id="sym-993605"></a>

## functions::IsValidRecord

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.cpp, строка 441 · function

```
bool functions::IsValidRecord(const LibraryRecord & record)
```

AST · строки 441–444

```
443 Возвращает (record.wholeInstructionSize != 0u)
```

<a id="sym-993606"></a>

## functions::PatchFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.h, строка 34 · prototype

```
Record functions::PatchFunction(char * originalAddress,char * patchAddress,uint32_t functionRva,uint32_t patchFunctionRva,const symbols::ThunkDB * thunkDb,const symbols::Contribution * contribution,Process::Handle processHandle,void * moduleBase,uint16_t moduleIndex,types::unordered_set<const void * > & patchedAddresses,const types::vector<const void * > & threadIPs,Process::Id processId,const char * functionName)
```

[Разбор связанной реализации](symbols-0994.md#sym-993600)

<a id="sym-993607"></a>

## functions::PatchLibraryFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.h, строка 53 · prototype

```
LibraryRecord functions::PatchLibraryFunction(char * srcAddress,char * destAddress,uint32_t srcRva,uint32_t destRva,const symbols::Contribution * contribution,Process::Handle processHandle,uint16_t moduleIndex)
```

[Разбор связанной реализации](symbols-0994.md#sym-993602)

<a id="sym-993608"></a>

## functions::PatchFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.h, строка 64 · prototype

```
void functions::PatchFunction(const Record & record,Process::Handle processHandle,void * processModuleBases[],void * newModuleBase,types::unordered_set<const void * > & patchedAddresses,const types::vector<const void * > & threadIPs)
```

[Разбор связанной реализации](symbols-0994.md#sym-993601)

<a id="sym-993609"></a>

## functions::PatchLibraryFunction

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.h, строка 74 · prototype

```
void functions::PatchLibraryFunction(const LibraryRecord & record,Process::Handle processHandle,void * processModuleBases[],void * newModuleBase)
```

[Разбор связанной реализации](symbols-0994.md#sym-993603)

<a id="sym-993610"></a>

## functions::IsValidRecord

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.h, строка 82 · prototype

```
bool functions::IsValidRecord(const Record & record)
```

[Разбор связанной реализации](symbols-0994.md#sym-993604)

<a id="sym-993611"></a>

## functions::IsValidRecord

Source/Developer/Windows/LiveCodingServer/Private/External/LC_FunctionPatcher.h, строка 83 · prototype

```
bool functions::IsValidRecord(const LibraryRecord & record)
```

[Разбор связанной реализации](symbols-0994.md#sym-993605)

<a id="sym-993612"></a>

## GrowingMemoryBlock::GrowingMemoryBlock

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.cpp, строка 15 · function

```
GrowingMemoryBlock::GrowingMemoryBlock(size_t initialCapacity)
```

AST · строки 15–21

```
16 Инициализирует — : m_capacity(initialCapacity) , m_size(0u) , m_data(new uint8_t[initialCapacity])
20 Вызывает LC_ASSERT(initialCapacity != 0u, "Initial capacity cannot be zero.")
```

<a id="sym-993613"></a>

## GrowingMemoryBlock::~GrowingMemoryBlock

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.cpp, строка 24 · function

```
GrowingMemoryBlock::~GrowingMemoryBlock(void)
```

AST · строки 24–27

```
26 Операция — delete[] m_data
```

<a id="sym-993614"></a>

## GrowingMemoryBlock::Insert

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.cpp, строка 30 · function

```
bool GrowingMemoryBlock::Insert(const void * data,size_t size)
```

AST · строки 30–56

```
33 Объявляет — const size_t oldCapacity = m_capacity;
34 Объявляет — size_t bytesAvailable = m_capacity - m_size;
35 Цикл с условием — while (bytesAvailable < size)
38   Обновляет m_capacity операцией *= с 2u
39   Записывает в bytesAvailable значение m_capacity - m_size
42 Если (oldCapacity != m_capacity)
45   Объявляет — uint8_t* newData = new uint8_t[m_capacity];
46   Вызывает memcpy(newData, m_data, m_size)
47   Операция — delete[] m_data
48   Записывает в m_data значение newData
52 Вызывает memcpy(m_data + m_size, data, size)
53 Обновляет m_size операцией += с size
55 Возвращает true
```

<a id="sym-993615"></a>

## GrowingMemoryBlock::GrowingMemoryBlock

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.h, строка 16 · prototype

```
GrowingMemoryBlock::GrowingMemoryBlock(size_t initialCapacity)
```

[Разбор связанной реализации](symbols-0994.md#sym-993612)

<a id="sym-993616"></a>

## GrowingMemoryBlock::~GrowingMemoryBlock

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.h, строка 17 · prototype

```
GrowingMemoryBlock::~GrowingMemoryBlock(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993613)

<a id="sym-993617"></a>

## GrowingMemoryBlock::Insert

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.h, строка 19 · prototype

```
bool GrowingMemoryBlock::Insert(const void * data,size_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993614)

<a id="sym-993618"></a>

## GrowingMemoryBlock::GetData

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.h, строка 21 · function

```
const void * GrowingMemoryBlock::GetData(void) const
```

AST · строки 21–24

```
23 Возвращает m_data
```

<a id="sym-993619"></a>

## GrowingMemoryBlock::GetSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.h, строка 26 · function

```
size_t GrowingMemoryBlock::GetSize(void) const
```

AST · строки 26–29

```
28 Возвращает m_size
```

<a id="sym-993620"></a>

## GrowingMemoryBlock::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.h, строка 36 · prototype

```
GrowingMemoryBlock::LC_DISABLE_COPY(GrowingMemoryBlock)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-993621"></a>

## GrowingMemoryBlock::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.h, строка 37 · prototype

```
GrowingMemoryBlock::LC_DISABLE_MOVE(GrowingMemoryBlock)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-993622"></a>

## GrowingMemoryBlock::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.h, строка 38 · prototype

```
GrowingMemoryBlock::LC_DISABLE_ASSIGNMENT(GrowingMemoryBlock)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993623"></a>

## GrowingMemoryBlock::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_GrowingMemoryBlock.h, строка 39 · prototype

```
GrowingMemoryBlock::LC_DISABLE_MOVE_ASSIGNMENT(GrowingMemoryBlock)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-993624"></a>

## hook::FindFirstInSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Hook.cpp, строка 12 · function

```
uint32_t hook::FindFirstInSection(const symbols::ImageSectionDB * imageSectionDb,const ImmutableString & sectionName)
```

AST · строки 12–21

```
14 Объявляет — const symbols::ImageSection* imageSection = symbols::FindImageSectionByName(imageSectionDb, sectionName);
15 Если (imageSection)
17   Возвращает imageSection->rva
20 Возвращает 0u
```

<a id="sym-993625"></a>

## hook::FindLastInSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Hook.cpp, строка 24 · function

```
uint32_t hook::FindLastInSection(const symbols::ImageSectionDB * imageSectionDb,const ImmutableString & sectionName)
```

AST · строки 24–33

```
26 Объявляет — const symbols::ImageSection* imageSection = symbols::FindImageSectionByName(imageSectionDb, sectionName);
27 Если (imageSection)
29   Возвращает imageSection->rva + imageSection->size
32 Возвращает 0u
```

<a id="sym-993626"></a>

## hook::FindFirstInSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Hook.h, строка 43 · prototype

```
uint32_t hook::FindFirstInSection(const symbols::ImageSectionDB * imageSectionDb,const ImmutableString & sectionName)
```

[Разбор связанной реализации](symbols-0994.md#sym-993624)

<a id="sym-993627"></a>

## hook::FindLastInSection

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Hook.h, строка 44 · prototype

```
uint32_t hook::FindLastInSection(const symbols::ImageSectionDB * imageSectionDb,const ImmutableString & sectionName)
```

[Разбор связанной реализации](symbols-0994.md#sym-993625)

<a id="sym-993628"></a>

## hook::CallHooksInRange

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Hook.h, строка 49 · function

```
void hook::CallHooksInRange(const void * rangeBegin,const void * rangeEnd,Args &&...args)
```

AST · строки 49–63

```
51 Объявляет — const T* firstHook = static_cast<const T*>(rangeBegin);
52 Объявляет — const T* lastHook = static_cast<const T*>(rangeEnd);
54 Цикл — for (const T* hook = firstHook; hook < lastHook; ++hook)
57   Объявляет — T function = *hook;
58   Если (function)
60     Вызывает function(args...)
```

<a id="sym-993629"></a>

## __anon67f21cf00111::Hash

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 21 · function

```
uint32_t __anon67f21cf00111::Hash(const char * key,size_t length)
```

AST · строки 21–24

```
23 Возвращает Hashing::Hash32(key, length * sizeof(char), 0u)
```

<a id="sym-993630"></a>

## __anon67f21cf00111::Clone

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 26 · function

```
const char * __anon67f21cf00111::Clone(const char * str,size_t length)
```

AST · строки 26–36

```
29 Объявляет — const size_t sizeNeeded = (length + 1u) * sizeof(char);
31 Объявляет — char* memory = static_cast<char*>(LC_ALLOC(&g_immutableStringAllocator, sizeNeeded, 8u));
32 Вызывает memcpy(memory, str, sizeof(char)*length)
33 Записывает в memory[length] значение '\0'
35 Возвращает memory
```

<a id="sym-993631"></a>

## detail::ToAnsiString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 42 · function

```
std::string detail::ToAnsiString(const wchar_t * str,size_t length)
```

AST · строки 42–50

```
44 Объявляет — const int sizeNeeded = ::WideCharToMultiByte(CP_ACP, 0, str, static_cast<int>(length), NULL, 0, NULL, NULL);
46 Объявляет — char* strTo = static_cast<char*>(_alloca(sizeNeeded * sizeof(char)));
48 Вызывает ::WideCharToMultiByte(CP_ACP, 0, str, static_cast<int>(length), strTo, sizeNeeded, NULL, NULL)
49 Возвращает std::string(strTo, static_cast<size_t>(sizeNeeded))
```

<a id="sym-993632"></a>

## detail::ToUtf8String

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 53 · function

```
ImmutableString detail::ToUtf8String(const wchar_t * str,size_t length)
```

AST · строки 53–61

```
55 Объявляет — const int sizeNeeded = ::WideCharToMultiByte(CP_UTF8, 0, str, static_cast<int>(length), NULL, 0, NULL, NULL);
57 Объявляет — char* strTo = static_cast<char*>(_alloca(sizeNeeded * sizeof(char)));
59 Вызывает ::WideCharToMultiByte(CP_UTF8, 0, str, static_cast<int>(length), strTo, sizeNeeded, NULL, NULL)
60 Возвращает ImmutableString(strTo, static_cast<size_t>(sizeNeeded))
```

<a id="sym-993633"></a>

## string::ToUtf8String

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 67 · function

```
ImmutableString string::ToUtf8String(const wchar_t * str)
```

AST · строки 67–70

```
69 Возвращает detail::ToUtf8String(str, wcslen(str))
```

<a id="sym-993634"></a>

## string::ToUtf8String

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 73 · function

```
ImmutableString string::ToUtf8String(const wchar_t * str,size_t count)
```

AST · строки 73–83

```
75 Объявляет — size_t length = 0u;
76 Цикл с условием — while ((str[length] != L'\0') && (length < count))
79   Операция — ++length
82 Возвращает detail::ToUtf8String(str, length)
```

<a id="sym-993635"></a>

## string::ToUtf8String

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 86 · function

```
ImmutableString string::ToUtf8String(const std::wstring & str)
```

AST · строки 86–89

```
88 Возвращает detail::ToUtf8String(str.c_str(), str.length())
```

<a id="sym-993636"></a>

## string::ToAnsiString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 92 · function

```
std::string string::ToAnsiString(const ImmutableString & utf8Str)
```

AST · строки 92–96

```
94 Объявляет — const std::wstring& wideStr = ToWideString(utf8Str);
95 Возвращает detail::ToAnsiString(wideStr.c_str(), wideStr.length())
```

<a id="sym-993637"></a>

## string::ToWideString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 99 · function

```
std::wstring string::ToWideString(const ImmutableString & utf8Str)
```

AST · строки 99–102

```
101 Возвращает string::ToWideString(utf8Str.c_str(), utf8Str.GetLength())
```

<a id="sym-993638"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 106 · function

```
ImmutableString::ImmutableString(void)
```

AST · строки 106–109

```
107 Инициализирует — : ImmutableString("", 0u)
108 Пустое тело функции.
```

<a id="sym-993639"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 112 · function

```
ImmutableString::ImmutableString(const char * str)
```

AST · строки 112–115

```
113 Инициализирует — : ImmutableString(str, strlen(str))
114 Пустое тело функции.
```

<a id="sym-993640"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 118 · function

```
ImmutableString::ImmutableString(const char * str,size_t length)
```

AST · строки 118–135

```
120 Если (FitsIntoShortString(length))
122   Вызывает memcpy(m_data.shortString.str, str, length)
123   Записывает в m_data.shortString.str[length] значение '\0'
124   Записывает в m_data.shortString.length значение static_cast<uint8_t>(length)
125   Записывает в m_data.shortString.hash значение Hash(str, length)
127   Обновляет m_data.shortString.length операцией |= с ShortString::MSB_SET_MASK
129 Иначе
131   Записывает в m_data.longString.str значение Clone(str, length)
132   Записывает в m_data.longString.length значение static_cast<uint32_t>(length)
133   Записывает в m_data.longString.hash значение Hash(str, length)
```

<a id="sym-993641"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 138 · function

```
ImmutableString::ImmutableString(const ImmutableString & other)
```

AST · строки 138–150

```
140 Если (other.IsShortString())
142   Записывает в m_data.shortString значение other.m_data.shortString
144 Иначе
146   Записывает в m_data.longString.length значение other.m_data.longString.length
147   Записывает в m_data.longString.str значение other.m_data.longString.str ? Clone(other.m_data.longString.str, other.GetLength()) : nullptr
148   Записывает в m_data.longString.hash значение other.m_data.longString.hash
```

<a id="sym-993642"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 153 · function

```
ImmutableString::ImmutableString(ImmutableString && other)
```

AST · строки 153–157

```
154 Инициализирует — : m_data(other.m_data)
156 Записывает в other.m_data значение {}
```

<a id="sym-993643"></a>

## ImmutableString::operator =

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 160 · function

```
ImmutableString & ImmutableString::operator =(ImmutableString && other)
```

Границы Ctags · строки 160–170

```
162 Вызывает LC_ASSERT(this != &other, "Impossible move assignment.")
164 Вызывает Free()
166 Записывает в m_data значение other.m_data
167 Записывает в other.m_data значение {}
169 Возвращает *this
```

<a id="sym-993644"></a>

## ImmutableString::~ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 173 · function

```
ImmutableString::~ImmutableString(void)
```

Передаёт управление Free без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает Free()
```

<a id="sym-993645"></a>

## ImmutableString::Find

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 179 · function

```
uint32_t ImmutableString::Find(char character) const
```

AST · строки 179–192

```
181 Объявляет — const uint32_t length = GetLength();
182 Объявляет — const char* str = c_str();
183 Цикл — for (uint32_t i = 0u; i < length; ++i)
185   Если (str[i] == character)
187     Возвращает i
191 Возвращает NOT_FOUND
```

<a id="sym-993646"></a>

## ImmutableString::Free

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.cpp, строка 195 · function

```
void ImmutableString::Free(void)
```

AST · строки 195–201

```
197 Если (!IsShortString())
199   Вызывает LC_FREE(&g_immutableStringAllocator, const_cast<char*>(m_data.longString.str), (GetLength() + 1u) * sizeof(char))
```

<a id="sym-993647"></a>

## string::ToUtf8String

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 22 · prototype

```
ImmutableString string::ToUtf8String(const wchar_t * str)
```

[Разбор связанной реализации](symbols-0994.md#sym-993633)

<a id="sym-993648"></a>

## string::ToUtf8String

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 23 · prototype

```
ImmutableString string::ToUtf8String(const wchar_t * str,size_t count)
```

[Разбор связанной реализации](symbols-0994.md#sym-993634)

<a id="sym-993649"></a>

## string::ToUtf8String

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 24 · prototype

```
ImmutableString string::ToUtf8String(const std::wstring & str)
```

[Разбор связанной реализации](symbols-0994.md#sym-993635)

<a id="sym-993650"></a>

## string::ToAnsiString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 26 · prototype

```
std::string string::ToAnsiString(const ImmutableString & utf8Str)
```

[Разбор связанной реализации](symbols-0994.md#sym-993636)

<a id="sym-993651"></a>

## string::ToWideString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 27 · prototype

```
std::wstring string::ToWideString(const ImmutableString & utf8Str)
```

[Разбор связанной реализации](symbols-0994.md#sym-993637)

<a id="sym-993652"></a>

## ImmutableString::Hasher::operator ()

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 38 · function

```
LC_ALWAYS_INLINE size_t ImmutableString::Hasher::operator ()(const ImmutableString & key) const
```

Возвращает результат key.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает key.GetHash()
```

<a id="sym-993653"></a>

## ImmutableString::Comparator::operator ()

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 46 · function

```
LC_ALWAYS_INLINE bool ImmutableString::Comparator::operator ()(const ImmutableString & lhs,const ImmutableString & rhs) const
```

AST · строки 46–49

```
48 Возвращает (lhs == rhs)
```

<a id="sym-993654"></a>

## ImmutableString::operator ==

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 52 · function

```
bool ImmutableString::operator ==(const ImmutableString & rhs) const
```

AST · строки 52–77

```
54 Если (GetHash() != rhs.GetHash())
56   Возвращает false
59 Если (GetLength() != rhs.GetLength())
61   Возвращает false
65 Объявляет — const char* lhsStr = c_str();
66 Объявляет — const char* rhsStr = rhs.c_str();
67 Цикл — for (/* nothing */; *lhsStr != '\0'; ++lhsStr, ++rhsStr)
69   Если (*lhsStr != *rhsStr)
71     Возвращает false
76 Возвращает true
```

<a id="sym-993655"></a>

## ImmutableString::operator !=

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 79 · function

```
bool ImmutableString::operator !=(const ImmutableString & rhs) const
```

AST · строки 79–82

```
81 Возвращает !(*this == rhs)
```

<a id="sym-993656"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 85 · prototype

```
ImmutableString::ImmutableString(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993638)

Комментарий исходника

```
leaves the string empty, does not allocate anything
```

<a id="sym-993657"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 88 · prototype

```
ImmutableString::ImmutableString(const char * str)
```

[Разбор связанной реализации](symbols-0994.md#sym-993639)

Комментарий исходника

```
copy and hash
```

<a id="sym-993658"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 91 · prototype

```
ImmutableString::ImmutableString(const char * str,size_t length)
```

[Разбор связанной реализации](symbols-0994.md#sym-993640)

Комментарий исходника

```
copy and hash
```

<a id="sym-993659"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 94 · prototype

```
ImmutableString::ImmutableString(const ImmutableString & other)
```

[Разбор связанной реализации](symbols-0994.md#sym-993641)

Комментарий исходника

```
copy
```

<a id="sym-993660"></a>

## ImmutableString::ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 97 · prototype

```
ImmutableString::ImmutableString(ImmutableString && other)
```

[Разбор связанной реализации](symbols-0994.md#sym-993642)

Комментарий исходника

```
move constructor
```

<a id="sym-993661"></a>

## ImmutableString::operator =

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 100 · prototype

```
ImmutableString & ImmutableString::operator =(const ImmutableString & other)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-993662"></a>

## ImmutableString::operator =

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 103 · prototype

```
ImmutableString & ImmutableString::operator =(ImmutableString && other)
```

[Разбор связанной реализации](symbols-0994.md#sym-993643)

Комментарий исходника

```
move assignment operator
```

<a id="sym-993663"></a>

## ImmutableString::~ImmutableString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 106 · prototype

```
ImmutableString::~ImmutableString(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993644)

Комментарий исходника

```
destructor
```

<a id="sym-993664"></a>

## ImmutableString::Find

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 108 · prototype

```
uint32_t ImmutableString::Find(char character) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993645)

<a id="sym-993665"></a>

## ImmutableString::GetHash

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 110 · function

```
uint32_t ImmutableString::GetHash(void) const
```

AST · строки 110–113

```
112 Возвращает m_data.longString.hash
```

<a id="sym-993666"></a>

## ImmutableString::GetLength

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 115 · function

```
uint32_t ImmutableString::GetLength(void) const
```

AST · строки 115–126

```
117 Если (IsShortString())
120   Возвращает static_cast<uint32_t>(m_data.shortString.length & ShortString::MSB_CLEAR_MASK)
122 Иначе
124   Возвращает m_data.longString.length
```

<a id="sym-993667"></a>

## ImmutableString::c_str

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 128 · function

```
const char * ImmutableString::c_str(void) const
```

AST · строки 128–138

```
130 Если (IsShortString())
132   Возвращает m_data.shortString.str
134 Иначе
136   Возвращает m_data.longString.str
```

<a id="sym-993668"></a>

## ImmutableString::FitsIntoShortString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 145 · function

```
bool ImmutableString::FitsIntoShortString(size_t lengthWithoutNullTerminator)
```

AST · строки 145–148

```
147 Возвращает (lengthWithoutNullTerminator < sizeof(ShortString::str))
```

<a id="sym-993669"></a>

## ImmutableString::IsShortString

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 150 · function

```
bool ImmutableString::IsShortString(void) const
```

AST · строки 150–154

```
153 Возвращает ((m_data.shortString.length & ShortString::MSB_SET_MASK) != 0u)
```

<a id="sym-993670"></a>

## ImmutableString::Free

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ImmutableString.h, строка 156 · prototype

```
void ImmutableString::Free(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993646)

<a id="sym-993671"></a>

## input::Key::Key

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.cpp, строка 13 · function

```
input::Key::Key(int vkCode)
```

Границы Ctags · строки 13–18

```
17 Пустое тело функции.
```

<a id="sym-993672"></a>

## input::Key::AssignCode

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.cpp, строка 21 · function

```
void input::Key::AssignCode(int vkCode)
```

Границы Ctags · строки 21–30

```
23 Если (m_vkCode != vkCode)
26   Записывает в m_isPressed значение false
27   Записывает в m_wasPressed значение false
29 Записывает в m_vkCode значение vkCode
```

<a id="sym-993673"></a>

## input::Key::Clear

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.cpp, строка 33 · function

```
void input::Key::Clear(void)
```

Выполняет присваивание m_wasPressed из m_isPressed. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 33–36

```
35 Записывает в m_wasPressed значение m_isPressed
```

<a id="sym-993674"></a>

## input::Key::Update

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.cpp, строка 39 · function

```
void input::Key::Update(void)
```

Границы Ctags · строки 39–42

```
41 Записывает в m_isPressed значение ((::GetAsyncKeyState(m_vkCode) & 0x8000) != 0)
```

<a id="sym-993675"></a>

## input::Key::IsPressed

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.cpp, строка 45 · function

```
bool input::Key::IsPressed(void) const
```

Границы Ctags · строки 45–48

```
47 Возвращает m_isPressed
```

<a id="sym-993676"></a>

## input::Key::WentDown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.cpp, строка 51 · function

```
bool input::Key::WentDown(void) const
```

Границы Ctags · строки 51–54

```
53 Возвращает (m_isPressed && !m_wasPressed)
```

<a id="sym-993677"></a>

## input::Key::Key

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.h, строка 16 · prototype

```
input::Key::Key(int vkCode)
```

[Разбор связанной реализации](symbols-0994.md#sym-993671)

<a id="sym-993678"></a>

## input::Key::AssignCode

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.h, строка 18 · prototype

```
void input::Key::AssignCode(int vkCode)
```

[Разбор связанной реализации](symbols-0994.md#sym-993672)

<a id="sym-993679"></a>

## input::Key::Clear

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.h, строка 20 · prototype

```
void input::Key::Clear(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993673)

<a id="sym-993680"></a>

## input::Key::Update

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.h, строка 21 · prototype

```
void input::Key::Update(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993674)

<a id="sym-993681"></a>

## input::Key::IsPressed

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.h, строка 22 · prototype

```
bool input::Key::IsPressed(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993675)

<a id="sym-993682"></a>

## input::Key::WentDown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Key.h, строка 23 · prototype

```
bool input::Key::WentDown(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993676)

<a id="sym-993683"></a>

## __anonb7ab426f0111::GetLowerBoundIn4GBRange

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 59 · function

```
const void * __anonb7ab426f0111::GetLowerBoundIn4GBRange(const void * moduleBase)
```

AST · строки 59–73

```
62 Объявляет — const uint64_t LOWEST_ADDRESS = 64u * 1024u;
63 Объявляет — const uint64_t base = pointer::AsInteger<uint64_t>(moduleBase);
66 Если (base >= 0x80000000ull + LOWEST_ADDRESS)
68   Возвращает pointer::FromInteger<const void*>(base - 0x80000000ull)
72 Возвращает pointer::FromInteger<const void*>(LOWEST_ADDRESS)
```

<a id="sym-993684"></a>

## __anonb7ab426f0111::GetUpperBoundIn4GBRange

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 75 · function

```
const void * __anonb7ab426f0111::GetUpperBoundIn4GBRange(const void * moduleBase)
```

AST · строки 75–90

```
77 Объявляет — const uint64_t HighestPossibleAddress = 0x00007FFFFFFF0000ull;
78 Объявляет — const uint64_t HighestPossibleAddressThreshold = HighestPossibleAddress - 2ull * 1024ull * 1024ull * 1024ull;
80 Объявляет — const uint64_t base = pointer::AsInteger<uint64_t>(moduleBase);
83 Если (base <= HighestPossibleAddressThreshold)
85   Возвращает pointer::FromInteger<const void*>(base + 2ull * 1024ull * 1024ull * 1024ull)
89 Возвращает pointer::FromInteger<const void*>(HighestPossibleAddress)
```

<a id="sym-993685"></a>

## __anonb7ab426f0111::GetCompilerPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 139 · function

```
std::wstring __anonb7ab426f0111::GetCompilerPath(const symbols::Compiland * compiland)
```

AST · строки 139–174

```
141 Объявляет — const std::wstring compilerPath = string::ToWideString(compiland->compilerPath.c_str());
144 Объявляет — const std::wstring overriddenCompilerPath = appSettings::GetCompilerPath();
145 Если (overriddenCompilerPath.length() != 0u)
148   Если (appSettings::g_useCompilerOverrideAsFallback->GetValue())
151     Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(compilerPath.c_str());
152     Если (Filesystem::DoesExist(attributes))
155       Возвращает compilerPath
157     Иначе
160       Возвращает overriddenCompilerPath
163   Иначе
166     Возвращает overriddenCompilerPath
169 Иначе
172   Возвращает compilerPath
```

<a id="sym-993686"></a>

## __anonb7ab426f0111::GetLinkerPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 177 · function

```
std::wstring __anonb7ab426f0111::GetLinkerPath(const symbols::LinkerDB * linkerDb)
```

AST · строки 177–212

```
179 Объявляет — const std::wstring linkerPath = string::ToWideString(linkerDb->linkerPath.c_str());
182 Объявляет — const std::wstring overriddenLinkerPath = appSettings::GetLinkerPath();
183 Если (overriddenLinkerPath.length() != 0u)
186   Если (appSettings::g_useLinkerOverrideAsFallback->GetValue())
189     Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(linkerPath.c_str());
190     Если (Filesystem::DoesExist(attributes))
193       Возвращает linkerPath
195     Иначе
198       Возвращает overriddenLinkerPath
201   Иначе
204     Возвращает overriddenLinkerPath
207 Иначе
210   Возвращает linkerPath
```

<a id="sym-993687"></a>

## __anonb7ab426f0111::DetermineSymbolRemovalStrategy

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 215 · function

```
coff::SymbolRemovalStrategy::Enum __anonb7ab426f0111::DetermineSymbolRemovalStrategy(const symbols::LinkerDB * linkerDb)
```

AST · строки 215–226

```
217 Объявляет — const std::wstring linkerPath = GetLinkerPath(linkerDb);
218 Объявляет — compiler::LinkerType::Enum linkerType = compiler::DetermineLinkerType(linkerPath.c_str());
220 Если (linkerType == compiler::LinkerType::LLD)
222   Возвращает coff::SymbolRemovalStrategy::LLD_COMPATIBLE
225 Возвращает coff::SymbolRemovalStrategy::MSVC_COMPATIBLE
```

<a id="sym-993688"></a>

## __anonb7ab426f0111::MakeCallHooksCommand

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 230 · function

```
commands::CallHooks __anonb7ab426f0111::MakeCallHooksCommand(hook::Type::Enum type,const void * moduleBase,uint32_t firstRva,uint32_t lastRva)
```

AST · строки 230–233

```
232 Возвращает commands::CallHooks { type, pointer::Offset<const void*>(moduleBase, firstRva), pointer::Offset<const void*>(moduleBase, lastRva) }
```

<a id="sym-993689"></a>

## __anonb7ab426f0111::MakeCallHooksCommand

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 237 · function

```
commands::CallHooks __anonb7ab426f0111::MakeCallHooksCommand(hook::Type::Enum type,const void * moduleBase,const ModuleCache::FindHookData & hookData)
```

Возвращает результат MakeCallHooksCommand с аргументами type, moduleBase, hookData.firstRva, hookData.lastRva. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает MakeCallHooksCommand(type, moduleBase, hookData.firstRva, hookData.lastRva)
```

<a id="sym-993690"></a>

## __anonb7ab426f0111::Compile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 243 · function

```
LiveModule::CompileResult __anonb7ab426f0111::Compile(ModuleCache * moduleCache,const symbols::ObjPath & normalizedObjPath,symbols::Compiland * compiland,const LiveModule::PerProcessData * processData,size_t processCount,unsigned int flags,LiveModule::UpdateType::Enum updateType)
```

AST · строки 243–456

```
245 Объявляет — const std::wstring compilerPath = GetCompilerPath(compiland);
246 Объявляет — const compiler::CompilerType::Enum compilerType = compiler::DetermineCompilerType(compilerPath.c_str());
251 Объявляет — const bool isPartOfAmalgamation = symbols::IsPartOfAmalgamation(compiland);
252 Если (isPartOfAmalgamation)
254   Если (amalgamation::ReadAndCompareDatabase(normalizedObjPath, compilerPath, compiland, appSettings::g_compilerOptions->GetValue()))
257     Вызывает LC_LOG_USER("Ignoring up-to-date split file %s", normalizedObjPath.c_str())
258     Возвращает LiveModule::CompileResult { 0u, false }
260   Иначе
265     Вызывает amalgamation::DeleteDatabase(normalizedObjPath)
271 Объявляет — std::string compilerOptions;
272 Вызывает compilerOptions.reserve(1u * 1024u * 1024u)
274 Если (compilerType == compiler::CompilerType::CL)
279   Обновляет compilerOptions операцией += с "-c "
282   Если (flags & CompileFlags::SERIALIZE_PDB_ACCESS)
284     Обновляет compilerOptions операцией += с "-FS "
290 Обновляет compilerOptions операцией += с compiland->commandLine.c_str()
291 Обновляет compilerOptions операцией += с " "
295 Объявляет — const std::wstring customOptions = appSettings::g_compilerOptions->GetValue();
296 Если (customOptions.length() != 0u)
298   Обновляет compilerOptions операцией += с string::ToAnsiString(string::ToUtf8String(customOptions))
299   Обновляет compilerOptions операцией += с " "
303 Если (compilerType == compiler::CompilerType::CL)
307   Объявляет — const bool hasPdbPath = (compiland->pdbPath.GetLength() != 0u);
308   Объявляет — const bool hasPdbCommandLine = string::Contains(compiland->commandLine.c_str(), "-Fd");
309   Если (hasPdbPath && !hasPdbCommandLine)
311     Обновляет compilerOptions операцией += с "-Fd\""
314     Обновляет compilerOptions операцией += с string::ToAnsiString(compiland->pdbPath)
315     Обновляет compilerOptions операцией += с "\" "
319   Если (!string::Contains(compiland->commandLine.c_str(), "-Fo"))
321     Обновляет compilerOptions операцией += с "-Fo\""
324     Обновляет compilerOptions операцией += с string::ToAnsiString(compiland->originalObjPath)
325     Обновляет compilerOptions операцией += с "\" "
328 Иначе
328   Если (compilerType == compiler::CompilerType::CLANG)
331     Обновляет compilerOptions операцией += с "-o\""
335     Обновляет compilerOptions операцией += с string::ToAnsiString(ImmutableString(string::ReplaceAll(string::ReplaceAll(compiland->originalObjPath.c_str(), "\\", "/"), "/", "\\\\").c_str()))
336     Обновляет compilerOptions операцией += с "\" "
340 Обновляет compilerOptions операцией += с "\""
345 Объявляет — const std::wstring wideSrcPath = string::ToWideString(compiland->srcPath);
346 Объявляет — const Filesystem::Path prettyPath = Filesystem::NormalizePathWithoutResolvingLinks(wideSrcPath.c_str());
348 Если (compilerType == compiler::CompilerType::CL)
350   Обновляет compilerOptions операцией += с string::ToAnsiString(string::ToUtf8String(prettyPath.GetString()))
352 Иначе
352   Если (compilerType == compiler::CompilerType::CLANG)
355     Обновляет compilerOptions операцией += с string::ToAnsiString(string::ToUtf8String(string::ReplaceAll(string::ReplaceAll(prettyPath.GetString(), L"\\", L"/"), L"/", L"\\\\")))
359 Обновляет compilerOptions операцией += с "\""
364 Объявляет — const Filesystem::Path responseFilePath = Filesystem::GenerateTempFilename();
365 Вызывает Filesystem::CreateFileWithData(responseFilePath.GetString(), compilerOptions.c_str(), compilerOptions.size() * sizeof(char))
367 Объявляет — std::wstring compilerCommandLine;
368 Вызывает compilerCommandLine.reserve(256u)
371 Обновляет compilerCommandLine операцией += с L"\""
372 Обновляет compilerCommandLine операцией += с compilerPath
373 Обновляет compilerCommandLine операцией += с L"\" "
376 Обновляет compilerCommandLine операцией += с L"@\""
377 Обновляет compilerCommandLine операцией += с responseFilePath.GetString()
378 Обновляет compilerCommandLine операцией += с L"\""
380 Объявляет — const Process::Environment environment = compiler::GetEnvironmentFromCache(compilerPath.c_str());
381 Объявляет — const void* environmentData = environment.data;
382 Объявляет — std::wstring workingDirectory = string::ToWideString(compiland->workingDirectory);
387 Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(workingDirectory.c_str());
388 Если (!Filesystem::DoesExist(attributes))
390   Записывает в workingDirectory значение Filesystem::GetDirectory(compilerPath.c_str()).GetString()
394 Вызывает LC_LOG_USER("Compiling %s %s", isPartOfAmalgamation ? "split file" : "file", normalizedObjPath.c_str())
396 Объявляет — Process::Context* processContext = Process::Spawn(compilerPath.c_str(), workingDirectory.c_str(), compilerCommandLine.c_str(), environmentData, Process::SpawnFlags::REDIRECT_STDOUT | Process::SpawnFlags::NO_WINDOW);
397 Объявляет — const unsigned int exitCode = Process::Wait(processContext);
399 Объявляет — const std::wstring processStdout = Process::GetStdOutData(processContext);
400 Объявляет — const wchar_t* compilerOutput = processStdout.c_str();
404 Вызывает LC_LOG_DEV("Compiler command-line: ")
405 Вызывает Logging::LogNoFormat<Logging::Channel::DEV>(compilerOptions.c_str())
406 Вызывает Logging::LogNoFormat<Logging::Channel::DEV>("\n")
410 Объявляет — CriticalSection::ScopedLock lock(&g_compileOutputCS);
413 Вызывает Logging::LogNoFormat<Logging::Channel::USER>(compilerOutput)
415 Объявляет — const size_t outputLength = processStdout.length();
416 Если (outputLength != 0u)
418   Если (updateType != LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
421     Цикл — for (size_t p = 0u; p < processCount; ++p)
423       Объявляет — const DuplexPipe* pipe = processData[p].liveProcess->GetPipe();
425       Объявляет — commands::LogOutput cmd {};
426       Вызывает pipe->SendCommandAndWaitForAck(cmd, compilerOutput, (outputLength + 1u) * sizeof(wchar_t))
430     Если (exitCode != 0u)
432       Объявляет — const ModuleCache::FindHookData& hookData = moduleCache->FindHooksInSectionBackwards(ModuleCache::SEARCH_ALL_MODULES, ImmutableString(LPP_COMPILE_ERROR_MESSAGE_SECTION));
433       Если ((hookData.firstRva != 0u) && (hookData.lastRva != 0u))
435         Объявляет — const size_t count = hookData.data->processes.size();
436         Цикл — for (size_t p = 0u; p < count; ++p)
438           Объявляет — const ModuleCache::ProcessData& hookProcessData = hookData.data->processes[p];
440           Объявляет — void* moduleBase = hookProcessData.moduleBase;
441           Объявляет — const DuplexPipe* pipe = hookProcessData.pipe;
443           Вызывает pipe->SendCommandAndWaitForAck(MakeCallHooksCommand(hook::Type::COMPILE_ERROR_MESSAGE, moduleBase, hookData), compilerOutput, (outputLength + 1u) * sizeof(wchar_t))
451 Вызывает Process::Destroy(processContext)
453 Вызывает Filesystem::Delete(responseFilePath.GetString())
455 Возвращает LiveModule::CompileResult { exitCode, true }
```

<a id="sym-993691"></a>

## __anonb7ab426f0111::FindOriginalSymbolForStrippedCandidate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 465 · function

```
const symbols::Symbol * __anonb7ab426f0111::FindOriginalSymbolForStrippedCandidate(const ModuleCache * moduleCache,const ImmutableString & symbolName,const coff::CoffDB * coffDb,const types::vector<SymbolAndRelocation> & cache)
```

AST · строки 465–529

```
473 Если (!coffDb)
475   Возвращает nullptr
480 Объявляет — const ModuleCache::FindSymbolData findData = moduleCache->FindSymbolByName(ModuleCache::SEARCH_ALL_MODULES, symbolName);
481 Если (!findData.symbol)
484   Возвращает nullptr
487 Если (!relocations::WouldPatchRelocation(symbolName))
490   Возвращает nullptr
497 Объявляет — const size_t relocationCount = cache.size();
498 Цикл — for (size_t i = 0u; i < relocationCount; ++i)
500   Объявляет — const coff::Symbol* symbol = cache[i].symbol;
501   Объявляет — const coff::Relocation* relocation = cache[i].relocation;
502   Объявляет — const ImmutableString& srcSymbolName = coff::GetSymbolName(coffDb, symbol);
505   Если (!relocations::WouldPatchRelocation(relocation, coffDb, srcSymbolName, findData))
517     Если (symbols::IsExceptionUnwindSymbolForDynamicInitializer(srcSymbolName))
519       Вызывает LC_LOG_DEV("Ignoring unpatched relocation from symbol %s", srcSymbolName.c_str())
520       Переходит к следующей итерации — continue;
523     Возвращает nullptr
528 Возвращает findData.symbol
```

<a id="sym-993692"></a>

## __anonb7ab426f0111::UpdateCoffCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 543 · function

```
types::vector<symbols::ObjPath> __anonb7ab426f0111::UpdateCoffCache(const T & compilands,CoffCache<coff::CoffDB> * coffCache,CacheUpdate::Enum updateType,const types::vector<symbols::ModifiedObjFile> & modifiedOrNewObjFiles)
```

AST · строки 543–603

```
545 Операция — LC_LOG_INDENT_DEV
547 Объявляет — types::vector<symbols::ObjPath> updatedCoffs;
548 Вызывает updatedCoffs.reserve(compilands.size())
550 Объявляет — auto taskRoot = scheduler::CreateEmptyTask();
552 Объявляет — types::vector<scheduler::TaskBase*> tasks;
553 Вызывает tasks.reserve(compilands.size())
555 Цикл — for (auto it = compilands.begin(); it != compilands.end(); ++it)
557   Объявляет — symbols::ObjPath objPath = it->first;
558   Объявляет — const std::wstring& wideObjPath = string::ToWideString(objPath);
559   Объявляет — const symbols::Compiland* compiland = it->second;
560   Объявляет — const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles);
562   Объявляет — const bool shouldUpdate = (updateType == CacheUpdate::NON_EXISTANT) ? (coffCache->Lookup(objPath) == nullptr) // NON-EXISTANT: update cache only for files which don't have an entry yet : true;
566   Если (shouldUpdate)
568     Вызывает updatedCoffs.push_back(objPath)
570     Объявляет — auto task = scheduler::CreateTask(taskRoot, [objPath, wideObjPath, coffCache, compilandUniqueId]() { LC_LOG_DEV("Updating COFF cache for file %s", objPath.c_str()); coff::ObjFile* objFile = coff::OpenObj(wideObjPath.c_str()); if (objFile && objFile->memoryFile) { coff::CoffDB* database = coff::GatherDatabase(objFile, compilandUniqueId); if (database) { coffCache->Update(objPath, database); } coff::CloseObj(objFile); } return true; });
588     Вызывает scheduler::RunTask(task)
590     Вызывает tasks.emplace_back(task)
595 Вызывает scheduler::RunTask(taskRoot)
596 Вызывает scheduler::WaitForTask(taskRoot)
599 Вызывает scheduler::DestroyTasks(tasks)
600 Вызывает scheduler::DestroyTask(taskRoot)
602 Возвращает updatedCoffs
```

<a id="sym-993693"></a>

## __anonb7ab426f0111::UpdateCoffCache::__anonb7ab426f0202

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 571 · function

```
__anonb7ab426f0111::UpdateCoffCache::__anonb7ab426f0202()
```

Лямбда AST · строки 571–587

```
570 Захват лямбды — [objPath, wideObjPath, coffCache, compilandUniqueId]
572 Вызывает LC_LOG_DEV("Updating COFF cache for file %s", objPath.c_str())
574 Объявляет — coff::ObjFile* objFile = coff::OpenObj(wideObjPath.c_str());
575 Если (objFile && objFile->memoryFile)
577   Объявляет — coff::CoffDB* database = coff::GatherDatabase(objFile, compilandUniqueId);
578   Если (database)
580     Вызывает coffCache->Update(objPath, database)
583   Вызывает coff::CloseObj(objFile)
586 Возвращает true
```

<a id="sym-993694"></a>

## __anonb7ab426f0111::FindPreferredImageBase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 607 · function

```
executable::PreferredBase __anonb7ab426f0111::FindPreferredImageBase(uint32_t imageSize,Process::Id processId,Process::Handle processHandle,void * moduleBase)
```

AST с фрагментами · строки 607–627

```
610 Объявляет — const uint32_t exeSize = Process::GetModuleSize(processHandle, moduleBase);
611 Объявляет — const uint32_t patchSize = imageSize;
613 Объявляет — const void* lowerBound = GetLowerBoundIn4GBRange(pointer::Offset<const void*>(moduleBase, exeSize));
614 Объявляет — const void* upperBound = GetUpperBoundIn4GBRange(moduleBase);
616 Вызывает LC_LOG_DEV("Scanning memory range from 0x%p to 0x%p (base: 0x%p, exeSize: 0x%X, patchSize: 0x%X, PID: %d)", lowerBound, upperBound, moduleBase, exeSize, patchSize, +processId)
620 Объявляет — const size_t MODULE_ALIGNMENT = 64u * 1024u;
621 Объявляет — void* preferredBase = Process::ScanMemoryRange(processHandle, lowerBound, upperBound, patchSize, MODULE_ALIGNMENT);
623 Объявляет — const executable::PreferredBase preferredImageBase = pointer::AsInteger<executable::PreferredBase>(preferredBase);
624 Вызывает LC_LOG_DEV("Preferred base address for image: 0x%" PRIX64 " (PID: %d)", preferredImageBase, +processId)
626 Возвращает preferredImageBase
```

<a id="sym-993695"></a>

## __anonb7ab426f0111::EnumerateInstructionPointers

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 632 · function

```
types::vector<const void * > __anonb7ab426f0111::EnumerateInstructionPointers(Process::Id processId)
```

AST · строки 632–654

```
634 Объявляет — const std::vector<Thread::Id>& threadIds = Process::EnumerateThreads(processId);
635 Объявляет — const size_t threadCount = threadIds.size();
637 Объявляет — types::vector<const void*> instructionPointers;
638 Вызывает instructionPointers.reserve(threadCount)
640 Цикл — for (size_t i=0u; i < threadCount; ++i)
642   Объявляет — const Thread::Id threadId = threadIds[i];
643   Объявляет — Thread::Handle threadHandle = Thread::Open(threadId);
645   Объявляет — const Thread::Context context = Thread::GetContext(threadHandle);
646   Объявляет — const void* ip = Thread::ReadInstructionPointer(&context);
648   Вызывает instructionPointers.push_back(ip)
650   Вызывает Thread::Close(threadHandle)
653 Возвращает instructionPointers
```

<a id="sym-993696"></a>

## __anonb7ab426f0111::CheckPatchAddressValidity

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 658 · function

```
bool __anonb7ab426f0111::CheckPatchAddressValidity(void * originalModuleBase,void * patchBase,Process::Handle processHandle)
```

AST с фрагментами · строки 658–701

```
660 Если (!patchBase)
662   Возвращает false
665 Ветка препроцессора — #if LC_64_BIT
670   Фрагмент с неоднозначным синтаксисом — else { if (patchBase >= originalModuleBase) {
674   Объявляет — const uint32_t patchSize = Process::GetModuleSize(processHandle, patchBase);
675   Объявляет — const uint64_t displacement = pointer::Displacement<uint64_t>(originalModuleBase, pointer::Offset<const char*>(patchBase, patchSize));
676   Если (displacement > 0x80000000ull)
678     Вызывает LC_ERROR_USER("Patch was loaded outside 2GB range and cannot be activated.")
679     Вызывает LC_ERROR_DEV("Patch loaded outside range (disp: 0x%p, base: 0x%p, patch base: 0x%p, patch size: 0x%X)", displacement, originalModuleBase, patchBase, patchSize)
680     Возвращает false
683   Иначе
685     Объявляет — const uint32_t exeSize = Process::GetModuleSize(processHandle, originalModuleBase);
686     Объявляет — const uint64_t displacement = pointer::Displacement<uint64_t>(patchBase, pointer::Offset<const char*>(originalModuleBase, exeSize));
687     Если (displacement > 0x80000000ull)
689       Вызывает LC_ERROR_USER("Patch was loaded outside 2GB range and cannot be activated.")
690       Вызывает LC_ERROR_DEV("Patch loaded outside range (disp: 0x%p, base: 0x%p, patch base: 0x%p, exe size: 0x%X)", displacement, originalModuleBase, patchBase, exeSize)
691       Возвращает false
694   Фрагмент с неоднозначным синтаксисом — }
695   Ветка препроцессора — #else
696     Вызывает LC_UNUSED(originalModuleBase)
697     Вызывает LC_UNUSED(processHandle)
700 Возвращает true
```

<a id="sym-993697"></a>

## __anonb7ab426f0111::PatchUE4NatVisSymbols

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 720 · function

```
void __anonb7ab426f0111::PatchUE4NatVisSymbols(void * originalModuleBase,void * patchBase,uint32_t originalRva,uint32_t patchRva,Process::Handle processHandle)
```

AST · строки 720–727

```
722 Объявляет — const void* originalAddr = pointer::Offset<const void*>(originalModuleBase, originalRva);
723 Объявляет — void* patchAddr = pointer::Offset<void*>(patchBase, patchRva);
725 Объявляет — const uintptr_t value = Process::ReadProcessMemory<uintptr_t>(processHandle, originalAddr);
726 Вызывает Process::WriteProcessMemory(processHandle, patchAddr, value)
```

<a id="sym-993698"></a>

## __anonb7ab426f0111::PatchSecurityCookie

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 731 · function

```
void __anonb7ab426f0111::PatchSecurityCookie(void * originalModuleBase,void * patchBase,uint32_t originalRva,uint32_t patchRva,Process::Handle processHandle)
```

AST · строки 731–744

```
733 Объявляет — const void* cookieAddr = pointer::Offset<const void*>(originalModuleBase, originalRva);
734 Объявляет — void* newCookieAddr = pointer::Offset<void*>(patchBase, patchRva);
736 Ветка препроцессора — #if LC_64_BIT
737   Операция — typedef uint64_t CookieType;
738   Ветка препроцессора — #else
739     Операция — typedef uint32_t CookieType;
742 Объявляет — const CookieType cookie = Process::ReadProcessMemory<CookieType>(processHandle, cookieAddr);
743 Вызывает Process::WriteProcessMemory(processHandle, newCookieAddr, cookie)
```

<a id="sym-993699"></a>

## __anonb7ab426f0111::PatchDllMain

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 748 · function

```
void __anonb7ab426f0111::PatchDllMain(void * patchBase,uint32_t dllMainRva,Process::Handle processHandle)
```

AST · строки 748–778

```
750 Вызывает LC_LOG_DEV("Disabling optional DLL entry point")
758 Ветка препроцессора — #if LC_64_BIT
763   Объявляет — const uint8_t PatchData[3u] = { 0xB0, 0x01, 0xC3 };
765   Ветка препроцессора — #else
770     Объявляет — const uint8_t PatchData[5u] = { 0xB0, 0x01, 0xC2, 0x0C, 0x00 };
774 Объявляет — uint8_t* address = pointer::Offset<uint8_t*>(patchBase, dllMainRva);
776 Вызывает Process::WriteProcessMemory(processHandle, address, PatchData, sizeof(PatchData))
```

<a id="sym-993700"></a>

## __anonb7ab426f0111::GetAmalgamatedSplitThreshold

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 782 · function

```
unsigned int __anonb7ab426f0111::GetAmalgamatedSplitThreshold(void)
```

AST · строки 782–800

```
786 Объявляет — const bool shouldSplit = appSettings::g_amalgamationSplitIntoSingleParts->GetInitialValue();
787 Если (!shouldSplit)
789   Возвращает 0u
792 Объявляет — const int threshold = appSettings::g_amalgamationSplitMinCppCount->GetInitialValue();
793 Если (threshold <= 1)
796   Возвращает 0u
799 Возвращает static_cast<unsigned int>(threshold)
```

<a id="sym-993701"></a>

## __anonb7ab426f0111::CallCompileStartHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 804 · function

```
void __anonb7ab426f0111::CallCompileStartHooks(ModuleCache * moduleCache,LiveModule::UpdateType::Enum updateType)
```

AST · строки 804–827

```
806 Если (updateType == LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
808   Завершает вызов без значения
811 Объявляет — const ModuleCache::FindHookData& hookData = moduleCache->FindHooksInSectionBackwards(ModuleCache::SEARCH_ALL_MODULES, ImmutableString(LPP_COMPILE_START_SECTION));
812 Если ((hookData.firstRva != 0u) && (hookData.lastRva != 0u))
814   Объявляет — const size_t count = hookData.data->processes.size();
815   Цикл — for (size_t p = 0u; p < count; ++p)
817     Объявляет — const ModuleCache::ProcessData& processData = hookData.data->processes[p];
819     Объявляет — const Process::Id pid = processData.processId;
820     Объявляет — void* moduleBase = processData.moduleBase;
821     Объявляет — const DuplexPipe* pipe = processData.pipe;
823     Вызывает LC_LOG_USER("Calling compile start hooks (PID: %d)", +pid)
824     Вызывает pipe->SendCommandAndWaitForAck(MakeCallHooksCommand(hook::Type::COMPILE_START, moduleBase, hookData), nullptr, 0u)
```

<a id="sym-993702"></a>

## __anonb7ab426f0111::CallCompileSuccessHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 831 · function

```
void __anonb7ab426f0111::CallCompileSuccessHooks(ModuleCache * moduleCache,LiveModule::UpdateType::Enum updateType)
```

AST · строки 831–854

```
833 Если (updateType == LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
835   Завершает вызов без значения
838 Объявляет — const ModuleCache::FindHookData& hookData = moduleCache->FindHooksInSectionBackwards(ModuleCache::SEARCH_ALL_MODULES, ImmutableString(LPP_COMPILE_SUCCESS_SECTION));
839 Если ((hookData.firstRva != 0u) && (hookData.lastRva != 0u))
841   Объявляет — const size_t count = hookData.data->processes.size();
842   Цикл — for (size_t p = 0u; p < count; ++p)
844     Объявляет — const ModuleCache::ProcessData& processData = hookData.data->processes[p];
846     Объявляет — const Process::Id pid = processData.processId;
847     Объявляет — void* moduleBase = processData.moduleBase;
848     Объявляет — const DuplexPipe* pipe = processData.pipe;
850     Вызывает LC_LOG_USER("Calling compile success hooks (PID: %d)", +pid)
851     Вызывает pipe->SendCommandAndWaitForAck(MakeCallHooksCommand(hook::Type::COMPILE_SUCCESS, moduleBase, hookData), nullptr, 0u)
```

<a id="sym-993703"></a>

## __anonb7ab426f0111::CallCompileErrorHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 858 · function

```
void __anonb7ab426f0111::CallCompileErrorHooks(ModuleCache * moduleCache,LiveModule::UpdateType::Enum updateType)
```

AST · строки 858–881

```
860 Если (updateType == LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
862   Завершает вызов без значения
865 Объявляет — const ModuleCache::FindHookData& hookData = moduleCache->FindHooksInSectionBackwards(ModuleCache::SEARCH_ALL_MODULES, ImmutableString(LPP_COMPILE_ERROR_SECTION));
866 Если ((hookData.firstRva != 0u) && (hookData.lastRva != 0u))
868   Объявляет — const size_t count = hookData.data->processes.size();
869   Цикл — for (size_t p = 0u; p < count; ++p)
871     Объявляет — const ModuleCache::ProcessData& processData = hookData.data->processes[p];
873     Объявляет — const Process::Id pid = processData.processId;
874     Объявляет — void* moduleBase = processData.moduleBase;
875     Объявляет — const DuplexPipe* pipe = processData.pipe;
877     Вызывает LC_LOG_USER("Calling compile error hooks (PID: %d)", +pid)
878     Вызывает pipe->SendCommandAndWaitForAck(MakeCallHooksCommand(hook::Type::COMPILE_ERROR, moduleBase, hookData), nullptr, 0u)
```

<a id="sym-993704"></a>

## LiveModule::LiveModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 885 · function

```
LiveModule::LiveModule(const wchar_t * moduleName,const executable::Header & imageHeader,RunMode::Enum runMode)
```

AST · строки 885–894

```
886 Инициализирует — : m_moduleName(moduleName) , m_imageHeader(imageHeader) , m_runMode(runMode) , m_compiledModulePatches()
891 Вызывает m_modifiedFiles.reserve(16u)
892 Вызывает m_compiledCompilands.reserve(16u)
893 Вызывает m_compiledModulePatches.reserve(64u)
```

<a id="sym-993705"></a>

## LiveModule::~LiveModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 897 · function

```
LiveModule::~LiveModule(void)
```

AST · строки 897–908

```
899 Операция — delete m_coffCache
900 Операция — delete m_moduleCache
902 Операция — delete m_contributionDB
903 Операция — delete m_compilandDB
904 Операция — delete m_libraryDB
905 Операция — delete m_linkerDB
906 Операция — delete m_thunkDB
907 Операция — delete m_imageSectionDB
```

<a id="sym-993706"></a>

## LiveModule::Load

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 911 · function

```
void LiveModule::Load(symbols::Provider * provider,symbols::DiaCompilandDB * diaCompilandDb)
```

AST · строки 911–1221

```
913 Объявляет — telemetry::Scope loadLiveModuleScope("Loading live module");
915 Записывает в m_coffCache значение new CoffCache<coff::CoffDB>
916 Записывает в m_moduleCache значение new ModuleCache
919 Объявляет — IDiaSymbol* linkerSymbol = symbols::FindLinkerSymbol(diaCompilandDb);
922 Объявляет — auto taskRoot = scheduler::CreateEmptyTask();
928 Объявляет — auto taskSymbolDB = scheduler::CreateTask(taskRoot, [provider]() { return symbols::GatherSymbols(provider); });
932 Вызывает scheduler::RunTask(taskSymbolDB)
935 Объявляет — auto taskLibraryDB = scheduler::CreateTask(taskRoot, [diaCompilandDb]() { return symbols::GatherLibraries(diaCompilandDb); });
939 Вызывает scheduler::RunTask(taskLibraryDB)
942 Объявляет — auto taskContributionDB = scheduler::CreateTask(taskRoot, [this]() { symbols::Provider* localProvider = symbols::OpenEXE(m_moduleName.c_str(), symbols::OpenOptions::NONE); symbols::DiaCompilandDB* localDiaCompilandDb = symbols::GatherDiaCompilands(localProvider); auto db = symbols::GatherContributions(localProvider); symbols::DestroyDiaCompilandDB(localDiaCompilandDb); symbols::Close(localProvider); return db; });
954 Вызывает scheduler::RunTask(taskContributionDB)
957 Объявляет — auto taskCompilandDB = scheduler::CreateTask(taskRoot, [this]() { symbols::Provider* localProvider = symbols::OpenEXE(m_moduleName.c_str(), symbols::OpenOptions::NONE); symbols::DiaCompilandDB* localDiaCompilandDb = symbols::GatherDiaCompilands(localProvider); uint32_t options = 0u; if (appSettings::g_enableDevLogCompilands->GetValue()) { options |= symbols::CompilandOptions::GENERATE_LOGS; } if (appSettings::g_compilerForcePchPdbs->GetValue()) { options |= symbols::CompilandOptions::FORCE_PCH_PDBS; } // in case the user wants to use a completely external build system, we track .objs only if (m_runMode == RunMode::EXTERNAL_BUILD_SYSTEM) { options |= symbols::CompilandOptions::TRACK_OBJ_ONLY; } symbols::CompilandDB* db = nullptr; // BEGIN EPIC MOD #if 1 db = symbols::GatherCompilands(localProvider, localDiaCompilandDb, GetAmalgamatedSplitThreshold(), options); #else const std::wstring fastBuildDatabasePath = appSettings::g_fastBuildDatabasePath->GetValue(); const std::wstring fastBuildDllName = appSettings::g_fastBuildDllName->GetValue(); if (fastBuildDatabasePath.length() > 0u) { db = FASTBuild::GatherCompilands(fastBuildDllName.c_str(), string::ToUtf8String(fastBuildDatabasePath).c_str(), string::ToUtf8String(m_moduleName).c_str(), GetAmalgamatedSplitThreshold(), options); // safety net if (!db) { db = new symbols::CompilandDB; } } else { db = symbols::GatherCompilands(localProvider, localDiaCompilandDb, GetAmalgamatedSplitThreshold(), options); } #endif // END EPIC MOD symbols::DestroyDiaCompilandDB(localDiaCompilandDb); symbols::Close(localProvider); return db; });
1007 Вызывает scheduler::RunTask(taskCompilandDB)
1010 Объявляет — auto taskThunkDB = scheduler::CreateTask(taskRoot, [linkerSymbol]() { return symbols::GatherThunks(linkerSymbol); });
1014 Вызывает scheduler::RunTask(taskThunkDB)
1017 Объявляет — auto taskImageSectionDB = scheduler::CreateTask(taskRoot, [linkerSymbol]() { return symbols::GatherImageSections(linkerSymbol); });
1021 Вызывает scheduler::RunTask(taskImageSectionDB)
1024 Объявляет — auto taskLinkerDB = scheduler::CreateTask(taskRoot, [linkerSymbol]() { return symbols::GatherLinker(linkerSymbol); });
1028 Вызывает scheduler::RunTask(taskLinkerDB)
1032 Вызывает scheduler::RunTask(taskRoot)
1033 Вызывает scheduler::WaitForTask(taskRoot)
1035 Записывает в m_symbolDB значение taskSymbolDB->GetResult()
1036 Записывает в m_contributionDB значение taskContributionDB->GetResult()
1037 Записывает в m_compilandDB значение taskCompilandDB->GetResult()
1038 Записывает в m_libraryDB значение taskLibraryDB->GetResult()
1039 Записывает в m_thunkDB значение taskThunkDB->GetResult()
1040 Записывает в m_imageSectionDB значение taskImageSectionDB->GetResult()
1041 Записывает в m_linkerDB значение taskLinkerDB->GetResult()
1044 Вызывает scheduler::DestroyTask(taskRoot)
1045 Вызывает scheduler::DestroyTask(taskSymbolDB)
1046 Вызывает scheduler::DestroyTask(taskContributionDB)
1047 Вызывает scheduler::DestroyTask(taskCompilandDB)
1048 Вызывает scheduler::DestroyTask(taskLibraryDB)
1049 Вызывает scheduler::DestroyTask(taskThunkDB)
1050 Вызывает scheduler::DestroyTask(taskImageSectionDB)
1051 Вызывает scheduler::DestroyTask(taskLinkerDB)
1053 Вызывает symbols::FinalizeContributions(m_compilandDB, m_contributionDB)
1058 Если (m_linkerDB->commandLine.GetLength() != 0u)
1060   Объявляет — const std::string& upperCaseCmdLine = string::ToUpper(m_linkerDB->commandLine.c_str());
1065   Объявляет — const bool containsFunctionpadmin = string::Contains(upperCaseCmdLine.c_str(), "/FUNCTIONPADMIN");
1066   Если (!containsFunctionpadmin)
1068     Вызывает LC_WARNING_USER("Linker option /FUNCTIONPADMIN seems to be missing for module %S, some functions might not be patchable", m_moduleName.c_str())
1074   Объявляет — const bool containsOptRef = string::Contains(upperCaseCmdLine.c_str(), "/OPT:REF");
1075   Объявляет — const bool containsOptIcf = string::Contains(upperCaseCmdLine.c_str(), "/OPT:ICF");
1078   Если (containsOptRef)
1080     Вызывает LC_WARNING_USER("Unsupported linker option /OPT:REF is set for module %S, some functions might not be patchable", m_moduleName.c_str())
1082   Если (containsOptIcf)
1084     Вызывает LC_WARNING_USER("Unsupported linker option /OPT:ICF is set for module %S, some functions might not be patchable", m_moduleName.c_str())
1087   Объявляет — const bool containsDebug = string::Contains(upperCaseCmdLine.c_str(), "/DEBUG");
1091   Если (!containsDebug)
1093     Объявляет — const bool containsOptNoRef = string::Contains(upperCaseCmdLine.c_str(), "/OPT:NOREF");
1094     Объявляет — const bool containsOptNoIcf = string::Contains(upperCaseCmdLine.c_str(), "/OPT:NOICF");
1097     Если (!containsOptNoRef)
1099       Вызывает LC_WARNING_USER("Linker option /OPT:NOREF seems to be missing for module %S, some functions might not be patchable", m_moduleName.c_str())
1101     Если (!containsOptNoIcf)
1103       Вызывает LC_WARNING_USER("Linker option /OPT:NOICF seems to be missing for module %S, some functions might not be patchable", m_moduleName.c_str())
1110 Вызывает symbols::DestroyLinkerSymbol(linkerSymbol)
1124 Перебор — for (auto it : m_symbolDB->symbolsByRva)
1126   Объявляет — const uint32_t rva = it.first;
1127   Объявляет — const symbols::Symbol* symbol = it.second;
1129   Объявляет — const symbols::Contribution* contribution = symbols::FindContributionByRVA(m_contributionDB, rva);
1130   Если (contribution)
1132     Объявляет — const ImmutableString& compilandName = symbols::GetContributionCompilandName(m_contributionDB, contribution);
1133     Вызывает m_externalSymbolsPerCompilandCache[compilandName].push_back(symbol)
1136     Если (symbols::IsPchSymbol(symbol->name))
1139       Вызывает m_pchSymbolToCompilandName.emplace(symbol->name, compilandName)
1145 Если (m_runMode == RunMode::EXTERNAL_BUILD_SYSTEM)
1147   Вызывает LC_LOG_DEV("Caching all .objs on Load() due to external build system being used")
1151   Операция — struct GatherResult { coff::CoffDB* database; symbols::ObjPath objPath; GatherResult(void) = default; // BEGIN EPIC MOD GatherResult(coff::CoffDB* _database, symbols::ObjPath _objPath) : database(_database), objPath(_objPath) {} // END EPIC MOD GatherResult(const GatherResult& other) = default; GatherResult(GatherResult&& other) = default; GatherResult& operator=(const GatherResult&) = delete; GatherResult& operator=(GatherResult&&) = default; }
1167   Объявляет — scheduler::TaskBase* gatherTaskRoot = scheduler::CreateEmptyTask();
1169   Объявляет — types::vector<scheduler::Task<GatherResult>*> gatherTasks;
1170   Вызывает gatherTasks.reserve(m_compilandDB->compilands.size())
1172   Перебор — for (auto it : m_compilandDB->compilands)
1174     Объявляет — const symbols::ObjPath& objPath = it.first;
1175     Объявляет — symbols::Compiland* compiland = it.second;
1177     Вызывает LC_LOG_DEV("Updating COFF cache for %s", objPath.c_str())
1180     Объявляет — auto task = scheduler::CreateTask(gatherTaskRoot, [objPath, compiland]() { const std::wstring& wideObjPath = string::ToWideString(objPath); coff::ObjFile* objFile = coff::OpenObj(wideObjPath.c_str()); coff::CoffDB* database = coff::GatherDatabase(objFile, compiland->uniqueId); coff::CloseObj(objFile); return GatherResult { database, objPath }; });
1189     Вызывает scheduler::RunTask(task)
1191     Вызывает gatherTasks.emplace_back(task)
1195   Вызывает scheduler::RunTask(gatherTaskRoot)
1196   Вызывает scheduler::WaitForTask(gatherTaskRoot)
1200   Объявляет — const size_t count = gatherTasks.size();
1201   Цикл — for (size_t i = 0u; i < count; ++i)
1203     Объявляет — const GatherResult& result = gatherTasks[i]->GetResult();
1204     Объявляет — coff::CoffDB* database = result.database;
1205     Если (database)
1207       Вызывает m_coffCache->Update(result.objPath, database)
1213   Вызывает scheduler::DestroyTasks(gatherTasks)
1214   Вызывает scheduler::DestroyTask(gatherTaskRoot)
1219 Записывает в m_mainModuleToken значение m_moduleCache->Insert(m_symbolDB, m_contributionDB, m_compilandDB, m_thunkDB, m_imageSectionDB, provider->lastModificationTime)
```

<a id="sym-993707"></a>

## LiveModule::Load::__anonb7ab426f0302

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 929 · function

```
LiveModule::Load::__anonb7ab426f0302()
```

Лямбда AST · строки 929–931

```
928 Захват лямбды — [provider]
930 Возвращает symbols::GatherSymbols(provider)
```

<a id="sym-993708"></a>

## LiveModule::Load::__anonb7ab426f0402

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 936 · function

```
LiveModule::Load::__anonb7ab426f0402()
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — [diaCompilandDb]
937 Возвращает symbols::GatherLibraries(diaCompilandDb)
```

<a id="sym-993709"></a>

## LiveModule::Load::__anonb7ab426f0502

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 943 · function

```
LiveModule::Load::__anonb7ab426f0502()
```

Лямбда AST · строки 943–953

```
942 Захват лямбды — [this]
944 Объявляет — symbols::Provider* localProvider = symbols::OpenEXE(m_moduleName.c_str(), symbols::OpenOptions::NONE);
945 Объявляет — symbols::DiaCompilandDB* localDiaCompilandDb = symbols::GatherDiaCompilands(localProvider);
947 Объявляет — auto db = symbols::GatherContributions(localProvider);
949 Вызывает symbols::DestroyDiaCompilandDB(localDiaCompilandDb)
950 Вызывает symbols::Close(localProvider)
952 Возвращает db
```

<a id="sym-993710"></a>

## LiveModule::Load::__anonb7ab426f0602

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 958 · function

```
LiveModule::Load::__anonb7ab426f0602()
```

Лямбда AST · строки 958–1006

```
957 Захват лямбды — [this]
959 Объявляет — symbols::Provider* localProvider = symbols::OpenEXE(m_moduleName.c_str(), symbols::OpenOptions::NONE);
960 Объявляет — symbols::DiaCompilandDB* localDiaCompilandDb = symbols::GatherDiaCompilands(localProvider);
962 Объявляет — uint32_t options = 0u;
963 Если (appSettings::g_enableDevLogCompilands->GetValue())
965   Обновляет options операцией |= с symbols::CompilandOptions::GENERATE_LOGS
967 Если (appSettings::g_compilerForcePchPdbs->GetValue())
969   Обновляет options операцией |= с symbols::CompilandOptions::FORCE_PCH_PDBS
973 Если (m_runMode == RunMode::EXTERNAL_BUILD_SYSTEM)
975   Обновляет options операцией |= с symbols::CompilandOptions::TRACK_OBJ_ONLY
978 Объявляет — symbols::CompilandDB* db = nullptr;
980 Ветка препроцессора — #if 1
981   Записывает в db значение symbols::GatherCompilands(localProvider, localDiaCompilandDb, GetAmalgamatedSplitThreshold(), options)
982   Ветка препроцессора — #else
983     Объявляет — const std::wstring fastBuildDatabasePath = appSettings::g_fastBuildDatabasePath->GetValue();
984     Объявляет — const std::wstring fastBuildDllName = appSettings::g_fastBuildDllName->GetValue();
985     Если (fastBuildDatabasePath.length() > 0u)
987       Записывает в db значение FASTBuild::GatherCompilands(fastBuildDllName.c_str(), string::ToUtf8String(fastBuildDatabasePath).c_str(), string::ToUtf8String(m_moduleName).c_str(), GetAmalgamatedSplitThreshold(), options)
990       Если (!db)
992         Записывает в db значение new symbols::CompilandDB
995     Иначе
997       Записывает в db значение symbols::GatherCompilands(localProvider, localDiaCompilandDb, GetAmalgamatedSplitThreshold(), options)
1002 Вызывает symbols::DestroyDiaCompilandDB(localDiaCompilandDb)
1003 Вызывает symbols::Close(localProvider)
1005 Возвращает db
```

<a id="sym-993711"></a>

## LiveModule::Load::__anonb7ab426f0702

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1011 · function

```
LiveModule::Load::__anonb7ab426f0702()
```

Лямбда AST · строки 1011–1013

```
1010 Захват лямбды — [linkerSymbol]
1012 Возвращает symbols::GatherThunks(linkerSymbol)
```

<a id="sym-993712"></a>

## LiveModule::Load::__anonb7ab426f0802

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1018 · function

```
LiveModule::Load::__anonb7ab426f0802()
```

Лямбда AST · строки 1018–1020

```
1017 Захват лямбды — [linkerSymbol]
1019 Возвращает symbols::GatherImageSections(linkerSymbol)
```

<a id="sym-993713"></a>

## LiveModule::Load::__anonb7ab426f0902

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1025 · function

```
LiveModule::Load::__anonb7ab426f0902()
```

Лямбда AST · строки 1025–1027

```
1024 Захват лямбды — [linkerSymbol]
1026 Возвращает symbols::GatherLinker(linkerSymbol)
```

<a id="sym-993714"></a>

## LiveModule::Load::GatherResult::GatherResult

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1156 · prototype

```
LiveModule::Load::GatherResult::GatherResult(void)
```

Явное объявление · строки 1156–1156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-993715"></a>

## LiveModule::Load::GatherResult::GatherResult

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1158 · function

```
LiveModule::Load::GatherResult::GatherResult(coff::CoffDB * _database,symbols::ObjPath _objPath)
```

AST · строки 1158–1158

```
1158 Инициализирует — : database(_database), objPath(_objPath)
1158 Пустое тело функции.
```

<a id="sym-993716"></a>

## LiveModule::Load::GatherResult::GatherResult

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1160 · prototype

```
LiveModule::Load::GatherResult::GatherResult(const GatherResult & other)
```

Явное объявление · строки 1160–1160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-993717"></a>

## LiveModule::Load::GatherResult::GatherResult

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1161 · prototype

```
LiveModule::Load::GatherResult::GatherResult(GatherResult && other)
```

Явное объявление · строки 1161–1161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-993718"></a>

## LiveModule::Load::GatherResult::operator =

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1163 · prototype

```
GatherResult & LiveModule::Load::GatherResult::operator =(const GatherResult &)
```

Явное объявление · строки 1163–1163

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-993719"></a>

## LiveModule::Load::GatherResult::operator =

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1164 · prototype

```
GatherResult & LiveModule::Load::GatherResult::operator =(GatherResult &&)
```

Явное объявление · строки 1164–1164

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-993720"></a>

## LiveModule::Load::__anonb7ab426f0a02

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1181 · function

```
LiveModule::Load::__anonb7ab426f0a02()
```

Лямбда AST · строки 1181–1188

```
1180 Захват лямбды — [objPath, compiland]
1182 Объявляет — const std::wstring& wideObjPath = string::ToWideString(objPath);
1183 Объявляет — coff::ObjFile* objFile = coff::OpenObj(wideObjPath.c_str());
1184 Объявляет — coff::CoffDB* database = coff::GatherDatabase(objFile, compiland->uniqueId);
1185 Вызывает coff::CloseObj(objFile)
1187 Возвращает GatherResult { database, objPath }
```

<a id="sym-993721"></a>

## LiveModule::Unload

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1224 · function

```
void LiveModule::Unload(void)
```

AST · строки 1224–1253

```
1226 Объявляет — const size_t patchCount = m_moduleCache->GetSize();
1227 Если (patchCount == 0u)
1229   Завершает вызов без значения
1233 Цикл — for (size_t i = 0u; i < patchCount - 1u; ++i)
1237   Объявляет — const ModuleCache::Data& entry = m_moduleCache->GetEntry(patchCount - 1u - i);
1239   Объявляет — const size_t processCount = entry.processes.size();
1240   Цикл — for (size_t p = 0u; p < processCount; ++p)
1242     Объявляет — const ModuleCache::ProcessData& process = entry.processes[p];
1243     Если (!Process::IsActive(process.processHandle))
1246       Переходит к следующей итерации — continue;
1249     Объявляет — const DuplexPipe* clientPipe = process.pipe;
1250     Вызывает clientPipe->SendCommandAndWaitForAck(commands::UnloadPatch { static_cast<HMODULE>(process.moduleBase) }, nullptr, 0u)
```

<a id="sym-993722"></a>

## LiveModule::RegisterProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1256 · function

```
void LiveModule::RegisterProcess(LiveProcess * liveProcess,void * moduleBase,const std::wstring & modulePath)
```

AST · строки 1256–1264

```
1258 Вызывает m_moduleCache->RegisterProcess(m_mainModuleToken, liveProcess, moduleBase)
1260 Вызывает liveProcess->ReserveVirtualMemoryPages(moduleBase)
1262 Объявляет — PerProcessData perProcessData = { liveProcess, moduleBase, modulePath };
1263 Вызывает m_perProcessData.emplace_back(perProcessData)
```

<a id="sym-993723"></a>

## LiveModule::UnregisterProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1267 · function

```
void LiveModule::UnregisterProcess(LiveProcess * liveProcess)
```

AST · строки 1267–1285

```
1269 Объявляет — const Process::Id processId = liveProcess->GetProcessId();
1271 Вызывает m_moduleCache->UnregisterProcess(liveProcess)
1272 Вызывает m_patchedAddressesPerProcess.erase(processId)
1274 Цикл — for (auto it = m_perProcessData.begin(); it != m_perProcessData.end(); ++it)
1276   Объявляет — const PerProcessData& data = *it;
1277   Если (data.liveProcess == liveProcess)
1279     Вызывает liveProcess->FreeVirtualMemoryPages(data.originalModuleBase)
1281     Вызывает m_perProcessData.erase(it)
1282     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-993724"></a>

## LiveModule::DisableControlFlowGuard

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1288 · function

```
void LiveModule::DisableControlFlowGuard(LiveProcess * liveProcess,void * moduleBase)
```

AST · строки 1288–1332

```
1290 Объявляет — Process::Handle processHandle = liveProcess->GetProcessHandle();
1305 Объявляет — const symbols::Symbol* cfgFuncPtr = symbols::FindSymbolByName(m_symbolDB, ImmutableString(LC_IDENTIFIER("__guard_check_icall_fptr")));
1306 Если (cfgFuncPtr)
1322   Вызывает Process::Suspend(processHandle)
1324   Объявляет — void* addr = Process::ReadProcessMemory<void*>(processHandle, pointer::Offset<const void*>(moduleBase, cfgFuncPtr->rva));
1325   Объявляет — const uint8_t OPCODE_RET = 0xC3;
1326   Вызывает Process::WriteProcessMemory(processHandle, addr, OPCODE_RET)
1328   Вызывает Process::Resume(processHandle)
```

<a id="sym-993725"></a>

## LiveModule::UpdateDirectoryCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1335 · function

```
void LiveModule::UpdateDirectoryCache(DirectoryCache * cache)
```

AST · строки 1335–1353

```
1338 Перебор — for (auto it : m_compilandDB->dependencies)
1340   Объявляет — symbols::Dependency* dependency = it.second;
1341   Если (!dependency->parentDirectory)
1344     Объявляет — const ImmutableString& path = it.first;
1345     Вызывает UpdateDirectoryCache(path, dependency, cache)
1351   Обновляет dependency->parentDirectory->hadChange операцией |= с dependency->hadInitialChange
```

<a id="sym-993726"></a>

## LiveModule::Update

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1356 · function

```
LiveModule::ErrorType::Enum LiveModule::Update(FileAttributeCache * fileCache,DirectoryCache * directoryCache,UpdateType::Enum updateType,const types::vector<symbols::ModifiedObjFile> & modifiedOrNewObjFiles,const types::vector<std::wstring> & additionalLibraries)
```

AST с фрагментами · строки 1356–4611

```
1359 Объявляет — telemetry::Scope updateScope("Update live module");
1361 Вызывает LC_LOG_DEV("LiveModule Update: %S", m_moduleName.c_str())
1364 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Checking modified files...")
1367 Объявляет — bool usesClang = false;
1368 Объявляет — bool forceAmalgamationPartsLinkage = false;
1371 Если (modifiedOrNewObjFiles.size() == 0u)
1374   Цикл — for (auto compilandIt = m_compilandDB->dependencies.begin(); compilandIt != m_compilandDB->dependencies.end(); ++compilandIt)
1376     Объявляет — symbols::Dependency* dependency = compilandIt->second;
1377     Если (!dependency->parentDirectory->hadChange)
1380       Переходит к следующей итерации — continue;
1383     Объявляет — const std::wstring filePath = string::ToWideString(compilandIt->first);
1384     Объявляет — const types::vector<symbols::ObjPath>& objPaths = dependency->objPaths;
1386     Объявляет — const FileAttributeCache::Data& cacheData = fileCache->UpdateCacheData(filePath);
1387     Объявляет — const uint64_t currentTime = cacheData.lastModificationTime;
1388     Если (currentTime != dependency->lastModification)
1390       Записывает в dependency->lastModification значение currentTime
1392       Объявляет — const Filesystem::Path prettyPath = Filesystem::NormalizePathWithoutResolvingLinks(filePath.c_str());
1393       Вызывает LC_LOG_USER("File %S was modified", prettyPath.GetString())
1397       Если (appSettings::g_amalgamationSplitIntoSingleParts->GetValue())
1400         Перебор — for (auto it : objPaths)
1402           Объявляет — symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, it);
1403           Если (compiland)
1405             Если (symbols::IsAmalgamation(compiland))
1408               Объявляет — symbols::AmalgamatedCompiland* amalgamatedCompiland = symbols::FindAmalgamatedCompiland(m_compilandDB, it);
1409               Если (amalgamatedCompiland)
1414                 Вызывает LC_LOG_USER("Splitting amalgamated/unity file %s", it.c_str())
1416                 Если (!amalgamatedCompiland->isSplit)
1419                   Записывает в forceAmalgamationPartsLinkage значение true
1422                 Вызывает m_modifiedFiles.insert(amalgamatedCompiland->singleParts.begin(), amalgamatedCompiland->singleParts.end())
1423                 Записывает в amalgamatedCompiland->isSplit значение true
1426             Иначе
1426               Если (symbols::IsPartOfAmalgamation(compiland))
1431                 Вызывает m_modifiedFiles.insert(it)
1434                 Объявляет — const ImmutableString& amalgamatedObjPath = compiland->amalgamationPath;
1435                 Объявляет — symbols::AmalgamatedCompiland* amalgamatedCompiland = symbols::FindAmalgamatedCompiland(m_compilandDB, amalgamatedObjPath);
1436                 Если (amalgamatedCompiland)
1438                   Если (!amalgamatedCompiland->isSplit)
1441                     Записывает в forceAmalgamationPartsLinkage значение true
1446                     Вызывает LC_LOG_USER("Splitting amalgamated/unity file %s", amalgamatedObjPath.c_str())
1448                     Вызывает m_modifiedFiles.insert(amalgamatedCompiland->singleParts.begin(), amalgamatedCompiland->singleParts.end())
1449                     Записывает в amalgamatedCompiland->isSplit значение true
1453               Иначе
1455                 Вызывает m_modifiedFiles.insert(it)
1460       Иначе
1463         Вызывает m_modifiedFiles.insert(objPaths.begin(), objPaths.end())
1468   Если (m_runMode == RunMode::DEFAULT)
1470     Если (m_modifiedFiles.size() == 0u)
1472       Если (m_compiledCompilands.size() == 0u)
1475         Возвращает ErrorType::NO_CHANGE
1477       Иначе
1482     Иначе
1485       Вызывает LC_LOG_USER("Detected %zu file(s) to be compiled for Live coding module %S", m_modifiedFiles.size(), m_moduleName.c_str())
1489   Иначе
1489     Если (m_runMode == RunMode::EXTERNAL_BUILD_SYSTEM)
1491       Если (m_modifiedFiles.size() == 0u)
1494         Возвращает ErrorType::NO_CHANGE
1498 Иначе
1500   Цикл — for (size_t i = 0u; i < modifiedOrNewObjFiles.size(); ++i)
1502     Вызывает LC_LOG_USER("File %S was modified or is new", modifiedOrNewObjFiles[i].objPath.c_str())
1506   Вызывает LC_LOG_USER("Building patch from %zu file(s) for Live coding module %S", modifiedOrNewObjFiles.size(), m_moduleName.c_str())
1511 Вызывает CallCompileStartHooks(m_moduleCache, updateType)
1514 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Updating first time COFF cache...")
1518 Операция — struct ModifiedFile { symbols::ObjPath amalgamatedObjPath; symbols::ObjPath objPath; symbols::Compiland* compiland; bool compiledOnce; LC_DISABLE_ASSIGNMENT(ModifiedFile); }
1529 Объявляет — types::vector<ModifiedFile> availableModifiedFiles;
1530 Вызывает availableModifiedFiles.reserve(m_modifiedFiles.size())
1535 Если (modifiedOrNewObjFiles.size() == 0u)
1537   Объявляет — telemetry::Scope updatingCoffCache("Updating first time COFF cache");
1539   Операция — struct GatherResult { size_t fileIndex; coff::CoffDB* database; }
1545   Объявляет — scheduler::TaskBase* taskRoot = scheduler::CreateEmptyTask();
1547   Объявляет — types::vector<scheduler::Task<GatherResult>*> gatherTasks;
1548   Вызывает gatherTasks.reserve(m_modifiedFiles.size())
1551   Объявляет — types::StringSet updatedFiles;
1552   Вызывает updatedFiles.reserve(m_modifiedFiles.size())
1554   Объявляет — size_t fileIndex = 0u;
1555   Цикл — for (auto fileIt = m_modifiedFiles.begin(); fileIt != m_modifiedFiles.end(); ++fileIt)
1557     Объявляет — const symbols::ObjPath& objPath = *fileIt;
1558     Объявляет — symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
1559     Если (!compiland)
1561       Вызывает LC_ERROR_DEV("Cannot determine compiland belonging to file %s", objPath.c_str())
1562       Переходит к следующей итерации — continue;
1570     Объявляет — const bool isPartOfAmalgamation = symbols::IsPartOfAmalgamation(compiland);
1571     Объявляет — const ImmutableString& amalgamatedObjPath = isPartOfAmalgamation ? compiland->amalgamationPath : objPath;
1575     Вызывает availableModifiedFiles.emplace_back(ModifiedFile { amalgamatedObjPath, objPath, compiland, false })
1577     Если (!m_coffCache->Lookup(amalgamatedObjPath))
1579       Объявляет — const auto updatedFileIt = updatedFiles.find(amalgamatedObjPath);
1580       Если (updatedFileIt == updatedFiles.end())
1582         Вызывает updatedFiles.insert(amalgamatedObjPath)
1584         Если (isPartOfAmalgamation)
1586           Вызывает LC_LOG_DEV("Touched %s for the first time, triggering COFF cache update for amalgamated file %s", objPath.c_str(), amalgamatedObjPath.c_str())
1588         Иначе
1590           Вызывает LC_LOG_DEV("Touched %s for the first time, updating COFF cache", objPath.c_str())
1594         Объявляет — auto task = scheduler::CreateTask(taskRoot, [fileIndex, amalgamatedObjPath, compiland]() { const std::wstring& wideObjPath = string::ToWideString(amalgamatedObjPath); coff::ObjFile* objFile = coff::OpenObj(wideObjPath.c_str()); coff::CoffDB* database = coff::GatherDatabase(objFile, compiland->uniqueId); coff::CloseObj(objFile); return GatherResult { fileIndex, database }; });
1603         Вызывает scheduler::RunTask(task)
1605         Вызывает gatherTasks.emplace_back(task)
1609     Операция — ++fileIndex
1614   Вызывает scheduler::RunTask(taskRoot)
1615   Вызывает scheduler::WaitForTask(taskRoot)
1619   Объявляет — const size_t count = gatherTasks.size();
1620   Цикл — for (size_t i=0u; i < count; ++i)
1622     Объявляет — const GatherResult& result = gatherTasks[i]->GetResult();
1623     Объявляет — const size_t fileIndex = result.fileIndex;
1624     Объявляет — coff::CoffDB* database = result.database;
1625     Если (database)
1627       Объявляет — const symbols::ObjPath& amalgamatedObjPath = availableModifiedFiles[fileIndex].amalgamatedObjPath;
1628       Вызывает m_coffCache->Update(amalgamatedObjPath, database)
1634   Вызывает scheduler::DestroyTasks(gatherTasks)
1635   Вызывает scheduler::DestroyTask(taskRoot)
1638 Объявляет — const PerProcessData* processData = m_perProcessData.data();
1639 Объявляет — const size_t processCount = m_perProcessData.size();
1642 Объявляет — bool enableReinstancingFlow = false;
1643 Если (updateType != LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
1645   Цикл — for (size_t p = 0u; p < processCount; ++p)
1647     Объявляет — const PerProcessData& data = processData[p];
1648     Обновляет enableReinstancingFlow операцией |= с data.liveProcess->IsReinstancingFlowEnabled()
1654 Если (m_runMode == RunMode::DEFAULT)
1657   Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Compiling...")
1660   Операция — struct LocalCompileResult { size_t fileIndex; double compileTime; CompileResult compileResult; }
1667   Объявляет — ModuleCache* moduleCache = m_moduleCache;
1668   Объявляет — double wholeCompileTime = 0.0;
1673   Объявляет — telemetry::Scope compilingPCHs("Compiling PCHs");
1675   Объявляет — unsigned int failedCompiles = 0u;
1677   Объявляет — auto taskRoot = scheduler::CreateEmptyTask();
1679   Объявляет — types::vector<scheduler::Task<LocalCompileResult>*> compileTasks;
1680   Вызывает compileTasks.reserve(m_modifiedFiles.size())
1682   Объявляет — const size_t count = availableModifiedFiles.size();
1683   Цикл — for (size_t i = 0u; i < count; ++i)
1685     Объявляет — const symbols::ObjPath& objPath = availableModifiedFiles[i].objPath;
1686     Объявляет — symbols::Compiland* compiland = availableModifiedFiles[i].compiland;
1688     Если (compilerOptions::CreatesPrecompiledHeader(compiland->commandLine.c_str()))
1690       Объявляет — auto task = scheduler::CreateTask(taskRoot, [i, moduleCache, objPath, compiland, processData, processCount, updateType]() { telemetry::Scope compileScope("Compile"); const CompileResult& result = Compile(moduleCache, objPath, compiland, processData, processCount, 0u, updateType); return LocalCompileResult{ i, compileScope.ReadSeconds(), result }; });
1696       Вызывает scheduler::RunTask(task)
1698       Записывает в availableModifiedFiles[i].compiledOnce значение true
1699       Вызывает compileTasks.emplace_back(task)
1704   Вызывает scheduler::RunTask(taskRoot)
1705   Вызывает scheduler::WaitForTask(taskRoot)
1708   Объявляет — const size_t taskCount = compileTasks.size();
1709   Цикл — for (size_t i = 0u; i < taskCount; ++i)
1711     Объявляет — const LocalCompileResult& result = compileTasks[i]->GetResult();
1712     Объявляет — const size_t fileIndex = result.fileIndex;
1713     Объявляет — const symbols::ObjPath& objPath = availableModifiedFiles[fileIndex].objPath;
1714     Объявляет — symbols::Compiland* compiland = availableModifiedFiles[fileIndex].compiland;
1715     Объявляет — const CompileResult& compileResult = result.compileResult;
1716     Объявляет — const double compileTime = result.compileTime;
1718     Вызывает OnCompiledFile(objPath, compiland, compileResult, compileTime, forceAmalgamationPartsLinkage)
1720     Если (compileResult.exitCode != 0u)
1722       Операция — ++failedCompiles
1726   Вызывает scheduler::DestroyTasks(compileTasks)
1727   Вызывает scheduler::DestroyTask(taskRoot)
1730   Если (failedCompiles != 0u)
1734     Вызывает LC_ERROR_USER("Compilation failed, %u PCH(s) could not be compiled (%.3fs)", failedCompiles, compilingPCHs.ReadSeconds())
1736     Вызывает CallCompileErrorHooks(m_moduleCache, updateType)
1738     Возвращает ErrorType::COMPILE_ERROR
1741   Обновляет wholeCompileTime операцией += с compilingPCHs.ReadSeconds()
1748   Объявляет — telemetry::Scope compilingZ7s("Compiling files using /Z7");
1750   Объявляет — unsigned int failedCompiles = 0u;
1752   Объявляет — auto taskRoot = scheduler::CreateEmptyTask();
1754   Объявляет — types::vector<scheduler::Task<LocalCompileResult>*> compileTasks;
1755   Вызывает compileTasks.reserve(m_modifiedFiles.size())
1757   Объявляет — const size_t count = availableModifiedFiles.size();
1758   Цикл — for (size_t i = 0u; i < count; ++i)
1760     Если (availableModifiedFiles[i].compiledOnce)
1762       Переходит к следующей итерации — continue;
1765     Объявляет — const symbols::ObjPath& objPath = availableModifiedFiles[i].objPath;
1766     Объявляет — symbols::Compiland* compiland = availableModifiedFiles[i].compiland;
1768     Если (compilerOptions::UsesC7DebugFormat(compiland->commandLine.c_str()))
1770       Объявляет — auto task = scheduler::CreateTask(taskRoot, [i, moduleCache, objPath, compiland, processData, processCount, updateType]() { telemetry::Scope compileScope("Compile"); const CompileResult& result = Compile(moduleCache, objPath, compiland, processData, processCount, 0u, updateType); return LocalCompileResult{ i, compileScope.ReadSeconds(), result }; });
1777       Вызывает scheduler::RunTask(task)
1779       Записывает в availableModifiedFiles[i].compiledOnce значение true
1780       Вызывает compileTasks.emplace_back(task)
1785   Вызывает scheduler::RunTask(taskRoot)
1786   Вызывает scheduler::WaitForTask(taskRoot)
1789   Объявляет — const size_t taskCount = compileTasks.size();
1790   Цикл — for (size_t i = 0u; i < taskCount; ++i)
1792     Объявляет — const LocalCompileResult& result = compileTasks[i]->GetResult();
1793     Объявляет — const size_t fileIndex = result.fileIndex;
1794     Объявляет — const symbols::ObjPath& objPath = availableModifiedFiles[fileIndex].objPath;
1795     Объявляет — symbols::Compiland* compiland = availableModifiedFiles[fileIndex].compiland;
1796     Объявляет — const CompileResult& compileResult = result.compileResult;
1797     Объявляет — const double compileTime = result.compileTime;
1799     Вызывает OnCompiledFile(objPath, compiland, compileResult, compileTime, forceAmalgamationPartsLinkage)
1801     Если (compileResult.exitCode != 0u)
1803       Операция — ++failedCompiles
1807   Вызывает scheduler::DestroyTasks(compileTasks)
1808   Вызывает scheduler::DestroyTask(taskRoot)
1811   Если (failedCompiles != 0u)
1815     Вызывает LC_ERROR_USER("Compilation failed, %u file(s) could not be compiled (%.3fs)", failedCompiles, compilingZ7s.ReadSeconds())
1817     Вызывает CallCompileErrorHooks(m_moduleCache, updateType)
1819     Возвращает ErrorType::COMPILE_ERROR
1822   Обновляет wholeCompileTime операцией += с compilingZ7s.ReadSeconds()
1830   Объявляет — telemetry::Scope compilingZis("Compiling files using /Zi");
1832   Объявляет — unsigned int failedCompiles = 0u;
1834   Объявляет — auto taskRoot = scheduler::CreateEmptyTask();
1836   Объявляет — types::vector<scheduler::Task<LocalCompileResult>*> compileTasks;
1837   Вызывает compileTasks.reserve(m_modifiedFiles.size())
1839   Объявляет — types::StringMap<types::vector<size_t>> filesPerPdb;
1840   Вызывает filesPerPdb.reserve(m_modifiedFiles.size())
1842   Объявляет — const size_t count = availableModifiedFiles.size();
1843   Цикл — for (size_t i = 0u; i < count; ++i)
1845     Если (availableModifiedFiles[i].compiledOnce)
1847       Переходит к следующей итерации — continue;
1849     Записывает в availableModifiedFiles[i].compiledOnce значение true
1851     Объявляет — const symbols::ObjPath& objPath = availableModifiedFiles[i].objPath;
1852     Объявляет — symbols::Compiland* compiland = availableModifiedFiles[i].compiland;
1854     Если (compilerOptions::UsesMinimalRebuild(compiland->commandLine.c_str()))
1857       Вызывает LC_WARNING_USER("Compiland %s uses compiler option \"Enable Minimal Rebuild (/Gm)\" and cannot be compiled concurrently. It is generally recommended to disable this compiler option.", objPath.c_str())
1859       Объявляет — telemetry::Scope compileScope("Compile");
1861       Объявляет — const CompileResult& result = Compile(moduleCache, objPath, compiland, processData, processCount, 0u, updateType);
1862       Вызывает OnCompiledFile(objPath, compiland, result, compileScope.ReadSeconds(), forceAmalgamationPartsLinkage)
1864       Если (result.exitCode != 0u)
1866         Операция — ++failedCompiles
1869     Иначе
1873       Вызывает filesPerPdb[compiland->pdbPath].push_back(i)
1877   Цикл — for (auto pdbIt = filesPerPdb.begin(); pdbIt != filesPerPdb.end(); ++pdbIt)
1879     Объявляет — const types::vector<size_t>& indices = pdbIt->second;
1880     Объявляет — const size_t indexCount = indices.size();
1882     Если (indexCount == 1u)
1884       Объявляет — const size_t fileIndex = indices[0];
1885       Объявляет — const symbols::ObjPath& objPath = availableModifiedFiles[fileIndex].objPath;
1886       Объявляет — symbols::Compiland* compiland = availableModifiedFiles[fileIndex].compiland;
1889       Объявляет — auto task = scheduler::CreateTask(taskRoot, [fileIndex, moduleCache, objPath, compiland, processData, processCount, updateType]() { telemetry::Scope compileScope("Compile"); const CompileResult& result = Compile(moduleCache, objPath, compiland, processData, processCount, 0u, updateType); return LocalCompileResult{ fileIndex, compileScope.ReadSeconds(), result }; });
1896       Вызывает scheduler::RunTask(task)
1898       Вызывает compileTasks.emplace_back(task)
1900     Иначе
1903       Цикл — for (size_t i = 0u; i < indexCount; ++i)
1905         Объявляет — const size_t fileIndex = indices[i];
1906         Объявляет — const symbols::ObjPath& objPath = availableModifiedFiles[fileIndex].objPath;
1907         Объявляет — symbols::Compiland* compiland = availableModifiedFiles[fileIndex].compiland;
1909         Объявляет — auto task = scheduler::CreateTask(taskRoot, [fileIndex, moduleCache, objPath, compiland, processData, processCount, updateType]() { telemetry::Scope compileScope("Compile"); const CompileResult& result = Compile(moduleCache, objPath, compiland, processData, processCount, CompileFlags::SERIALIZE_PDB_ACCESS, updateType); return LocalCompileResult{ fileIndex, compileScope.ReadSeconds(), result }; });
1916         Вызывает scheduler::RunTask(task)
1918         Вызывает compileTasks.emplace_back(task)
1924   Вызывает scheduler::RunTask(taskRoot)
1925   Вызывает scheduler::WaitForTask(taskRoot)
1928   Объявляет — const size_t taskCount = compileTasks.size();
1929   Цикл — for (size_t i = 0u; i < taskCount; ++i)
1931     Объявляет — const LocalCompileResult& result = compileTasks[i]->GetResult();
1932     Объявляет — const size_t fileIndex = result.fileIndex;
1933     Объявляет — const symbols::ObjPath& objPath = availableModifiedFiles[fileIndex].objPath;
1934     Объявляет — symbols::Compiland* compiland = availableModifiedFiles[fileIndex].compiland;
1935     Объявляет — const CompileResult& compileResult = result.compileResult;
1936     Объявляет — const double compileTime = result.compileTime;
1938     Вызывает OnCompiledFile(objPath, compiland, compileResult, compileTime, forceAmalgamationPartsLinkage)
1940     Если (compileResult.exitCode != 0u)
1942       Операция — ++failedCompiles
1946   Вызывает scheduler::DestroyTasks(compileTasks)
1947   Вызывает scheduler::DestroyTask(taskRoot)
1950   Если (failedCompiles != 0u)
1954     Вызывает LC_ERROR_USER("Compilation failed, %u file(s) could not be compiled (%.3fs)", failedCompiles, compilingZis.ReadSeconds())
1956     Вызывает CallCompileErrorHooks(m_moduleCache, updateType)
1958     Возвращает ErrorType::COMPILE_ERROR
1961   Обновляет wholeCompileTime операцией += с compilingZis.ReadSeconds()
1964   Вызывает LC_SUCCESS_USER("Successfully compiled modified files (%.3fs)", wholeCompileTime)
1966 Иначе
1966   Если (m_runMode == RunMode::EXTERNAL_BUILD_SYSTEM)
1968     Если (modifiedOrNewObjFiles.size() == 0u)
1971       Объявляет — const size_t count = availableModifiedFiles.size();
1972       Цикл — for (size_t i = 0u; i < count; ++i)
1974         Объявляет — const symbols::ObjPath& objPath = availableModifiedFiles[i].objPath;
1975         Объявляет — symbols::Compiland* compiland = availableModifiedFiles[i].compiland;
1977         Вызывает m_compiledCompilands.emplace(objPath, compiland)
1978         Вызывает symbols::MarkCompilandAsRecompiled(compiland)
1981     Иначе
1985       Объявляет — const size_t count = modifiedOrNewObjFiles.size();
1986       Цикл — for (size_t i = 0u; i < count; ++i)
1988         Объявляет — const std::wstring& wideObjPath = modifiedOrNewObjFiles[i].objPath;
1989         Объявляет — const symbols::ObjPath& objPath = string::ToUtf8String(wideObjPath);
1990         Объявляет — symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
1993         Вызывает m_compiledCompilands.emplace(objPath, compiland)
1997     Вызывает m_modifiedFiles.clear()
2003 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Updating compilands...")
2014 Операция — typedef std::pair<symbols::ObjPath, const symbols::Compiland*> CompilandInfo;
2017 Объявляет — types::StringMap<CompilandInfo> externalSymbols;
2018 Вызывает externalSymbols.reserve(16384u)
2021 Объявляет — types::StringSet neededCompilands;
2022 Вызывает neededCompilands.reserve(m_compilandDB->compilands.size())
2025 Объявляет — telemetry::Scope gatherNeededCompilandsScope("Gather needed compilands");
2027 Вызывает LC_LOG_DEV("Finding set of .obj files")
2028 Операция — LC_LOG_INDENT_DEV
2030 Объявляет — auto UpdateExternalSymbolsAndNeededFiles = [&] ( const symbols::ObjPath& objPath, const symbols::Compiland* compiland, uint32_t compilandUniqueId, const types::StringMap<ImmutableString>& pchSymbolToCompilandName, types::StringMap<CompilandInfo>& externalSymbols, types::StringSet& neededCompilands ) { coff::ObjFile* coffFile = coff::OpenObj(string::ToWideString(objPath).c_str()); if (coffFile && coffFile->memoryFile) { coff::ExternalSymbolDB* externalSymbolDb = coff::GatherExternalSymbolDatabase(coffFile, compilandUniqueId); types::vector<std::string> linkerDirectives = coff::ExtractLinkerDirectives(coffFile); coff::CloseObj(coffFile); if (externalSymbolDb) { LC_LOG_DEV("Updated external symbols for compiland %s", objPath.c_str()); const size_t symbolCount = externalSymbolDb->symbols.size(); for (size_t i = 0u; i < symbolCount; ++i) { const ImmutableString& symbolName = externalSymbolDb->symbols[i]; externalSymbols.emplace(symbolName, CompilandInfo { objPath, compiland }); } coff::DestroyDatabase(externalSymbolDb); } else { LC_ERROR_DEV("External symbol database for COFF %s is invalid", objPath.c_str()); } // we need to pull in any precompiled headers that might be used by this compiland. // check the linker includes if they want to force-link any precompiled header symbol. for (size_t i = 0u; i < linkerDirectives.size(); ++i) { const std::string& directive = linkerDirectives[i]; // note that directives appear in both lower- and upper-case, so convert to upper-case first const std::string& upperCaseDirective = string::ToUpper(directive); if (string::Contains(upperCaseDirective.c_str(), "INCLUDE:")) { const std::size_t colonPos = directive.find(':'); const std::string symbolName(directive.c_str() + colonPos + 1u, directive.c_str() + directive.length()); // is this a symbol emitted by a precompiled header? const auto compilandIt = pchSymbolToCompilandName.find(ImmutableString(symbolName.c_str())); if (compilandIt != pchSymbolToCompilandName.end()) { // yes, so pull in this compiland as well const symbols::ObjPath& pchObjPath = compilandIt->second; LC_LOG_DEV("%s requires precompiled header %s", objPath.c_str(), pchObjPath.c_str()); neededCompilands.emplace(pchObjPath); } } } } };
2088 Если (modifiedOrNewObjFiles.size() == 0u)
2091   Цикл — for (auto it = m_compilandDB->compilands.begin(); it != m_compilandDB->compilands.end(); ++it)
2093     Объявляет — const symbols::ObjPath& objPath = it->first;
2094     Объявляет — const symbols::Compiland* compiland = it->second;
2096     Если (IsCompilandRecompiled(compiland))
2101       Вызывает LC_LOG_DEV("%s is recompiled", objPath.c_str())
2102       Вызывает neededCompilands.emplace(objPath)
2104       Вызывает UpdateExternalSymbolsAndNeededFiles(objPath, compiland, compiland->uniqueId, m_pchSymbolToCompilandName, externalSymbols, neededCompilands)
2106     Иначе
2109       Объявляет — auto cacheIt = m_externalSymbolsPerCompilandCache.find(objPath);
2110       Если (cacheIt != m_externalSymbolsPerCompilandCache.end())
2112         Объявляет — const size_t symbolCount = cacheIt->second.size();
2113         Цикл — for (size_t i = 0u; i < symbolCount; ++i)
2115           Объявляет — const ImmutableString& symbolName = cacheIt->second[i]->name;
2116           Вызывает externalSymbols.emplace(symbolName, CompilandInfo { objPath, compiland })
2119       Иначе
2126 Иначе
2128   Цикл — for (auto it = modifiedOrNewObjFiles.begin(); it != modifiedOrNewObjFiles.end(); ++it)
2130     Объявляет — const symbols::ObjPath objPath(string::ToUtf8String(it->objPath));
2131     Объявляет — const symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
2134     Объявляет — const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, it->objPath.c_str(), modifiedOrNewObjFiles);
2139     Вызывает LC_LOG_DEV("%s %s", objPath.c_str(), compiland ? "was recompiled" : "is new")
2140     Вызывает neededCompilands.emplace(objPath)
2142     Вызывает UpdateExternalSymbolsAndNeededFiles(objPath, compiland, compilandUniqueId, m_pchSymbolToCompilandName, externalSymbols, neededCompilands)
2148 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Reconstructing symbols...")
2154 Объявляет — telemetry::Scope reconstructingSymbolsFromObjScope("Reconstructing symbols");
2156 Вызывает LC_LOG_DEV("Reconstructing symbols from OBJ")
2157 Операция — LC_LOG_INDENT_DEV
2160 Объявляет — types::vector<symbols::ObjPath> objToReconstruct;
2161 Вызывает objToReconstruct.reserve(neededCompilands.size())
2163 Цикл — for (auto it = neededCompilands.begin(); it != neededCompilands.end(); ++it)
2165   Объявляет — const symbols::ObjPath& objPath = *it;
2166   Если (m_reconstructedCompilands.find(objPath) == m_reconstructedCompilands.end())
2169     Если (appSettings::g_amalgamationSplitIntoSingleParts->GetValue())
2172       Объявляет — const symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
2173       Если (compiland && symbols::IsPartOfAmalgamation(compiland))
2175         Если (m_reconstructedCompilands.find(compiland->amalgamationPath) == m_reconstructedCompilands.end())
2178           Вызывает LC_LOG_DEV("Amalgamated file %s not in cache yet", compiland->amalgamationPath.c_str())
2179           Вызывает objToReconstruct.emplace_back(compiland->amalgamationPath)
2180           Вызывает m_reconstructedCompilands.insert(compiland->amalgamationPath)
2186     Вызывает LC_LOG_DEV("%s not in cache yet", objPath.c_str())
2187     Вызывает objToReconstruct.emplace_back(objPath)
2188     Вызывает m_reconstructedCompilands.insert(objPath)
2192 Объявляет — const size_t count = objToReconstruct.size();
2193 Если (count > 0u)
2195   Объявляет — executable::Image* image = executable::OpenImage(m_moduleName.c_str(), Filesystem::OpenMode::READ);
2196   Объявляет — executable::ImageSectionDB* imageSections = executable::GatherImageSectionDB(image);
2200   Объявляет — auto taskRoot = scheduler::CreateEmptyTask();
2202   Объявляет — types::vector<scheduler::TaskBase*> tasks;
2203   Вызывает tasks.reserve(count)
2205   Цикл — for (size_t i = 0u; i < count; ++i)
2207     Объявляет — symbols::ObjPath objPath = objToReconstruct[i];
2208     Если (!m_coffCache->Lookup(objPath))
2213       Объявляет — auto task = scheduler::CreateTask(taskRoot, [this, objPath, &modifiedOrNewObjFiles]() { const symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath); const std::wstring& wideObjPath = string::ToWideString(objPath); const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles); LC_LOG_DEV("Need %s for the first time, updating COFF cache", objPath.c_str()); coff::ObjFile* objFile = coff::OpenObj(wideObjPath.c_str()); if (objFile && objFile->memoryFile) { // note that even though we might be dealing with a single-part .obj of an amalgamated .obj // here, the symbols will be disambiguated using the same uniqueId as the original amalgamated file. coff::CoffDB* database = coff::GatherDatabase(objFile, compilandUniqueId); if (database) { m_coffCache->Update(objPath, database); } coff::CloseObj(objFile); } return true; });
2237       Вызывает scheduler::RunTask(task)
2239       Вызывает tasks.emplace_back(task)
2244   Вызывает scheduler::RunTask(taskRoot)
2245   Вызывает scheduler::WaitForTask(taskRoot)
2248   Вызывает scheduler::DestroyTasks(tasks)
2249   Вызывает scheduler::DestroyTask(taskRoot)
2252   Объявляет — types::StringSet noSymbolsToIgnore;
2255   Объявляет — symbols::Provider* provider = symbols::OpenEXE(m_moduleName.c_str(), symbols::OpenOptions::NONE);
2257   Вызывает symbols::GatherDynamicInitializers(provider, image, imageSections, m_imageSectionDB, m_contributionDB, m_compilandDB, m_coffCache, m_symbolDB)
2259   Цикл — for (size_t i = 0u; i < count; ++i)
2261     Объявляет — const symbols::ObjPath& objPath = objToReconstruct[i];
2262     Объявляет — const coff::CoffDB* database = m_coffCache->Lookup(objPath);
2263     Если (!database)
2265       Вызывает LC_ERROR_USER("COFF database for compiland %s is invalid (lazy reconstruct)", objPath.c_str())
2266       Переходит к следующей итерации — continue;
2269     Вызывает symbols::ReconstructFromExecutableCoff(provider, image, imageSections, database, noSymbolsToIgnore, objPath, m_contributionDB, m_thunkDB, m_imageSectionDB, m_symbolDB)
2272   Вызывает symbols::Close(provider)
2274   Вызывает executable::DestroyImageSectionDB(imageSections)
2275   Вызывает executable::CloseImage(image)
2280 Вызывает symbols::TransformAnonymousNamespaceSymbols(m_symbolDB, m_contributionDB, m_compilandDB, modifiedOrNewObjFiles)
2284 Вызывает UpdateCoffCache(m_compiledCompilands, m_coffCache, CacheUpdate::ALL, modifiedOrNewObjFiles)
2287 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Stripping COFFs...")
2291 Операция — typedef types::StringSet StrippedSymbols;
2292 Объявляет — types::StringMap<StrippedSymbols> strippedSymbolsPerCompiland;
2293 Вызывает strippedSymbolsPerCompiland.reserve(neededCompilands.size())
2295 Объявляет — types::StringMap<StrippedSymbols> forceStrippedSymbolsPerCompiland;
2296 Вызывает forceStrippedSymbolsPerCompiland.reserve(neededCompilands.size())
2298 Объявляет — telemetry::Scope strippingScope("Stripping COFFs");
2300 Вызывает LC_LOG_DEV("Stripping .OBJ files")
2301 Операция — LC_LOG_INDENT_DEV
2304 Объявляет — const coff::SymbolRemovalStrategy::Enum removalStrategy = DetermineSymbolRemovalStrategy(m_linkerDB);
2306 Объявляет — types::StringMap<coff::RawCoff*> rawCoffDb;
2309 Цикл — for (auto compilandIt = neededCompilands.begin(); compilandIt != neededCompilands.end(); ++compilandIt)
2311   Объявляет — const symbols::ObjPath& objPath = *compilandIt;
2312   Объявляет — symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
2313   Объявляет — const std::wstring wideObjPath = string::ToWideString(objPath);
2315   Объявляет — const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles);
2317   Объявляет — coff::ObjFile* objFile = coff::OpenObj(wideObjPath.c_str());
2318   Если (objFile && objFile->memoryFile)
2320     Объявляет — coff::RawCoff* rawCoff = coff::ReadRaw(objFile, compilandUniqueId);
2321     Вызывает coff::CloseObj(objFile)
2323     Если (rawCoff)
2325       Вызывает rawCoffDb.emplace(objPath, rawCoff)
2333 Операция — typedef types::vector<types::vector<SymbolAndRelocation>> RelocationsPerDestinationSymbolCache;
2334 Объявляет — types::StringMap<RelocationsPerDestinationSymbolCache> relocationsCachePerCompiland;
2337 Цикл — for (auto coffIt = rawCoffDb.begin(); coffIt != rawCoffDb.end(); ++coffIt)
2339   Объявляет — const symbols::ObjPath& objPath = coffIt->first;
2340   Объявляет — const std::wstring wideObjPath = string::ToWideString(objPath);
2341   Объявляет — coff::RawCoff* rawCoff = coffIt->second;
2343   Вызывает LC_LOG_DEV("Stripping file %s", objPath.c_str())
2348   Объявляет — const std::wstring bakPath = wideObjPath + L".bak";
2349   Вызывает Filesystem::Move(wideObjPath.c_str(), bakPath.c_str())
2361   Объявляет — types::vector<std::string> linkerDirectives = coff::ExtractLinkerDirectives(rawCoff);
2362   Цикл — for (auto it = linkerDirectives.begin(); it != linkerDirectives.end(); /*nothing*/)
2364     Объявляет — const std::string& directive = *it;
2367     Объявляет — const std::string& upperCaseDirective = string::ToUpper(directive);
2368     Если (string::Contains(upperCaseDirective.c_str(), "EDITANDCONTINUE"))
2370       Записывает в it значение linkerDirectives.erase(it)
2371       Переходит к следующей итерации — continue;
2373     Иначе
2373       Если (string::Contains(upperCaseDirective.c_str(), "EXPORT:"))
2375         Записывает в it значение linkerDirectives.erase(it)
2376         Переходит к следующей итерации — continue;
2378       Иначе
2378         Если (string::Contains(upperCaseDirective.c_str(), "INCLUDE:"))
2380           Объявляет — const std::size_t colonPos = directive.find(':');
2382           Объявляет — std::string symbolName(directive.c_str() + colonPos + 1u, directive.c_str() + directive.length());
2383           Если (symbolName.length() >= 2 && symbolName.front() == '\"' && symbolName.back() == '\"')
2385             Записывает в symbolName значение symbolName.substr(1, symbolName.length() - 2)
2389           Объявляет — const ModuleCache::FindSymbolData findData = m_moduleCache->FindSymbolByName(ModuleCache::SEARCH_ALL_MODULES, ImmutableString(symbolName.c_str()));
2390           Если (findData.symbol)
2392             Вызывает LC_LOG_DEV("Removing linker /INCLUDE directive to symbol %s", symbolName.c_str())
2393             Записывает в it значение linkerDirectives.erase(it)
2394             Переходит к следующей итерации — continue;
2397         Иначе
2397           Если (string::Contains(upperCaseDirective.c_str(), "ENTRY:"))
2399             Записывает в it значение linkerDirectives.erase(it)
2400             Переходит к следующей итерации — continue;
2403     Операция — ++it
2406   Вызывает coff::ReplaceLinkerDirectives(rawCoff, linkerDirectives)
2410   Объявляет — const size_t symbolCount = coff::GetSymbolCount(rawCoff);
2411   Объявляет — RelocationsPerDestinationSymbolCache relocationsPerDstSymbol;
2412   Вызывает relocationsPerDstSymbol.resize(symbolCount)
2414   Объявляет — const coff::CoffDB* coffDb = m_coffCache->Lookup(objPath);
2415   Если (coffDb)
2417     Объявляет — const size_t count = coffDb->symbols.size();
2418     Цикл — for (size_t i = 0u; i < count; ++i)
2420       Объявляет — const coff::Symbol* symbol = coffDb->symbols[i];
2421       Объявляет — const size_t relocationCount = symbol->relocations.size();
2422       Цикл — for (size_t j = 0u; j < relocationCount; ++j)
2424         Объявляет — const coff::Relocation* relocation = symbol->relocations[j];
2426         Вызывает relocationsPerDstSymbol[relocation->dstSymbolNameIndex].push_back(SymbolAndRelocation { symbol, relocation })
2431   Объявляет — StrippedSymbols& strippedSymbols = strippedSymbolsPerCompiland[objPath];
2432   Вызывает strippedSymbols.reserve(symbolCount)
2434   Объявляет — StrippedSymbols& forceStrippedSymbols = forceStrippedSymbolsPerCompiland[objPath];
2435   Вызывает forceStrippedSymbols.reserve(symbolCount)
2437   Цикл — for (size_t i = 0u; i < symbolCount; i += coff::GetAuxSymbolCount(rawCoff, i) + 1u)
2439     Если (coff::IsAbsoluteSymbol(rawCoff, i))
2441       Переходит к следующей итерации — continue;
2443     Иначе
2443       Если (coff::IsDebugSymbol(rawCoff, i))
2445         Переходит к следующей итерации — continue;
2447       Иначе
2447         Если (coff::IsSectionSymbol(rawCoff, i))
2449           Переходит к следующей итерации — continue;
2452     Объявляет — const ImmutableString& symbolName = coff::GetSymbolName(rawCoff, i);
2453     Если (symbols::IsStringLiteral(symbolName))
2455       Переходит к следующей итерации — continue;
2457     Иначе
2457       Если (symbols::IsFloatingPointSseAvxConstant(symbolName))
2459         Переходит к следующей итерации — continue;
2461       Иначе
2461         Если (symbols::IsLineNumber(symbolName))
2463           Переходит к следующей итерации — continue;
2466     Если (symbols::IsPchSymbol(symbolName))
2469       Переходит к следующей итерации — continue;
2471     Иначе
2471       Если (symbols::IsRttiObjectLocator(symbolName))
2475         Переходит к следующей итерации — continue;
2477       Иначе
2477         Если (symbols::IsPointerToDynamicInitializer(symbolName))
2483           Переходит к следующей итерации — continue;
2485         Иначе
2485           Если (symbols::IsExceptionRelatedSymbol(symbolName))
2500             Переходит к следующей итерации — continue;
2503           Иначе
2503             Если (symbols::IsUENoStripSymbol(symbolName))
2505               Переходит к следующей итерации — continue;
2509     Вызывает LC_LOG_DEV("Considering symbol %s for stripping", symbolName.c_str())
2510     Операция — LC_LOG_INDENT_DEV
2512     Объявляет — bool tryStrip = false;
2513     Объявляет — bool doStrip = false;
2515     Объявляет — const coff::SymbolType::Enum type = coff::GetSymbolType(rawCoff, i);
2516     Если (coff::IsUndefinedSymbol(rawCoff, i))
2523       Объявляет — const auto& symbolIt = externalSymbols.find(symbolName);
2524       Если (symbolIt != externalSymbols.end())
2526         Объявляет — const symbols::Compiland* otherCompiland = symbolIt->second.second;
2527         Если (otherCompiland)
2529           Если (symbols::IsCompilandRecompiled(otherCompiland))
2534             Записывает в tryStrip значение true
2535             Вызывает LC_LOG_DEV("Symbol comes from recompiled compiland")
2537           Иначе
2542             Объявляет — const ModuleCache::FindSymbolData findData = m_moduleCache->FindSymbolByName(ModuleCache::SEARCH_ALL_MODULES, symbolName);
2543             Если (findData.symbol)
2545               Записывает в doStrip значение true
2546               Вызывает forceStrippedSymbols.insert(symbolName)
2548             Иначе
2550               Вызывает LC_LOG_DEV("Symbol seems to be new (compiland)")
2554         Иначе
2557           Вызывает LC_LOG_DEV("Symbol comes from new compiland")
2560       Иначе
2565         Объявляет — const ModuleCache::FindSymbolData findData = m_moduleCache->FindSymbolByName(ModuleCache::SEARCH_ALL_MODULES, symbolName);
2566         Если (findData.symbol)
2568           Записывает в doStrip значение true
2569           Вызывает forceStrippedSymbols.insert(symbolName)
2571         Иначе
2573           Вызывает LC_LOG_DEV("Symbol seems to be new (library)")
2577     Иначе
2582       Если ((type == coff::SymbolType::EXTERNAL_DATA) || (type == coff::SymbolType::STATIC_DATA))
2585         Объявляет — const uint32_t symbolSectionIndex = coff::GetSymbolSectionIndex(rawCoff, i);
2586         Объявляет — const ImmutableString& sectionName = coff::GetSectionName(rawCoff, symbolSectionIndex);
2587         Если (coff::IsMSVCJustMyCodeSection(sectionName.c_str()))
2589           Вызывает LC_LOG_DEV("Symbol is an MSVC JustMyCode symbol")
2591         Иначе
2593           Записывает в tryStrip значение true
2596       Иначе
2598         Вызывает LC_LOG_DEV("Symbol is a function defined in this compiland")
2602     Если (tryStrip)
2604       Вызывает LC_LOG_DEV("Trying to strip symbol %s", symbolName.c_str())
2607       Объявляет — const symbols::Symbol* strippedSymbol = FindOriginalSymbolForStrippedCandidate(m_moduleCache, symbolName, coffDb, relocationsPerDstSymbol[i]);
2608       Если (strippedSymbol)
2610         Записывает в doStrip значение true
2614     Если (doStrip)
2616       Вызывает coff::RemoveSymbol(rawCoff, i, removalStrategy)
2617       Вызывает strippedSymbols.insert(symbolName)
2625   Вызывает relocationsCachePerCompiland.emplace(objPath, relocationsPerDstSymbol)
2631 Если (neededCompilands.size() > 1u)
2633   Вызывает LC_LOG_DEV("Performing global COFF stripping")
2634   Операция — LC_LOG_INDENT_DEV
2637   Объявляет — StrippedSymbols allStrippedSymbols;
2638   Объявляет — StrippedSymbols allForceStrippedSymbols;
2640   Цикл — for (auto symbolsIt = strippedSymbolsPerCompiland.begin(); symbolsIt != strippedSymbolsPerCompiland.end(); ++symbolsIt)
2642     Объявляет — const StrippedSymbols& strippedSymbols = symbolsIt->second;
2643     Вызывает allStrippedSymbols.insert(strippedSymbols.begin(), strippedSymbols.end())
2646   Цикл — for (auto symbolsIt = forceStrippedSymbolsPerCompiland.begin(); symbolsIt != forceStrippedSymbolsPerCompiland.end(); ++symbolsIt)
2648     Объявляет — const StrippedSymbols& strippedSymbols = symbolsIt->second;
2649     Вызывает allForceStrippedSymbols.insert(strippedSymbols.begin(), strippedSymbols.end())
2653   Цикл — for (auto coffIt = rawCoffDb.begin(); coffIt != rawCoffDb.end(); ++coffIt)
2655     Объявляет — const symbols::ObjPath& objPath = coffIt->first;
2657     Вызывает LC_LOG_DEV("Compiland %s", objPath.c_str())
2658     Операция — LC_LOG_INDENT_DEV
2660     Объявляет — StrippedSymbols& strippedSymbols = strippedSymbolsPerCompiland[objPath];
2661     Объявляет — StrippedSymbols& forceStrippedSymbols = forceStrippedSymbolsPerCompiland[objPath];
2663     Объявляет — coff::RawCoff* rawCoff = coffIt->second;
2665     Объявляет — const size_t symbolCount = coff::GetSymbolCount(rawCoff);
2666     Цикл — for (size_t i = 0u; i < symbolCount; i += coff::GetAuxSymbolCount(rawCoff, i) + 1u)
2668       Если (coff::IsAbsoluteSymbol(rawCoff, i))
2670         Переходит к следующей итерации — continue;
2672       Иначе
2672         Если (coff::IsDebugSymbol(rawCoff, i))
2674           Переходит к следующей итерации — continue;
2676         Иначе
2676           Если (coff::IsSectionSymbol(rawCoff, i))
2678             Переходит к следующей итерации — continue;
2680           Иначе
2680             Если (coff::IsRemovedSymbol(rawCoff, i, removalStrategy))
2683               Переходит к следующей итерации — continue;
2685             Иначе
2685               Если (!coff::IsUndefinedSymbol(rawCoff, i))
2688                 Переходит к следующей итерации — continue;
2691       Объявляет — const ImmutableString& symbolName = coff::GetSymbolName(rawCoff, i);
2693       Объявляет — const auto findIt = allStrippedSymbols.find(symbolName);
2694       Объявляет — const auto forceFindIt = allForceStrippedSymbols.find(symbolName);
2696       Если ((findIt != allStrippedSymbols.end()) || (forceFindIt != allForceStrippedSymbols.end()))
2701         Вызывает LC_LOG_DEV("Stripping symbol %s", symbolName.c_str())
2703         Вызывает coff::RemoveSymbol(rawCoff, i, removalStrategy)
2704         Вызывает strippedSymbols.insert(symbolName)
2705         Вызывает forceStrippedSymbols.insert(symbolName)
2713 Цикл — for (auto coffIt = rawCoffDb.begin(); coffIt != rawCoffDb.end(); ++coffIt)
2715   Объявляет — const symbols::ObjPath& objPath = coffIt->first;
2716   Объявляет — const std::wstring wideObjPath = string::ToWideString(objPath);
2717   Объявляет — coff::RawCoff* rawCoff = coffIt->second;
2718   Объявляет — const size_t symbolCount = coff::GetSymbolCount(rawCoff);
2719   Объявляет — const coff::CoffDB* coffDb = m_coffCache->Lookup(objPath);
2720   Объявляет — const RelocationsPerDestinationSymbolCache& relocationsPerDstSymbol = relocationsCachePerCompiland[objPath];
2722   Объявляет — StrippedSymbols& strippedSymbols = strippedSymbolsPerCompiland[objPath];
2726   Объявляет — types::unordered_set<size_t> sectionsWithMeaningfulSymbols;
2727   Цикл — for (size_t i = 0u; i < symbolCount; i += coff::GetAuxSymbolCount(rawCoff, i) + 1u)
2729     Если (coff::IsAbsoluteSymbol(rawCoff, i))
2731       Переходит к следующей итерации — continue;
2733     Иначе
2733       Если (coff::IsDebugSymbol(rawCoff, i))
2735         Переходит к следующей итерации — continue;
2737       Иначе
2737         Если (coff::IsUndefinedSymbol(rawCoff, i))
2739           Переходит к следующей итерации — continue;
2741         Иначе
2741           Если (coff::IsSectionSymbol(rawCoff, i))
2743             Переходит к следующей итерации — continue;
2745           Иначе
2745             Если (coff::IsRemovedSymbol(rawCoff, i, removalStrategy))
2747               Переходит к следующей итерации — continue;
2751     Объявляет — const uint32_t symbolSectionIndex = coff::GetSymbolSectionIndex(rawCoff, i);
2752     Вызывает sectionsWithMeaningfulSymbols.insert(symbolSectionIndex)
2758   Объявляет — const symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
2762   Объявляет — compiler::CompilerType::Enum compilerType = compiler::CompilerType::CL;
2763   Если (compiland)
2765     Объявляет — const std::wstring compilerPath = GetCompilerPath(compiland);
2766     Записывает в compilerType значение compiler::DetermineCompilerType(compilerPath.c_str())
2768     Если (compilerType == compiler::CompilerType::CLANG)
2770       Записывает в usesClang значение true
2772       Цикл — for (size_t i = 0u; i < relocationsPerDstSymbol.size(); ++i)
2774         Объявляет — const auto& relocationsForSymbol = relocationsPerDstSymbol[i];
2775         Если (relocationsForSymbol.size() == 0u)
2777           Переходит к следующей итерации — continue;
2780         Объявляет — const size_t relocationCount = relocationsForSymbol.size();
2781         Цикл — for (size_t j = 0u; j < relocationCount; ++j)
2783           Объявляет — const coff::Relocation* relocation = relocationsForSymbol[j].relocation;
2784           Если (relocation->dstIsSection)
2788             Объявляет — const coff::Symbol* symbol = relocationsForSymbol[j].symbol;
2789             Объявляет — const ImmutableString& srcSymbolName = coff::GetSymbolName(coffDb, symbol);
2792             Если (strippedSymbolsPerCompiland.find(srcSymbolName) == strippedSymbolsPerCompiland.end())
2795               Если (relocation->dstSectionIndex >= 0)
2797                 Вызывает sectionsWithMeaningfulSymbols.insert(static_cast<uint32_t>(relocation->dstSectionIndex))
2801               Выходит из ближайшего цикла или switch — break;
2809   Объявляет — const size_t sectionCount = coff::GetSectionCount(rawCoff);
2810   Цикл — for (size_t i = 0u; i < sectionCount; ++i)
2812     Объявляет — const IMAGE_SECTION_HEADER* header = &rawCoff->sections[i].header;
2813     Если (coffDetail::IsDirectiveSection(header))
2815       Переходит к следующей итерации — continue;
2817     Иначе
2817       Если (coffDetail::IsDiscardableSection(header))
2824         Если (!coff::IsSelectAnyComdatSection(rawCoff, i))
2827           Переходит к следующей итерации — continue;
2830       Иначе
2830         Если (!coffDetail::IsPartOfImage(header))
2833           Переходит к следующей итерации — continue;
2838     Если (compilerType == compiler::CompilerType::CLANG)
2840       Объявляет — const ImmutableString& sectionName = coff::GetSectionName(rawCoff, i);
2843       Если (string::StartsWith(sectionName.c_str(), ".CRT$"))
2845         Переходит к следующей итерации — continue;
2848       Иначе
2848         Если (string::StartsWith(sectionName.c_str(), ".xdata"))
2850           Переходит к следующей итерации — continue;
2852         Иначе
2852           Если (string::StartsWith(sectionName.c_str(), ".pdata"))
2854             Переходит к следующей итерации — continue;
2858     Если (sectionsWithMeaningfulSymbols.find(i) == sectionsWithMeaningfulSymbols.end())
2861       Вызывает coff::RemoveSection(rawCoff, i)
2864       Вызывает coff::RemoveAssociatedComdatSections(rawCoff, i)
2870   Цикл — for (size_t i = 0u; i < symbolCount; i += coff::GetAuxSymbolCount(rawCoff, i) + 1u)
2872     Если (coff::IsAbsoluteSymbol(rawCoff, i))
2874       Переходит к следующей итерации — continue;
2876     Иначе
2876       Если (coff::IsDebugSymbol(rawCoff, i))
2878         Переходит к следующей итерации — continue;
2880       Иначе
2880         Если (coff::IsUndefinedSymbol(rawCoff, i))
2882           Переходит к следующей итерации — continue;
2884         Иначе
2884           Если (coff::IsSectionSymbol(rawCoff, i))
2886             Переходит к следующей итерации — continue;
2888           Иначе
2888             Если (coff::IsRemovedSymbol(rawCoff, i, removalStrategy))
2890               Переходит к следующей итерации — continue;
2893     Объявляет — const uint32_t symbolSectionIndex = coff::GetSymbolSectionIndex(rawCoff, i);
2894     Объявляет — const coff::RawSection& section = rawCoff->sections[symbolSectionIndex];
2895     Если (section.wasRemoved)
2897       Объявляет — const ImmutableString& symbolName = coff::GetSymbolName(rawCoff, i);
2898       Объявляет — const symbols::Symbol* strippedSymbol = FindOriginalSymbolForStrippedCandidate(m_moduleCache, symbolName, coffDb, relocationsPerDstSymbol[i]);
2899       Если (strippedSymbol)
2901         Вызывает coff::RemoveSymbol(rawCoff, i, removalStrategy)
2902         Вызывает coff::RemoveRelocations(rawCoff, i)
2903         Вызывает strippedSymbols.insert(symbolName)
2910     Если (usesClang)
2912       Объявляет — const ImmutableString& symbolName = coff::GetSymbolName(rawCoff, i);
2913       Объявляет — const bool isClangDynamicInitializer = (string::StartsWith(symbolName.c_str(), "_GLOBAL__sub_I_"));
2914       Если (isClangDynamicInitializer)
2916         Вызывает coff::PatchFunctionSymbol(rawCoff, i, symbolSectionIndex)
2921   Вызывает coff::WriteRaw(wideObjPath.c_str(), rawCoff, removalStrategy)
2922   Вызывает coff::DestroyRaw(rawCoff)
2927 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Generating linker command line...")
2930 Объявляет — telemetry::Scope generateLinkerCommandLine("Generate linker command line");
2934 Объявляет — std::wstring linkerOptions;
2935 Вызывает linkerOptions.reserve(4u * 1024u * 1024u)
2938 Объявляет — const wchar_t BOM_0xFFFE = 65279u;
2939 Вызывает linkerOptions.push_back(BOM_0xFFFE)
2942 Обновляет linkerOptions операцией += с appSettings::g_linkerOptions->GetValue()
2943 Обновляет linkerOptions операцией += с L" "
2944 Обновляет linkerOptions операцией += с COMMON_LINKER_OPTIONS
2948 Вызывает LC_LOG_DEV("Gathering external symbols")
2950 Цикл — for (auto compilandIt = m_compiledCompilands.begin(); compilandIt != m_compiledCompilands.end(); ++compilandIt)
2952   Объявляет — const symbols::ObjPath& objPath = compilandIt->first;
2953   Объявляет — const std::wstring& wideObjPath = string::ToWideString(objPath);
2954   Объявляет — const symbols::Compiland* compiland = compilandIt->second;
2955   Объявляет — const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles);
2957   Объявляет — coff::ObjFile* coffFile = coff::OpenObj(wideObjPath.c_str());
2959   Если (coffFile && coffFile->memoryFile)
2961     Объявляет — coff::ExternalSymbolDB* externalSymbolDb = coff::GatherExternalSymbolDatabase(coffFile, compilandUniqueId);
2962     Вызывает coff::CloseObj(coffFile)
2966     Если (externalSymbolDb)
2968       Объявляет — const size_t symbolCount = externalSymbolDb->symbols.size();
2969       Цикл — for (size_t i = 0u; i < symbolCount; ++i)
2971         Объявляет — const coff::SymbolType::Enum type = externalSymbolDb->types[i];
2972         Если (type == coff::SymbolType::EXTERNAL_FUNCTION)
2974           Объявляет — const ImmutableString& function = externalSymbolDb->symbols[i];
2975           Обновляет linkerOptions операцией += с L"/INCLUDE:"
2976           Обновляет linkerOptions операцией += с string::ToWideString(function)
2977           Обновляет linkerOptions операцией += с L"\n"
2981       Вызывает coff::DestroyDatabase(externalSymbolDb)
2983     Иначе
2985       Вызывает LC_ERROR_USER("External symbol database for COFF %s is invalid", objPath.c_str())
2991 Объявляет — std::wstring pdbPath;
2992 Объявляет — std::wstring exePath;
2993 Объявляет — bool isExeOrPdbFileStillThere = false;
2994 Тело цикла — do
2996   Объявляет — std::wstring patchInstanceStr(L".patch_");
2997   Обновляет patchInstanceStr операцией += с std::to_wstring(m_patchCounter)
3010   Объявляет — const std::wstring originalPdbPath = (m_linkerDB->pdbPath.GetLength() != 0u) ? string::ToWideString(m_linkerDB->pdbPath) // we have a valid, original PDB path for the module : std::wstring(Filesystem::RemoveExtension(m_moduleName.c_str()).GetString()) + L".pdb";
3014   Записывает в isExeOrPdbFileStillThere значение false
3015   Записывает в pdbPath значение string::Replace(originalPdbPath, L".pdb", patchInstanceStr + std::wstring(L".pdb"))
3016   Записывает в exePath значение string::Replace(originalPdbPath, L".pdb", patchInstanceStr + std::wstring(L".exe"))
3018   Объявляет — const Filesystem::PathAttributes& pdbAttributes = Filesystem::GetAttributes(pdbPath.c_str());
3019   Объявляет — const Filesystem::PathAttributes& exeAttributes = Filesystem::GetAttributes(exePath.c_str());
3021   Если (Filesystem::DoesExist(pdbAttributes))
3023     Если (!Filesystem::DeleteIfExists(pdbPath.c_str()))
3026       Записывает в isExeOrPdbFileStillThere значение true
3030   Если (Filesystem::DoesExist(exeAttributes))
3032     Если (!Filesystem::DeleteIfExists(exePath.c_str()))
3035       Записывает в isExeOrPdbFileStillThere значение true
3039   Если (isExeOrPdbFileStillThere)
3041     Операция — ++m_patchCounter
2994 Условие продолжения — (isExeOrPdbFileStillThere)
3047 Обновляет linkerOptions операцией += с L"/OUT:\""
3048 Обновляет linkerOptions операцией += с exePath
3049 Обновляет linkerOptions операцией += с L"\" "
3052 Обновляет linkerOptions операцией += с L"/PDB:\""
3053 Обновляет linkerOptions операцией += с pdbPath
3054 Обновляет linkerOptions операцией += с L"\"\n"
3058 Цикл — for (auto it = neededCompilands.begin(); it != neededCompilands.end(); ++it)
3060   Объявляет — const symbols::ObjPath& objPath = *it;
3061   Вызывает LC_LOG_DEV("Pulling in OBJ file %s", objPath.c_str())
3063   Обновляет linkerOptions операцией += с L"\""
3064   Обновляет linkerOptions операцией += с string::ToWideString(objPath)
3065   Обновляет linkerOptions операцией += с L"\"\n"
3071 Объявляет — const size_t count = m_libraryDB->libraries.size();
3072 Цикл — for (size_t i = 0u; i < count; ++i)
3074   Объявляет — const symbols::FilePath& libPath = m_libraryDB->libraries[i];
3075   Вызывает LC_LOG_DEV("Pulling in LIB file %s", libPath.c_str())
3077   Обновляет linkerOptions операцией += с L"\""
3078   Обновляет linkerOptions операцией += с string::ToWideString(libPath)
3079   Обновляет linkerOptions операцией += с L"\"\n"
3084 Объявляет — const size_t count = additionalLibraries.size();
3085 Цикл — for (size_t i = 0u; i < count; ++i)
3087   Объявляет — const std::wstring& libPath = additionalLibraries[i];
3088   Вызывает LC_LOG_DEV("Pulling in additional LIB file %s", libPath.c_str())
3090   Обновляет linkerOptions операцией += с L"\""
3091   Обновляет linkerOptions операцией += с libPath
3092   Обновляет linkerOptions операцией += с L"\"\n"
3098 Если (appSettings::g_ue4EnableNatVisSupport->GetValue())
3100   Объявляет — const std::wstring& lppExePath = Process::Current::GetImagePath().GetString();
3101   Объявляет — std::wstring libPath = Filesystem::GetDirectory(lppExePath.c_str()).GetString();
3102   Обновляет libPath операцией += с L"\\UE4_NatVisHelper.lib"
3106   Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(libPath.c_str());
3107   Если (!Filesystem::DoesExist(attributes))
3109     Вызывает LC_WARNING_USER("Cannot find UE4 NatVis helper library at %S", libPath.c_str())
3113   Обновляет linkerOptions операцией += с L"\""
3114   Обновляет linkerOptions операцией += с libPath
3115   Обновляет linkerOptions операцией += с L"\"\n"
3118   Обновляет linkerOptions операцией += с L"/INCLUDE:"
3119   Обновляет linkerOptions операцией += с string::ToWideString(g_ue4NameTableInLIB)
3120   Обновляет linkerOptions операцией += с L"\n"
3121   Обновляет linkerOptions операцией += с L"/INCLUDE:"
3122   Обновляет linkerOptions операцией += с string::ToWideString(g_ue4ObjectArrayInLIB)
3123   Обновляет linkerOptions операцией += с L"\n"
3127 Обновляет linkerOptions операцией += с L"\""
3128 Ветка препроцессора — #if LC_64_BIT
3129   Обновляет linkerOptions операцией += с *FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / L"Extras/NatvisHelpers/Win64/NatvisHelpers.lib")
3130   Ветка препроцессора — #else
3131     Обновляет linkerOptions операцией += с *FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / L"Extras/NatvisHelpers/Win32/NatvisHelpers.lib")
3133 Обновляет linkerOptions операцией += с L"\"\n"
3135 Обновляет linkerOptions операцией += с L"/INCLUDE:InitNatvisHelpers\n"
3138 Вызывает generateLinkerCommandLine.End()
3140 Объявляет — telemetry::Scope linkScope("Linking");
3142 Объявляет — std::wstring linkerPath = GetLinkerPath(m_linkerDB);
3143 Объявляет — std::wstring linkerWorkingDirectory = (m_linkerDB->workingDirectory.GetLength() != 0u) ? string::ToWideString(m_linkerDB->workingDirectory) // we have a valid working directory : Filesystem::GetDirectory(linkerPath.c_str()).GetString();
3150 Объявляет — const Filesystem::Path responseFilePath = Filesystem::GenerateTempFilename();
3151 Вызывает Filesystem::CreateFileWithData(responseFilePath.GetString(), linkerOptions.c_str(), linkerOptions.size() * sizeof(wchar_t))
3154 Объявляет — const Process::Environment linkerEnvironment = compiler::GetEnvironmentFromCache(linkerPath.c_str());
3155 Объявляет — const void* linkerEnvironmentData = linkerEnvironment.data;
3157 Объявляет — std::wstring linkerCommandLine;
3160 Если (!Filesystem::GetVfsEntries().empty())
3162   Перебор — for (auto& entry : Filesystem::GetVfsEntries())
3164     Обновляет linkerCommandLine операцией += с L" -vfs=\"" + entry.virtualPath + L";" + entry.localPath + L"\""
3166   Обновляет linkerCommandLine операцией += с L" local \""
3167   Обновляет linkerCommandLine операцией += с linkerPath.c_str()
3168   Обновляет linkerCommandLine операцией += с '\"'
3169   Записывает в linkerPath значение *FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / L"Binaries/Win64/UnrealBuildAccelerator/x64/UbaCli.exe")
3170   Записывает в linkerWorkingDirectory значение Filesystem::Devirtualize(linkerWorkingDirectory)
3172 Иначе
3174   Записывает в linkerCommandLine значение Filesystem::GetFilename(linkerPath.c_str()).GetString()
3177 Обновляет linkerCommandLine операцией += с L" @\""
3178 Обновляет linkerCommandLine операцией += с responseFilePath.GetString()
3179 Обновляет linkerCommandLine операцией += с L"\""
3181 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Linking patch...")
3184 Объявляет — Process::Context* linkerProcessContext = Process::Spawn(linkerPath.c_str(), linkerWorkingDirectory.c_str(), linkerCommandLine.c_str(), linkerEnvironmentData, Process::SpawnFlags::REDIRECT_STDOUT | Process::SpawnFlags::NO_WINDOW);
3185 Объявляет — const unsigned int linkerExitCode = Process::Wait(linkerProcessContext);
3187 Объявляет — const double linkerTime = linkScope.ReadSeconds();
3190 Цикл — for (auto compilandIt = neededCompilands.begin(); compilandIt != neededCompilands.end(); ++compilandIt)
3192   Объявляет — const symbols::ObjPath& objPath = *compilandIt;
3193   Объявляет — const std::wstring originalPath(string::ToWideString(objPath));
3194   Объявляет — const std::wstring bakPath = originalPath + L".bak";
3196   Объявляет — const Filesystem::PathAttributes& attributes = Filesystem::GetAttributes(bakPath.c_str());
3197   Если (Filesystem::DoesExist(attributes))
3199     Вызывает Filesystem::Delete(originalPath.c_str())
3200     Вызывает Filesystem::Move(bakPath.c_str(), originalPath.c_str())
3205 Объявляет — const std::wstring linkerProcessStdout = Process::GetStdOutData(linkerProcessContext);
3206 Объявляет — const wchar_t* linkerOutput = linkerProcessStdout.c_str();
3210 Вызывает Logging::LogNoFormat<Logging::Channel::USER>(linkerOutput)
3212 Объявляет — const size_t outputLength = linkerProcessStdout.length();
3213 Если (outputLength != 0u)
3215   Если (updateType != LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
3217     Цикл — for (size_t p = 0u; p < processCount; ++p)
3219       Объявляет — const DuplexPipe* pipe = processData[p].liveProcess->GetPipe();
3221       Объявляет — commands::LogOutput cmd {};
3222       Вызывает pipe->SendCommandAndWaitForAck(cmd, linkerOutput, (outputLength + 1u) * sizeof(wchar_t))
3228 Вызывает Process::Destroy(linkerProcessContext)
3230 Вызывает Filesystem::Delete(responseFilePath.GetString())
3232 Вызывает linkScope.End()
3234 Если (linkerExitCode != 0u)
3236   Вызывает LC_ERROR_USER("Failed to link patch (%.3fs) (Exit code: 0x%X)", linkerTime, linkerExitCode)
3238   Вызывает CallCompileErrorHooks(m_moduleCache, updateType)
3240   Возвращает ErrorType::LINK_ERROR
3243 Вызывает LC_SUCCESS_USER("Successfully linked patch (%.3fs)", linkerTime)
3246 Цикл — for (auto compilandIt = m_compiledCompilands.begin(); compilandIt != m_compiledCompilands.end(); ++compilandIt)
3248   Объявляет — symbols::Compiland* compiland = compilandIt->second;
3249   Если (compiland)
3251     Вызывает symbols::ClearCompilandAsRecompiled(compiland)
3254 Операция — ++m_patchCounter
3257 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Preparing patch image...")
3261 Объявляет — executable::Image* image = executable::OpenImage(exePath.c_str(), Filesystem::OpenMode::READ_WRITE);
3262 Если (!image)
3264   Вызывает LC_ERROR_USER("Cannot load patch executable %S", exePath.c_str())
3267   Вызывает m_modifiedFiles.clear()
3268   Вызывает m_compiledCompilands.clear()
3270   Вызывает CallCompileErrorHooks(m_moduleCache, updateType)
3272   Возвращает ErrorType::LOAD_PATCH_ERROR
3275 Объявляет — executable::ImageSectionDB* imageSections = executable::GatherImageSectionDB(image);
3280 Вызывает LC_LOG_DEV("Patching entry point")
3282 Объявляет — ExecutablePatcher executablePatcher(image, imageSections);
3283 Объявляет — const uint32_t entryPointRva = executablePatcher.DisableEntryPointInImage(image, imageSections);
3284 Вызывает executable::DestroyImageSectionDB(imageSections)
3287 Объявляет — const uint32_t patchImageSize = executable::GetSize(image);
3288 Вызывает executable::CloseImage(image)
3291 Вызывает LC_LOG_DEV("Loading code into process")
3293 Объявляет — types::vector<void*> loadedPatches;
3295 Ветка препроцессора — #if LC_64_BIT
3296   Объявляет — executable::PreferredBase currentPreferredImageBase = 0u;
3299 Цикл — for (size_t i = 0u; i < processCount; ++i)
3301   Объявляет — const PerProcessData& data = processData[i];
3303   Объявляет — commands::LoadPatch cmd = {};
3304   Вызывает wcscpy_s(cmd.path, Filesystem::Devirtualize(exePath).c_str())
3306   Ветка препроцессора — #if LC_64_BIT
3310     Вызывает LC_LOG_DEV("Scanning memory for suitable patch location (PID: %d)", data.liveProcess->GetProcessId())
3313     Вызывает Process::Suspend(data.liveProcess->GetProcessHandle())
3316     Вызывает data.liveProcess->FreeVirtualMemoryPages(data.originalModuleBase)
3318     Объявляет — const executable::PreferredBase preferredImageBase = FindPreferredImageBase(patchImageSize, data.liveProcess->GetProcessId(), data.liveProcess->GetProcessHandle(), data.originalModuleBase);
3321     Объявляет — const bool imageNeedsToBeRebased = (currentPreferredImageBase != preferredImageBase);
3322     Объявляет — const bool imageNeedsToBeCopied = (currentPreferredImageBase == 0u) ? false // this is the first image, so no copying needed : imageNeedsToBeRebased;
3326     Объявляет — std::wstring rebasedExePath = exePath;
3327     Если (imageNeedsToBeCopied)
3330       Записывает в rebasedExePath значение string::Replace(rebasedExePath, L".exe", std::wstring(L"_PID_") + std::to_wstring(+data.liveProcess->GetProcessId()) + L".exe")
3331       Вызывает Filesystem::Copy(exePath.c_str(), rebasedExePath.c_str())
3332       Вызывает wcscpy_s(cmd.path, Filesystem::Devirtualize(rebasedExePath).c_str())
3335     Если (imageNeedsToBeRebased)
3338       Объявляет — executable::Image* rebasedImage = executable::OpenImage(rebasedExePath.c_str(), Filesystem::OpenMode::READ_WRITE);
3339       Вызывает LC_LOG_DEV("Rebasing patch executable to image base 0x%" PRIX64 " (PID: %d)", preferredImageBase, data.liveProcess->GetProcessId())
3340       Вызывает executable::RebaseImage(rebasedImage, preferredImageBase)
3341       Вызывает executable::CloseImage(rebasedImage)
3343       Записывает в currentPreferredImageBase значение preferredImageBase
3350     Вызывает Process::Resume(data.liveProcess->GetProcessHandle())
3353   Вызывает data.liveProcess->GetPipe()->SendCommandAndWaitForAck(cmd, nullptr, 0u)
3356   Объявляет — CommandMap commandMap;
3357   Вызывает commandMap.RegisterAction<actions::LoadPatchInfo>()
3358   Вызывает commandMap.HandleCommands(data.liveProcess->GetPipe(), &loadedPatches)
3362 Ветка препроцессора — #if LC_64_BIT
3364   Цикл — for (size_t i = 0u; i < processCount; ++i)
3366     Объявляет — const PerProcessData& data = processData[i];
3367     Вызывает data.liveProcess->ReserveVirtualMemoryPages(data.originalModuleBase)
3371 Если (processCount != loadedPatches.size())
3374   Вызывает LC_ERROR_USER("Client communication broken, patch could not be loaded.")
3377   Вызывает m_modifiedFiles.clear()
3378   Вызывает m_compiledCompilands.clear()
3380   Вызывает CallCompileErrorHooks(m_moduleCache, updateType)
3382   Возвращает ErrorType::LOAD_PATCH_ERROR
3385 Объявляет — bool patchesLoadedSuccessfully = true;
3386 Цикл — for (size_t i = 0u; i < processCount; ++i)
3388   Объявляет — const PerProcessData& data = processData[i];
3389   Объявляет — void* patchBase = loadedPatches[i];
3390   Вызывает LC_LOG_DEV("Loaded patch at 0x%p (PID: %d)", patchBase, data.liveProcess->GetProcessId())
3392   Записывает в patchesLoadedSuccessfully значение CheckPatchAddressValidity(data.originalModuleBase, patchBase, data.liveProcess->GetProcessHandle())
3393   Если (!patchesLoadedSuccessfully)
3395     Выходит из ближайшего цикла или switch — break;
3399 Если (!patchesLoadedSuccessfully)
3401   Вызывает LC_ERROR_USER("Patch could not be activated.")
3404   Цикл — for (size_t i = 0u; i < processCount; ++i)
3406     Объявляет — const DuplexPipe* clientPipe = processData[i].liveProcess->GetPipe();
3407     Вызывает clientPipe->SendCommandAndWaitForAck(commands::UnloadPatch { static_cast<HMODULE>(loadedPatches[i]) }, nullptr, 0u)
3411   Вызывает m_modifiedFiles.clear()
3412   Вызывает m_compiledCompilands.clear()
3414   Вызывает CallCompileErrorHooks(m_moduleCache, updateType)
3416   Возвращает ErrorType::ACTIVATE_PATCH_ERROR
3422 Если (updateType != LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
3424   Цикл — for (size_t p = 0u; p < processCount; ++p)
3426     Объявляет — const PerProcessData& data = processData[p];
3427     Вызывает data.liveProcess->GetPipe()->SendCommandAndWaitForAck(commands::EnterSyncPoint {}, nullptr, 0u)
3433 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Loading patch PDB...")
3436 Вызывает LC_LOG_DEV("Loading patch PDB")
3438 Объявляет — telemetry::Scope loadPatchPDBScope("Loading PDB database");
3440 Объявляет — symbols::Provider* patchSymbolProvider = symbols::OpenEXE(Filesystem::Devirtualize(exePath).c_str(), symbols::OpenOptions::ACCUMULATE_SIZE);
3441 Объявляет — symbols::DiaCompilandDB* patch_diaCompilandDb = symbols::GatherDiaCompilands(patchSymbolProvider);
3442 Объявляет — IDiaSymbol* patch_linkerSymbol = symbols::FindLinkerSymbol(patch_diaCompilandDb);
3445 Объявляет — auto taskRootPatchLoading = scheduler::CreateEmptyTask();
3449 Объявляет — auto taskPatch_symbolDB = scheduler::CreateTask(taskRootPatchLoading, [patchSymbolProvider]() { return symbols::GatherSymbols(patchSymbolProvider); });
3453 Вызывает scheduler::RunTask(taskPatch_symbolDB)
3456 Объявляет — auto taskPatch_contributionDB = scheduler::CreateTask(taskRootPatchLoading, [exePath]() { symbols::Provider* localProvider = symbols::OpenEXE(Filesystem::Devirtualize(exePath).c_str(), symbols::OpenOptions::NONE); symbols::DiaCompilandDB* localDiaCompilandDb = symbols::GatherDiaCompilands(localProvider); auto db = symbols::GatherContributions(localProvider); symbols::DestroyDiaCompilandDB(localDiaCompilandDb); symbols::Close(localProvider); return db; });
3468 Вызывает scheduler::RunTask(taskPatch_contributionDB)
3474 Объявляет — auto taskPatch_compilandDB = scheduler::CreateTask(taskRootPatchLoading, [this, exePath]() { symbols::Provider* localProvider = symbols::OpenEXE(Filesystem::Devirtualize(exePath).c_str(), symbols::OpenOptions::NONE); symbols::DiaCompilandDB* localDiaCompilandDb = symbols::GatherDiaCompilands(localProvider); uint32_t options = 0u; if (appSettings::g_enableDevLogCompilands->GetValue()) { options |= symbols::CompilandOptions::GENERATE_LOGS; } if (appSettings::g_compilerForcePchPdbs->GetValue()) { options |= symbols::CompilandOptions::FORCE_PCH_PDBS; } // in case the user wants to use a completely external build system, we track .objs only if (m_runMode == RunMode::EXTERNAL_BUILD_SYSTEM) { options |= symbols::CompilandOptions::TRACK_OBJ_ONLY; } // TODO: what if somebody uses FASTBuild? how to get the new dependencies? // does this step even have to be done? seems like this might not even be needed in ANY CASE. // -> this has to be done to figure out new #include files for existing compilands! // => but it should be split in two: figuring out compilands, and figuring out include files. symbols::CompilandDB* db = symbols::GatherCompilands(localProvider, localDiaCompilandDb, GetAmalgamatedSplitThreshold(), options); symbols::DestroyDiaCompilandDB(localDiaCompilandDb); symbols::Close(localProvider); return db; });
3506 Вызывает scheduler::RunTask(taskPatch_compilandDB)
3509 Объявляет — auto taskPatch_thunkDB = scheduler::CreateTask(taskRootPatchLoading, [patch_linkerSymbol]() { return symbols::GatherThunks(patch_linkerSymbol); });
3513 Вызывает scheduler::RunTask(taskPatch_thunkDB)
3516 Объявляет — auto taskPatch_imageSectionDB = scheduler::CreateTask(taskRootPatchLoading, [patch_linkerSymbol]() { return symbols::GatherImageSections(patch_linkerSymbol); });
3520 Вызывает scheduler::RunTask(taskPatch_imageSectionDB)
3524 Вызывает scheduler::RunTask(taskRootPatchLoading)
3525 Вызывает scheduler::WaitForTask(taskRootPatchLoading)
3528 Объявляет — symbols::SymbolDB* patch_symbolDB = taskPatch_symbolDB->GetResult();
3529 Объявляет — symbols::ContributionDB* patch_contributionDB = taskPatch_contributionDB->GetResult();
3530 Объявляет — symbols::CompilandDB* patch_compilandDB = taskPatch_compilandDB->GetResult();
3531 Объявляет — symbols::ThunkDB* patch_thunkDB = taskPatch_thunkDB->GetResult();
3532 Объявляет — symbols::ImageSectionDB* patch_imageSectionDB = taskPatch_imageSectionDB->GetResult();
3534 Вызывает symbols::DestroyLinkerSymbol(patch_linkerSymbol)
3537 Вызывает scheduler::DestroyTask(taskRootPatchLoading)
3538 Вызывает scheduler::DestroyTask(taskPatch_symbolDB)
3539 Вызывает scheduler::DestroyTask(taskPatch_contributionDB)
3540 Вызывает scheduler::DestroyTask(taskPatch_compilandDB)
3541 Вызывает scheduler::DestroyTask(taskPatch_thunkDB)
3542 Вызывает scheduler::DestroyTask(taskPatch_imageSectionDB)
3544 Вызывает symbols::FinalizeContributions(patch_compilandDB, patch_contributionDB)
3546 Вызывает LC_LOG_DEV("Updating cache of external symbols")
3552 Перебор — for (auto it : m_compiledCompilands)
3554   Объявляет — const symbols::ObjPath& objPath = it.first;
3555   Вызывает m_externalSymbolsPerCompilandCache.erase(objPath)
3564 Перебор — for (auto it : patch_symbolDB->symbolsByRva)
3566   Объявляет — const uint32_t rva = it.first;
3567   Объявляет — const symbols::Symbol* symbol = it.second;
3568   Объявляет — const symbols::Contribution* contribution = symbols::FindContributionByRVA(patch_contributionDB, rva);
3569   Если (contribution)
3571     Объявляет — const ImmutableString& compilandName = symbols::GetContributionCompilandName(patch_contributionDB, contribution);
3572     Вызывает m_externalSymbolsPerCompilandCache[compilandName].push_back(symbol)
3577 Вызывает loadPatchPDBScope.End()
3582 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Updating COFF cache...")
3586 Вызывает LC_LOG_DEV("Updating COFF cache for new patch compilands")
3591 Объявляет — types::vector<symbols::ObjPath> updatedCoffs = UpdateCoffCache(patch_compilandDB->compilands, m_coffCache, CacheUpdate::NON_EXISTANT, modifiedOrNewObjFiles);
3597 Вызывает LC_LOG_DEV("Reconstructing symbols from original OBJ")
3599 Операция — LC_LOG_INDENT_DEV
3601 Объявляет — executable::Image* originalImage = executable::OpenImage(m_moduleName.c_str(), Filesystem::OpenMode::READ);
3602 Объявляет — executable::ImageSectionDB* originalImageSections = executable::GatherImageSectionDB(originalImage);
3604 Объявляет — types::StringSet noSymbolsToIgnore;
3606 Объявляет — symbols::Provider* provider = symbols::OpenEXE(m_moduleName.c_str(), symbols::OpenOptions::NONE);
3608 Вызывает symbols::GatherDynamicInitializers(provider, originalImage, originalImageSections, m_imageSectionDB, m_contributionDB, m_compilandDB, m_coffCache, m_symbolDB)
3610 Объявляет — const size_t count = updatedCoffs.size();
3611 Цикл — for (size_t i = 0u; i < count; ++i)
3613   Объявляет — const symbols::ObjPath& objPath = updatedCoffs[i];
3615   Если (m_reconstructedCompilands.find(objPath) == m_reconstructedCompilands.end())
3618     Вызывает LC_LOG_DEV("COFF %s not in cache yet", objPath.c_str())
3620     Объявляет — const coff::CoffDB* database = m_coffCache->Lookup(objPath);
3621     Если (!database)
3623       Вызывает LC_ERROR_USER("COFF database for compiland %s is invalid (lazy reconstruct)", objPath.c_str())
3624       Переходит к следующей итерации — continue;
3627     Вызывает m_reconstructedCompilands.emplace(objPath)
3629     Вызывает symbols::ReconstructFromExecutableCoff(provider, originalImage, originalImageSections, database, noSymbolsToIgnore, objPath, m_contributionDB, m_thunkDB, m_imageSectionDB, m_symbolDB)
3634 Вызывает symbols::Close(provider)
3636 Вызывает executable::DestroyImageSectionDB(originalImageSections)
3637 Вызывает executable::CloseImage(originalImage)
3642 Вызывает symbols::TransformAnonymousNamespaceSymbols(m_symbolDB, m_contributionDB, m_compilandDB, modifiedOrNewObjFiles)
3646 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Reconstructing patch symbols...")
3650 Объявляет — executable::Image* patchImage = executable::OpenImage(exePath.c_str(), Filesystem::OpenMode::READ);
3651 Объявляет — executable::ImageSectionDB* patchImageSections = executable::GatherImageSectionDB(patchImage);
3654 Объявляет — const symbols::DynamicInitializerDB initializerDb = symbols::GatherDynamicInitializers(patchSymbolProvider, patchImage, patchImageSections, patch_imageSectionDB, patch_contributionDB, patch_compilandDB, m_coffCache, patch_symbolDB);
3656 Вызывает LC_LOG_DEV("Reconstructing patch symbols from OBJ")
3657 Операция — LC_LOG_INDENT_DEV
3659 Цикл — for (auto it = patch_compilandDB->compilands.begin(); it != patch_compilandDB->compilands.end(); ++it)
3661   Объявляет — const symbols::ObjPath& patchObjPath = it->first;
3662   Объявляет — const coff::CoffDB* database = m_coffCache->Lookup(patchObjPath);
3663   Если (!database)
3665     Вызывает LC_ERROR_USER("COFF database for compiland %s is invalid", patchObjPath.c_str())
3666     Переходит к следующей итерации — continue;
3669   Вызывает symbols::ReconstructFromExecutableCoff(patchSymbolProvider, patchImage, patchImageSections, database, strippedSymbolsPerCompiland[patchObjPath], patchObjPath, patch_contributionDB, patch_thunkDB, patch_imageSectionDB, patch_symbolDB)
3674 Вызывает symbols::MergeCompilandsAndDependencies(m_compilandDB, patch_compilandDB)
3677 Вызывает UpdateDirectoryCache(directoryCache)
3684 Цикл — for (auto it = patch_compilandDB->compilands.begin(); it != patch_compilandDB->compilands.end(); ++it)
3686   Объявляет — const symbols::ObjPath& patchObjPath = it->first;
3687   Объявляет — const bool isPartOfAmalgamation = amalgamation::IsPartOfAmalgamation(patchObjPath.c_str());
3688   Если (isPartOfAmalgamation)
3690     Объявляет — auto originalIt = m_compilandDB->compilands.find(patchObjPath);
3691     Если (originalIt != m_compilandDB->compilands.end())
3694       Объявляет — const symbols::ObjPath& originalObjPath = originalIt->first;
3695       Объявляет — const symbols::Compiland* compiland = originalIt->second;
3696       Вызывает amalgamation::WriteDatabase(originalObjPath, GetCompilerPath(compiland), compiland, appSettings::g_compilerOptions->GetValue())
3701 Вызывает symbols::DestroyDiaCompilandDB(patch_diaCompilandDb)
3702 Записывает в patch_diaCompilandDb значение nullptr
3705 Вызывает executable::DestroyImageSectionDB(patchImageSections)
3706 Вызывает executable::CloseImage(patchImage)
3709 Объявляет — uint64_t patchLastModicationTime = patchSymbolProvider->lastModificationTime;
3711 Вызывает symbols::Close(patchSymbolProvider)
3716 Вызывает TransformAnonymousNamespaceSymbols(patch_symbolDB, patch_contributionDB, m_compilandDB, modifiedOrNewObjFiles)
3720 Объявляет — ModulePatch* compiledModulePatch = nullptr;
3722 Объявляет — const size_t token = m_moduleCache->Insert(patch_symbolDB, patch_contributionDB, patch_compilandDB, patch_thunkDB, patch_imageSectionDB, patchLastModicationTime);
3725 Цикл — for (size_t p = 0u; p < processCount; ++p)
3727   Объявляет — const PerProcessData& data = processData[p];
3728   Вызывает m_moduleCache->RegisterProcess(token, data.liveProcess, loadedPatches[p])
3733 Записывает в compiledModulePatch значение new ModulePatch(exePath, pdbPath, token)
3734 Вызывает m_compiledModulePatches.push_back(compiledModulePatch)
3740 Вызывает compiledModulePatch->RegisterEntryPointCode(executablePatcher.GetEntryPointCode())
3747 Если (updateType != LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
3749   Объявляет — const ModuleCache::FindHookData& hookData = m_moduleCache->FindHooksInSectionBackwards(token, ImmutableString(LPP_PREPATCH_SECTION));
3750   Если ((hookData.firstRva != 0u) && (hookData.lastRva != 0u))
3752     Объявляет — const size_t count = hookData.data->processes.size();
3753     Цикл — for (size_t p = 0u; p < count; ++p)
3755       Объявляет — const ModuleCache::ProcessData& hookProcessData = hookData.data->processes[p];
3757       Объявляет — const Process::Id pid = hookProcessData.processId;
3758       Объявляет — void* moduleBase = hookProcessData.moduleBase;
3759       Объявляет — const DuplexPipe* pipe = hookProcessData.pipe;
3761       Вызывает LC_LOG_USER("Calling pre-patch hooks (PID: %d)", +pid)
3762       Вызывает pipe->SendCommandAndWaitForAck(MakeCallHooksCommand(hook::Type::PREPATCH, moduleBase, hookData), nullptr, 0u)
3765     Вызывает compiledModulePatch->RegisterPrePatchHooks(hookData.data->index, hookData.firstRva, hookData.lastRva)
3773 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Patching relocations...")
3777 Объявляет — auto patchRelocationsPreEntryPoint = [&](bool forceBackwards) { // END EPIC MOD LC_LOG_DEV("Patching relocations before calling entry point"); // walk all relocations in the .OBJ files, find their current locations in the .exe, // and patch the relocations to point to the original symbols in the original .exe. // we need to patch relocations *before* calling the DLL entry point, because global // initializer code might refer to symbols that have been stripped by us. // note that we only patch relocations to data symbols at this time, because functions haven't been
		// hooked yet, and we need to ensure that dynamic initializers end up using new code paths (if available), while
		// still referring to existing data symbols.
		{
			telemetry::Scope patchingRelocationsScope("Patching relocations");

			uint32_t relocationsHandledCount = 0u;
			size_t relocationsCount = 0u;

			for (auto it = patch_compilandDB->compilands.begin(); it != patch_compilandDB->compilands.end(); ++it)
			{
				const symbols::ObjPath& objPath = it->first;

				LC_LOG_DEV("Patching relocations for file %s", objPath.c_str());
				LC_LOG_INDENT_DEV;

				const coff::CoffDB* coffDb = m_coffCache->Lookup(objPath);
				if (!coffDb)
				{
					LC_ERROR_USER("Could not find COFF database for file %s", objPath.c_str());
					continue;
				}

				const std::wstring wideObjPath = string::ToWideString(objPath);

				// note that we need to take the original compiland here, to make sure that single split-files get assigned
				// the same unique ID as the corresponding amalgamated file.
				symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
				const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles);

				const types::StringSet& strippedSymbols = strippedSymbolsPerCompiland[objPath];
				const types::StringSet& forceStrippedSymbols = forceStrippedSymbolsPerCompiland[objPath];

				const size_t symbolCount = coffDb->symbols.size();
				for (size_t i = 0u; i < symbolCount; ++i)
				{
					const coff::Symbol* symbol = coffDb->symbols[i];
					relocationsCount += symbol->relocations.size();

					// check if the patch knows this symbol.
					// if not, it has probably been stripped and there is no need to walk all its relocations.
					const ImmutableString& symbolName = symbols::TransformAnonymousNamespacePattern(coff::GetSymbolName(coffDb, symbol), compilandUniqueId);
					const symbols::Symbol* realSymbol = symbols::FindSymbolByName(patch_symbolDB, symbolName);
					if (!realSymbol)
					{
						// this symbol has been stripped from the executable.
						// in optimized builds, the compiler will sometimes e.g. leave a static function in an OBJ file,
						// which will be kicked out by the linker.
						continue;
					}

					// before patching relocations, check whether the symbol which relocations we want to patch originated from
					// a compiland that is the same as the file we're working on. // this might not be the case, especially when using static libraries, COMDATs, and compilands that use the // same inline function but have slightly different compiler options (/hotpatch vs. no /hotpatch, e.g. // __local_stdio_printf_options in the main module vs. in the dynamic runtime) const symbols::Contribution* originalContribution = symbols::FindContributionByRVA(patch_contributionDB, realSymbol->rva); if (originalContribution) { const ImmutableString& compilandName = symbols::GetContributionCompilandName(patch_contributionDB, originalContribution); if (compilandName != objPath) { LC_LOG_DEV("Ignoring relocations for symbol %s in file %s (original compiland: %s)", symbolName.c_str(), objPath.c_str(), compilandName.c_str()); continue; } } const size_t relocationCount = symbol->relocations.size(); for (size_t j = 0u; j < relocationCount; ++j) { const coff::Relocation* relocation = symbol->relocations[j]; if (relocation->dstIsSection) { // don't patch relocations to sections continue; } // ignore relocations to symbols in .msvcjmc (MSVC JustMyCode) sections if (relocation->dstSectionIndex >= 0) { const uint32_t index = static_cast<uint32_t>(relocation->dstSectionIndex); const coff::Section& section = coffDb->sections[index]; if (coff::IsMSVCJustMyCodeSection(section.name.c_str())) { LC_LOG_DEV("Ignoring relocation to symbol in section %s", section.name.c_str()); continue; } } ImmutableString dstSymbolName = symbols::TransformAnonymousNamespacePattern(GetRelocationDstSymbolName(coffDb, relocation), compilandUniqueId); const bool refersToDataSymbol = !coff::IsFunctionSymbol(coff::GetRelocationDstSymbolType(relocation)); const bool refersToStrippedSymbol = (strippedSymbols.find(dstSymbolName) != strippedSymbols.end()); if (refersToDataSymbol || refersToStrippedSymbol) { // BEGIN EPIC MOD const relocations::Record& relocationRecord = relocations::PatchRelocation(relocation, coffDb, forceStrippedSymbols, m_moduleCache, symbolName, dstSymbolName, realSymbol, token, &loadedPatches[0], forceBackwards); if (!forceBackwards && relocations::IsValidRecord(relocationRecord)) { compiledModulePatch->RegisterPreEntryPointRelocation(relocationRecord); } // END EPIC MOD ++relocationsHandledCount; } } } } LC_LOG_TELEMETRY("Handled %d of %d relocations in %.3fms (avg: %.3fus)", relocationsHandledCount, relocationsCount, patchingRelocationsScope.ReadMilliSeconds(), (patchingRelocationsScope.ReadMicroSeconds() / relocationsHandledCount)); } // BEGIN EPIC MOD };
3903 Вызывает patchRelocationsPreEntryPoint(enableReinstancingFlow)
3907 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Patching public functions in lib compilands...")
3910 Вызывает LC_LOG_DEV("Patching public functions in lib compilands")
3912 Объявляет — telemetry::Scope patchingFunctionsScope("Patching functions");
3914 Объявляет — uint32_t functionsPatchedCount = 0u;
3915 Объявляет — size_t functionsCount = patch_symbolDB->patchableFunctionSymbols.size();
3921 Операция — LC_LOG_INDENT_DEV
3923 Перебор — for (auto it : patch_symbolDB->patchableFunctionSymbols)
3925   Объявляет — const symbols::Symbol* symbol = it;
3926   Объявляет — const ImmutableString& functionName = symbol->name;
3929   Если (symbol->rva == entryPointRva)
3931     Вызывает LC_LOG_DEV("Ignoring entry point function %s", functionName.c_str())
3932     Переходит к следующей итерации — continue;
3937   Если (symbols::IsExceptionRelatedSymbol(functionName))
3939     Вызывает LC_LOG_DEV("Ignoring exception-related function %s", functionName.c_str())
3940     Переходит к следующей итерации — continue;
3942   Иначе
3942     Если (symbols::IsRuntimeCheckRelatedSymbol(functionName))
3944       Вызывает LC_LOG_DEV("Ignoring runtime check function %s", functionName.c_str())
3945       Переходит к следующей итерации — continue;
3947     Иначе
3947       Если (symbols::IsSdlCheckRelatedSymbol(functionName))
3949         Вызывает LC_LOG_DEV("Ignoring SDL check function %s", functionName.c_str())
3950         Переходит к следующей итерации — continue;
3954   Объявляет — const symbols::Contribution* contribution = symbols::FindContributionByRVA(patch_contributionDB, symbol->rva);
3955   Если (!contribution)
3957     Вызывает LC_ERROR_DEV("Ignoring function %s because its contribution cannot be found", functionName.c_str())
3958     Переходит к следующей итерации — continue;
3961   Если (contribution->size < 5u)
3963     Вызывает LC_LOG_DEV("Ignoring function %s that is only %d bytes long", functionName.c_str(), contribution->size)
3964     Переходит к следующей итерации — continue;
3967   Объявляет — const ModuleCache::FindSymbolData& originalData = m_moduleCache->FindSymbolByName(token, functionName);
3968   Если (!originalData.symbol)
3970     Вызывает LC_LOG_DEV("Ignoring new function %s", functionName.c_str())
3971     Переходит к следующей итерации — continue;
3976   Объявляет — const symbols::Contribution* originalContribution = symbols::FindContributionByRVA(originalData.data->contributionDb, originalData.symbol->rva);
3977   Если (originalContribution)
3979     Объявляет — const ImmutableString& compilandName = symbols::GetContributionCompilandName(originalData.data->contributionDb, originalContribution);
3980     Объявляет — const symbols::Compiland* originalCompiland = symbols::FindCompiland(originalData.data->compilandDb, compilandName);
3981     Если (!originalCompiland)
3983       Объявляет — const size_t moduleProcessCount = originalData.data->processes.size();
3984       Цикл — for (size_t p = 0u; p < moduleProcessCount; ++p)
3986         Операция — ++functionsPatchedCount
3988         Объявляет — const Process::Id pid = originalData.data->processes[p].processId;
3989         Объявляет — void* moduleBase = originalData.data->processes[p].moduleBase;
3990         Объявляет — Process::Handle processHandle = originalData.data->processes[p].processHandle;
3992         Объявляет — const symbols::Symbol* patchSymbol = symbol;
3994         Объявляет — char* srcAddress = pointer::Offset<char*>(loadedPatches[p], patchSymbol->rva);
3995         Объявляет — char* destAddress = pointer::Offset<char*>(moduleBase, originalData.symbol->rva);
3997         Вызывает LC_LOG_DEV("Patching library function %s at 0x%p (0x%X) (PID: %d)", functionName.c_str(), moduleBase, patchSymbol->rva, +pid)
3999         Объявляет — const functions::LibraryRecord& record = functions::PatchLibraryFunction(srcAddress, destAddress, patchSymbol->rva, originalData.symbol->rva, contribution, processHandle, originalData.data->index);
4002         Если (functions::IsValidRecord(record))
4004           Вызывает compiledModulePatch->RegisterLibraryFunctionPatch(record)
4011 Вызывает LC_LOG_TELEMETRY("Patched %d of %d functions in %.3fms (avg: %.3fus)", functionsPatchedCount, functionsCount, patchingFunctionsScope.ReadMilliSeconds(), (patchingFunctionsScope.ReadMicroSeconds() / functionsPatchedCount))
4019 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Patching dynamic initializers...")
4022 Объявляет — const size_t count = initializerDb.dynamicInitializers.size();
4024 Вызывает LC_LOG_DEV("Scanning %d dynamic initializer candidates", count)
4025 Операция — LC_LOG_INDENT_DEV
4027 Цикл — for (size_t i = 0u; i < count; ++i)
4029   Объявляет — const symbols::Symbol* initializerSymbol = initializerDb.dynamicInitializers[i];
4030   Объявляет — const ImmutableString& name = initializerSymbol->name;
4033   Если (symbols::IsUEInitializerSymbol(name))
4035     Вызывает LC_LOG_DEV("Skipping dynamic initializer symbol %s", name.c_str())
4036     Переходит к следующей итерации — continue;
4040   Объявляет — const ModuleCache::FindSymbolData& originalData = m_moduleCache->FindSymbolByName(token, name);
4041   Если (originalData.symbol)
4044     Объявляет — const uint32_t rva = initializerSymbol->rva;
4046     Цикл — for (size_t p = 0u; p < processCount; ++p)
4048       Объявляет — const PerProcessData& data = processData[p];
4050       Вызывает LC_LOG_DEV("Patching dynamic initializer symbol %s at RVA 0x%X (PID: %d)", name.c_str(), rva, data.liveProcess->GetProcessId())
4052       Объявляет — void* initializerAddress = pointer::Offset<void*>(loadedPatches[p], rva);
4053       Вызывает Process::WriteProcessMemory(data.liveProcess->GetProcessHandle(), initializerAddress, nullptr)
4056     Вызывает compiledModulePatch->RegisterPatchedDynamicInitializer(rva)
4058   Иначе
4060     Вызывает LC_WARNING_DEV("Cannot find symbol %s in original executable", name.c_str())
4069 Если (usesClang)
4071   Объявляет — const symbols::Symbol* firstInitializerSymbol = symbols::FindSymbolByName(patch_symbolDB, ImmutableString(LC_IDENTIFIER("__xc_a")));
4072   Объявляет — const symbols::Symbol* lastInitializerSymbol = symbols::FindSymbolByName(patch_symbolDB, ImmutableString(LC_IDENTIFIER("__xc_z")));
4073   Если (firstInitializerSymbol && lastInitializerSymbol)
4075     Объявляет — executable::Image* thisImage = executable::OpenImage(exePath.c_str(), Filesystem::OpenMode::READ);
4076     Объявляет — executable::ImageSectionDB* sectionDb = executable::GatherImageSectionDB(thisImage);
4080     Операция — typedef _PVFV DynamicInitializer;
4084     Объявляет — const uint32_t firstRva = firstInitializerSymbol->rva + sizeof(DynamicInitializer);
4085     Объявляет — const uint32_t lastRva = lastInitializerSymbol->rva - sizeof(DynamicInitializer);
4087     Цикл — for (uint32_t rva = firstRva; rva <= lastRva; rva += sizeof(DynamicInitializer))
4089       Ветка препроцессора — #if LC_64_BIT
4090         Объявляет — const uint64_t initializerAddress = executable::ReadFromImage<uint64_t>(thisImage, sectionDb, rva);
4091         Ветка препроцессора — #else
4092           Объявляет — const uint32_t initializerAddress = executable::ReadFromImage<uint32_t>(thisImage, sectionDb, rva);
4097       Объявляет — const uint32_t dynamicInitializerRva = static_cast<uint32_t>(initializerAddress - executable::GetPreferredBase(thisImage));
4098       Объявляет — const symbols::Symbol* symbol = symbols::FindSymbolByRVA(patch_symbolDB, dynamicInitializerRva);
4099       Если (symbol)
4102         Объявляет — const ModuleCache::FindSymbolData& findData = m_moduleCache->FindSymbolByName(token, symbol->name);
4104         Объявляет — const bool symbolFound = (findData.symbol != nullptr);
4109         Объявляет — const bool isClangDynamicInitializer = (string::Contains(symbol->name.c_str(), "_GLOBAL__sub_I_"));
4110         Если (symbolFound || isClangDynamicInitializer)
4114           Цикл — for (size_t p = 0u; p < processCount; ++p)
4116             Объявляет — const PerProcessData& data = processData[p];
4118             Объявляет — void* address = pointer::Offset<void*>(loadedPatches[p], rva);
4119             Вызывает Process::WriteProcessMemory(data.liveProcess->GetProcessHandle(), address, nullptr)
4122           Вызывает compiledModulePatch->RegisterPatchedDynamicInitializer(rva)
4127     Вызывает executable::DestroyImageSectionDB(sectionDb)
4128     Вызывает executable::CloseImage(thisImage)
4149 Объявляет — const symbols::Symbol* originalCookie = symbols::FindSymbolByName(m_symbolDB, ImmutableString(LC_IDENTIFIER("__security_cookie")));
4150 Объявляет — const symbols::Symbol* newCookie = symbols::FindSymbolByName(patch_symbolDB, ImmutableString(LC_IDENTIFIER("__security_cookie")));
4151 Если (originalCookie && newCookie)
4153   Цикл — for (size_t p = 0u; p < processCount; ++p)
4155     Объявляет — const PerProcessData& data = processData[p];
4156     Вызывает PatchSecurityCookie(data.originalModuleBase, loadedPatches[p], originalCookie->rva, newCookie->rva, data.liveProcess->GetProcessHandle())
4159   Вызывает compiledModulePatch->RegisterSecurityCookie(originalCookie->rva, newCookie->rva)
4164 Если (appSettings::g_ue4EnableNatVisSupport->GetValue())
4167   Объявляет — const symbols::Symbol* originalNameTable = symbols::FindSymbolByName(m_symbolDB, ImmutableString(g_ue4NameTableInDLL));
4168   Объявляет — const symbols::Symbol* newNameTable = symbols::FindSymbolByName(patch_symbolDB, ImmutableString(g_ue4NameTableInLIB));
4170   Если (originalNameTable && newNameTable)
4172     Цикл — for (size_t p = 0u; p < processCount; ++p)
4174       Объявляет — const PerProcessData& data = processData[p];
4175       Вызывает PatchUE4NatVisSymbols(data.originalModuleBase, loadedPatches[p], originalNameTable->rva, newNameTable->rva, data.liveProcess->GetProcessHandle())
4178     Вызывает compiledModulePatch->RegisterUe4NameTable(originalNameTable->rva, newNameTable->rva)
4182   Объявляет — const symbols::Symbol* originalObjectArray = symbols::FindSymbolByName(m_symbolDB, ImmutableString(g_ue4ObjectArrayInDLL));
4183   Объявляет — const symbols::Symbol* newObjectArray = symbols::FindSymbolByName(patch_symbolDB, ImmutableString(g_ue4ObjectArrayInLIB));
4185   Если (originalObjectArray && newObjectArray)
4187     Цикл — for (size_t p = 0u; p < processCount; ++p)
4189       Объявляет — const PerProcessData& data = processData[p];
4190       Вызывает PatchUE4NatVisSymbols(data.originalModuleBase, loadedPatches[p], originalObjectArray->rva, newObjectArray->rva, data.liveProcess->GetProcessHandle())
4193     Вызывает compiledModulePatch->RegisterUe4ObjectArray(originalObjectArray->rva, newObjectArray->rva)
4201 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Restoring and calling entry point...")
4206 Ветка препроцессора — #if LC_64_BIT
4207   Объявляет — const symbols::Symbol* dllMainSymbol = symbols::FindSymbolByName(patch_symbolDB, ImmutableString("DllMain"));
4208   Ветка препроцессора — #else
4209     Объявляет — const symbols::Symbol* dllMainSymbol = symbols::FindSymbolByName(patch_symbolDB, ImmutableString("_DllMain@12"));
4212 Если (dllMainSymbol)
4215   Цикл — for (size_t p = 0u; p < processCount; ++p)
4217     Объявляет — const PerProcessData& data = processData[p];
4218     Вызывает PatchDllMain(loadedPatches[p], dllMainSymbol->rva, data.liveProcess->GetProcessHandle())
4221   Вызывает compiledModulePatch->RegisterDllMain(dllMainSymbol->rva)
4224 Вызывает LC_LOG_DEV("Restoring original entry point")
4227 Цикл — for (size_t p = 0u; p < processCount; ++p)
4229   Объявляет — const PerProcessData& data = processData[p];
4230   Вызывает executablePatcher.RestoreEntryPoint(data.liveProcess->GetProcessHandle(), loadedPatches[p], entryPointRva)
4233 Вызывает LC_LOG_DEV("Calling original entry point")
4236 Цикл — for (size_t p = 0u; p < processCount; ++p)
4238   Объявляет — const PerProcessData& data = processData[p];
4239   Вызывает data.liveProcess->GetPipe()->SendCommandAndWaitForAck(commands::CallEntryPoint { loadedPatches[p], entryPointRva }, nullptr, 0u)
4251 Цикл — for (size_t p = 0u; p < processCount; ++p)
4253   Объявляет — const PerProcessData& data = processData[p];
4254   Вызывает executablePatcher.DisableEntryPoint(data.liveProcess->GetProcessHandle(), loadedPatches[p], entryPointRva)
4260 Объявляет — auto patchRelocations = [&](bool forceBackwards) { // END EPIC MOD // dynamic initializers have run, patch the remaining relocations // BEGIN EPIC MOD GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Patching remaining relocations..."); // END EPIC MOD { telemetry::Scope patchingRelocationsScope("Patching remaining relocations"); uint32_t relocationsHandledCount = 0u; size_t relocationsCount = 0u; LC_LOG_DEV("Patching relocations after calling entry point"); for (auto it = patch_compilandDB->compilands.begin(); it != patch_compilandDB->compilands.end(); ++it) { const symbols::ObjPath& objPath = it->first; LC_LOG_DEV("Patching relocations for file %s", objPath.c_str()); LC_LOG_INDENT_DEV; const coff::CoffDB* coffDb = m_coffCache->Lookup(objPath); if (!coffDb) { LC_ERROR_USER("Could not find COFF database for file %s", objPath.c_str()); continue; } const std::wstring wideObjPath = string::ToWideString(objPath); // note that we need to take the original compiland here, to make sure that single split-files get assigned // the same unique ID as the corresponding amalgamated file. symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath); const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles); const types::StringSet& strippedSymbols = strippedSymbolsPerCompiland[objPath]; const types::StringSet& forceStrippedSymbols = forceStrippedSymbolsPerCompiland[objPath]; const size_t symbolCount = coffDb->symbols.size(); for (size_t i = 0u; i < symbolCount; ++i) { const coff::Symbol* symbol = coffDb->symbols[i]; relocationsCount += symbol->relocations.size(); // check if the patch knows this symbol. // if not, it has probably been stripped and there is no need to walk all its relocations. const ImmutableString& symbolName = coff::GetSymbolName(coffDb, symbol); const symbols::Symbol* realSymbol = symbols::FindSymbolByName(patch_symbolDB, symbolName); if (!realSymbol) { // this symbol has been stripped from the executable. // in optimized builds, the compiler will sometimes e.g. leave a static function in an OBJ file, // which will be kicked out by the linker. continue; } // before patching relocations, check whether the symbol which relocations we want to patch originated from // a compiland that is the same as the file we're working on.
					// this might not be the case, especially when using static libraries, COMDATs, and compilands that use the
					// same inline function but have slightly different compiler options (/hotpatch vs. no /hotpatch, e.g.
					// __local_stdio_printf_options in the main module vs. in the dynamic runtime)
					const symbols::Contribution* originalContribution = symbols::FindContributionByRVA(patch_contributionDB, realSymbol->rva);
					if (originalContribution)
					{
						const ImmutableString& compilandName = symbols::GetContributionCompilandName(patch_contributionDB, originalContribution);
						if (compilandName != objPath)
						{
							LC_LOG_DEV("Ignoring relocations for symbol %s in file %s (original compiland: %s)",
								symbolName.c_str(), objPath.c_str(), compilandName.c_str());
							continue;
						}
					}

					const size_t relocationCount = symbol->relocations.size();
					for (size_t j = 0u; j < relocationCount; ++j)
					{
						const coff::Relocation* relocation = symbol->relocations[j];
						if (relocation->dstIsSection)
						{
							// don't patch relocations to sections continue; } // ignore relocations to symbols in .msvcjmc (MSVC JustMyCode) sections if (relocation->dstSectionIndex >= 0) { const uint32_t index = static_cast<uint32_t>(relocation->dstSectionIndex); const coff::Section& section = coffDb->sections[index]; if (coff::IsMSVCJustMyCodeSection(section.name.c_str())) { LC_LOG_DEV("Ignoring relocation to symbol in section %s", section.name.c_str()); continue; } } ImmutableString dstSymbolName = symbols::TransformAnonymousNamespacePattern(GetRelocationDstSymbolName(coffDb, relocation), compilandUniqueId); // relocations to data symbols and stripped symbols have already been done const bool refersToFunctionSymbol = coff::IsFunctionSymbol(coff::GetRelocationDstSymbolType(relocation)); const bool refersToStrippedSymbol = (strippedSymbols.find(dstSymbolName) != strippedSymbols.end()); if (refersToFunctionSymbol && !refersToStrippedSymbol) { // BEGIN EPIC MOD const relocations::Record& relocationRecord = relocations::PatchRelocation(relocation, coffDb, forceStrippedSymbols, m_moduleCache, symbolName, dstSymbolName, realSymbol, token, &loadedPatches[0], forceBackwards); if (!forceBackwards && relocations::IsValidRecord(relocationRecord)) { compiledModulePatch->RegisterPostEntryPointRelocation(relocationRecord); } // END EPIC MOD ++relocationsHandledCount; } } } } LC_LOG_TELEMETRY("Handled %d of %d remaining relocations in %.3fms (avg: %.3fus)", relocationsHandledCount, relocationsCount, patchingRelocationsScope.ReadMilliSeconds(), (patchingRelocationsScope.ReadMicroSeconds() / relocationsHandledCount)); } // BEGIN EPIC MOD };
4385 Вызывает patchRelocations(enableReinstancingFlow)
4389 Объявляет — auto patchFunctions = [&](bool forceBackwards) // END EPIC MOD { // BEGIN EPIC MOD GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Patching functions..."); // END EPIC MOD // suspend the main processes before patching functions, because they might not use synchronization points. for (size_t p = 0u; p < processCount; ++p) { const PerProcessData& data = processData[p]; Process::Suspend(data.liveProcess->GetProcessHandle()); } // determining which functions have changed (or lead to a different execution path) would be very hard // to do, therefore we hook all functions. // even though internal functions can only be referenced from external ones, it is not enough to hook // only those. the reason for that is that global/static instances might refer to internal functions // by function-pointer, address, etc., so internal functions must also be hooked. { telemetry::Scope patchingFunctionsScope("Patching functions"); // the processes are all halted. fetch instruction pointers from all their threads. typedef types::vector<const void*> PerProcessThreadIPs; types::vector<PerProcessThreadIPs> processThreadIPs; processThreadIPs.reserve(processCount); for (size_t p = 0u; p < processCount; ++p) { const PerProcessData& data = processData[p]; processThreadIPs.emplace_back(EnumerateInstructionPointers(data.liveProcess->GetProcessId())); } uint32_t functionsPatchedCount = 0u; size_t functionsCount = 0u; // we deliberately do not hook functions in lib compilands because they cannot have changed, per definition. // they are part of a static library that won't be recompiled during a Live++ session. for (auto it = patch_compilandDB->compilands.begin(); it != patch_compilandDB->compilands.end(); ++it) { const symbols::ObjPath& objPath = it->first; LC_LOG_DEV("Patching functions for file %s", objPath.c_str()); LC_LOG_INDENT_DEV; const coff::CoffDB* coffDb = m_coffCache->Lookup(objPath); if (!coffDb) { LC_ERROR_USER("Could not find COFF database for file %s", objPath.c_str()); continue; } const std::wstring& wideObjPath = string::ToWideString(objPath); const symbols::Compiland* compiland = it->second; const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles); for (size_t i = 0u; i < coffDb->symbols.size(); ++i) { const coff::Symbol* symbol = coffDb->symbols[i]; if (!coff::IsFunctionSymbol(symbol->type)) { continue; } ++functionsCount; const ImmutableString& functionName = symbols::TransformAnonymousNamespacePattern(coff::GetSymbolName(coffDb, symbol), compilandUniqueId); if (symbols::IsExceptionRelatedSymbol(functionName)) { LC_LOG_DEV("Ignoring exception-related function %s", functionName.c_str()); continue; } const symbols::Symbol* patchSymbol = symbols::FindSymbolByName(patch_symbolDB, functionName); if (!patchSymbol) { LC_WARNING_DEV("Cannot find function %s in patch, possibly stripped by linker", functionName.c_str()); continue; } const ModuleCache::FindSymbolData& originalData = m_moduleCache->FindSymbolByName(token, functionName); if (!originalData.symbol) { LC_LOG_DEV("Ignoring new function %s", functionName.c_str()); continue; } // if the original function to be patched did not come from a compiland, it cannot possibly have changed and // therefore can be ignored. const symbols::Contribution* originalContribution = symbols::FindContributionByRVA(originalData.data->contributionDb, originalData.symbol->rva); if (originalContribution) { const ImmutableString& compilandName = symbols::GetContributionCompilandName(originalData.data->contributionDb, originalContribution); const symbols::Compiland* originalCompiland = symbols::FindCompiland(originalData.data->compilandDb, compilandName); if (!originalCompiland) { LC_LOG_DEV("Ignoring function %s originally contributed from lib compiland %s", functionName.c_str(), compilandName.c_str()); continue; } } const size_t moduleProcessCount = originalData.data->processes.size(); for (size_t p = 0u; p < moduleProcessCount; ++p) { ++functionsPatchedCount; const ModuleCache::ProcessData& hookProcessData = originalData.data->processes[p]; const Process::Id pid = hookProcessData.processId; void* moduleBase = hookProcessData.moduleBase; Process::Handle processHandle = hookProcessData.processHandle; char* originalAddress = pointer::Offset<char*>(moduleBase, originalData.symbol->rva); char* patchAddress = pointer::Offset<char*>(loadedPatches[p], patchSymbol->rva); types::unordered_set<const void*>& patchedAddresses = m_patchedAddressesPerProcess[pid]; const functions::Record& record = functions::PatchFunction(originalAddress, patchAddress, originalData.symbol->rva, patchSymbol->rva, originalData.data->thunkDb, originalContribution, processHandle, moduleBase, originalData.data->index, patchedAddresses, processThreadIPs[p], pid, functionName.c_str()); // BEGIN EPIC MOD if (!forceBackwards && functions::IsValidRecord(record)) { compiledModulePatch->RegisterFunctionPatch(record); } // END EPIC MOD } } } } // resume the main processes again for (size_t p = 0u; p < processCount; ++p) { const PerProcessData& data = processData[p]; Process::Resume(data.liveProcess->GetProcessHandle()); } // BEGIN EPIC MOD };
4532 Если (!enableReinstancingFlow)
4534   Вызывает patchFunctions(enableReinstancingFlow)
4541 Если (updateType != LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
4543   Объявляет — const ModuleCache::FindHookData& hookData = m_moduleCache->FindHooksInSectionBackwards(ModuleCache::SEARCH_ALL_MODULES, ImmutableString(LPP_POSTPATCH_SECTION));
4544   Если ((hookData.firstRva != 0u) && (hookData.lastRva != 0u))
4546     Объявляет — const size_t count = hookData.data->processes.size();
4547     Цикл — for (size_t p = 0u; p < count; ++p)
4549       Объявляет — const Process::Id pid = hookData.data->processes[p].processId;
4550       Объявляет — void* moduleBase = hookData.data->processes[p].moduleBase;
4551       Объявляет — const DuplexPipe* pipe = hookData.data->processes[p].pipe;
4553       Вызывает LC_LOG_USER("Calling post-patch hooks (PID: %d)", +pid)
4554       Вызывает pipe->SendCommandAndWaitForAck(MakeCallHooksCommand(hook::Type::POSTPATCH, moduleBase, hookData), nullptr, 0u)
4557     Вызывает compiledModulePatch->RegisterPostPatchHooks(hookData.data->index, hookData.firstRva, hookData.lastRva)
4564 Если (enableReinstancingFlow)
4566   Если (updateType != LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
4568     Цикл — for (size_t p = 0u; p < processCount; ++p)
4570       Объявляет — const PerProcessData& data = processData[p];
4571       Вызывает data.liveProcess->GetPipe()->SendCommandAndWaitForAck(commands::TriggerReload{}, nullptr, 0u)
4576   Вызывает patchRelocationsPreEntryPoint(false)
4577   Вызывает patchRelocations(false)
4578   Вызывает patchFunctions(false)
4583 Если (updateType != LiveModule::UpdateType::NO_CLIENT_COMMUNICATION)
4585   Цикл — for (size_t p = 0u; p < processCount; ++p)
4587     Объявляет — const PerProcessData& data = processData[p];
4588     Вызывает data.liveProcess->GetPipe()->SendCommandAndWaitForAck(commands::LeaveSyncPoint {}, nullptr, 0u)
4593 Вызывает m_modifiedFiles.clear()
4594 Вызывает m_compiledCompilands.clear()
4596 Вызывает LC_SUCCESS_USER("Patch creation for module %S successful (%.3fs)", m_moduleName.c_str(), updateScope.ReadSeconds())
4599 Если (processCount > 1u)
4601   Цикл — for (size_t p = 0u; p < processCount; ++p)
4603     Объявляет — const PerProcessData& data = processData[p];
4604     Вызывает LC_SUCCESS_USER("Patched process %S (PID: %d)", data.modulePath.c_str(), data.liveProcess->GetProcessId())
4608 Вызывает CallCompileSuccessHooks(m_moduleCache, updateType)
4610 Возвращает ErrorType::SUCCESS
```

<a id="sym-993727"></a>

## LiveModule::Update::ModifiedFile::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1525 · prototype

```
LiveModule::Update::ModifiedFile::LC_DISABLE_ASSIGNMENT(ModifiedFile)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993728"></a>

## LiveModule::Update::__anonb7ab426f0b02

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1595 · function

```
LiveModule::Update::__anonb7ab426f0b02()
```

Лямбда AST · строки 1595–1602

```
1594 Захват лямбды — [fileIndex, amalgamatedObjPath, compiland]
1596 Объявляет — const std::wstring& wideObjPath = string::ToWideString(amalgamatedObjPath);
1597 Объявляет — coff::ObjFile* objFile = coff::OpenObj(wideObjPath.c_str());
1598 Объявляет — coff::CoffDB* database = coff::GatherDatabase(objFile, compiland->uniqueId);
1599 Вызывает coff::CloseObj(objFile)
1601 Возвращает GatherResult { fileIndex, database }
```

<a id="sym-993729"></a>

## LiveModule::Update::__anonb7ab426f0c02

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1691 · function

```
LiveModule::Update::__anonb7ab426f0c02()
```

Лямбда AST · строки 1691–1695

```
1690 Захват лямбды — [i, moduleCache, objPath, compiland, processData, processCount, updateType]
1692 Объявляет — telemetry::Scope compileScope("Compile");
1693 Объявляет — const CompileResult& result = Compile(moduleCache, objPath, compiland, processData, processCount, 0u, updateType);
1694 Возвращает LocalCompileResult{ i, compileScope.ReadSeconds(), result }
```

<a id="sym-993730"></a>

## LiveModule::Update::__anonb7ab426f0d02

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1771 · function

```
LiveModule::Update::__anonb7ab426f0d02()
```

Лямбда AST · строки 1771–1776

```
1770 Захват лямбды — [i, moduleCache, objPath, compiland, processData, processCount, updateType]
1772 Объявляет — telemetry::Scope compileScope("Compile");
1774 Объявляет — const CompileResult& result = Compile(moduleCache, objPath, compiland, processData, processCount, 0u, updateType);
1775 Возвращает LocalCompileResult{ i, compileScope.ReadSeconds(), result }
```

<a id="sym-993731"></a>

## LiveModule::Update::__anonb7ab426f0e02

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1890 · function

```
LiveModule::Update::__anonb7ab426f0e02()
```

Лямбда AST · строки 1890–1895

```
1889 Захват лямбды — [fileIndex, moduleCache, objPath, compiland, processData, processCount, updateType]
1891 Объявляет — telemetry::Scope compileScope("Compile");
1893 Объявляет — const CompileResult& result = Compile(moduleCache, objPath, compiland, processData, processCount, 0u, updateType);
1894 Возвращает LocalCompileResult{ fileIndex, compileScope.ReadSeconds(), result }
```

<a id="sym-993732"></a>

## LiveModule::Update::__anonb7ab426f0f02

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 1910 · function

```
LiveModule::Update::__anonb7ab426f0f02()
```

Лямбда AST · строки 1910–1915

```
1909 Захват лямбды — [fileIndex, moduleCache, objPath, compiland, processData, processCount, updateType]
1911 Объявляет — telemetry::Scope compileScope("Compile");
1913 Объявляет — const CompileResult& result = Compile(moduleCache, objPath, compiland, processData, processCount, CompileFlags::SERIALIZE_PDB_ACCESS, updateType);
1914 Возвращает LocalCompileResult{ fileIndex, compileScope.ReadSeconds(), result }
```

<a id="sym-993733"></a>

## LiveModule::Update::__anonb7ab426f1002

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 2035 · function

```
LiveModule::Update::__anonb7ab426f1002( const symbols::ObjPath& objPath, const symbols::Compiland* compiland, uint32_t compilandUniqueId, const types::StringMap<ImmutableString>& pchSymbolToCompilandName, types::StringMap<CompilandInfo>& externalSymbols, types::StringSet& neededCompilands )
```

Лямбда AST · строки 2035–2086

```
2030 Захват лямбды — [&]
2036 Объявляет — coff::ObjFile* coffFile = coff::OpenObj(string::ToWideString(objPath).c_str());
2037 Если (coffFile && coffFile->memoryFile)
2039   Объявляет — coff::ExternalSymbolDB* externalSymbolDb = coff::GatherExternalSymbolDatabase(coffFile, compilandUniqueId);
2040   Объявляет — types::vector<std::string> linkerDirectives = coff::ExtractLinkerDirectives(coffFile);
2041   Вызывает coff::CloseObj(coffFile)
2043   Если (externalSymbolDb)
2045     Вызывает LC_LOG_DEV("Updated external symbols for compiland %s", objPath.c_str())
2047     Объявляет — const size_t symbolCount = externalSymbolDb->symbols.size();
2048     Цикл — for (size_t i = 0u; i < symbolCount; ++i)
2050       Объявляет — const ImmutableString& symbolName = externalSymbolDb->symbols[i];
2051       Вызывает externalSymbols.emplace(symbolName, CompilandInfo { objPath, compiland })
2054     Вызывает coff::DestroyDatabase(externalSymbolDb)
2056   Иначе
2058     Вызывает LC_ERROR_DEV("External symbol database for COFF %s is invalid", objPath.c_str())
2063   Цикл — for (size_t i = 0u; i < linkerDirectives.size(); ++i)
2065     Объявляет — const std::string& directive = linkerDirectives[i];
2068     Объявляет — const std::string& upperCaseDirective = string::ToUpper(directive);
2069     Если (string::Contains(upperCaseDirective.c_str(), "INCLUDE:"))
2071       Объявляет — const std::size_t colonPos = directive.find(':');
2072       Объявляет — const std::string symbolName(directive.c_str() + colonPos + 1u, directive.c_str() + directive.length());
2075       Объявляет — const auto compilandIt = pchSymbolToCompilandName.find(ImmutableString(symbolName.c_str()));
2076       Если (compilandIt != pchSymbolToCompilandName.end())
2079         Объявляет — const symbols::ObjPath& pchObjPath = compilandIt->second;
2080         Вызывает LC_LOG_DEV("%s requires precompiled header %s", objPath.c_str(), pchObjPath.c_str())
2081         Вызывает neededCompilands.emplace(pchObjPath)
```

<a id="sym-993734"></a>

## LiveModule::Update::__anonb7ab426f1102

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 2214 · function

```
LiveModule::Update::__anonb7ab426f1102()
```

Лямбда AST · строки 2214–2236

```
2213 Захват лямбды — [this, objPath, &modifiedOrNewObjFiles]
2215 Объявляет — const symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
2216 Объявляет — const std::wstring& wideObjPath = string::ToWideString(objPath);
2217 Объявляет — const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles);
2219 Вызывает LC_LOG_DEV("Need %s for the first time, updating COFF cache", objPath.c_str())
2221 Объявляет — coff::ObjFile* objFile = coff::OpenObj(wideObjPath.c_str());
2222 Если (objFile && objFile->memoryFile)
2226   Объявляет — coff::CoffDB* database = coff::GatherDatabase(objFile, compilandUniqueId);
2227   Если (database)
2229     Вызывает m_coffCache->Update(objPath, database)
2232   Вызывает coff::CloseObj(objFile)
2235 Возвращает true
```

<a id="sym-993735"></a>

## LiveModule::Update::__anonb7ab426f1202

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 3450 · function

```
LiveModule::Update::__anonb7ab426f1202()
```

Лямбда AST · строки 3450–3452

```
3449 Захват лямбды — [patchSymbolProvider]
3451 Возвращает symbols::GatherSymbols(patchSymbolProvider)
```

<a id="sym-993736"></a>

## LiveModule::Update::__anonb7ab426f1302

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 3457 · function

```
LiveModule::Update::__anonb7ab426f1302()
```

Лямбда AST · строки 3457–3467

```
3456 Захват лямбды — [exePath]
3458 Объявляет — symbols::Provider* localProvider = symbols::OpenEXE(Filesystem::Devirtualize(exePath).c_str(), symbols::OpenOptions::NONE);
3459 Объявляет — symbols::DiaCompilandDB* localDiaCompilandDb = symbols::GatherDiaCompilands(localProvider);
3461 Объявляет — auto db = symbols::GatherContributions(localProvider);
3463 Вызывает symbols::DestroyDiaCompilandDB(localDiaCompilandDb)
3464 Вызывает symbols::Close(localProvider)
3466 Возвращает db
```

<a id="sym-993737"></a>

## LiveModule::Update::__anonb7ab426f1402

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 3475 · function

```
LiveModule::Update::__anonb7ab426f1402()
```

Лямбда AST · строки 3475–3505

```
3474 Захват лямбды — [this, exePath]
3476 Объявляет — symbols::Provider* localProvider = symbols::OpenEXE(Filesystem::Devirtualize(exePath).c_str(), symbols::OpenOptions::NONE);
3477 Объявляет — symbols::DiaCompilandDB* localDiaCompilandDb = symbols::GatherDiaCompilands(localProvider);
3479 Объявляет — uint32_t options = 0u;
3480 Если (appSettings::g_enableDevLogCompilands->GetValue())
3482   Обновляет options операцией |= с symbols::CompilandOptions::GENERATE_LOGS
3484 Если (appSettings::g_compilerForcePchPdbs->GetValue())
3486   Обновляет options операцией |= с symbols::CompilandOptions::FORCE_PCH_PDBS
3490 Если (m_runMode == RunMode::EXTERNAL_BUILD_SYSTEM)
3492   Обновляет options операцией |= с symbols::CompilandOptions::TRACK_OBJ_ONLY
3499 Объявляет — symbols::CompilandDB* db = symbols::GatherCompilands(localProvider, localDiaCompilandDb, GetAmalgamatedSplitThreshold(), options);
3501 Вызывает symbols::DestroyDiaCompilandDB(localDiaCompilandDb)
3502 Вызывает symbols::Close(localProvider)
3504 Возвращает db
```

<a id="sym-993738"></a>

## LiveModule::Update::__anonb7ab426f1502

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 3510 · function

```
LiveModule::Update::__anonb7ab426f1502()
```

Лямбда AST · строки 3510–3512

```
3509 Захват лямбды — [patch_linkerSymbol]
3511 Возвращает symbols::GatherThunks(patch_linkerSymbol)
```

<a id="sym-993739"></a>

## LiveModule::Update::__anonb7ab426f1602

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 3517 · function

```
LiveModule::Update::__anonb7ab426f1602()
```

Лямбда AST · строки 3517–3519

```
3516 Захват лямбды — [patch_linkerSymbol]
3518 Возвращает symbols::GatherImageSections(patch_linkerSymbol)
```

<a id="sym-993740"></a>

## LiveModule::Update::__anonb7ab426f1702

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 3778 · function

```
LiveModule::Update::__anonb7ab426f1702(bool forceBackwards)
```

Лямбда AST · строки 3778–3899

```
3777 Захват лямбды — [&]
3780 Вызывает LC_LOG_DEV("Patching relocations before calling entry point")
3790 Объявляет — telemetry::Scope patchingRelocationsScope("Patching relocations");
3792 Объявляет — uint32_t relocationsHandledCount = 0u;
3793 Объявляет — size_t relocationsCount = 0u;
3795 Цикл — for (auto it = patch_compilandDB->compilands.begin(); it != patch_compilandDB->compilands.end(); ++it)
3797   Объявляет — const symbols::ObjPath& objPath = it->first;
3799   Вызывает LC_LOG_DEV("Patching relocations for file %s", objPath.c_str())
3800   Операция — LC_LOG_INDENT_DEV
3802   Объявляет — const coff::CoffDB* coffDb = m_coffCache->Lookup(objPath);
3803   Если (!coffDb)
3805     Вызывает LC_ERROR_USER("Could not find COFF database for file %s", objPath.c_str())
3806     Переходит к следующей итерации — continue;
3809   Объявляет — const std::wstring wideObjPath = string::ToWideString(objPath);
3813   Объявляет — symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
3814   Объявляет — const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles);
3816   Объявляет — const types::StringSet& strippedSymbols = strippedSymbolsPerCompiland[objPath];
3817   Объявляет — const types::StringSet& forceStrippedSymbols = forceStrippedSymbolsPerCompiland[objPath];
3819   Объявляет — const size_t symbolCount = coffDb->symbols.size();
3820   Цикл — for (size_t i = 0u; i < symbolCount; ++i)
3822     Объявляет — const coff::Symbol* symbol = coffDb->symbols[i];
3823     Обновляет relocationsCount операцией += с symbol->relocations.size()
3827     Объявляет — const ImmutableString& symbolName = symbols::TransformAnonymousNamespacePattern(coff::GetSymbolName(coffDb, symbol), compilandUniqueId);
3828     Объявляет — const symbols::Symbol* realSymbol = symbols::FindSymbolByName(patch_symbolDB, symbolName);
3829     Если (!realSymbol)
3834       Переходит к следующей итерации — continue;
3842     Объявляет — const symbols::Contribution* originalContribution = symbols::FindContributionByRVA(patch_contributionDB, realSymbol->rva);
3843     Если (originalContribution)
3845       Объявляет — const ImmutableString& compilandName = symbols::GetContributionCompilandName(patch_contributionDB, originalContribution);
3846       Если (compilandName != objPath)
3848         Вызывает LC_LOG_DEV("Ignoring relocations for symbol %s in file %s (original compiland: %s)", symbolName.c_str(), objPath.c_str(), compilandName.c_str())
3850         Переходит к следующей итерации — continue;
3854     Объявляет — const size_t relocationCount = symbol->relocations.size();
3855     Цикл — for (size_t j = 0u; j < relocationCount; ++j)
3857       Объявляет — const coff::Relocation* relocation = symbol->relocations[j];
3858       Если (relocation->dstIsSection)
3861         Переходит к следующей итерации — continue;
3865       Если (relocation->dstSectionIndex >= 0)
3867         Объявляет — const uint32_t index = static_cast<uint32_t>(relocation->dstSectionIndex);
3868         Объявляет — const coff::Section& section = coffDb->sections[index];
3869         Если (coff::IsMSVCJustMyCodeSection(section.name.c_str()))
3871           Вызывает LC_LOG_DEV("Ignoring relocation to symbol in section %s", section.name.c_str())
3872           Переходит к следующей итерации — continue;
3876       Объявляет — ImmutableString dstSymbolName = symbols::TransformAnonymousNamespacePattern(GetRelocationDstSymbolName(coffDb, relocation), compilandUniqueId);
3877       Объявляет — const bool refersToDataSymbol = !coff::IsFunctionSymbol(coff::GetRelocationDstSymbolType(relocation));
3878       Объявляет — const bool refersToStrippedSymbol = (strippedSymbols.find(dstSymbolName) != strippedSymbols.end());
3879       Если (refersToDataSymbol || refersToStrippedSymbol)
3882         Объявляет — const relocations::Record& relocationRecord = relocations::PatchRelocation(relocation, coffDb, forceStrippedSymbols, m_moduleCache, symbolName, dstSymbolName, realSymbol, token, &loadedPatches[0], forceBackwards);
3883         Если (!forceBackwards && relocations::IsValidRecord(relocationRecord))
3885           Вызывает compiledModulePatch->RegisterPreEntryPointRelocation(relocationRecord)
3889         Операция — ++relocationsHandledCount
3895 Вызывает LC_LOG_TELEMETRY("Handled %d of %d relocations in %.3fms (avg: %.3fus)", relocationsHandledCount, relocationsCount, patchingRelocationsScope.ReadMilliSeconds(), (patchingRelocationsScope.ReadMicroSeconds() / relocationsHandledCount))
```

<a id="sym-993741"></a>

## LiveModule::Update::__anonb7ab426f1802

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4261 · function

```
LiveModule::Update::__anonb7ab426f1802(bool forceBackwards)
```

Лямбда AST · строки 4261–4381

```
4260 Захват лямбды — [&]
4265 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Patching remaining relocations...")
4268 Объявляет — telemetry::Scope patchingRelocationsScope("Patching remaining relocations");
4270 Объявляет — uint32_t relocationsHandledCount = 0u;
4271 Объявляет — size_t relocationsCount = 0u;
4273 Вызывает LC_LOG_DEV("Patching relocations after calling entry point")
4275 Цикл — for (auto it = patch_compilandDB->compilands.begin(); it != patch_compilandDB->compilands.end(); ++it)
4277   Объявляет — const symbols::ObjPath& objPath = it->first;
4279   Вызывает LC_LOG_DEV("Patching relocations for file %s", objPath.c_str())
4280   Операция — LC_LOG_INDENT_DEV
4282   Объявляет — const coff::CoffDB* coffDb = m_coffCache->Lookup(objPath);
4283   Если (!coffDb)
4285     Вызывает LC_ERROR_USER("Could not find COFF database for file %s", objPath.c_str())
4286     Переходит к следующей итерации — continue;
4289   Объявляет — const std::wstring wideObjPath = string::ToWideString(objPath);
4293   Объявляет — symbols::Compiland* compiland = symbols::FindCompiland(m_compilandDB, objPath);
4294   Объявляет — const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles);
4296   Объявляет — const types::StringSet& strippedSymbols = strippedSymbolsPerCompiland[objPath];
4297   Объявляет — const types::StringSet& forceStrippedSymbols = forceStrippedSymbolsPerCompiland[objPath];
4299   Объявляет — const size_t symbolCount = coffDb->symbols.size();
4300   Цикл — for (size_t i = 0u; i < symbolCount; ++i)
4302     Объявляет — const coff::Symbol* symbol = coffDb->symbols[i];
4303     Обновляет relocationsCount операцией += с symbol->relocations.size()
4307     Объявляет — const ImmutableString& symbolName = coff::GetSymbolName(coffDb, symbol);
4308     Объявляет — const symbols::Symbol* realSymbol = symbols::FindSymbolByName(patch_symbolDB, symbolName);
4309     Если (!realSymbol)
4314       Переходит к следующей итерации — continue;
4322     Объявляет — const symbols::Contribution* originalContribution = symbols::FindContributionByRVA(patch_contributionDB, realSymbol->rva);
4323     Если (originalContribution)
4325       Объявляет — const ImmutableString& compilandName = symbols::GetContributionCompilandName(patch_contributionDB, originalContribution);
4326       Если (compilandName != objPath)
4328         Вызывает LC_LOG_DEV("Ignoring relocations for symbol %s in file %s (original compiland: %s)", symbolName.c_str(), objPath.c_str(), compilandName.c_str())
4330         Переходит к следующей итерации — continue;
4334     Объявляет — const size_t relocationCount = symbol->relocations.size();
4335     Цикл — for (size_t j = 0u; j < relocationCount; ++j)
4337       Объявляет — const coff::Relocation* relocation = symbol->relocations[j];
4338       Если (relocation->dstIsSection)
4341         Переходит к следующей итерации — continue;
4345       Если (relocation->dstSectionIndex >= 0)
4347         Объявляет — const uint32_t index = static_cast<uint32_t>(relocation->dstSectionIndex);
4348         Объявляет — const coff::Section& section = coffDb->sections[index];
4349         Если (coff::IsMSVCJustMyCodeSection(section.name.c_str()))
4351           Вызывает LC_LOG_DEV("Ignoring relocation to symbol in section %s", section.name.c_str())
4352           Переходит к следующей итерации — continue;
4356       Объявляет — ImmutableString dstSymbolName = symbols::TransformAnonymousNamespacePattern(GetRelocationDstSymbolName(coffDb, relocation), compilandUniqueId);
4359       Объявляет — const bool refersToFunctionSymbol = coff::IsFunctionSymbol(coff::GetRelocationDstSymbolType(relocation));
4360       Объявляет — const bool refersToStrippedSymbol = (strippedSymbols.find(dstSymbolName) != strippedSymbols.end());
4361       Если (refersToFunctionSymbol && !refersToStrippedSymbol)
4364         Объявляет — const relocations::Record& relocationRecord = relocations::PatchRelocation(relocation, coffDb, forceStrippedSymbols, m_moduleCache, symbolName, dstSymbolName, realSymbol, token, &loadedPatches[0], forceBackwards);
4365         Если (!forceBackwards && relocations::IsValidRecord(relocationRecord))
4367           Вызывает compiledModulePatch->RegisterPostEntryPointRelocation(relocationRecord)
4371         Операция — ++relocationsHandledCount
4377 Вызывает LC_LOG_TELEMETRY("Handled %d of %d remaining relocations in %.3fms (avg: %.3fus)", relocationsHandledCount, relocationsCount, patchingRelocationsScope.ReadMilliSeconds(), (patchingRelocationsScope.ReadMicroSeconds() / relocationsHandledCount))
```

<a id="sym-993742"></a>

## LiveModule::Update::__anonb7ab426f1902

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4391 · function

```
LiveModule::Update::__anonb7ab426f1902(bool forceBackwards)
```

Лямбда AST · строки 4391–4528

```
4389 Захват лямбды — [&]
4394 Вызывает GLiveCodingServer->GetStatusChangeDelegate().ExecuteIfBound(L"Patching functions...")
4398 Цикл — for (size_t p = 0u; p < processCount; ++p)
4400   Объявляет — const PerProcessData& data = processData[p];
4401   Вызывает Process::Suspend(data.liveProcess->GetProcessHandle())
4411 Объявляет — telemetry::Scope patchingFunctionsScope("Patching functions");
4414 Операция — typedef types::vector<const void*> PerProcessThreadIPs;
4415 Объявляет — types::vector<PerProcessThreadIPs> processThreadIPs;
4416 Вызывает processThreadIPs.reserve(processCount)
4417 Цикл — for (size_t p = 0u; p < processCount; ++p)
4419   Объявляет — const PerProcessData& data = processData[p];
4420   Вызывает processThreadIPs.emplace_back(EnumerateInstructionPointers(data.liveProcess->GetProcessId()))
4423 Объявляет — uint32_t functionsPatchedCount = 0u;
4424 Объявляет — size_t functionsCount = 0u;
4428 Цикл — for (auto it = patch_compilandDB->compilands.begin(); it != patch_compilandDB->compilands.end(); ++it)
4430   Объявляет — const symbols::ObjPath& objPath = it->first;
4432   Вызывает LC_LOG_DEV("Patching functions for file %s", objPath.c_str())
4433   Операция — LC_LOG_INDENT_DEV
4435   Объявляет — const coff::CoffDB* coffDb = m_coffCache->Lookup(objPath);
4436   Если (!coffDb)
4438     Вызывает LC_ERROR_USER("Could not find COFF database for file %s", objPath.c_str())
4439     Переходит к следующей итерации — continue;
4442   Объявляет — const std::wstring& wideObjPath = string::ToWideString(objPath);
4443   Объявляет — const symbols::Compiland* compiland = it->second;
4444   Объявляет — const uint32_t compilandUniqueId = symbols::GetCompilandId(compiland, wideObjPath.c_str(), modifiedOrNewObjFiles);
4446   Цикл — for (size_t i = 0u; i < coffDb->symbols.size(); ++i)
4448     Объявляет — const coff::Symbol* symbol = coffDb->symbols[i];
4449     Если (!coff::IsFunctionSymbol(symbol->type))
4451       Переходит к следующей итерации — continue;
4454     Операция — ++functionsCount
4456     Объявляет — const ImmutableString& functionName = symbols::TransformAnonymousNamespacePattern(coff::GetSymbolName(coffDb, symbol), compilandUniqueId);
4457     Если (symbols::IsExceptionRelatedSymbol(functionName))
4459       Вызывает LC_LOG_DEV("Ignoring exception-related function %s", functionName.c_str())
4460       Переходит к следующей итерации — continue;
4463     Объявляет — const symbols::Symbol* patchSymbol = symbols::FindSymbolByName(patch_symbolDB, functionName);
4464     Если (!patchSymbol)
4466       Вызывает LC_WARNING_DEV("Cannot find function %s in patch, possibly stripped by linker", functionName.c_str())
4467       Переходит к следующей итерации — continue;
4470     Объявляет — const ModuleCache::FindSymbolData& originalData = m_moduleCache->FindSymbolByName(token, functionName);
4471     Если (!originalData.symbol)
4473       Вызывает LC_LOG_DEV("Ignoring new function %s", functionName.c_str())
4474       Переходит к следующей итерации — continue;
4479     Объявляет — const symbols::Contribution* originalContribution = symbols::FindContributionByRVA(originalData.data->contributionDb, originalData.symbol->rva);
4480     Если (originalContribution)
4482       Объявляет — const ImmutableString& compilandName = symbols::GetContributionCompilandName(originalData.data->contributionDb, originalContribution);
4483       Объявляет — const symbols::Compiland* originalCompiland = symbols::FindCompiland(originalData.data->compilandDb, compilandName);
4484       Если (!originalCompiland)
4486         Вызывает LC_LOG_DEV("Ignoring function %s originally contributed from lib compiland %s", functionName.c_str(), compilandName.c_str())
4487         Переходит к следующей итерации — continue;
4491     Объявляет — const size_t moduleProcessCount = originalData.data->processes.size();
4492     Цикл — for (size_t p = 0u; p < moduleProcessCount; ++p)
4494       Операция — ++functionsPatchedCount
4496       Объявляет — const ModuleCache::ProcessData& hookProcessData = originalData.data->processes[p];
4498       Объявляет — const Process::Id pid = hookProcessData.processId;
4499       Объявляет — void* moduleBase = hookProcessData.moduleBase;
4500       Объявляет — Process::Handle processHandle = hookProcessData.processHandle;
4502       Объявляет — char* originalAddress = pointer::Offset<char*>(moduleBase, originalData.symbol->rva);
4503       Объявляет — char* patchAddress = pointer::Offset<char*>(loadedPatches[p], patchSymbol->rva);
4504       Объявляет — types::unordered_set<const void*>& patchedAddresses = m_patchedAddressesPerProcess[pid];
4506       Объявляет — const functions::Record& record = functions::PatchFunction(originalAddress, patchAddress, originalData.symbol->rva, patchSymbol->rva, originalData.data->thunkDb, originalContribution, processHandle, moduleBase, originalData.data->index, patchedAddresses, processThreadIPs[p], pid, functionName.c_str());
4511       Если (!forceBackwards && functions::IsValidRecord(record))
4513         Вызывает compiledModulePatch->RegisterFunctionPatch(record)
4522 Цикл — for (size_t p = 0u; p < processCount; ++p)
4524   Объявляет — const PerProcessData& data = processData[p];
4525   Вызывает Process::Resume(data.liveProcess->GetProcessHandle())
```

<a id="sym-993743"></a>

## LiveModule::InstallCompiledPatches

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4614 · function

```
bool LiveModule::InstallCompiledPatches(LiveProcess * liveProcess,void * originalModuleBase)
```

AST с фрагментами · строки 4614–4847

```
4616 Если (!appSettings::g_installCompiledPatchesMultiProcess->GetValue())
4619   Возвращает true
4622 Если (m_compiledModulePatches.size() == 0u)
4625   Возвращает true
4628 Вызывает LC_LOG_DEV("LiveModule InstallCompiledPatches: %S", m_moduleName.c_str())
4630 Объявляет — telemetry::Scope wholeScope("Installing patches");
4632 Объявляет — Process::Handle processHandle = liveProcess->GetProcessHandle();
4633 Объявляет — const Process::Id processId = liveProcess->GetProcessId();
4634 Объявляет — const DuplexPipe* pipe = liveProcess->GetPipe();
4637 Ветка препроцессора — #if LC_64_BIT
4639   Вызывает liveProcess->FreeVirtualMemoryPages(originalModuleBase)
4643 Перебор — for (auto modulePatch : m_compiledModulePatches)
4645   Объявляет — const std::wstring& originalExePath = modulePatch->GetExePath();
4647   Вызывает LC_LOG_USER("Installing patch %S (PID: %d)", originalExePath.c_str(), +processId)
4651   Объявляет — std::wstring exePath = originalExePath;
4653   Записывает в exePath значение string::Replace(exePath, L".exe", std::wstring(L"_PID_") + std::to_wstring(+processId) + L".exe")
4654   Вызывает Filesystem::Copy(originalExePath.c_str(), exePath.c_str())
4657   Объявляет — const size_t token = modulePatch->GetToken();
4658   Объявляет — const ModulePatch::Data& patchData = modulePatch->GetData();
4663   Объявляет — executable::Image* image = executable::OpenImage(exePath.c_str(), Filesystem::OpenMode::READ);
4664   Если (!image)
4666     Вызывает LC_ERROR_USER("Cannot load patch executable %S", exePath.c_str())
4667     Возвращает false
4670   Объявляет — const uint32_t entryPointRva = executable::GetEntryPointRva(image);
4671   Объявляет — const uint32_t patchImageSize = executable::GetSize(image);
4672   Вызывает executable::CloseImage(image)
4675   Вызывает LC_LOG_DEV("Loading code into process")
4677   Объявляет — types::vector<void*> loadedPatches;
4679   Объявляет — commands::LoadPatch cmd = {};
4680   Вызывает wcscpy_s(cmd.path, exePath.c_str())
4682   Ветка препроцессора — #if LC_64_BIT
4686     Вызывает LC_LOG_DEV("Scanning memory for suitable patch location (PID: %d)", +processId)
4689     Вызывает Process::Suspend(processHandle)
4691     Объявляет — const executable::PreferredBase preferredImageBase = FindPreferredImageBase(patchImageSize, processId, processHandle, originalModuleBase);
4694     Объявляет — executable::Image* rebasedImage = executable::OpenImage(exePath.c_str(), Filesystem::OpenMode::READ_WRITE);
4695     Вызывает LC_LOG_DEV("Rebasing patch executable to image base 0x%" PRIX64 " (PID: %d)", preferredImageBase, +processId)
4696     Вызывает executable::RebaseImage(rebasedImage, preferredImageBase)
4697     Вызывает executable::CloseImage(rebasedImage)
4703     Вызывает Process::Resume(processHandle)
4706   Вызывает pipe->SendCommandAndWaitForAck(cmd, nullptr, 0u)
4709   Объявляет — CommandMap commandMap;
4710   Вызывает commandMap.RegisterAction<actions::LoadPatchInfo>()
4711   Вызывает commandMap.HandleCommands(pipe, &loadedPatches)
4714   Объявляет — void* moduleBase = loadedPatches[0];
4715   Объявляет — const bool patchesLoadedSuccessfully = CheckPatchAddressValidity(originalModuleBase, moduleBase, processHandle);
4716   Если (!patchesLoadedSuccessfully)
4718     Вызывает LC_ERROR_USER("Patch could not be activated.")
4720     Вызывает pipe->SendCommandAndWaitForAck(commands::UnloadPatch { static_cast<HMODULE>(moduleBase) }, nullptr, 0u)
4721     Возвращает false
4726   Вызывает pipe->SendCommandAndWaitForAck(commands::EnterSyncPoint {}, nullptr, 0u)
4730   Вызывает m_moduleCache->RegisterProcess(token, liveProcess, moduleBase)
4732   Объявляет — types::vector<void*> processModuleBases = m_moduleCache->GatherModuleBases(processId);
4735   Вызывает LC_LOG_DEV("Calling pre-patch hooks")
4737   Объявляет — void* hookModule = processModuleBases[patchData.prePatchHookModuleIndex];
4738   Вызывает pipe->SendCommandAndWaitForAck(MakeCallHooksCommand(hook::Type::PREPATCH, hookModule, patchData.firstPrePatchHook, patchData.lastPrePatchHook), nullptr, 0u)
4742   Вызывает LC_LOG_DEV("Patching relocations before calling entry point")
4743   Перебор — for (auto record : patchData.preEntryPointRelocations)
4745     Вызывает relocations::PatchRelocation(record, processHandle, &processModuleBases[0], moduleBase)
4749   Вызывает LC_LOG_DEV("Patching dynamic initializers")
4750   Перебор — for (auto rva : patchData.patchedInitializers)
4752     Вызывает LC_LOG_DEV("Patching dynamic initializer symbol at RVA 0x%X (PID: %d)", rva, +processId)
4754     Объявляет — void* initializerAddress = pointer::Offset<void*>(moduleBase, rva);
4755     Вызывает Process::WriteProcessMemory(processHandle, initializerAddress, nullptr)
4759   Вызывает LC_LOG_DEV("Patching security cookie")
4760   Вызывает PatchSecurityCookie(originalModuleBase, moduleBase, patchData.originalCookieRva, patchData.patchCookieRva, processHandle)
4762   Если (appSettings::g_ue4EnableNatVisSupport->GetValue())
4764     Вызывает LC_LOG_DEV("Patching symbols for UE4 NatVis visualizers")
4765     Вызывает PatchUE4NatVisSymbols(originalModuleBase, moduleBase, patchData.originalUe4NameTableRva, patchData.patchUe4NameTableRva, processHandle)
4766     Вызывает PatchUE4NatVisSymbols(originalModuleBase, moduleBase, patchData.originalUe4ObjectArrayRva, patchData.patchUe4ObjectArrayRva, processHandle)
4773   Если (patchData.dllMainRva != 0u)
4775     Вызывает PatchDllMain(moduleBase, patchData.dllMainRva, processHandle)
4778   Вызывает LC_LOG_DEV("Restoring original entry point")
4783   Объявляет — ExecutablePatcher executablePatcher(patchData.entryPointCode);
4784   Вызывает executablePatcher.RestoreEntryPoint(processHandle, moduleBase, entryPointRva)
4786   Вызывает LC_LOG_DEV("Calling original entry point")
4788   Вызывает pipe->SendCommandAndWaitForAck(commands::CallEntryPoint { moduleBase, entryPointRva }, nullptr, 0u)
4790   Вызывает executablePatcher.DisableEntryPoint(processHandle, moduleBase, entryPointRva)
4794   Вызывает LC_LOG_DEV("Patching relocations after calling entry point")
4795   Перебор — for (auto record : patchData.postEntryPointRelocations)
4797     Вызывает relocations::PatchRelocation(record, processHandle, &processModuleBases[0], moduleBase)
4802   Вызывает Process::Suspend(processHandle)
4806   Объявляет — types::unordered_set<const void*>& patchedAddresses = m_patchedAddressesPerProcess[processId];
4807   Объявляет — types::vector<const void*> threadIPs = EnumerateInstructionPointers(processId);
4809   Вызывает LC_LOG_DEV("Patching functions")
4810   Перебор — for (auto record : patchData.functionPatches)
4812     Вызывает functions::PatchFunction(record, processHandle, &processModuleBases[0], moduleBase, patchedAddresses, threadIPs)
4815   Вызывает LC_LOG_DEV("Patching public functions in lib compilands")
4816   Перебор — for (auto record : patchData.libraryFunctionPatches)
4818     Вызывает functions::PatchLibraryFunction(record, processHandle, &processModuleBases[0], moduleBase)
4823   Вызывает Process::Resume(processHandle)
4826   Вызывает LC_LOG_DEV("Calling post-patch hooks")
4828   Объявляет — void* hookModule = processModuleBases[patchData.postPatchHookModuleIndex];
4829   Вызывает pipe->SendCommandAndWaitForAck(MakeCallHooksCommand(hook::Type::POSTPATCH, hookModule, patchData.firstPostPatchHook, patchData.lastPostPatchHook), nullptr, 0u)
4834   Вызывает pipe->SendCommandAndWaitForAck(commands::LeaveSyncPoint {}, nullptr, 0u)
4838 Ветка препроцессора — #if LC_64_BIT
4840   Вызывает liveProcess->ReserveVirtualMemoryPages(originalModuleBase)
4844 Вызывает LC_SUCCESS_USER("Successfully installed %zu patches (%.3fs)", m_compiledModulePatches.size(), wholeScope.ReadSeconds())
4846 Возвращает true
```

<a id="sym-993744"></a>

## LiveModule::GetModuleName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4850 · function

```
const std::wstring & LiveModule::GetModuleName(void) const
```

Границы Ctags · строки 4850–4853

```
4852 Возвращает m_moduleName
```

<a id="sym-993745"></a>

## LiveModule::GetImageHeader

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4856 · function

```
const executable::Header & LiveModule::GetImageHeader(void) const
```

Границы Ctags · строки 4856–4859

```
4858 Возвращает m_imageHeader
```

<a id="sym-993746"></a>

## LiveModule::GetCompilandDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4862 · function

```
const symbols::CompilandDB * LiveModule::GetCompilandDatabase(void) const
```

AST · строки 4862–4865

```
4864 Возвращает m_compilandDB
```

<a id="sym-993747"></a>

## LiveModule::GetLinkerDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4868 · function

```
const symbols::LinkerDB * LiveModule::GetLinkerDatabase(void) const
```

AST · строки 4868–4871

```
4870 Возвращает m_linkerDB
```

<a id="sym-993748"></a>

## LiveModule::HasInstalledPatches

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4874 · function

```
bool LiveModule::HasInstalledPatches(void) const
```

AST · строки 4874–4877

```
4876 Возвращает (m_patchCounter != 0u)
```

<a id="sym-993749"></a>

## LiveModule::actions::LoadPatchInfo::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4880 · function

```
bool LiveModule::actions::LoadPatchInfo::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 4880–4888

```
4882 Объявляет — types::vector<void*>* loadedPatches = static_cast<types::vector<void*>*>(context);
4883 Вызывает loadedPatches->emplace_back(command->module)
4885 Вызывает pipe->SendAck()
4887 Возвращает false
```

<a id="sym-993750"></a>

## LiveModule::UpdateDirectoryCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4891 · function

```
void LiveModule::UpdateDirectoryCache(const ImmutableString & path,symbols::Dependency * dependency,DirectoryCache * cache)
```

AST · строки 4891–4895

```
4893 Объявляет — const std::wstring directoryOnly = Filesystem::GetDirectory(string::ToWideString(path).c_str()).GetString();
4894 Записывает в dependency->parentDirectory значение cache->AddDirectory(directoryOnly)
```

<a id="sym-993751"></a>

## LiveModule::OnCompiledFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4898 · function

```
void LiveModule::OnCompiledFile(const symbols::ObjPath & objPath,symbols::Compiland * compiland,const CompileResult & compileResult,double compileTime,bool forceAmalgamationPartsLinkage)
```

AST · строки 4898–4933

```
4900 Если (compileResult.exitCode == 0u)
4902   Если (compileResult.wasCompiled)
4904     Вызывает LC_SUCCESS_USER("Successfully compiled %s (%.3fs)", objPath.c_str(), compileTime)
4912   Если (compileResult.wasCompiled || forceAmalgamationPartsLinkage)
4915     Вызывает m_compiledCompilands.emplace(objPath, compiland)
4916     Вызывает symbols::MarkCompilandAsRecompiled(compiland)
4921   Вызывает m_modifiedFiles.erase(objPath)
4923 Иначе
4929   Вызывает m_compiledCompilands.erase(objPath)
4930   Вызывает symbols::ClearCompilandAsRecompiled(compiland)
4931   Вызывает LC_ERROR_USER("Failed to compile %s (%.3fs) (Exit code: 0x%X)", objPath.c_str(), compileTime, compileResult.exitCode)
```

<a id="sym-993752"></a>

## LiveModule::IsModifiedSource

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.cpp, строка 4936 · function

```
bool LiveModule::IsModifiedSource(const wchar_t * sourceFile) const
```

AST · строки 4936–4958

```
4938 Если (m_moduleCache == nullptr || m_moduleCache->GetSize() == 0)
4940   Возвращает false
4943 Объявляет — Filesystem::PathAttributes attr = Filesystem::GetAttributes(sourceFile);
4944 Если (!Filesystem::DoesExist(attr))
4946   Возвращает false
4949 Цикл — for (size_t i = 0; i < m_moduleCache->GetSize(); ++i)
4951   Объявляет — const ModuleCache::Data& data = m_moduleCache->GetEntry(i);
4952   Если (data.lastModificationTime > attr.lastModificationTime)
4954     Возвращает false
4957 Возвращает true
```

<a id="sym-993753"></a>

## LiveModule::LiveModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 65 · prototype

```
LiveModule::LiveModule(const wchar_t * moduleName,const executable::Header & imageHeader,RunMode::Enum runMode)
```

[Разбор связанной реализации](symbols-0994.md#sym-993704)

<a id="sym-993754"></a>

## LiveModule::~LiveModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 66 · prototype

```
LiveModule::~LiveModule(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993705)

<a id="sym-993755"></a>

## LiveModule::Load

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 68 · prototype

```
void LiveModule::Load(symbols::Provider * provider,symbols::DiaCompilandDB * diaCompilandDb)
```

[Разбор связанной реализации](symbols-0994.md#sym-993706)

<a id="sym-993756"></a>

## LiveModule::Unload

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 71 · prototype

```
void LiveModule::Unload(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993721)

Комментарий исходника

```
unloads all patches that have been loaded into all processes so far
```

<a id="sym-993757"></a>

## LiveModule::RegisterProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 73 · prototype

```
void LiveModule::RegisterProcess(LiveProcess * liveProcess,void * moduleBase,const std::wstring & modulePath)
```

[Разбор связанной реализации](symbols-0994.md#sym-993722)

<a id="sym-993758"></a>

## LiveModule::UnregisterProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 74 · prototype

```
void LiveModule::UnregisterProcess(LiveProcess * liveProcess)
```

[Разбор связанной реализации](symbols-0994.md#sym-993723)

<a id="sym-993759"></a>

## LiveModule::DisableControlFlowGuard

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 76 · prototype

```
void LiveModule::DisableControlFlowGuard(LiveProcess * liveProcess,void * moduleBase)
```

[Разбор связанной реализации](symbols-0994.md#sym-993724)

<a id="sym-993760"></a>

## LiveModule::UpdateDirectoryCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 78 · prototype

```
void LiveModule::UpdateDirectoryCache(DirectoryCache * cache)
```

[Разбор связанной реализации](symbols-0994.md#sym-993725)

<a id="sym-993761"></a>

## LiveModule::Update

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 85 · prototype

```
ErrorType::Enum LiveModule::Update(FileAttributeCache * fileCache,DirectoryCache * directoryCache,UpdateType::Enum updateType,const types::vector<symbols::ModifiedObjFile> & modifiedOrNewObjFiles,const types::vector<std::wstring> & additionalLibraries)
```

[Разбор связанной реализации](symbols-0994.md#sym-993726)

Комментарий исходника

```
builds a patch for this module according to changed files.
in DEFAULT mode, this checks for file modifications, compiles files automatically, builds a patch containing changes, and loads them into the host application.
in EXTERNAL_BUILD_SYSTEM mode, this does not compile files but builds a patch containing modified .objs, loading the patch into the host application.
optionally, an array of modified or new .objs can be given in this mode, which builds a patch containing these files, not checking for any other modifications.
BEGIN EPIC MOD
```

<a id="sym-993762"></a>

## LiveModule::InstallCompiledPatches

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 87 · prototype

```
bool LiveModule::InstallCompiledPatches(LiveProcess * liveProcess,void * originalModuleBase)
```

[Разбор связанной реализации](symbols-0994.md#sym-993743)

Комментарий исходника

```
END EPIC MOD
```

<a id="sym-993763"></a>

## LiveModule::GetModuleName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 89 · prototype

```
const std::wstring & LiveModule::GetModuleName(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993744)

<a id="sym-993764"></a>

## LiveModule::GetImageHeader

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 90 · prototype

```
const executable::Header & LiveModule::GetImageHeader(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993745)

<a id="sym-993765"></a>

## LiveModule::GetCompilandDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 92 · prototype

```
const symbols::CompilandDB * LiveModule::GetCompilandDatabase(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993746)

<a id="sym-993766"></a>

## LiveModule::GetLinkerDatabase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 93 · prototype

```
const symbols::LinkerDB * LiveModule::GetLinkerDatabase(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993747)

<a id="sym-993767"></a>

## LiveModule::HasInstalledPatches

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 95 · prototype

```
bool LiveModule::HasInstalledPatches(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993748)

<a id="sym-993768"></a>

## LiveModule::IsModifiedSource

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 98 · prototype

```
bool LiveModule::IsModifiedSource(const wchar_t * sourceFile) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993752)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-993769"></a>

## LiveModule::UpdateDirectoryCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 102 · prototype

```
void LiveModule::UpdateDirectoryCache(const ImmutableString & path,symbols::Dependency * dependency,DirectoryCache * cache)
```

[Разбор связанной реализации](symbols-0994.md#sym-993750)

<a id="sym-993770"></a>

## LiveModule::OnCompiledFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 104 · prototype

```
void LiveModule::OnCompiledFile(const symbols::ObjPath & objPath,symbols::Compiland * compiland,const CompileResult & compileResult,double compileTime,bool forceAmalgamationPartsLinkage)
```

[Разбор связанной реализации](symbols-0994.md#sym-993751)

<a id="sym-993771"></a>

## LiveModule::actions::DECLARE_ACTION

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveModule.h, строка 116 · prototype

```
LiveModule::actions::DECLARE_ACTION(LoadPatchInfo)
```

[Одноимённые определения макроса](macros.md#macro-225)

<a id="sym-993772"></a>

## liveProcess::GetLowerBoundIn4GBRange

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 25 · function

```
const void * liveProcess::GetLowerBoundIn4GBRange(const void * moduleBase)
```

AST · строки 25–39

```
28 Объявляет — const uint64_t LOWEST_ADDRESS = 64u * 1024u;
29 Объявляет — const uint64_t base = pointer::AsInteger<uint64_t>(moduleBase);
32 Если (base >= 0x80000000ull + LOWEST_ADDRESS)
34   Возвращает pointer::FromInteger<const void*>(base - 0x80000000ull)
38 Возвращает pointer::FromInteger<const void*>(LOWEST_ADDRESS)
```

<a id="sym-993773"></a>

## liveProcess::GetUpperBoundIn4GBRange

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 41 · function

```
const void * liveProcess::GetUpperBoundIn4GBRange(const void * moduleBase)
```

AST · строки 41–56

```
43 Объявляет — const uint64_t HighestPossibleAddress = 0x00007FFFFFFF0000ull;
44 Объявляет — const uint64_t HighestPossibleAddressThreshold = HighestPossibleAddress - 2ull * 1024ull * 1024ull * 1024ull;
46 Объявляет — const uint64_t base = pointer::AsInteger<uint64_t>(moduleBase);
49 Если (base <= HighestPossibleAddressThreshold)
51   Возвращает pointer::FromInteger<const void*>(base + 2ull * 1024ull * 1024ull * 1024ull)
55 Возвращает pointer::FromInteger<const void*>(HighestPossibleAddress)
```

<a id="sym-993774"></a>

## LiveProcess::LiveProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 61 · function

```
LiveProcess::LiveProcess(Process::Handle processHandle,Process::Id processId,Thread::Id commandThreadId,const void * jumpToSelf,const DuplexPipe * pipe,const wchar_t * imagePath,const wchar_t * commandLine,const wchar_t * workingDirectory,const void * environment,size_t environmentSize)
```

AST · строки 61–87

```
63 Инициализирует — : m_processHandle(processHandle) , m_processId(processId) , m_commandThreadId(commandThreadId) , m_jumpToSelf(jumpToSelf) , m_pipe(pipe) , m_imagePath(imagePath) , m_commandLine(commandLine) , m_workingDirectory(workingDirectory) , m_environment(environment, environmentSize) , m_imagesTriedToLoad() , m_heartBeatDelta(0ull) // BEGIN EPIC MOD #if WITH_VISUALSTUDIO_DTE // END EPIC MOD , m_vsDebugger(nullptr) , m_vsDebuggerThreads() // BEGIN EPIC MOD #endif // END EPIC MOD , m_codeCave(nullptr) , m_restartState(RestartState::DEFAULT) , m_virtualMemoryRange(processHandle)
86 Вызывает m_imagesTriedToLoad.reserve(256u)
```

<a id="sym-993775"></a>

## LiveProcess::ReadHeartBeatDelta

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 90 · function

```
void LiveProcess::ReadHeartBeatDelta(const wchar_t * const processGroupName)
```

AST · строки 90–94

```
92 Объявляет — HeartBeat heartBeat(processGroupName, m_processId);
93 Записывает в m_heartBeatDelta значение heartBeat.ReadBeatDelta()
```

<a id="sym-993776"></a>

## LiveProcess::MadeProgress

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 97 · function

```
bool LiveProcess::MadeProgress(void) const
```

AST · строки 97–108

```
99 Если (m_heartBeatDelta >= 100ull * 10000ull)
104   Возвращает false
107 Возвращает true
```

<a id="sym-993777"></a>

## LiveProcess::HandleDebuggingPreCompile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 111 · function

```
void LiveProcess::HandleDebuggingPreCompile(void)
```

AST · строки 111–179

```
114 Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
116   Если (!MadeProgress())
120     Записывает в m_vsDebugger значение visualStudio::FindDebuggerForProcess(m_processId)
121     Если (m_vsDebugger)
126       Записывает в m_vsDebuggerThreads значение visualStudio::EnumerateThreads(m_vsDebugger)
127       Если (m_vsDebuggerThreads.size() > 0u)
129         Если (visualStudio::FreezeThreads(m_vsDebugger, m_vsDebuggerThreads))
131           Если (visualStudio::ThawThread(m_vsDebugger, m_vsDebuggerThreads, m_commandThreadId))
133             Если (visualStudio::Resume(m_vsDebugger))
135               Вызывает LC_SUCCESS_USER("Automating debugger attached to process (PID: %d)", m_processId)
137               Завершает вызов без значения
139             Иначе
141               Вызывает LC_LOG_USER("Failed to resume debugger (PID: %d)", m_processId)
144           Иначе
147             Вызывает LC_LOG_USER("Failed to thaw Live coding command thread in debugger (PID: %d)", m_processId)
151         Иначе
153           Вызывает LC_LOG_USER("Failed to freeze threads in debugger (PID: %d)", m_processId)
156       Иначе
158         Вызывает LC_LOG_USER("Failed to enumerate threads in debugger (PID: %d)", m_processId)
161     Иначе
163       Вызывает LC_LOG_USER("Failed to find debugger attached to process (PID: %d)", m_processId)
168     Записывает в m_vsDebugger значение nullptr
169     Вызывает LC_LOG_USER("Failed to automate debugger attached to process (PID: %d), using fallback mechanism", m_processId)
170     Вызывает LC_SUCCESS_USER("Waiting for client process (PID: %d), hit 'Continue' (F5 in Visual Studio) if being held in the debugger", m_processId)
178 Вызывает InstallCodeCave()
```

<a id="sym-993778"></a>

## LiveProcess::HandleDebuggingPostCompile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 182 · function

```
void LiveProcess::HandleDebuggingPostCompile(void)
```

AST · строки 182–213

```
184 Если (m_codeCave)
187   Вызывает UninstallCodeCave()
190 Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
192   Вложенное определение — else if (m_vsDebugger)
209   Записывает в m_vsDebugger значение nullptr
```

<a id="sym-993779"></a>

## LiveProcess::InstallCodeCave

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 216 · function

```
void LiveProcess::InstallCodeCave(void)
```

AST · строки 216–220

```
218 Записывает в m_codeCave значение new CodeCave(m_processHandle, m_processId, m_commandThreadId, m_jumpToSelf)
219 Вызывает m_codeCave->Install()
```

<a id="sym-993780"></a>

## LiveProcess::UninstallCodeCave

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 223 · function

```
void LiveProcess::UninstallCodeCave(void)
```

AST · строки 223–228

```
225 Вызывает m_codeCave->Uninstall()
226 Операция — delete m_codeCave
227 Записывает в m_codeCave значение nullptr
```

<a id="sym-993781"></a>

## LiveProcess::AddLoadedImage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 231 · function

```
void LiveProcess::AddLoadedImage(const executable::Header & imageHeader)
```

Передаёт управление m_imagesTriedToLoad.insert с аргументами imageHeader. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает m_imagesTriedToLoad.insert(imageHeader)
```

<a id="sym-993782"></a>

## LiveProcess::RemoveLoadedImage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 237 · function

```
void LiveProcess::RemoveLoadedImage(const executable::Header & imageHeader)
```

Передаёт управление m_imagesTriedToLoad.erase с аргументами imageHeader. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает m_imagesTriedToLoad.erase(imageHeader)
```

<a id="sym-993783"></a>

## LiveProcess::TriedToLoadImage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 243 · function

```
bool LiveProcess::TriedToLoadImage(const executable::Header & imageHeader) const
```

AST · строки 243–246

```
245 Возвращает (m_imagesTriedToLoad.find(imageHeader) != m_imagesTriedToLoad.end())
```

<a id="sym-993784"></a>

## LiveProcess::PrepareForRestart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 249 · function

```
bool LiveProcess::PrepareForRestart(void)
```

AST · строки 249–271

```
252 Объявляет — Event requestRestart(primitiveNames::RequestRestart(m_processId).c_str(), Event::Type::AUTO_RESET);
253 Вызывает requestRestart.Signal()
258 Объявляет — Event restartPrepared(primitiveNames::PreparedRestart(m_processId).c_str(), Event::Type::AUTO_RESET);
259 Объявляет — const bool success = restartPrepared.WaitTimeout(10u * 1000u);
260 Если (success)
262   Записывает в m_restartState значение RestartState::SUCCESSFUL_PREPARE
263   Возвращает true
265 Иначе
267   Вызывает LC_ERROR_USER("Client did not respond to restart request within 10 seconds, aborting restart (PID: %d)", m_processId)
268   Записывает в m_restartState значение RestartState::FAILED_PREPARE
269   Возвращает false
```

<a id="sym-993785"></a>

## LiveProcess::WaitForExitBeforeRestart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 274 · function

```
void LiveProcess::WaitForExitBeforeRestart(void)
```

AST · строки 274–288

```
276 Если (m_restartState == RestartState::SUCCESSFUL_PREPARE)
280   Объявляет — Event executeRestart(primitiveNames::Restart(m_processId).c_str(), Event::Type::AUTO_RESET);
281   Вызывает executeRestart.Signal()
284   Вызывает Process::Wait(m_processHandle)
286   Записывает в m_restartState значение RestartState::SUCCESSFUL_EXIT
```

<a id="sym-993786"></a>

## LiveProcess::Restart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 292 · function

```
void LiveProcess::Restart(void * restartJob)
```

AST · строки 292–316

```
295 Если (m_restartState == RestartState::SUCCESSFUL_EXIT)
299   Объявляет — std::wstring commandLine(m_commandLine);
301   Объявляет — const std::wstring argument(L" -LiveCoding");
302   Если (commandLine.length() >= argument.length() && commandLine.compare(commandLine.length() - argument.length(), argument.length(), argument) != 0)
304     Обновляет commandLine операцией += с argument
308   Объявляет — Process::Context* context = Process::Spawn(m_imagePath.c_str(), m_workingDirectory.c_str(), commandLine.c_str(), m_environment.GetData(), Process::SpawnFlags::SUSPENDED);
309   Объявляет — void* TargetHandle;
310   Вызывает DuplicateHandle(GetCurrentProcess(), restartJob, +Process::GetHandle(context), &TargetHandle, 0, Windows::TRUE, DUPLICATE_SAME_ACCESS)
311   Вызывает Process::ResumeMainThread(context)
314   Записывает в m_restartState значение RestartState::SUCCESSFUL_RESTART
```

<a id="sym-993787"></a>

## LiveProcess::WasSuccessfulRestart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 319 · function

```
bool LiveProcess::WasSuccessfulRestart(void) const
```

AST · строки 319–322

```
321 Возвращает (m_restartState == RestartState::SUCCESSFUL_RESTART)
```

<a id="sym-993788"></a>

## LiveProcess::ReserveVirtualMemoryPages

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 325 · function

```
void LiveProcess::ReserveVirtualMemoryPages(void * moduleBase)
```

AST · строки 325–336

```
327 Ветка препроцессора — #if LC_64_BIT
329   Объявляет — const void* lowerBound = liveProcess::GetLowerBoundIn4GBRange(moduleBase);
330   Объявляет — const void* upperBound = liveProcess::GetUpperBoundIn4GBRange(moduleBase);
332   Вызывает m_virtualMemoryRange.ReservePages(lowerBound, upperBound, 64u * 1024u)
333   Ветка препроцессора — #else
334     Вызывает LC_UNUSED(moduleBase)
```

<a id="sym-993789"></a>

## LiveProcess::FreeVirtualMemoryPages

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 339 · function

```
void LiveProcess::FreeVirtualMemoryPages(void * moduleBase)
```

AST · строки 339–350

```
341 Ветка препроцессора — #if LC_64_BIT
343   Объявляет — const void* lowerBound = liveProcess::GetLowerBoundIn4GBRange(moduleBase);
344   Объявляет — const void* upperBound = liveProcess::GetUpperBoundIn4GBRange(moduleBase);
346   Вызывает m_virtualMemoryRange.FreePages(lowerBound, upperBound)
347   Ветка препроцессора — #else
348     Вызывает LC_UNUSED(moduleBase)
```

<a id="sym-993790"></a>

## LiveProcess::AddLazyLoadedModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 353 · function

```
void LiveProcess::AddLazyLoadedModule(const std::wstring moduleName,Windows::HMODULE moduleBase)
```

AST · строки 353–359

```
355 Объявляет — LazyLoadedModule module;
356 Записывает в module.m_moduleBase значение moduleBase
357 Записывает в module.m_loaded значение false
358 Вызывает m_lazyLoadedModules.insert(std::make_pair(moduleName, module))
```

<a id="sym-993791"></a>

## LiveProcess::SetLazyLoadedModuleAsLoaded

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 361 · function

```
void LiveProcess::SetLazyLoadedModuleAsLoaded(const std::wstring moduleName)
```

AST · строки 361–368

```
363 Объявляет — std::unordered_map<std::wstring, LazyLoadedModule>::iterator it = m_lazyLoadedModules.find(moduleName);
364 Если (it != m_lazyLoadedModules.end())
366   Записывает в it->second.m_loaded значение true
```

<a id="sym-993792"></a>

## LiveProcess::IsPendingLazyLoadedModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 370 · function

```
bool LiveProcess::IsPendingLazyLoadedModule(const std::wstring & moduleName) const
```

AST · строки 370–374

```
372 Объявляет — std::unordered_map<std::wstring, LazyLoadedModule>::const_iterator iter = m_lazyLoadedModules.find(moduleName);
373 Возвращает iter != m_lazyLoadedModules.end() && !iter->second.m_loaded
```

<a id="sym-993793"></a>

## LiveProcess::GetLazyLoadedModuleBase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.cpp, строка 376 · function

```
Windows::HMODULE LiveProcess::GetLazyLoadedModuleBase(const std::wstring & moduleName) const
```

AST · строки 376–387

```
378 Объявляет — std::unordered_map<std::wstring, LazyLoadedModule>::const_iterator iter = m_lazyLoadedModules.find(moduleName);
379 Если (iter == m_lazyLoadedModules.end())
381   Возвращает nullptr
383 Иначе
385   Возвращает iter->second.m_moduleBase
```

<a id="sym-993794"></a>

## LiveProcess::LiveProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 24 · prototype

```
LiveProcess::LiveProcess(Process::Handle processHandle,Process::Id processId,Thread::Id commandThreadId,const void * jumpToSelf,const DuplexPipe * pipe,const wchar_t * imagePath,const wchar_t * commandLine,const wchar_t * workingDirectory,const void * environment,size_t environmentSize)
```

[Разбор связанной реализации](symbols-0994.md#sym-993774)

<a id="sym-993795"></a>

## LiveProcess::ReadHeartBeatDelta

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 27 · prototype

```
void LiveProcess::ReadHeartBeatDelta(const wchar_t * const processGroupName)
```

[Разбор связанной реализации](symbols-0994.md#sym-993775)

<a id="sym-993796"></a>

## LiveProcess::MadeProgress

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 30 · prototype

```
bool LiveProcess::MadeProgress(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993776)

Комментарий исходника

```
returns whether this process made some progress, based on the heart beat received from the client
```

<a id="sym-993797"></a>

## LiveProcess::HandleDebuggingPreCompile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 33 · prototype

```
void LiveProcess::HandleDebuggingPreCompile(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993777)

Комментарий исходника

```
handles any debugging mechanism that might currently debug our process before we compile changes
```

<a id="sym-993798"></a>

## LiveProcess::HandleDebuggingPostCompile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 36 · prototype

```
void LiveProcess::HandleDebuggingPostCompile(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993778)

Комментарий исходника

```
handles any debugging mechanism that might currently debug our process after we compiled changes
```

<a id="sym-993799"></a>

## LiveProcess::InstallCodeCave

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 38 · prototype

```
void LiveProcess::InstallCodeCave(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993779)

<a id="sym-993800"></a>

## LiveProcess::UninstallCodeCave

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 39 · prototype

```
void LiveProcess::UninstallCodeCave(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993780)

<a id="sym-993801"></a>

## LiveProcess::AddLoadedImage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 41 · prototype

```
void LiveProcess::AddLoadedImage(const executable::Header & imageHeader)
```

[Разбор связанной реализации](symbols-0994.md#sym-993781)

<a id="sym-993802"></a>

## LiveProcess::RemoveLoadedImage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 42 · prototype

```
void LiveProcess::RemoveLoadedImage(const executable::Header & imageHeader)
```

[Разбор связанной реализации](symbols-0994.md#sym-993782)

<a id="sym-993803"></a>

## LiveProcess::TriedToLoadImage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 43 · prototype

```
bool LiveProcess::TriedToLoadImage(const executable::Header & imageHeader) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993783)

<a id="sym-993804"></a>

## LiveProcess::PrepareForRestart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 46 · prototype

```
bool LiveProcess::PrepareForRestart(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993784)

<a id="sym-993805"></a>

## LiveProcess::WaitForExitBeforeRestart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 47 · prototype

```
void LiveProcess::WaitForExitBeforeRestart(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993785)

<a id="sym-993806"></a>

## LiveProcess::Restart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 49 · prototype

```
void LiveProcess::Restart(void * restartJob)
```

[Разбор связанной реализации](symbols-0994.md#sym-993786)

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-993807"></a>

## LiveProcess::WasSuccessfulRestart

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 51 · prototype

```
bool LiveProcess::WasSuccessfulRestart(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993787)

Комментарий исходника

```
END EPIC MOD
```

<a id="sym-993808"></a>

## LiveProcess::ReserveVirtualMemoryPages

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 54 · prototype

```
void LiveProcess::ReserveVirtualMemoryPages(void * moduleBase)
```

[Разбор связанной реализации](symbols-0994.md#sym-993788)

<a id="sym-993809"></a>

## LiveProcess::FreeVirtualMemoryPages

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 55 · prototype

```
void LiveProcess::FreeVirtualMemoryPages(void * moduleBase)
```

[Разбор связанной реализации](symbols-0994.md#sym-993789)

<a id="sym-993810"></a>

## LiveProcess::GetProcessHandle

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 58 · function

```
Process::Handle LiveProcess::GetProcessHandle(void) const
```

AST · строки 58–61

```
60 Возвращает m_processHandle
```

<a id="sym-993811"></a>

## LiveProcess::GetProcessId

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 63 · function

```
Process::Id LiveProcess::GetProcessId(void) const
```

AST · строки 63–66

```
65 Возвращает m_processId
```

<a id="sym-993812"></a>

## LiveProcess::GetCommandThreadId

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 68 · function

```
Thread::Id LiveProcess::GetCommandThreadId(void) const
```

AST · строки 68–71

```
70 Возвращает m_commandThreadId
```

<a id="sym-993813"></a>

## LiveProcess::GetJumpToSelf

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 73 · function

```
const void * LiveProcess::GetJumpToSelf(void) const
```

AST · строки 73–76

```
75 Возвращает m_jumpToSelf
```

<a id="sym-993814"></a>

## LiveProcess::GetPipe

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 78 · function

```
const DuplexPipe * LiveProcess::GetPipe(void) const
```

AST · строки 78–81

```
80 Возвращает m_pipe
```

<a id="sym-993815"></a>

## LiveProcess::SetBuildArguments

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 84 · function

```
void LiveProcess::SetBuildArguments(const wchar_t * buildArguments)
```

Выполняет присваивание m_buildArguments из buildArguments. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в m_buildArguments значение buildArguments
```

<a id="sym-993816"></a>

## LiveProcess::GetBuildArguments

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 89 · function

```
const wchar_t * LiveProcess::GetBuildArguments()
```

Возвращает результат m_buildArguments.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает m_buildArguments.c_str()
```

<a id="sym-993817"></a>

## LiveProcess::AddLazyLoadedModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 102 · prototype

```
void LiveProcess::AddLazyLoadedModule(const std::wstring moduleName,Windows::HMODULE moduleBase)
```

[Разбор связанной реализации](symbols-0994.md#sym-993790)

<a id="sym-993818"></a>

## LiveProcess::SetLazyLoadedModuleAsLoaded

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 103 · prototype

```
void LiveProcess::SetLazyLoadedModuleAsLoaded(const std::wstring moduleName)
```

[Разбор связанной реализации](symbols-0994.md#sym-993791)

<a id="sym-993819"></a>

## LiveProcess::IsPendingLazyLoadedModule

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 104 · prototype

```
bool LiveProcess::IsPendingLazyLoadedModule(const std::wstring & moduleName) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993792)

<a id="sym-993820"></a>

## LiveProcess::GetLazyLoadedModules

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 105 · function

```
const types::unordered_map<std::wstring,LazyLoadedModule> & LiveProcess::GetLazyLoadedModules() const
```

Границы Ctags · строки 105–105

```
105 Возвращает m_lazyLoadedModules
```

<a id="sym-993821"></a>

## LiveProcess::GetLazyLoadedModuleBase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 106 · prototype

```
Windows::HMODULE LiveProcess::GetLazyLoadedModuleBase(const std::wstring & moduleName) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993793)

<a id="sym-993822"></a>

## LiveProcess::SetReinstancingFlow

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 110 · function

```
void LiveProcess::SetReinstancingFlow(bool enable)
```

Выполняет присваивание m_reinstancingFlow из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в m_reinstancingFlow значение enable
```

<a id="sym-993823"></a>

## LiveProcess::IsReinstancingFlowEnabled

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 114 · function

```
bool LiveProcess::IsReinstancingFlowEnabled() const
```

AST · строки 114–117

```
116 Возвращает m_reinstancingFlow
```

<a id="sym-993824"></a>

## LiveProcess::DisableCompileFinishNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 121 · function

```
void LiveProcess::DisableCompileFinishNotification()
```

Выполняет присваивание m_disableCompileFinishNotification из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в m_disableCompileFinishNotification значение true
```

<a id="sym-993825"></a>

## LiveProcess::IsDisableCompileFinishNotification

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 125 · function

```
bool LiveProcess::IsDisableCompileFinishNotification()
```

AST · строки 125–128

```
127 Возвращает m_disableCompileFinishNotification
```

<a id="sym-993826"></a>

## LiveProcess::AddPage

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 132 · function

```
void LiveProcess::AddPage(void * page)
```

Передаёт управление m_virtualMemoryRange.AddPage с аргументами page. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает m_virtualMemoryRange.AddPage(page)
```

<a id="sym-993827"></a>

## LiveProcess::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 203 · prototype

```
LiveProcess::LC_DISABLE_COPY(LiveProcess)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-993828"></a>

## LiveProcess::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 204 · prototype

```
LiveProcess::LC_DISABLE_MOVE(LiveProcess)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-993829"></a>

## LiveProcess::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 205 · prototype

```
LiveProcess::LC_DISABLE_ASSIGNMENT(LiveProcess)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993830"></a>

## LiveProcess::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_LiveProcess.h, строка 206 · prototype

```
LiveProcess::LC_DISABLE_MOVE_ASSIGNMENT(LiveProcess)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-993831"></a>

## Mallocator::Mallocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.cpp, строка 24 · function

```
Mallocator::Mallocator(const char * name,size_t alignment)
```

AST · строки 24–31

```
25 Инициализирует — : m_heap(::GetProcessHeap()) , m_name(name) , m_alignment(alignment) , m_stats()
30 Вызывает LC_ASSERT(alignment <= 8u, "Desired alignment is too large.")
```

<a id="sym-993832"></a>

## Mallocator::Allocate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.cpp, строка 34 · function

```
void * Mallocator::Allocate(size_t size,size_t alignment)
```

AST · строки 34–40

```
36 Вызывает LC_ASSERT(alignment <= m_alignment, "Desired alignment is larger than initial alignment.")
38 Вызывает m_stats.RegisterAllocation(size + PER_ALLOCATION_OVERHEAD)
39 Возвращает ::HeapAlloc(m_heap, 0u, size)
```

<a id="sym-993833"></a>

## Mallocator::Free

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.cpp, строка 43 · function

```
void Mallocator::Free(void * ptr,size_t size)
```

AST · строки 43–50

```
45 Если (ptr)
47   Вызывает m_stats.UnregisterAllocation(size + PER_ALLOCATION_OVERHEAD)
48   Вызывает ::HeapFree(m_heap, 0u, ptr)
```

<a id="sym-993834"></a>

## Mallocator::PrintStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.cpp, строка 53 · function

```
void Mallocator::PrintStats(void) const
```

Передаёт управление m_stats.Print с аргументами m_name. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает m_stats.Print(m_name)
```

<a id="sym-993835"></a>

## Mallocator::GetStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.cpp, строка 59 · function

```
const AllocatorStats & Mallocator::GetStats(void) const
```

Границы Ctags · строки 59–62

```
61 Возвращает m_stats
```

<a id="sym-993836"></a>

## Mallocator::Mallocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.h, строка 18 · prototype

```
Mallocator::Mallocator(const char * name,size_t alignment)
```

[Разбор связанной реализации](symbols-0994.md#sym-993831)

<a id="sym-993837"></a>

## Mallocator::Allocate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.h, строка 20 · prototype

```
void * Mallocator::Allocate(size_t size,size_t alignment)
```

[Разбор связанной реализации](symbols-0994.md#sym-993832)

<a id="sym-993838"></a>

## Mallocator::Free

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.h, строка 21 · prototype

```
void Mallocator::Free(void * ptr,size_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993833)

<a id="sym-993839"></a>

## Mallocator::PrintStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.h, строка 23 · prototype

```
void Mallocator::PrintStats(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993834)

<a id="sym-993840"></a>

## Mallocator::GetStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Mallocator.h, строка 25 · prototype

```
const AllocatorStats & Mallocator::GetStats(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993835)

<a id="sym-993841"></a>

## MemoryBlock::MemoryBlock

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.cpp, строка 11 · function

```
MemoryBlock::MemoryBlock(const void * data,size_t size)
```

AST · строки 11–16

```
12 Инициализирует — : m_data(malloc(size)) , m_size(size)
15 Вызывает memcpy(m_data, data, size)
```

<a id="sym-993842"></a>

## MemoryBlock::~MemoryBlock

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.cpp, строка 19 · function

```
MemoryBlock::~MemoryBlock(void)
```

Передаёт управление free с аргументами m_data. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает free(m_data)
```

<a id="sym-993843"></a>

## MemoryBlock::MemoryBlock

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.h, строка 16 · prototype

```
MemoryBlock::MemoryBlock(const void * data,size_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993841)

<a id="sym-993844"></a>

## MemoryBlock::~MemoryBlock

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.h, строка 17 · prototype

```
MemoryBlock::~MemoryBlock(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993842)

<a id="sym-993845"></a>

## MemoryBlock::GetData

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.h, строка 19 · function

```
const void * MemoryBlock::GetData(void) const
```

AST · строки 19–22

```
21 Возвращает m_data
```

<a id="sym-993846"></a>

## MemoryBlock::GetSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.h, строка 24 · function

```
size_t MemoryBlock::GetSize(void) const
```

AST · строки 24–27

```
26 Возвращает m_size
```

<a id="sym-993847"></a>

## MemoryBlock::LC_DISABLE_COPY

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.h, строка 33 · prototype

```
MemoryBlock::LC_DISABLE_COPY(MemoryBlock)
```

[Одноимённые определения макроса](macros.md#macro-1515)

<a id="sym-993848"></a>

## MemoryBlock::LC_DISABLE_MOVE

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.h, строка 34 · prototype

```
MemoryBlock::LC_DISABLE_MOVE(MemoryBlock)
```

[Одноимённые определения макроса](macros.md#macro-1516)

<a id="sym-993849"></a>

## MemoryBlock::LC_DISABLE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.h, строка 35 · prototype

```
MemoryBlock::LC_DISABLE_ASSIGNMENT(MemoryBlock)
```

[Одноимённые определения макроса](macros.md#macro-1514)

<a id="sym-993850"></a>

## MemoryBlock::LC_DISABLE_MOVE_ASSIGNMENT

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MemoryBlock.h, строка 36 · prototype

```
MemoryBlock::LC_DISABLE_MOVE_ASSIGNMENT(MemoryBlock)
```

[Одноимённые определения макроса](macros.md#macro-1517)

<a id="sym-993851"></a>

## MicroAllocator::MicroAllocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.cpp, строка 19 · function

```
MicroAllocator::MicroAllocator(const char * name,size_t alignment)
```

AST · строки 19–41

```
20 Инициализирует — : m_poolAllocators() , m_blockAllocator(name, alignment) , m_name(name)
25 Цикл — for (size_t i = 4u; i <= POOL_ALLOCATOR_COUNT; i += 4u)
27   Объявляет — const size_t elementSize = i;
30   Объявляет — const uint32_t pageSize = VirtualMemory::GetPageSize();
31   Объявляет — const size_t growSize = bitUtil::RoundUpToMultiple<size_t>(elementSize * ELEMENT_COUNT_PER_POOL_GROWTH, pageSize);
32   Записывает в m_poolAllocators[i] значение new PoolAllocator<PoolAllocatorMultiThreadPolicy>(name, elementSize, alignment, growSize)
36 Цикл — for (size_t i = 1u; i <= POOL_ALLOCATOR_COUNT; ++i)
38   Объявляет — const size_t nextMultiple = bitUtil::RoundUpToMultiple<size_t>(i, 4u);
39   Записывает в m_poolAllocators[i] значение m_poolAllocators[nextMultiple]
```

<a id="sym-993852"></a>

## MicroAllocator::~MicroAllocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.cpp, строка 44 · function

```
MicroAllocator::~MicroAllocator(void)
```

AST · строки 44–50

```
46 Цикл — for (size_t i = 4u; i <= POOL_ALLOCATOR_COUNT; i += 4u)
48   Операция — delete m_poolAllocators[i]
```

<a id="sym-993853"></a>

## MicroAllocator::Allocate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.cpp, строка 53 · function

```
void * MicroAllocator::Allocate(size_t size,size_t alignment)
```

AST · строки 53–64

```
55 Вызывает LC_ASSERT(size > 0u, "Allocations of zero size are not allowed.")
56 Если (size <= POOL_ALLOCATOR_COUNT)
58   Объявляет — PoolAllocator<PoolAllocatorMultiThreadPolicy>* allocator = m_poolAllocators[size];
59   Возвращает allocator->Allocate(size, alignment)
63 Возвращает m_blockAllocator.Allocate(size, alignment)
```

<a id="sym-993854"></a>

## MicroAllocator::Free

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.cpp, строка 67 · function

```
void MicroAllocator::Free(void * ptr,size_t size)
```

AST · строки 67–78

```
69 Если (size <= POOL_ALLOCATOR_COUNT)
71   Объявляет — PoolAllocator<PoolAllocatorMultiThreadPolicy>* allocator = m_poolAllocators[size];
72   Вызывает allocator->Free(ptr, size)
74 Иначе
76   Вызывает m_blockAllocator.Free(ptr, size)
```

<a id="sym-993855"></a>

## MicroAllocator::PrintStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.cpp, строка 81 · function

```
void MicroAllocator::PrintStats(void) const
```

AST · строки 81–91

```
83 Объявляет — AllocatorStats stats;
84 Цикл — for (size_t i = 4u; i <= POOL_ALLOCATOR_COUNT; i += 4u)
86   Объявляет — const PoolAllocator<PoolAllocatorMultiThreadPolicy>* allocator = m_poolAllocators[i];
87   Вызывает stats.Merge(allocator->GetStats())
89 Вызывает stats.Merge(m_blockAllocator.GetStats())
90 Вызывает stats.Print(m_name)
```

<a id="sym-993856"></a>

## MicroAllocator::MicroAllocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.h, строка 24 · prototype

```
MicroAllocator::MicroAllocator(const char * name,size_t alignment)
```

[Разбор связанной реализации](symbols-0994.md#sym-993851)

<a id="sym-993857"></a>

## MicroAllocator::~MicroAllocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.h, строка 25 · prototype

```
MicroAllocator::~MicroAllocator(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993852)

<a id="sym-993858"></a>

## MicroAllocator::Allocate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.h, строка 27 · prototype

```
void * MicroAllocator::Allocate(size_t size,size_t alignment)
```

[Разбор связанной реализации](symbols-0994.md#sym-993853)

<a id="sym-993859"></a>

## MicroAllocator::Free

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.h, строка 28 · prototype

```
void MicroAllocator::Free(void * ptr,size_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993854)

<a id="sym-993860"></a>

## MicroAllocator::PrintStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_MicroAllocator.h, строка 30 · prototype

```
void MicroAllocator::PrintStats(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993855)

<a id="sym-993861"></a>

## ModuleCache::ModuleCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.cpp, строка 12 · function

```
ModuleCache::ModuleCache(void)
```

AST · строки 12–17

```
13 Инициализирует — : m_cs() , m_cache()
16 Вызывает m_cache.reserve(128u)
```

<a id="sym-993862"></a>

## ModuleCache::Insert

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.cpp, строка 20 · function

```
size_t ModuleCache::Insert(const symbols::SymbolDB * symbolDb,const symbols::ContributionDB * contributionDb,const symbols::CompilandDB * compilandDb,const symbols::ThunkDB * thunkDb,const symbols::ImageSectionDB * imageSectionDb,uint64_t lastModicationTime)
```

AST · строки 20–29

```
23 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
25 Объявляет — const size_t token = m_cache.size();
26 Вызывает m_cache.push_back(Data { static_cast<uint16_t>(token), symbolDb, contributionDb, compilandDb, thunkDb, imageSectionDb, lastModicationTime, {} })
28 Возвращает token
```

<a id="sym-993863"></a>

## ModuleCache::RegisterProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.cpp, строка 32 · function

```
void ModuleCache::RegisterProcess(size_t token,LiveProcess * liveProcess,void * moduleBase)
```

AST · строки 32–37

```
34 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
36 Вызывает m_cache[token].processes.emplace_back(ProcessData { liveProcess->GetProcessId(), liveProcess->GetProcessHandle(), liveProcess->GetPipe(), moduleBase })
```

<a id="sym-993864"></a>

## ModuleCache::UnregisterProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.cpp, строка 40 · function

```
void ModuleCache::UnregisterProcess(LiveProcess * liveProcess)
```

AST · строки 40–62

```
42 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
44 Объявляет — const size_t count = m_cache.size();
45 Цикл — for (size_t i = 0u; i < count; ++i)
47   Объявляет — Data& data = m_cache[i];
49   Цикл — for (auto it = data.processes.begin(); it != data.processes.end(); /* nothing */)
51     Объявляет — const ProcessData& process = *it;
52     Если (process.processId == liveProcess->GetProcessId())
54       Записывает в it значение data.processes.erase(it)
56     Иначе
58       Операция — ++it
```

<a id="sym-993865"></a>

## ModuleCache::FindSymbolByName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.cpp, строка 65 · function

```
ModuleCache::FindSymbolData ModuleCache::FindSymbolByName(size_t ignoreToken,const ImmutableString & symbolName) const
```

AST · строки 65–86

```
67 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
69 Объявляет — const size_t count = m_cache.size();
70 Цикл — for (size_t i = 0u; i < count; ++i)
72   Если (i == ignoreToken)
74     Переходит к следующей итерации — continue;
77   Объявляет — const Data& data = m_cache[i];
78   Объявляет — const symbols::Symbol* symbol = symbols::FindSymbolByName(data.symbolDb, symbolName);
79   Если (symbol)
81     Возвращает FindSymbolData { &data, symbol }
85 Возвращает FindSymbolData {}
```

<a id="sym-993866"></a>

## ModuleCache::FindSymbolByNameBackwards

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.cpp, строка 90 · function

```
ModuleCache::FindSymbolData ModuleCache::FindSymbolByNameBackwards(size_t ignoreToken,const ImmutableString & symbolName) const
```

AST · строки 90–112

```
92 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
94 Объявляет — const size_t count = m_cache.size();
95 Цикл — for (size_t i = 0u; i < count; ++i)
97   Объявляет — const size_t index = count - 1u - i;
98   Если (index == ignoreToken)
100     Переходит к следующей итерации — continue;
103   Объявляет — const Data& data = m_cache[index];
104   Объявляет — const symbols::Symbol* symbol = symbols::FindSymbolByName(data.symbolDb, symbolName);
105   Если (symbol)
107     Возвращает FindSymbolData{ &data, symbol }
111 Возвращает FindSymbolData{}
```

<a id="sym-993867"></a>

## ModuleCache::FindHooksInSectionBackwards

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.cpp, строка 116 · function

```
ModuleCache::FindHookData ModuleCache::FindHooksInSectionBackwards(size_t ignoreToken,const ImmutableString & sectionName) const
```

AST · строки 116–142

```
118 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
120 Объявляет — const size_t count = m_cache.size();
121 Цикл — for (size_t i = 0u; i < count; ++i)
123   Объявляет — const size_t index = count - 1u - i;
124   Если (index == ignoreToken)
126     Переходит к следующей итерации — continue;
129   Объявляет — const Data& data = m_cache[index];
130   Объявляет — const uint32_t firstRva = hook::FindFirstInSection(data.imageSectionDb, sectionName);
131   Если (firstRva != 0u)
133     Объявляет — const uint32_t lastRva = hook::FindLastInSection(data.imageSectionDb, sectionName);
134     Если (lastRva != 0u)
136       Возвращает FindHookData { &data, firstRva, lastRva }
141 Возвращает FindHookData {}
```

<a id="sym-993868"></a>

## ModuleCache::GatherModuleBases

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.cpp, строка 145 · function

```
types::vector<void * > ModuleCache::GatherModuleBases(Process::Id processId) const
```

AST · строки 145–168

```
147 Объявляет — types::vector<void*> result;
149 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
151 Объявляет — const size_t count = m_cache.size();
152 Вызывает result.resize(count, nullptr)
154 Цикл — for (size_t i = 0u; i < count; ++i)
156   Объявляет — const Data& data = m_cache[i];
157   Перебор — for (auto it : data.processes)
159     Если (it.processId == processId)
161       Записывает в result[i] значение it.moduleBase
162       Выходит из ближайшего цикла или switch — break;
167 Возвращает result
```

<a id="sym-993869"></a>

## ModuleCache::ModuleCache

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 64 · prototype

```
ModuleCache::ModuleCache(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993861)

<a id="sym-993870"></a>

## ModuleCache::Insert

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 70 · prototype

```
size_t ModuleCache::Insert(const symbols::SymbolDB * symbolDb,const symbols::ContributionDB * contributionDb,const symbols::CompilandDB * compilandDb,const symbols::ThunkDB * thunkDb,const symbols::ImageSectionDB * imageSectionDb,uint64_t lastModicationTime)
```

[Разбор связанной реализации](symbols-0994.md#sym-993862)

Комментарий исходника

```
adds an entry to the cache. does not take ownership of the databases.
returns a token for registering a process associated with this entry.
BEGIN EPIC MOD
```

<a id="sym-993871"></a>

## ModuleCache::RegisterProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 74 · prototype

```
void ModuleCache::RegisterProcess(size_t token,LiveProcess * liveProcess,void * moduleBase)
```

[Разбор связанной реализации](symbols-0994.md#sym-993863)

Комментарий исходника

```
associates a process with an entry identified by a previously returned token.
```

<a id="sym-993872"></a>

## ModuleCache::UnregisterProcess

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 77 · prototype

```
void ModuleCache::UnregisterProcess(LiveProcess * liveProcess)
```

[Разбор связанной реализации](symbols-0994.md#sym-993864)

Комментарий исходника

```
removes a process from all entries
```

<a id="sym-993873"></a>

## ModuleCache::FindSymbolByName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 81 · prototype

```
FindSymbolData ModuleCache::FindSymbolByName(size_t ignoreToken,const ImmutableString & symbolName) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993865)

Комментарий исходника

```
tries finding a symbol by name, starting from the first module, walking to the latest, excluding the module with the given token
```

<a id="sym-993874"></a>

## ModuleCache::FindSymbolByNameBackwards

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 85 · prototype

```
FindSymbolData ModuleCache::FindSymbolByNameBackwards(size_t ignoreToken,const ImmutableString & symbolName) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993866)

Комментарий исходника

```
BEGIN EPIC MOD
tries finding a symbol by name, starting from the last module, walking to the first, excluding the module with the given token
```

<a id="sym-993875"></a>

## ModuleCache::FindHooksInSectionBackwards

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 89 · prototype

```
FindHookData ModuleCache::FindHooksInSectionBackwards(size_t ignoreToken,const ImmutableString & sectionName) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993867)

Комментарий исходника

```
tries finding the first and last hook in a given section, starting from the newest module, walking to the first, excluding the module with the given token
```

<a id="sym-993876"></a>

## ModuleCache::GatherModuleBases

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 92 · prototype

```
types::vector<void * > ModuleCache::GatherModuleBases(Process::Id processId) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993868)

<a id="sym-993877"></a>

## ModuleCache::GetSize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 95 · function

```
size_t ModuleCache::GetSize(void) const
```

Возвращает результат m_cache.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает m_cache.size()
```

<a id="sym-993878"></a>

## ModuleCache::GetEntry

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModuleCache.h, строка 100 · function

```
const Data & ModuleCache::GetEntry(size_t i) const
```

Возвращает результат индексирования m_cache значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_cache.

Границы Ctags · строки 100–103

```
102 Возвращает m_cache[i]
```

<a id="sym-993879"></a>

## ModulePatch::ModulePatch

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 12 · function

```
ModulePatch::ModulePatch(const std::wstring & exePath,const std::wstring & pdbPath,size_t token)
```

AST · строки 12–18

```
13 Инициализирует — : m_exePath(exePath) , m_pdbPath(pdbPath) , m_token(token) , m_data()
17 Пустое тело функции.
```

<a id="sym-993880"></a>

## ModulePatch::RegisterEntryPointCode

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 21 · function

```
void ModulePatch::RegisterEntryPointCode(const uint8_t * code)
```

AST · строки 21–24

```
23 Вызывает memcpy(m_data.entryPointCode, code, sizeof(m_data.entryPointCode))
```

<a id="sym-993881"></a>

## ModulePatch::RegisterPrePatchHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 27 · function

```
void ModulePatch::RegisterPrePatchHooks(uint16_t moduleIndex,uint32_t firstRva,uint32_t lastRva)
```

AST · строки 27–32

```
29 Записывает в m_data.prePatchHookModuleIndex значение moduleIndex
30 Записывает в m_data.firstPrePatchHook значение firstRva
31 Записывает в m_data.lastPrePatchHook значение lastRva
```

<a id="sym-993882"></a>

## ModulePatch::RegisterPostPatchHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 35 · function

```
void ModulePatch::RegisterPostPatchHooks(uint16_t moduleIndex,uint32_t firstRva,uint32_t lastRva)
```

AST · строки 35–40

```
37 Записывает в m_data.postPatchHookModuleIndex значение moduleIndex
38 Записывает в m_data.firstPostPatchHook значение firstRva
39 Записывает в m_data.lastPostPatchHook значение lastRva
```

<a id="sym-993883"></a>

## ModulePatch::RegisterSecurityCookie

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 43 · function

```
void ModulePatch::RegisterSecurityCookie(uint32_t originalRva,uint32_t patchRva)
```

AST · строки 43–47

```
45 Записывает в m_data.originalCookieRva значение originalRva
46 Записывает в m_data.patchCookieRva значение patchRva
```

<a id="sym-993884"></a>

## ModulePatch::RegisterUe4NameTable

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 50 · function

```
void ModulePatch::RegisterUe4NameTable(uint32_t originalRva,uint32_t patchRva)
```

AST · строки 50–54

```
52 Записывает в m_data.originalUe4NameTableRva значение originalRva
53 Записывает в m_data.patchUe4NameTableRva значение patchRva
```

<a id="sym-993885"></a>

## ModulePatch::RegisterUe4ObjectArray

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 57 · function

```
void ModulePatch::RegisterUe4ObjectArray(uint32_t originalRva,uint32_t patchRva)
```

AST · строки 57–61

```
59 Записывает в m_data.originalUe4ObjectArrayRva значение originalRva
60 Записывает в m_data.patchUe4NameTableRva значение patchRva
```

<a id="sym-993886"></a>

## ModulePatch::RegisterDllMain

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 64 · function

```
void ModulePatch::RegisterDllMain(uint32_t rva)
```

Выполняет присваивание m_data.dllMainRva из rva. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в m_data.dllMainRva значение rva
```

<a id="sym-993887"></a>

## ModulePatch::RegisterPreEntryPointRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 70 · function

```
void ModulePatch::RegisterPreEntryPointRelocation(const relocations::Record & record)
```

AST · строки 70–79

```
73 Если (!appSettings::g_installCompiledPatchesMultiProcess->GetValue())
75   Завершает вызов без значения
78 Вызывает m_data.preEntryPointRelocations.emplace_back(record)
```

<a id="sym-993888"></a>

## ModulePatch::RegisterPostEntryPointRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 82 · function

```
void ModulePatch::RegisterPostEntryPointRelocation(const relocations::Record & record)
```

AST · строки 82–91

```
85 Если (!appSettings::g_installCompiledPatchesMultiProcess->GetValue())
87   Завершает вызов без значения
90 Вызывает m_data.postEntryPointRelocations.emplace_back(record)
```

<a id="sym-993889"></a>

## ModulePatch::RegisterPatchedDynamicInitializer

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 94 · function

```
void ModulePatch::RegisterPatchedDynamicInitializer(uint32_t rva)
```

AST · строки 94–103

```
97 Если (!appSettings::g_installCompiledPatchesMultiProcess->GetValue())
99   Завершает вызов без значения
102 Вызывает m_data.patchedInitializers.emplace_back(rva)
```

<a id="sym-993890"></a>

## ModulePatch::RegisterFunctionPatch

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 106 · function

```
void ModulePatch::RegisterFunctionPatch(const functions::Record & record)
```

AST · строки 106–115

```
109 Если (!appSettings::g_installCompiledPatchesMultiProcess->GetValue())
111   Завершает вызов без значения
114 Вызывает m_data.functionPatches.emplace_back(record)
```

<a id="sym-993891"></a>

## ModulePatch::RegisterLibraryFunctionPatch

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 118 · function

```
void ModulePatch::RegisterLibraryFunctionPatch(const functions::LibraryRecord & record)
```

AST · строки 118–127

```
121 Если (!appSettings::g_installCompiledPatchesMultiProcess->GetValue())
123   Завершает вызов без значения
126 Вызывает m_data.libraryFunctionPatches.emplace_back(record)
```

<a id="sym-993892"></a>

## ModulePatch::GetExePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 130 · function

```
const std::wstring & ModulePatch::GetExePath(void) const
```

Границы Ctags · строки 130–133

```
132 Возвращает m_exePath
```

<a id="sym-993893"></a>

## ModulePatch::GetPdbPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 136 · function

```
const std::wstring & ModulePatch::GetPdbPath(void) const
```

Границы Ctags · строки 136–139

```
138 Возвращает m_pdbPath
```

<a id="sym-993894"></a>

## ModulePatch::GetToken

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 142 · function

```
size_t ModulePatch::GetToken(void) const
```

AST · строки 142–145

```
144 Возвращает m_token
```

<a id="sym-993895"></a>

## ModulePatch::GetData

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.cpp, строка 148 · function

```
const ModulePatch::Data & ModulePatch::GetData(void) const
```

Границы Ctags · строки 148–151

```
150 Возвращает m_data
```

<a id="sym-993896"></a>

## ModulePatch::ModulePatch

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 51 · prototype

```
ModulePatch::ModulePatch(const std::wstring & exePath,const std::wstring & pdbPath,size_t token)
```

[Разбор связанной реализации](symbols-0994.md#sym-993879)

<a id="sym-993897"></a>

## ModulePatch::RegisterEntryPointCode

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 53 · prototype

```
void ModulePatch::RegisterEntryPointCode(const uint8_t * code)
```

[Разбор связанной реализации](symbols-0994.md#sym-993880)

<a id="sym-993898"></a>

## ModulePatch::RegisterPrePatchHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 55 · prototype

```
void ModulePatch::RegisterPrePatchHooks(uint16_t moduleIndex,uint32_t firstRva,uint32_t lastRva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993881)

<a id="sym-993899"></a>

## ModulePatch::RegisterPostPatchHooks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 56 · prototype

```
void ModulePatch::RegisterPostPatchHooks(uint16_t moduleIndex,uint32_t firstRva,uint32_t lastRva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993882)

<a id="sym-993900"></a>

## ModulePatch::RegisterSecurityCookie

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 59 · prototype

```
void ModulePatch::RegisterSecurityCookie(uint32_t originalRva,uint32_t patchRva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993883)

Комментарий исходника

```
Security cookie
```

<a id="sym-993901"></a>

## ModulePatch::RegisterUe4NameTable

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 62 · prototype

```
void ModulePatch::RegisterUe4NameTable(uint32_t originalRva,uint32_t patchRva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993884)

Комментарий исходника

```
UE4-specific
```

<a id="sym-993902"></a>

## ModulePatch::RegisterUe4ObjectArray

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 63 · prototype

```
void ModulePatch::RegisterUe4ObjectArray(uint32_t originalRva,uint32_t patchRva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993885)

<a id="sym-993903"></a>

## ModulePatch::RegisterDllMain

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 65 · prototype

```
void ModulePatch::RegisterDllMain(uint32_t rva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993886)

<a id="sym-993904"></a>

## ModulePatch::RegisterPreEntryPointRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 67 · prototype

```
void ModulePatch::RegisterPreEntryPointRelocation(const relocations::Record & record)
```

[Разбор связанной реализации](symbols-0994.md#sym-993887)

<a id="sym-993905"></a>

## ModulePatch::RegisterPostEntryPointRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 68 · prototype

```
void ModulePatch::RegisterPostEntryPointRelocation(const relocations::Record & record)
```

[Разбор связанной реализации](symbols-0994.md#sym-993888)

<a id="sym-993906"></a>

## ModulePatch::RegisterPatchedDynamicInitializer

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 70 · prototype

```
void ModulePatch::RegisterPatchedDynamicInitializer(uint32_t rva)
```

[Разбор связанной реализации](symbols-0994.md#sym-993889)

<a id="sym-993907"></a>

## ModulePatch::RegisterFunctionPatch

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 72 · prototype

```
void ModulePatch::RegisterFunctionPatch(const functions::Record & record)
```

[Разбор связанной реализации](symbols-0994.md#sym-993890)

<a id="sym-993908"></a>

## ModulePatch::RegisterLibraryFunctionPatch

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 73 · prototype

```
void ModulePatch::RegisterLibraryFunctionPatch(const functions::LibraryRecord & record)
```

[Разбор связанной реализации](symbols-0994.md#sym-993891)

<a id="sym-993909"></a>

## ModulePatch::GetExePath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 75 · prototype

```
const std::wstring & ModulePatch::GetExePath(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993892)

<a id="sym-993910"></a>

## ModulePatch::GetPdbPath

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 76 · prototype

```
const std::wstring & ModulePatch::GetPdbPath(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993893)

<a id="sym-993911"></a>

## ModulePatch::GetToken

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 77 · prototype

```
size_t ModulePatch::GetToken(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993894)

<a id="sym-993912"></a>

## ModulePatch::GetData

Source/Developer/Windows/LiveCodingServer/Private/External/LC_ModulePatch.h, строка 79 · prototype

```
const Data & ModulePatch::GetData(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-993913"></a>

## __unDName

Source/Developer/Windows/LiveCodingServer/Private/External/LC_NameMangling.cpp, строка 16 · prototype

```
char * __cdecl __unDName(char * buffer,const char * mangled,int buflen,malloc_func_t memget,free_func_t memfree,unsigned short flags)
```

Комментарий исходника

```
undocumented function found in MSVC CRT
```

<a id="sym-993914"></a>

## nameMangling::UndecorateSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_NameMangling.cpp, строка 19 · function

```
std::string nameMangling::UndecorateSymbol(const char * symbolName,uint16_t flags)
```

AST · строки 19–25

```
21 Объявляет — char buffer[65536];
22 Вызывает __unDName(buffer, symbolName, 65536, malloc, free, flags)
24 Возвращает std::string(buffer)
```

<a id="sym-993915"></a>

## nameMangling::UndecorateSymbolWide

Source/Developer/Windows/LiveCodingServer/Private/External/LC_NameMangling.cpp, строка 28 · function

```
std::wstring nameMangling::UndecorateSymbolWide(const char * symbolName,uint16_t flags)
```

AST · строки 28–34

```
30 Объявляет — char buffer[65536];
31 Вызывает __unDName(buffer, symbolName, 65536, malloc, free, flags)
33 Возвращает string::ToWideString(buffer)
```

<a id="sym-993916"></a>

## nameMangling::UndecorateSymbol

Source/Developer/Windows/LiveCodingServer/Private/External/LC_NameMangling.h, строка 33 · prototype

```
std::string nameMangling::UndecorateSymbol(const char * symbolName,uint16_t flags)
```

[Разбор связанной реализации](symbols-0994.md#sym-993914)

Комментарий исходника

```
0x0001	Remove leading underscores from Microsoft extended keywords
0x0002	Disable expansion of Microsoft extended keywords
0x0004	Disable expansion of return type for primary declaration
0x0008	Disable expansion of the declaration model
0x0010	Disable expansion of the declaration language specifier
0x0060	Disable all modifiers on the 'this' type
0x0080	Disable expansion of access specifiers for members
0x0100	Disable expansion of 'throw-signatures' for functions and pointers to functions
0x0200	Disable expansion of 'static' or 'virtual'ness of members
0x0400	Disable expansion of Microsoft model for UDT returns
0x0800	Undecorate 32 - bit decorated names
0x1000	Crack only the name for primary declaration
return just[scope::]name. Does expand template params
0x2000	Input is just a type encoding; compose an abstract declarator
0x8000	Disable enum / class / struct / union prefix
0x20000	Disable expansion of __ptr64 keyword -> this cannot be used because it doesn't fit into 16-bit flags
```

<a id="sym-993917"></a>

## nameMangling::UndecorateSymbolWide

Source/Developer/Windows/LiveCodingServer/Private/External/LC_NameMangling.h, строка 34 · prototype

```
std::wstring nameMangling::UndecorateSymbolWide(const char * symbolName,uint16_t flags)
```

[Разбор связанной реализации](symbols-0994.md#sym-993915)

<a id="sym-993918"></a>

## OutputFile::OutputFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_OutputFile.cpp, строка 15 · function

```
OutputFile::OutputFile(const wchar_t * logFilePath)
```

AST · строки 15–27

```
16 Инициализирует — : m_logFile(nullptr)
18 Записывает в m_logFile значение ::CreateFileW(logFilePath, GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr)
19 Если (m_logFile == INVALID_HANDLE_VALUE)
21   Вызывает LC_ERROR_USER("Cannot obtain handle for file %S. Error: 0x%X", logFilePath, ::GetLastError())
23 Иначе
25   Вызывает LC_LOG_USER("Creating log file at %S", Filesystem::NormalizePath(logFilePath).GetString())
```

<a id="sym-993919"></a>

## OutputFile::~OutputFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_OutputFile.cpp, строка 30 · function

```
OutputFile::~OutputFile(void)
```

AST · строки 30–33

```
32 Вызывает ::CloseHandle(m_logFile)
```

<a id="sym-993920"></a>

## OutputFile::Log

Source/Developer/Windows/LiveCodingServer/Private/External/LC_OutputFile.cpp, строка 36 · function

```
void OutputFile::Log(const char * msg)
```

Передаёт управление WriteToFile с аргументами msg. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает WriteToFile(msg)
```

<a id="sym-993921"></a>

## OutputFile::WriteToFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_OutputFile.cpp, строка 42 · function

```
void OutputFile::WriteToFile(const char * text)
```

AST · строки 42–51

```
44 Объявляет — const bool isValidFile = (m_logFile && (m_logFile != INVALID_HANDLE_VALUE));
45 Если (isValidFile)
47   Объявляет — DWORD bytesWritten = 0u;
48   Объявляет — const size_t length = strlen(text);
49   Вызывает ::WriteFile(m_logFile, text, static_cast<DWORD>(length), &bytesWritten, nullptr)
```

<a id="sym-993922"></a>

## OutputFile::OutputFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_OutputFile.h, строка 15 · prototype

```
OutputFile::OutputFile(const wchar_t * logFilePath)
```

[Разбор связанной реализации](symbols-0994.md#sym-993918)

<a id="sym-993923"></a>

## OutputFile::~OutputFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_OutputFile.h, строка 16 · prototype

```
OutputFile::~OutputFile(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993919)

<a id="sym-993924"></a>

## OutputFile::Log

Source/Developer/Windows/LiveCodingServer/Private/External/LC_OutputFile.h, строка 18 · prototype

```
void OutputFile::Log(const char * msg)
```

[Разбор связанной реализации](symbols-0994.md#sym-993920)

<a id="sym-993925"></a>

## OutputFile::WriteToFile

Source/Developer/Windows/LiveCodingServer/Private/External/LC_OutputFile.h, строка 21 · prototype

```
void OutputFile::WriteToFile(const char * text)
```

[Разбор связанной реализации](symbols-0994.md#sym-993921)

<a id="sym-993926"></a>

## __anon2813f4c90111::Install

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.cpp, строка 24 · function

```
void __anon2813f4c90111::Install(Process::Handle processHandle,void * address,const Assembler::Instruction & instruction)
```

AST · строки 24–28

```
26 Вызывает Process::WriteProcessMemory(processHandle, address, instruction.machineCode, instruction.size)
27 Вызывает Process::FlushInstructionCache(processHandle, address, instruction.size)
```

<a id="sym-993927"></a>

## __anon2813f4c90111::Install

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.cpp, строка 32 · function

```
void __anon2813f4c90111::Install(Process::Handle processHandle,void * address,const Assembler::SizedInstruction<N> & instruction)
```

AST · строки 32–36

```
34 Вызывает Process::WriteProcessMemory(processHandle, address, instruction.machineCode, N)
35 Вызывает Process::FlushInstructionCache(processHandle, address, N)
```

<a id="sym-993928"></a>

## patch::InstallNOPs

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.cpp, строка 40 · function

```
void patch::InstallNOPs(Process::Handle processHandle,void * address,uint8_t size)
```

AST · строки 40–44

```
42 Объявляет — const Assembler::Instruction& nop = Assembler::MakeNOP(size);
43 Вызывает Install(processHandle, address, nop)
```

<a id="sym-993929"></a>

## patch::InstallJumpToSelf

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.cpp, строка 47 · function

```
void patch::InstallJumpToSelf(Process::Handle processHandle,void * address)
```

Передаёт управление InstallRelativeShortJump с аргументами processHandle, address, address. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает InstallRelativeShortJump(processHandle, address, address)
```

<a id="sym-993930"></a>

## patch::InstallRelativeShortJump

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.cpp, строка 53 · function

```
void patch::InstallRelativeShortJump(Process::Handle processHandle,void * address,void * destination)
```

AST · строки 53–63

```
55 Объявляет — char* oldFuncAddr = static_cast<char*>(address);
56 Объявляет — char* newFuncAddr = static_cast<char*>(destination);
58 Объявляет — const ptrdiff_t displacement = newFuncAddr - oldFuncAddr;
59 Вызывает LC_ASSERT(displacement >= std::numeric_limits<int8_t>::min(), "Displacement is out-of-range.")
60 Вызывает LC_ASSERT(displacement <= std::numeric_limits<int8_t>::max(), "Displacement is out-of-range.")
62 Вызывает Install(processHandle, address, Assembler::MakeJMP8Relative(static_cast<int8_t>(displacement)))
```

<a id="sym-993931"></a>

## patch::InstallRelativeNearJump

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.cpp, строка 66 · function

```
void patch::InstallRelativeNearJump(Process::Handle processHandle,void * address,void * destination)
```

AST · строки 66–76

```
68 Объявляет — char* oldFuncAddr = static_cast<char*>(address);
69 Объявляет — char* newFuncAddr = static_cast<char*>(destination);
71 Объявляет — const ptrdiff_t displacement = newFuncAddr - oldFuncAddr;
72 Вызывает LC_ASSERT(displacement >= std::numeric_limits<int32_t>::min(), "Displacement is out-of-range.")
73 Вызывает LC_ASSERT(displacement <= std::numeric_limits<int32_t>::max(), "Displacement is out-of-range.")
75 Вызывает Install(processHandle, address, Assembler::MakeJMP32Relative(static_cast<int32_t>(displacement)))
```

<a id="sym-993932"></a>

## patch::InstallNOPs

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.h, строка 15 · prototype

```
void patch::InstallNOPs(Process::Handle processHandle,void * address,uint8_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993928)

<a id="sym-993933"></a>

## patch::InstallJumpToSelf

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.h, строка 16 · prototype

```
void patch::InstallJumpToSelf(Process::Handle processHandle,void * address)
```

[Разбор связанной реализации](symbols-0994.md#sym-993929)

<a id="sym-993934"></a>

## patch::InstallRelativeShortJump

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.h, строка 18 · prototype

```
void patch::InstallRelativeShortJump(Process::Handle processHandle,void * address,void * destination)
```

[Разбор связанной реализации](symbols-0994.md#sym-993930)

<a id="sym-993935"></a>

## patch::InstallRelativeNearJump

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Patch.h, строка 19 · prototype

```
void patch::InstallRelativeNearJump(Process::Handle processHandle,void * address,void * destination)
```

[Разбор связанной реализации](symbols-0994.md#sym-993931)

<a id="sym-993936"></a>

## freeList::Initialize

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.cpp, строка 26 · function

```
void * freeList::Initialize(void * memoryBlock,size_t memorySize,size_t originalElementSize,size_t alignment,size_t headerSize)
```

AST · строки 26–66

```
28 Операция — union { void* as_void; char* as_char; Slot* as_slot; }
39 Объявляет — const size_t minimumSize = sizeof(Slot*) > originalElementSize ? sizeof(Slot*) : originalElementSize;
40 Объявляет — const size_t elementSize = bitUtil::RoundUpToMultiple(minimumSize, alignment);
43 Записывает в as_void значение memoryBlock
44 Записывает в as_char значение pointer::AlignTop<char*>(as_char + headerSize, alignment)
47 Объявляет — Slot* next = as_slot;
50 Объявляет — const size_t numElements = (static_cast<char*>(memoryBlock) + memorySize - as_char) / elementSize;
52 Обновляет as_char операцией += с elementSize
55 Объявляет — Slot* runner = next;
56 Цикл — for (size_t i = 1u; i < numElements; ++i)
58   Записывает в runner->next значение as_slot
59   Записывает в runner значение as_slot
60   Обновляет as_char операцией += с elementSize
63 Записывает в runner->next значение nullptr
65 Возвращает next
```

<a id="sym-993937"></a>

## PoolAllocator::PoolAllocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.cpp, строка 71 · function

```
PoolAllocator::PoolAllocator(const char * name,size_t maxElementSize,size_t maxAlignment,size_t growSize)
```

AST · строки 71–81

```
72 Инициализирует — : m_freeList(nullptr) , m_threadPolicy() , m_maxSize(maxElementSize) , m_maxAlignment(maxAlignment) , m_growSize(growSize) , m_name(name) , m_stats() , m_blockList(nullptr)
80 Пустое тело функции.
```

<a id="sym-993938"></a>

## PoolAllocator::~PoolAllocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.cpp, строка 85 · function

```
PoolAllocator::~PoolAllocator(void)
```

Передаёт управление Purge без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Purge()
```

<a id="sym-993939"></a>

## PoolAllocator::Allocate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.cpp, строка 92 · function

```
void * PoolAllocator::Allocate(size_t size,size_t alignment)
```

AST · строки 92–122

```
94 Вызывает LC_ASSERT(size <= m_maxSize, "Size of allocation too large for pool allocator.")
95 Вызывает LC_ASSERT(alignment <= m_maxAlignment, "Alignment of allocation too large for pool allocator.")
97 Вызывает m_threadPolicy.Enter()
99 Если (!m_freeList)
102   Объявляет — void* block = VirtualMemory::Allocate(m_growSize);
105   Записывает в m_freeList значение freeList::Initialize(block, m_growSize, m_maxSize, m_maxAlignment, sizeof(BlockHeader))
107   Вызывает m_stats.RegisterAllocation(m_growSize)
110   Объявляет — BlockHeader* header = static_cast<BlockHeader*>(block);
111   Записывает в header->next значение m_blockList
112   Записывает в m_blockList значение header
116 Объявляет — freeList::Slot* head = static_cast<freeList::Slot*>(m_freeList);
117 Записывает в m_freeList значение head->next
119 Вызывает m_threadPolicy.Leave()
121 Возвращает head
```

<a id="sym-993940"></a>

## PoolAllocator::Free

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.cpp, строка 126 · function

```
void PoolAllocator::Free(void * ptr,size_t)
```

AST · строки 126–142

```
128 Если (!ptr)
130   Завершает вызов без значения
133 Вызывает m_threadPolicy.Enter()
135 Объявляет — freeList::Slot* head = static_cast<freeList::Slot*>(ptr);
138 Записывает в head->next значение static_cast<freeList::Slot*>(m_freeList)
139 Записывает в m_freeList значение head
141 Вызывает m_threadPolicy.Leave()
```

<a id="sym-993941"></a>

## PoolAllocator::Purge

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.cpp, строка 146 · function

```
void PoolAllocator::Purge(void)
```

AST · строки 146–162

```
148 Вызывает m_threadPolicy.Enter()
150 Объявляет — BlockHeader* header = m_blockList;
151 Цикл с условием — while (header)
153   Объявляет — BlockHeader* temp = header;
154   Записывает в header значение header->next
155   Вызывает VirtualMemory::Free(temp)
157   Вызывает m_stats.UnregisterAllocation(m_growSize)
159 Записывает в m_blockList значение nullptr
161 Вызывает m_threadPolicy.Leave()
```

<a id="sym-993942"></a>

## PoolAllocator::PrintStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.cpp, строка 166 · function

```
void PoolAllocator::PrintStats(void) const
```

Передаёт управление m_stats.Print с аргументами m_name. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает m_stats.Print(m_name)
```

<a id="sym-993943"></a>

## PoolAllocator::GetStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.cpp, строка 173 · function

```
const AllocatorStats & PoolAllocator::GetStats(void) const
```

Границы Ctags · строки 173–176

```
175 Возвращает m_stats
```

<a id="sym-993944"></a>

## PoolAllocatorSingleThreadPolicy::Enter

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 16 · function

```
void PoolAllocatorSingleThreadPolicy::Enter(void)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-993945"></a>

## PoolAllocatorSingleThreadPolicy::Leave

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 17 · function

```
void PoolAllocatorSingleThreadPolicy::Leave(void)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-993946"></a>

## PoolAllocatorMultiThreadPolicy::Enter

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 23 · function

```
void PoolAllocatorMultiThreadPolicy::Enter(void)
```

Передаёт управление m_cs.Enter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает m_cs.Enter()
```

<a id="sym-993947"></a>

## PoolAllocatorMultiThreadPolicy::Leave

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 28 · function

```
void PoolAllocatorMultiThreadPolicy::Leave(void)
```

Передаёт управление m_cs.Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает m_cs.Leave()
```

<a id="sym-993948"></a>

## PoolAllocator::PoolAllocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 43 · prototype

```
PoolAllocator::PoolAllocator(const char * name,size_t maxElementSize,size_t maxAlignment,size_t growSize)
```

[Разбор связанной реализации](symbols-0994.md#sym-993937)

<a id="sym-993949"></a>

## PoolAllocator::~PoolAllocator

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 44 · prototype

```
PoolAllocator::~PoolAllocator(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993938)

<a id="sym-993950"></a>

## PoolAllocator::Allocate

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 46 · prototype

```
void * PoolAllocator::Allocate(size_t size,size_t alignment)
```

[Разбор связанной реализации](symbols-0994.md#sym-993939)

<a id="sym-993951"></a>

## PoolAllocator::Free

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 47 · prototype

```
void PoolAllocator::Free(void * ptr,size_t size)
```

[Разбор связанной реализации](symbols-0994.md#sym-993940)

<a id="sym-993952"></a>

## PoolAllocator::Purge

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 49 · prototype

```
void PoolAllocator::Purge(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993941)

<a id="sym-993953"></a>

## PoolAllocator::PrintStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 51 · prototype

```
void PoolAllocator::PrintStats(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993942)

<a id="sym-993954"></a>

## PoolAllocator::GetStats

Source/Developer/Windows/LiveCodingServer/Private/External/LC_PoolAllocator.h, строка 53 · prototype

```
const AllocatorStats & PoolAllocator::GetStats(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993943)

<a id="sym-993955"></a>

## relocations::WouldPatchRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.cpp, строка 18 · function

```
bool relocations::WouldPatchRelocation(const ImmutableString & dstSymbolName)
```

AST · строки 18–46

```
20 Если (symbols::IsExceptionRelatedSymbol(dstSymbolName))
22   Возвращает false
24 Иначе
24   Если (symbols::IsVTable(dstSymbolName))
26     Возвращает false
28   Иначе
28     Если (symbols::IsRuntimeCheckRelatedSymbol(dstSymbolName))
30       Возвращает false
32     Иначе
32       Если (symbols::IsImageBaseRelatedSymbol(dstSymbolName))
34         Возвращает false
36       Иначе
36         Если (symbols::IsTlsArrayRelatedSymbol(dstSymbolName))
38           Возвращает false
40         Иначе
40           Если (string::Contains(dstSymbolName.c_str(), "$__resumable"))
42             Возвращает false
45 Возвращает true
```

<a id="sym-993956"></a>

## relocations::WouldPatchRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.cpp, строка 49 · function

```
bool relocations::WouldPatchRelocation(const coff::Relocation * relocation,const coff::CoffDB * coffDb,const ImmutableString & srcSymbolName,const ModuleCache::FindSymbolData & originalData)
```

AST · строки 49–113

```
57 Объявляет — const coff::Relocation::Type::Enum type = relocation->type;
58 Объявляет — const uint32_t characteristics = coff::GetRelocationDestinationSectionCharacteristics(coffDb, relocation);
60 Если (coffDetail::IsReadSection(characteristics) && !coffDetail::IsWriteSection(characteristics) && !coffDetail::IsCodeSection(characteristics))
62   Возвращает false
64 Иначе
64   Если (symbols::IsExceptionRelatedSymbol(srcSymbolName))
66     Возвращает false
69 Выбор ветви — switch (type)
71   Ветка coff::Relocation::Type::RELATIVE
73   Ветка препроцессора — #if LC_64_BIT
74     Ветка coff::Relocation::Type::RELATIVE_OFFSET_1
75     Ветка coff::Relocation::Type::RELATIVE_OFFSET_2
76     Ветка coff::Relocation::Type::RELATIVE_OFFSET_3
77     Ветка coff::Relocation::Type::RELATIVE_OFFSET_4
78     Ветка coff::Relocation::Type::RELATIVE_OFFSET_5
80   Возвращает true
82   Ветка coff::Relocation::Type::SECTION_RELATIVE
84     Объявляет — const ImmutableString& sectionName = coff::GetTlsSectionName();
85     Объявляет — const symbols::ImageSection* imageSection = symbols::FindImageSectionByName(originalData.data->imageSectionDb, sectionName);
86     Если (imageSection)
88       Возвращает true
91     Возвращает false
94   Ветка coff::Relocation::Type::VA_32
95   Ветка препроцессора — #if LC_64_BIT
96     Возвращает false
97     Ветка препроцессора — #else
98       Возвращает true
101   Ветка coff::Relocation::Type::RVA_32
102     Возвращает true
104   Ветка препроцессора — #if LC_64_BIT
105     Ветка coff::Relocation::Type::VA_64
106       Возвращает true
109   Ветка coff::Relocation::Type::UNKNOWN
110   Ветка default
111     Возвращает false
```

<a id="sym-993957"></a>

## relocations::PatchRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.cpp, строка 116 · function

```
relocations::Record relocations::PatchRelocation(const coff::Relocation * relocation,const coff::CoffDB * coffDb,const types::StringSet & forceRelocationSymbols,const ModuleCache * moduleCache,const ImmutableString & srcSymbolName,const ImmutableString & dstSymbolName,const symbols::Symbol * srcSymbol,size_t newModuleIndex,void * newModuleBases[],bool forceBackwards)
```

AST · строки 116–465

```
132 Объявляет — Record record = { coff::Relocation::Type::UNKNOWN, 0u, 0u, {} };
134 Объявляет — const coff::Relocation::Type::Enum type = relocation->type;
135 Объявляет — const uint32_t characteristics = coff::GetRelocationDestinationSectionCharacteristics(coffDb, relocation);
137 Объявляет — const bool forceRelocation = (forceRelocationSymbols.find(dstSymbolName) != forceRelocationSymbols.end());
138 Если (!forceRelocation)
141   Если (coffDetail::IsReadSection(characteristics) && !coffDetail::IsWriteSection(characteristics) && !coffDetail::IsCodeSection(characteristics))
143     Вызывает LC_LOG_DEV("Ignoring relocation to %s because it is read-only", dstSymbolName.c_str())
144     Возвращает record
151   Если (symbols::IsExceptionRelatedSymbol(srcSymbolName))
153     Вызывает LC_LOG_DEV("Ignoring relocation from %s because it is exception-related", srcSymbolName.c_str())
154     Возвращает record
157   Если (symbols::IsExceptionRelatedSymbol(dstSymbolName))
159     Вызывает LC_LOG_DEV("Ignoring relocation to %s because it is exception-related", dstSymbolName.c_str())
160     Возвращает record
165   Если (symbols::IsVTable(dstSymbolName))
167     Вызывает LC_LOG_DEV("Ignoring relocation to %s because it is a vtable", dstSymbolName.c_str())
168     Возвращает record
171   Если (symbols::IsRuntimeCheckRelatedSymbol(dstSymbolName))
174     Вызывает LC_LOG_DEV("Ignoring relocation to %s because it belongs to runtime checks", dstSymbolName.c_str())
175     Возвращает record
178   Если (symbols::IsImageBaseRelatedSymbol(dstSymbolName))
181     Вызывает LC_LOG_DEV("Ignoring relocation to %s", dstSymbolName.c_str())
182     Возвращает record
195   Если (symbols::IsTlsArrayRelatedSymbol(dstSymbolName))
199     Вызывает LC_LOG_DEV("Ignoring relocation to %s", dstSymbolName.c_str())
200     Возвращает record
203   Если (string::Contains(dstSymbolName.c_str(), "$__resumable"))
205     Вызывает LC_LOG_DEV("Ignoring relocation to %s", dstSymbolName.c_str())
206     Возвращает record
211 Объявляет — bool backwards = forceBackwards || symbols::IsUEReversePatchSymbol(dstSymbolName) || symbols::IsUEReversePatchSymbol(srcSymbolName);
217 Объявляет — const ModuleCache::FindSymbolData originalData = backwards ? moduleCache->FindSymbolByNameBackwards(ModuleCache::SEARCH_ALL_MODULES, dstSymbolName) : moduleCache->FindSymbolByName(newModuleIndex, dstSymbolName);
219 Объявляет — const symbols::Symbol* originalSymbol = originalData.symbol;
220 Если (!originalSymbol)
223   Возвращает record
229 Объявляет — uint32_t originalRva = originalSymbol->rva;
232 Если ((relocation->dstOffset == 0u) && (coff::IsFunctionSymbol(relocation->dstSymbolType)))
234   Объявляет — const types::vector<uint32_t>& thunkRvas = symbols::FindThunkTableEntriesByRVA(originalData.data->thunkDb, originalRva);
235   Если (thunkRvas.size() != 0u)
238     Записывает в originalRva значение thunkRvas[0]
243 Выбор ветви — switch (type)
245   Ветка coff::Relocation::Type::RELATIVE
247   Ветка препроцессора — #if LC_64_BIT
248     Ветка coff::Relocation::Type::RELATIVE_OFFSET_1
249     Ветка coff::Relocation::Type::RELATIVE_OFFSET_2
250     Ветка coff::Relocation::Type::RELATIVE_OFFSET_3
251     Ветка coff::Relocation::Type::RELATIVE_OFFSET_4
252     Ветка coff::Relocation::Type::RELATIVE_OFFSET_5
255   Записывает в record.relocationType значение relocation->type
256   Записывает в record.patchIndex значение static_cast<uint16_t>(originalData.data->index)
257   Записывает в record.newModuleRva значение srcSymbol->rva + relocation->srcRva
258   Записывает в record.data.relativeRelocation.originalModuleRva значение originalRva + relocation->dstOffset
261   Объявляет — const uint32_t relocationSize = 4u + coff::Relocation::Type::GetByteDistance(type);
263   Объявляет — const size_t count = originalData.data->processes.size();
264   Цикл — for (size_t p = 0u; p < count; ++p)
266     Объявляет — void* moduleBase = originalData.data->processes[p].moduleBase;
267     Объявляет — Process::Handle processHandle = originalData.data->processes[p].processHandle;
268     Объявляет — void* newModuleBase = newModuleBases[p];
272     Объявляет — void* relocationAddress = pointer::Offset<void*>(newModuleBase, srcSymbol->rva + relocation->srcRva);
274     Объявляет — const void* originalAddress = pointer::Offset<const void*>(moduleBase, originalRva + relocation->dstOffset);
276     Ветка препроцессора — #if LC_64_BIT
277       Объявляет — const void* byteFollowingRelocation = pointer::Offset<const void*>(relocationAddress, relocationSize);
278       Объявляет — const int64_t displacement64 = pointer::Displacement<int64_t>(byteFollowingRelocation, originalAddress);
281       Объявляет — const bool tooFarAhead = (displacement64 > 0x7FFFFFFFll);
282       Объявляет — const bool tooFarBehind = (displacement64 < -0x7FFFFFFFll);
283       Если (tooFarAhead || tooFarBehind)
285         Вызывает LC_ERROR_DEV("Unable to reach address with 32-bit relative relocation. Ignoring relocation.")
286         Переходит к следующей итерации — continue;
289       Объявляет — const uint32_t displacement = static_cast<uint32_t>(displacement64);
290       Ветка препроцессора — #else
296         Объявляет — const void* byteFollowingRelocation = pointer::Offset<const void*>(relocationAddress, relocationSize);
297         Объявляет — const uint32_t displacement = pointer::Displacement<uint32_t>(byteFollowingRelocation, originalAddress);
300     Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, displacement)
303     Вызывает LC_LOG_DEV("Patched relocation from symbol %d:%s to %d:%s at 0x%p (0x%x + 0x%x) (relative offset)", newModuleIndex, srcSymbolName.c_str(), record.patchIndex, dstSymbolName.c_str(), record.patchIndex, newModuleBase, srcSymbol->rva, relocation->srcRva)
307   Выходит из ближайшего цикла или switch — break;
309   Ветка coff::Relocation::Type::SECTION_RELATIVE
315     Объявляет — const ImmutableString& sectionName = coff::GetTlsSectionName();
316     Объявляет — const symbols::ImageSection* imageSection = symbols::FindImageSectionByName(originalData.data->imageSectionDb, sectionName);
317     Если (imageSection)
319       Объявляет — const uint32_t originalSectionRva = imageSection->rva;
320       Объявляет — const uint32_t sectionRelativeRva = originalSymbol->rva - originalSectionRva;
322       Записывает в record.relocationType значение relocation->type
323       Записывает в record.patchIndex значение static_cast<uint16_t>(originalData.data->index)
324       Записывает в record.newModuleRva значение srcSymbol->rva + relocation->srcRva
325       Записывает в record.data.sectionRelativeRelocation.sectionRelativeRva значение sectionRelativeRva
327       Объявляет — const size_t count = originalData.data->processes.size();
328       Цикл — for (size_t p = 0u; p < count; ++p)
330         Объявляет — Process::Handle processHandle = originalData.data->processes[p].processHandle;
331         Объявляет — void* newModuleBase = newModuleBases[p];
335         Объявляет — void* relocationAddress = pointer::Offset<void*>(newModuleBase, srcSymbol->rva + relocation->srcRva);
337         Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, sectionRelativeRva)
340         Вызывает LC_LOG_DEV("Patched relocation from symbol %d:%s to %d:%s at 0x%p (0x%x + 0x%x) (section relative)", newModuleIndex, srcSymbolName.c_str(), record.patchIndex, dstSymbolName.c_str(), newModuleBase, srcSymbol->rva, relocation->srcRva)
344     Иначе
346       Вызывает LC_ERROR_DEV("Could not patch relocation of type %s (%d) to symbol %s", coff::Relocation::Type::ToString(type), type, dstSymbolName.c_str())
347       Возвращает record
350     Выходит из ближайшего цикла или switch — break;
352   Ветка coff::Relocation::Type::VA_32
354     Ветка препроцессора — #if LC_64_BIT
357       Вызывает LC_ERROR_DEV("Ignoring relocation of type %s (%d) to symbol %s", coff::Relocation::Type::ToString(type), type, dstSymbolName.c_str())
358       Возвращает record
359       Ветка препроцессора — #else
360         Записывает в record.relocationType значение relocation->type
361         Записывает в record.patchIndex значение static_cast<uint16_t>(originalData.data->index)
362         Записывает в record.newModuleRva значение srcSymbol->rva + relocation->srcRva
363         Записывает в record.data.va32Relocation.originalModuleRva значение originalRva + relocation->dstOffset
365         Объявляет — const size_t count = originalData.data->processes.size();
366         Цикл — for (size_t p = 0u; p < count; ++p)
368           Объявляет — void* moduleBase = originalData.data->processes[p].moduleBase;
369           Объявляет — Process::Handle processHandle = originalData.data->processes[p].processHandle;
370           Объявляет — void* newModuleBase = newModuleBases[p];
374           Объявляет — void* relocationAddress = pointer::Offset<void*>(newModuleBase, srcSymbol->rva + relocation->srcRva);
376           Объявляет — const void* originalAddress = pointer::Offset<const void*>(moduleBase, originalRva + relocation->dstOffset);
379           Объявляет — const uint32_t va = static_cast<uint32_t>(reinterpret_cast<uintptr_t>(originalAddress));
381           Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, va)
383           Вызывает LC_LOG_DEV("Patched relocation from symbol %s to %s at 0x%p (0x%x + 0x%x)", srcSymbolName.c_str(), dstSymbolName.c_str(), newModuleBase, srcSymbol->rva, relocation->srcRva)
387     Выходит из ближайшего цикла или switch — break;
389   Ветка coff::Relocation::Type::RVA_32
391     Записывает в record.relocationType значение relocation->type
392     Записывает в record.patchIndex значение static_cast<uint16_t>(originalData.data->index)
393     Записывает в record.newModuleRva значение srcSymbol->rva + relocation->srcRva
394     Записывает в record.data.rva32Relocation.originalModuleRva значение originalRva + relocation->dstOffset
396     Объявляет — const size_t count = originalData.data->processes.size();
397     Цикл — for (size_t p = 0u; p < count; ++p)
399       Объявляет — void* moduleBase = originalData.data->processes[p].moduleBase;
400       Объявляет — Process::Handle processHandle = originalData.data->processes[p].processHandle;
401       Объявляет — void* newModuleBase = newModuleBases[p];
405       Объявляет — void* relocationAddress = pointer::Offset<void*>(newModuleBase, srcSymbol->rva + relocation->srcRva);
407       Объявляет — const void* originalAddress = pointer::Offset<const void*>(moduleBase, originalRva + relocation->dstOffset);
412       Объявляет — const int64_t displacementToNewBase = pointer::Displacement<int64_t>(newModuleBase, originalAddress);
413       Объявляет — const int32_t displacement = static_cast<int32_t>(displacementToNewBase);
415       Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, displacement)
418       Вызывает LC_LOG_DEV("Patched relocation from symbol %d:%s to %d:%s at 0x%p (0x%x + 0x%x) (RVA_32)", newModuleIndex, srcSymbolName.c_str(), record.patchIndex, dstSymbolName.c_str(), newModuleBase, srcSymbol->rva, relocation->srcRva)
422     Выходит из ближайшего цикла или switch — break;
424   Ветка препроцессора — #if LC_64_BIT
425     Ветка coff::Relocation::Type::VA_64
427       Записывает в record.relocationType значение relocation->type
428       Записывает в record.patchIndex значение static_cast<uint16_t>(originalData.data->index)
429       Записывает в record.newModuleRva значение srcSymbol->rva + relocation->srcRva
430       Записывает в record.data.va64Relocation.originalModuleRva значение originalRva + relocation->dstOffset
432       Объявляет — const size_t count = originalData.data->processes.size();
433       Цикл — for (size_t p = 0u; p < count; ++p)
435         Объявляет — void* moduleBase = originalData.data->processes[p].moduleBase;
436         Объявляет — Process::Handle processHandle = originalData.data->processes[p].processHandle;
437         Объявляет — void* newModuleBase = newModuleBases[p];
441         Объявляет — void* relocationAddress = pointer::Offset<void*>(newModuleBase, srcSymbol->rva + relocation->srcRva);
443         Объявляет — const void* originalAddress = pointer::Offset<const void*>(moduleBase, originalRva + relocation->dstOffset);
446         Объявляет — const uint64_t va = static_cast<uint64_t>(reinterpret_cast<uintptr_t>(originalAddress));
448         Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, va)
451         Вызывает LC_LOG_DEV("Patched relocation from symbol %d:%s to %d:%s at 0x%p (0x%x + 0x%x) (VA_64)", newModuleIndex, srcSymbolName.c_str(), record.patchIndex, dstSymbolName.c_str(), newModuleBase, srcSymbol->rva, relocation->srcRva)
455       Выходит из ближайшего цикла или switch — break;
458   Ветка coff::Relocation::Type::UNKNOWN
459   Ветка default
460     Вызывает LC_ERROR_DEV("Unknown relocation type %s (%d)", coff::Relocation::Type::ToString(type), type)
461     Выходит из ближайшего цикла или switch — break;
464 Возвращает record
```

<a id="sym-993958"></a>

## relocations::PatchRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.cpp, строка 468 · function

```
void relocations::PatchRelocation(const Record & record,Process::Handle processHandle,void * processModuleBases[],void * newModuleBase)
```

AST · строки 468–554

```
476 Объявляет — void* moduleBase = processModuleBases[record.patchIndex];
477 Если (!moduleBase)
479   Завершает вызов без значения
482 Объявляет — void* relocationAddress = pointer::Offset<void*>(newModuleBase, record.newModuleRva);
484 Выбор ветви — switch (record.relocationType)
486   Ветка coff::Relocation::Type::RELATIVE
488   Ветка препроцессора — #if LC_64_BIT
489     Ветка coff::Relocation::Type::RELATIVE_OFFSET_1
490     Ветка coff::Relocation::Type::RELATIVE_OFFSET_2
491     Ветка coff::Relocation::Type::RELATIVE_OFFSET_3
492     Ветка coff::Relocation::Type::RELATIVE_OFFSET_4
493     Ветка coff::Relocation::Type::RELATIVE_OFFSET_5
496   Объявляет — const uint32_t relocationSize = 4u + coff::Relocation::Type::GetByteDistance(record.relocationType);
497   Объявляет — const void* originalAddress = pointer::Offset<const void*>(moduleBase, record.data.relativeRelocation.originalModuleRva);
499   Ветка препроцессора — #if LC_64_BIT
500     Объявляет — const void* byteFollowingRelocation = pointer::Offset<const void*>(relocationAddress, relocationSize);
501     Объявляет — const int64_t displacement64 = pointer::Displacement<int64_t>(byteFollowingRelocation, originalAddress);
502     Объявляет — const uint32_t displacement = static_cast<uint32_t>(displacement64);
503     Ветка препроцессора — #else
504       Объявляет — const void* byteFollowingRelocation = pointer::Offset<const void*>(relocationAddress, relocationSize);
505       Объявляет — const uint32_t displacement = pointer::Displacement<uint32_t>(byteFollowingRelocation, originalAddress);
508   Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, displacement)
510   Выходит из ближайшего цикла или switch — break;
512   Ветка coff::Relocation::Type::SECTION_RELATIVE
514     Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, record.data.sectionRelativeRelocation.sectionRelativeRva)
516     Выходит из ближайшего цикла или switch — break;
518   Ветка coff::Relocation::Type::VA_32
520     Ветка препроцессора — #if LC_32_BIT
521       Объявляет — const void* originalAddress = pointer::Offset<const void*>(moduleBase, record.data.va32Relocation.originalModuleRva);
522       Объявляет — const uint32_t va = static_cast<uint32_t>(reinterpret_cast<uintptr_t>(originalAddress));
524       Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, va)
527     Выходит из ближайшего цикла или switch — break;
529   Ветка coff::Relocation::Type::RVA_32
531     Объявляет — const void* originalAddress = pointer::Offset<const void*>(moduleBase, record.data.rva32Relocation.originalModuleRva);
532     Объявляет — const int64_t displacementToNewBase = pointer::Displacement<int64_t>(newModuleBase, originalAddress);
533     Объявляет — const int32_t displacement = static_cast<int32_t>(displacementToNewBase);
535     Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, displacement)
537     Выходит из ближайшего цикла или switch — break;
539   Ветка препроцессора — #if LC_64_BIT
540     Ветка coff::Relocation::Type::VA_64
542       Объявляет — const void* originalAddress = pointer::Offset<const void*>(moduleBase, record.data.va64Relocation.originalModuleRva);
543       Объявляет — const uint64_t va = static_cast<uint64_t>(reinterpret_cast<uintptr_t>(originalAddress));
545       Вызывает Process::WriteProcessMemory(processHandle, relocationAddress, va)
547       Выходит из ближайшего цикла или switch — break;
550   Ветка coff::Relocation::Type::UNKNOWN
551   Ветка default
552     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-993959"></a>

## relocations::IsValidRecord

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.cpp, строка 557 · function

```
bool relocations::IsValidRecord(const Record & record)
```

AST · строки 557–560

```
559 Возвращает (record.relocationType != coff::Relocation::Type::UNKNOWN)
```

<a id="sym-993960"></a>

## relocations::WouldPatchRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.h, строка 53 · prototype

```
bool relocations::WouldPatchRelocation(const ImmutableString & dstSymbolName)
```

[Разбор связанной реализации](symbols-0994.md#sym-993955)

<a id="sym-993961"></a>

## relocations::WouldPatchRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.h, строка 55 · prototype

```
bool relocations::WouldPatchRelocation(const coff::Relocation * relocation,const coff::CoffDB * coffDb,const ImmutableString & srcSymbolName,const ModuleCache::FindSymbolData & originalData)
```

[Разбор связанной реализации](symbols-0994.md#sym-993956)

<a id="sym-993962"></a>

## relocations::PatchRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.h, строка 63 · prototype

```
Record relocations::PatchRelocation(const coff::Relocation * relocation,const coff::CoffDB * coffDb,const types::StringSet & forceRelocationSymbols,const ModuleCache * moduleCache,const ImmutableString & srcSymbolName,const ImmutableString & dstSymbolName,const symbols::Symbol * srcSymbol,size_t newModuleIndex,void * newModuleBases[],bool forceBackwards)
```

[Разбор связанной реализации](symbols-0994.md#sym-993957)

<a id="sym-993963"></a>

## relocations::PatchRelocation

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.h, строка 79 · prototype

```
void relocations::PatchRelocation(const Record & record,Process::Handle processHandle,void * processModuleBases[],void * newModuleBase)
```

[Разбор связанной реализации](symbols-0994.md#sym-993958)

<a id="sym-993964"></a>

## relocations::IsValidRecord

Source/Developer/Windows/LiveCodingServer/Private/External/LC_RelocationPatcher.h, строка 87 · prototype

```
bool relocations::IsValidRecord(const Record & record)
```

[Разбор связанной реализации](symbols-0994.md#sym-993959)

<a id="sym-993965"></a>

## __anonae9674780111::EmptyTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.cpp, строка 24 · function

```
bool __anonae9674780111::EmptyTask(void)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-993966"></a>

## __anonae9674780111::GetLogicalProcessorCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.cpp, строка 29 · function

```
unsigned int __anonae9674780111::GetLogicalProcessorCount(void)
```

AST · строки 29–35

```
31 Объявляет — SYSTEM_INFO info = {};
32 Вызывает ::GetSystemInfo(&info)
34 Возвращает info.dwNumberOfProcessors
```

<a id="sym-993967"></a>

## __anonae9674780111::GetPhysicalProcessorCount

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.cpp, строка 37 · function

```
unsigned int __anonae9674780111::GetPhysicalProcessorCount(void)
```

AST · строки 37–104

```
40 Объявляет — SYSTEM_LOGICAL_PROCESSOR_INFORMATION* buffer = nullptr;
41 Объявляет — DWORD bytesNeeded = 0u;
42 Объявляет — BOOL result = ::GetLogicalProcessorInformation(buffer, &bytesNeeded);
44 Если (result == Windows::FALSE)
47   Если (::GetLastError() == ERROR_INSUFFICIENT_BUFFER)
50     Записывает в buffer значение static_cast<SYSTEM_LOGICAL_PROCESSOR_INFORMATION*>(::malloc(bytesNeeded))
51     Записывает в result значение ::GetLogicalProcessorInformation(buffer, &bytesNeeded)
55     Если ((result == Windows::FALSE) || (buffer == nullptr))
58       Вызывает ::free(buffer)
59       Возвращает GetLogicalProcessorCount()
62     Объявляет — SYSTEM_LOGICAL_PROCESSOR_INFORMATION* info = buffer;
64     Объявляет — unsigned int coreCount = 0u;
65     Объявляет — DWORD byteOffset = 0u;
68     Цикл с условием — while (byteOffset + sizeof(SYSTEM_LOGICAL_PROCESSOR_INFORMATION) <= bytesNeeded)
70       Выбор ветви — switch (info->Relationship)
72         Ветка RelationProcessorCore
73           Операция — ++coreCount
74           Выходит из ближайшего цикла или switch — break;
76         Ветка RelationNumaNode
77         Ветка RelationCache
78         Ветка RelationProcessorPackage
79         Ветка RelationGroup
80         Ветка RelationAll
81         Ветка default
82           Выходит из ближайшего цикла или switch — break;
85       Обновляет byteOffset операцией += с sizeof(SYSTEM_LOGICAL_PROCESSOR_INFORMATION)
86       Операция — ++info
89     Вызывает ::free(buffer)
92     Если (coreCount == 0u)
94       Возвращает GetLogicalProcessorCount()
97     Возвращает coreCount
103 Возвращает GetLogicalProcessorCount()
```

<a id="sym-993968"></a>

## scheduler::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.cpp, строка 108 · function

```
void scheduler::Startup(void)
```

AST с фрагментами · строки 108–119

```
111 Записывает в g_taskQueue значение new scheduler::TaskQueue
113 Объявляет — const unsigned int coreCount = GetPhysicalProcessorCount();
114 Записывает в g_workerThreads значение new scheduler::WorkerThread
115 Цикл — for (unsigned int i = 0u; i < coreCount; ++i)
117   Записывает в g_workerThreads[i] значение new scheduler::WorkerThread(g_taskQueue)
```

<a id="sym-993969"></a>

## scheduler::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.cpp, строка 122 · function

```
void scheduler::Shutdown(void)
```

AST · строки 122–127

```
126 Операция — delete g_taskQueue
```

<a id="sym-993970"></a>

## scheduler::CreateEmptyTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.cpp, строка 130 · function

```
scheduler::TaskBase * scheduler::CreateEmptyTask(void)
```

AST · строки 130–133

```
132 Возвращает new Task<bool>(&EmptyTask)
```

<a id="sym-993971"></a>

## scheduler::DestroyTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.cpp, строка 136 · function

```
void scheduler::DestroyTask(TaskBase * task)
```

AST · строки 136–139

```
138 Операция — delete task
```

<a id="sym-993972"></a>

## scheduler::RunTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.cpp, строка 142 · function

```
void scheduler::RunTask(TaskBase * task)
```

Передаёт управление g_taskQueue->PushTask с аргументами task. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает g_taskQueue->PushTask(task)
```

<a id="sym-993973"></a>

## scheduler::WaitForTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.cpp, строка 148 · function

```
void scheduler::WaitForTask(TaskBase * task)
```

AST · строки 148–164

```
150 Цикл с условием — while (!task->IsFinished())
153   Объявляет — TaskBase* newTask = g_taskQueue->TryPopTask();
154   Если (newTask)
156     Вызывает newTask->Execute()
158   Иначе
161     Вызывает Thread::Current::SleepMilliSeconds(10u)
```

<a id="sym-993974"></a>

## scheduler::Startup

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.h, строка 15 · prototype

```
void scheduler::Startup(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993968)

<a id="sym-993975"></a>

## scheduler::Shutdown

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.h, строка 16 · prototype

```
void scheduler::Shutdown(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993969)

<a id="sym-993976"></a>

## scheduler::CreateTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.h, строка 21 · function

```
Task<std::invoke_result_t<F>> * scheduler::CreateTask(F && function)
```

AST · строки 21–24

```
23 Возвращает new Task<std::invoke_result_t<F()>>(function)
```

<a id="sym-993977"></a>

## scheduler::CreateTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.h, строка 28 · function

```
Task<std::invoke_result_t<F>> * scheduler::CreateTask(TaskBase * parent,F && function)
```

AST · строки 28–31

```
30 Возвращает new Task<std::invoke_result_t<F>>(parent, function)
```

<a id="sym-993978"></a>

## scheduler::CreateEmptyTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.h, строка 35 · prototype

```
TaskBase * scheduler::CreateEmptyTask(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993970)

Комментарий исходника

```
creates an empty task
```

<a id="sym-993979"></a>

## scheduler::DestroyTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.h, строка 38 · prototype

```
void scheduler::DestroyTask(TaskBase * task)
```

[Разбор связанной реализации](symbols-0994.md#sym-993971)

Комментарий исходника

```
destroys a task
```

<a id="sym-993980"></a>

## scheduler::DestroyTasks

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.h, строка 42 · function

```
void scheduler::DestroyTasks(const T & container)
```

AST · строки 42–49

```
44 Объявляет — const size_t count = container.size();
45 Цикл — for (size_t i = 0u; i < count; ++i)
47   Вызывает DestroyTask(container[i])
```

<a id="sym-993981"></a>

## scheduler::RunTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.h, строка 52 · prototype

```
void scheduler::RunTask(TaskBase * task)
```

[Разбор связанной реализации](symbols-0994.md#sym-993972)

<a id="sym-993982"></a>

## scheduler::WaitForTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_Scheduler.h, строка 54 · prototype

```
void scheduler::WaitForTask(TaskBase * task)
```

[Разбор связанной реализации](symbols-0994.md#sym-993973)

<a id="sym-993983"></a>

## scheduler::TaskQueue::TaskQueue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerQueue.cpp, строка 11 · function

```
scheduler::TaskQueue::TaskQueue(void)
```

Границы Ctags · строки 11–19

```
18 Пустое тело функции.
```

<a id="sym-993984"></a>

## scheduler::TaskQueue::PushTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerQueue.cpp, строка 22 · function

```
void scheduler::TaskQueue::PushTask(TaskBase * task)
```

Границы Ctags · строки 22–36

```
25 Вызывает m_producerSema.Wait()
28 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
30 Записывает в m_tasks[m_writeIndex & ACCESS_MASK] значение task
31 Операция — ++m_writeIndex
35 Вызывает m_consumerSema.Signal()
```

<a id="sym-993985"></a>

## scheduler::TaskQueue::PopTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerQueue.cpp, строка 39 · function

```
scheduler::TaskBase * scheduler::TaskQueue::PopTask(void)
```

Границы Ctags · строки 39–56

```
42 Вызывает m_consumerSema.Wait()
44 Объявляет — TaskBase* task = nullptr;
46 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
48 Записывает в task значение m_tasks[m_readIndex & ACCESS_MASK]
49 Операция — ++m_readIndex
53 Вызывает m_producerSema.Signal()
55 Возвращает task
```

<a id="sym-993986"></a>

## scheduler::TaskQueue::TryPopTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerQueue.cpp, строка 59 · function

```
scheduler::TaskBase * scheduler::TaskQueue::TryPopTask(void)
```

Границы Ctags · строки 59–81

```
62 Объявляет — const bool isAvailable = m_consumerSema.TryWait();
63 Если (!isAvailable)
66   Возвращает nullptr
69 Объявляет — TaskBase* task = nullptr;
71 Объявляет — CriticalSection::ScopedLock lock(&m_cs);
73 Записывает в task значение m_tasks[m_readIndex & ACCESS_MASK]
74 Операция — ++m_readIndex
78 Вызывает m_producerSema.Signal()
80 Возвращает task
```

<a id="sym-993987"></a>

## scheduler::TaskQueue::TaskQueue

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerQueue.h, строка 30 · prototype

```
scheduler::TaskQueue::TaskQueue(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993983)

<a id="sym-993988"></a>

## scheduler::TaskQueue::PushTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerQueue.h, строка 33 · prototype

```
void scheduler::TaskQueue::PushTask(TaskBase * task)
```

[Разбор связанной реализации](symbols-0994.md#sym-993984)

Комментарий исходника

```
blocks when there is no more room for a task
```

<a id="sym-993989"></a>

## scheduler::TaskQueue::PopTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerQueue.h, строка 36 · prototype

```
TaskBase * scheduler::TaskQueue::PopTask(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993985)

Комментарий исходника

```
blocks when there is no task in the queue
```

<a id="sym-993990"></a>

## scheduler::TaskQueue::TryPopTask

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerQueue.h, строка 39 · prototype

```
TaskBase * scheduler::TaskQueue::TryPopTask(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993986)

Комментарий исходника

```
does not block
```

<a id="sym-993991"></a>

## scheduler::TaskBase::TaskBase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.cpp, строка 11 · function

```
scheduler::TaskBase::TaskBase(TaskBase * parent)
```

Границы Ctags · строки 11–19

```
15 Если (m_parent)
17   Вызывает m_parent->OnChildAttach()
```

<a id="sym-993992"></a>

## scheduler::TaskBase::~TaskBase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.cpp, строка 22 · function

```
scheduler::TaskBase::~TaskBase(void)
```

Границы Ctags · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-993993"></a>

## scheduler::TaskBase::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.cpp, строка 27 · function

```
void scheduler::TaskBase::Execute(void)
```

Границы Ctags · строки 27–41

```
29 Вызывает DoExecute()
31 Объявляет — CriticalSection::ScopedLock lock(&m_taskCS);
32 Операция — --m_openTasks
34 Если (IsFinished())
36   Если (m_parent)
38     Вызывает m_parent->OnChildDetach()
```

<a id="sym-993994"></a>

## scheduler::TaskBase::IsFinished

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.cpp, строка 44 · function

```
bool scheduler::TaskBase::IsFinished(void) const
```

Границы Ctags · строки 44–48

```
46 Объявляет — CriticalSection::ScopedLock lock(&m_taskCS);
47 Возвращает (m_openTasks == 0u)
```

<a id="sym-993995"></a>

## scheduler::TaskBase::OnChildAttach

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.cpp, строка 51 · function

```
void scheduler::TaskBase::OnChildAttach(void)
```

Границы Ctags · строки 51–55

```
53 Объявляет — CriticalSection::ScopedLock lock(&m_taskCS);
54 Операция — ++m_openTasks
```

<a id="sym-993996"></a>

## scheduler::TaskBase::OnChildDetach

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.cpp, строка 58 · function

```
void scheduler::TaskBase::OnChildDetach(void)
```

Границы Ctags · строки 58–62

```
60 Объявляет — CriticalSection::ScopedLock lock(&m_taskCS);
61 Операция — --m_openTasks
```

<a id="sym-993997"></a>

## scheduler::TaskBase::TaskBase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 22 · prototype

```
scheduler::TaskBase::TaskBase(TaskBase * parent)
```

[Разбор связанной реализации](symbols-0994.md#sym-993991)

<a id="sym-993998"></a>

## scheduler::TaskBase::~TaskBase

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 23 · prototype

```
scheduler::TaskBase::~TaskBase(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993992)

<a id="sym-993999"></a>

## scheduler::TaskBase::Execute

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 25 · prototype

```
void scheduler::TaskBase::Execute(void)
```

[Разбор связанной реализации](symbols-0994.md#sym-993993)

<a id="sym-994000"></a>

## scheduler::TaskBase::IsFinished

Source/Developer/Windows/LiveCodingServer/Private/External/LC_SchedulerTask.h, строка 26 · prototype

```
bool scheduler::TaskBase::IsFinished(void) const
```

[Разбор связанной реализации](symbols-0994.md#sym-993994)

