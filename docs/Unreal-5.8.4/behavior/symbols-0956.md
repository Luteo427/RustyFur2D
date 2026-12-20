# Записи 955001–956000

[По модулям](README.md) · [Предыдущий том](symbols-0955.md) · [Следующий том](symbols-0957.md)

<a id="sym-955001"></a>

## Java_com_epicgames_unreal_tests_TestActivity_runTests

Source/Developer/LowLevelTestsRunner/Private/Platform/Android/AndroidTestRunner.cpp, строка 31 · function

```
JNIEXPORT jint JNICALL Java_com_epicgames_unreal_tests_TestActivity_runTests(JNIEnv * env,jobject jobj,jstring jpath,jobjectArray jargs)
```

AST · строки 31–64

```
35 Объявляет — jboolean isCopy;
36 Объявляет — const char* Path = env->GetStringUTFChars(jpath, &isCopy);
38 Объявляет — const jsize jargsCount = env->GetArrayLength(jargs);
40 Объявляет — TUniquePtr<const char* []> Args = MakeUnique<const char* []>(jargsCount + 1);
41 Если (Path != nullptr)
43   Записывает в Args[0] значение AndroidPath = Path
46 Цикл — for (int i = 0; i < jargsCount; i++)
47   Объявляет — jboolean isArgCopy;
48   Объявляет — jstring jarg = (jstring)env->GetObjectArrayElement(jargs, i);
49   Объявляет — const char* Arg = env->GetStringUTFChars(jarg, &isArgCopy);
50   Объявляет — char* ArgCpy = new char[strlen(Arg)];
51   Если (Arg != nullptr)
53     Вызывает strcpy(ArgCpy, Arg)
54     Записывает в Args[i + 1] значение ArgCpy
56   Вызывает env->ReleaseStringUTFChars(jarg, Arg)
59 Объявляет — int MainReturn = LowLevelTestsMain(jargsCount + 1, Args.Get());
61 Вызывает env->ReleaseStringUTFChars(jpath, Path)
63 Возвращает MainReturn
```

<a id="sym-955002"></a>

## JNI_OnLoad

Source/Developer/LowLevelTestsRunner/Private/Platform/Android/AndroidTestRunner.cpp, строка 66 · function

```
JNIEXPORT jint JNI_OnLoad(JavaVM * InJavaVM,void * InReserved)
```

AST · строки 66–69

```
68 Возвращает JNI_VERSION_1_6
```

<a id="sym-955003"></a>

## CFRunLoopStop

Source/Developer/LowLevelTestsRunner/Private/Platform/Apple/AppleTestRunnerHelper.cpp, строка 53 · prototype

```
CFRunLoopStop(CFRunLoopGetMain ())
```

Реализация для этой записи пока не установлена.

<a id="sym-955004"></a>

## GetCacheDirectory

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/IOSTestRunner.cpp, строка 10 · function

```
const char * GetCacheDirectory()
```

AST · строки 10–13

```
12 Возвращает "/private/var/tmp/unit_tests_pds_cache"
```

<a id="sym-955005"></a>

## GetProcessExecutablePath

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/IOSTestRunner.cpp, строка 15 · function

```
const char * GetProcessExecutablePath()
```

AST · строки 15–32

```
17 Объявляет — static char Path[512] = { 0 };
18 Объявляет — uint32_t PathSize = sizeof(Path);
19 Если (_NSGetExecutablePath(Path, &PathSize) == 0)
22   Записывает в PathSize значение strlen(Path)
23   Если (PathSize < sizeof(Path) - 2)
25     Записывает в Path[PathSize] значение '/'
26     Записывает в Path[PathSize + 1] значение '\0'
27     Возвращает Path
31 Возвращает NULL
```

<a id="sym-955006"></a>

## main

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/IOSTestRunner.cpp, строка 34 · function

```
int main(int argc,const char * argv[])
```

AST с фрагментами · строки 34–45

```
36 Объявляет — AppleTestsRunnerHelper* Helper = [[AppleTestsRunnerHelper alloc] initWithArgc:argc Argv:argv]; [Helper startTestsOnThread]; CFRunLoopRun();
42 Объявляет — int Result = Helper.Result;
43 Фрагмент с неоднозначным синтаксисом — [Helper release]
43 Операция — ;
44 Возвращает Result
```

<a id="sym-955007"></a>

## FAppEntry::PlatformInit

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 16 · function

```
void FAppEntry::PlatformInit()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-955008"></a>

## FAppEntry::PreInit

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 17 · function

```
void FAppEntry::PreInit(IOSAppDelegate * AppDelegate,UIApplication * Application)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-955009"></a>

## FAppEntry::Init

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 18 · function

```
void FAppEntry::Init()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-955010"></a>

## FAppEntry::Tick

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 19 · function

```
void FAppEntry::Tick()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-955011"></a>

## FAppEntry::SuspendTick

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 20 · function

```
void FAppEntry::SuspendTick()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-955012"></a>

## FAppEntry::ResumeAudioContext

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 21 · function

```
void FAppEntry::ResumeAudioContext()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-955013"></a>

## FAppEntry::ResetAudioContextResumeTime

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 22 · function

```
void FAppEntry::ResetAudioContextResumeTime()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-955014"></a>

## FAppEntry::Shutdown

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 23 · function

```
void FAppEntry::Shutdown()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-955015"></a>

## FAppEntry::Suspend

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 24 · function

```
void FAppEntry::Suspend(bool bIsInterrupt=false)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-955016"></a>

## FAppEntry::Resume

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 25 · function

```
void FAppEntry::Resume(bool bIsInterrupt=false)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-955017"></a>

## FAppEntry::RestartAudio

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 26 · function

```
void FAppEntry::RestartAudio()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-955018"></a>

## FAppEntry::IncrementAudioSuspendCounters

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 27 · function

```
void FAppEntry::IncrementAudioSuspendCounters()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-955019"></a>

## FAppEntry::DecrementAudioSuspendCounters

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 28 · function

```
void FAppEntry::DecrementAudioSuspendCounters()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-955020"></a>

## FAppEntry::IsStartupMoviePlaying

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 30 · function

```
bool FAppEntry::IsStartupMoviePlaying()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-955021"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLowLevelTests,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-955022"></a>

## MessageBoxExtImpl

Source/Developer/LowLevelTestsRunner/Private/Platform/IOS/MissingModuleSymbols.cpp, строка 60 · function

```
@end EAppReturnType::Type MessageBoxExtImpl(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

AST · строки 60–63

```
62 Возвращает EAppReturnType::Type::Yes
```

<a id="sym-955023"></a>

## GetProcessExecutablePath

Source/Developer/LowLevelTestsRunner/Private/Platform/Linux/LinuxTestRunner.cpp, строка 13 · function

```
const char * GetProcessExecutablePath()
```

AST · строки 13–35

```
15 Объявляет — static char Buffer[512] = { 0 };
16 Объявляет — ssize_t Result = readlink("/proc/self/exe", Buffer, sizeof(Buffer));
17 Если (Result > 0 && Result < (sizeof(Buffer) - 1))
19   Записывает в Buffer[Result] значение '\0'
22   Цикл — for (int Index = (int)Result; Index >= 0; --Index)
24     Если (Buffer[Index] == '/')
26       Записывает в Buffer[Index + 1] значение '\0'
27       Выходит из ближайшего цикла или switch — break;
31   Возвращает Buffer
34 Возвращает nullptr
```

<a id="sym-955024"></a>

## GetCacheDirectory

Source/Developer/LowLevelTestsRunner/Private/Platform/Linux/LinuxTestRunner.cpp, строка 37 · function

```
const char * GetCacheDirectory()
```

AST · строки 37–40

```
39 Возвращает "/var/tmp/playground_test_pds_cache"
```

<a id="sym-955025"></a>

## InitializeLinuxPlatform

Source/Developer/LowLevelTestsRunner/Private/Platform/Linux/LinuxTestRunner.cpp, строка 42 · function

```
void InitializeLinuxPlatform()
```

AST · строки 42–45

```
44 Вызывает GLog->AddOutputDevice(new FOutputDeviceDebug())
```

<a id="sym-955026"></a>

## main

Source/Developer/LowLevelTestsRunner/Private/Platform/Linux/LinuxTestRunner.cpp, строка 47 · function

```
int main(int argc,const char * argv[])
```

AST · строки 47–51

```
49 Вызывает FTestDelegates::GetGlobalPlatformSetup().BindStatic(&InitializeLinuxPlatform)
50 Возвращает RunTests(argc, argv)
```

<a id="sym-955027"></a>

## GetCacheDirectory

Source/Developer/LowLevelTestsRunner/Private/Platform/Mac/MacTestRunner.cpp, строка 10 · function

```
const char * GetCacheDirectory()
```

AST · строки 10–13

```
12 Возвращает "/private/var/tmp/basic_test_pds_cache"
```

<a id="sym-955028"></a>

## GetProcessExecutablePath

Source/Developer/LowLevelTestsRunner/Private/Platform/Mac/MacTestRunner.cpp, строка 15 · function

```
const char * GetProcessExecutablePath()
```

AST · строки 15–32

```
17 Объявляет — static char Path[512] = { 0 };
18 Объявляет — uint32_t PathSize = sizeof(Path);
19 Если (_NSGetExecutablePath(Path, &PathSize) == 0)
22   Записывает в PathSize значение strlen(Path)
23   Если (PathSize < sizeof(Path) - 2)
25     Записывает в Path[PathSize] значение '/'
26     Записывает в Path[PathSize + 1] значение '\0'
27     Возвращает Path
31 Возвращает NULL
```

<a id="sym-955029"></a>

## main

Source/Developer/LowLevelTestsRunner/Private/Platform/Mac/MacTestRunner.cpp, строка 34 · function

```
int main(int argc,const char * argv[])
```

AST с фрагментами · строки 34–53

```
36 Объявляет — AppleTestsRunnerHelper* Helper = [[AppleTestsRunnerHelper alloc] initWithArgc:argc Argv:argv]; [Helper startTestsOnThread]; CFRunLoopRun();
42 Объявляет — int Result = Helper.Result;
43 Фрагмент с неоднозначным синтаксисом — [Helper release]
43 Операция — ;
45 Если (GGameThreadId != FPlatformTLS::GetCurrentThreadId())
48   Объявляет — FTaskTagScope Scope(ETaskTag::EGameThread);
49   Записывает в GGameThreadId значение FPlatformTLS::GetCurrentThreadId()
52 Возвращает Result
```

<a id="sym-955030"></a>

## GetProcessExecutablePath

Source/Developer/LowLevelTestsRunner/Private/Platform/Windows/WindowsTestRunner.cpp, строка 6 · function

```
const char * GetProcessExecutablePath()
```

AST · строки 6–26

```
8 Объявляет — static char Buffer[512] = { 0 };
9 Объявляет — const int Result = GetModuleFileNameA(NULL, Buffer, 512);
10 Если (Result != 0)
13   Цикл — for (int Index = Result; Index >= 0; --Index)
15     Если (Buffer[Index] == '/' || Buffer[Index] == '\\')
17       Записывает в Buffer[Index + 1] значение '\0'
18       Выходит из ближайшего цикла или switch — break;
22   Возвращает Buffer
25 Возвращает nullptr
```

<a id="sym-955031"></a>

## GetCacheDirectory

Source/Developer/LowLevelTestsRunner/Private/Platform/Windows/WindowsTestRunner.cpp, строка 28 · function

```
const char * GetCacheDirectory()
```

AST · строки 28–37

```
30 Объявляет — static char Buffer[1024] = { 0 };
31 Если (Buffer[0] == 0)
33   Вызывает GetTempPathA(sizeof(Buffer), Buffer)
36 Возвращает Buffer
```

<a id="sym-955032"></a>

## main

Source/Developer/LowLevelTestsRunner/Private/Platform/Windows/WindowsTestRunner.cpp, строка 39 · function

```
int main(int argc,const char * argv[])
```

Возвращает результат RunTests с аргументами argc, argv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает RunTests(argc, argv)
```

<a id="sym-955033"></a>

## InitCoreUObject

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUObjectUtilities.cpp, строка 54 · function

```
void InitCoreUObject()
```

AST · строки 54–102

```
56 Вызывает IPackageResourceManager::Initialize()
58 Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::FileSystemReady)
60 Если (!GetTransientPackage())
62   Вызывает FModuleManager::Get().AddExtraBinarySearchPaths()
63   Вызывает FConfigCacheIni::InitializeConfigSystem()
64   Вызывает FPlatformFileManager::Get().InitializeNewAsyncIO()
66   Ветка препроцессора — #if WITH_ENGINE && UE_LLT_WITH_MOCK_ENGINE_DEFAULTS
67     Вызывает GConfig->SetString(TEXT("/Script/Engine.Engine"), TEXT("AIControllerClassName"), TEXT("/Script/AIModule.AIController"), GEngineIni)
68     Вызывает GConfig->SetString(TEXT("/Script/Engine.Engine"), TEXT("DefaultMaterialName"), TEXT("/Engine/Transient.MockDefaultMaterial"), GEngineIni)
69     Вызывает GConfig->SetString(TEXT("/Script/Engine.Engine"), TEXT("DefaultLightFunctionMaterialName"), TEXT("/Engine/Transient.MockDefaultMaterial"), GEngineIni)
70     Вызывает GConfig->SetString(TEXT("/Script/Engine.Engine"), TEXT("DefaultDeferredDecalMaterialName"), TEXT("/Engine/Transient.MockDefaultMaterial"), GEngineIni)
71     Вызывает GConfig->SetString(TEXT("/Script/Engine.Engine"), TEXT("DefaultPostProcessMaterialName"), TEXT("/Engine/Transient.MockDefaultMaterial"), GEngineIni)
74   Вызывает FModuleManager::Get().LoadModule(TEXT("CoreUObject"))
75   Вызывает FCoreDelegates::OnInit.Broadcast()
77   Ветка препроцессора — #if WITH_ENGINE
78     Вызывает FUMGCoreStyle::ResetToDefault()
79     Ветка препроцессора — #if UE_LLT_WITH_MOCK_ENGINE_DEFAULTS
80       Объявляет — UMaterial* MockMaterial = NewObject<UMaterial>(GetTransientPackage(), UMaterial::StaticClass(), TEXT("MockDefaultMaterial"), RF_Transient | RF_MarkAsRootSet);
83     Ветка препроцессора — #if UE_LLT_USE_PLATFORM_FILE_STUB
84       Перебор — for (const TCHAR* MissingPackage : KnownEngineMissingPackages)
86         Вызывает FLinkerLoad::AddKnownMissingPackage(FName(MissingPackage))
91   Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::PreObjectSystemReady)
93   Вызывает ProcessNewlyLoadedUObjects()
95   Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::ObjectSystemReady)
97 Вызывает FGCObject::StaticInit()
98 Если (GUObjectArray.IsOpenForDisregardForGC())
100   Вызывает GUObjectArray.CloseDisregardForGC()
```

<a id="sym-955034"></a>

## CleanupCoreUObject

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUObjectUtilities.cpp, строка 104 · function

```
void CleanupCoreUObject()
```

AST · строки 104–110

```
106 Вызывает IPackageResourceManager::Shutdown()
108 Вызывает FCoreDelegates::OnPreExit.Broadcast()
109 Вызывает FCoreDelegates::OnExit.Broadcast()
```

<a id="sym-955035"></a>

## InitCommandLine

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 18 · function

```
void InitCommandLine()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-955036"></a>

## CleanupCommandLine

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 22 · function

```
void CleanupCommandLine()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-955037"></a>

## InitGWarn

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 26 · function

```
void InitGWarn()
```

AST · строки 26–36

```
28 Если (GWarn == nullptr)
30   Ветка препроцессора — #if WITH_APPLICATION_CORE
31     Записывает в GWarn значение FPlatformApplicationMisc::GetFeedbackContext()
32     Ветка препроцессора — #else
33       Записывает в GWarn значение FPlatformOutputDevices::GetFeedbackContext()
```

<a id="sym-955038"></a>

## InitIOThreadPool

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 38 · function

```
void InitIOThreadPool(bool MultiThreaded,int32 StackSize)
```

AST · строки 38–43

```
40 Записывает в GIOThreadPool значение FQueuedThreadPool::Allocate()
41 Объявляет — int32 NumThreadsInIOThreadPool = (MultiThreaded && FPlatformProcess::SupportsMultithreading()) ? FPlatformMisc::NumberOfIOWorkerThreadsToSpawn() : 1;
42 Вызывает verify(GIOThreadPool->Create(NumThreadsInIOThreadPool, StackSize, TPri_AboveNormal, TEXT("IOThreadPool")))
```

<a id="sym-955039"></a>

## InitThreadPool

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 45 · function

```
void InitThreadPool(bool MultiThreaded,int32 StackSize)
```

AST · строки 45–50

```
47 Записывает в GThreadPool значение FQueuedThreadPool::Allocate()
48 Объявляет — int32 NumThreadsInThreadPool = (MultiThreaded && FPlatformProcess::SupportsMultithreading()) ? FPlatformMisc::NumberOfWorkerThreadsToSpawn() : 1;
49 Вызывает verify(GThreadPool->Create(NumThreadsInThreadPool, StackSize, TPri_SlightlyBelowNormal, TEXT("ThreadPool")))
```

<a id="sym-955040"></a>

## InitBackgroundPriorityThreadPool

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 52 · function

```
void InitBackgroundPriorityThreadPool(bool MultiThreaded,int32 StackSize)
```

AST · строки 52–57

```
54 Записывает в GBackgroundPriorityThreadPool значение FQueuedThreadPool::Allocate()
55 Объявляет — int32 NumThreadsInBgPriorityThreadPool = (MultiThreaded && FPlatformProcess::SupportsMultithreading()) ? 2 : 1;
56 Вызывает verify(GBackgroundPriorityThreadPool->Create(NumThreadsInBgPriorityThreadPool, StackSize, TPri_Lowest, TEXT("BackgroundThreadPool")))
```

<a id="sym-955041"></a>

## CleanupThreadPool

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 59 · function

```
void CleanupThreadPool()
```

AST · строки 59–65

```
61 Если (GThreadPool != nullptr)
63   Вызывает GThreadPool->Destroy()
```

<a id="sym-955042"></a>

## CleanupIOThreadPool

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 67 · function

```
void CleanupIOThreadPool()
```

AST · строки 67–73

```
69 Если (GIOThreadPool != nullptr)
71   Вызывает GIOThreadPool->Destroy()
```

<a id="sym-955043"></a>

## CleanupBackgroundPriorityThreadPool

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 75 · function

```
void CleanupBackgroundPriorityThreadPool()
```

AST · строки 75–81

```
77 Если (GBackgroundPriorityThreadPool != nullptr)
79   Вызывает GBackgroundPriorityThreadPool->Destroy()
```

<a id="sym-955044"></a>

## CleanupAllThreadPools

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 83 · function

```
void CleanupAllThreadPools()
```

AST · строки 83–88

```
85 Вызывает CleanupThreadPool()
86 Вызывает CleanupIOThreadPool()
87 Вызывает CleanupBackgroundPriorityThreadPool()
```

<a id="sym-955045"></a>

## InitAllThreadPools

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 90 · function

```
void InitAllThreadPools(bool MultiThreaded)
```

AST · строки 90–95

```
92 Вызывает InitIOThreadPool(MultiThreaded)
93 Вызывает InitThreadPool(MultiThreaded)
94 Вызывает InitBackgroundPriorityThreadPool(MultiThreaded)
```

<a id="sym-955046"></a>

## InitTaskGraph

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 97 · function

```
void InitTaskGraph(bool MultiThreaded,ENamedThreads::Type ThreadToAttach)
```

AST · строки 97–103

```
99 Вызывает FTaskGraphInterface::Startup(MultiThreaded ? FPlatformMisc::NumberOfWorkerThreadsToSpawn() : 1)
100 Вызывает FTaskGraphInterface::Get().AttachToThread(ThreadToAttach)
102 Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::TaskGraphSystemReady)
```

<a id="sym-955047"></a>

## CleanupTaskGraph

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 105 · function

```
void CleanupTaskGraph()
```

Передаёт управление FTaskGraphInterface::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает FTaskGraphInterface::Shutdown()
```

<a id="sym-955048"></a>

## InitTaskGraphAndDependencies

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 110 · function

```
void InitTaskGraphAndDependencies(bool MultiThreaded)
```

AST · строки 110–114

```
112 Вызывает InitTaskGraph(MultiThreaded)
113 Вызывает InitAllThreadPools(MultiThreaded)
```

<a id="sym-955049"></a>

## CleanupTaskGraphAndDependencies

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 116 · function

```
void CleanupTaskGraphAndDependencies()
```

AST · строки 116–120

```
118 Вызывает CleanupAllThreadPools()
119 Вызывает CleanupTaskGraph()
```

<a id="sym-955050"></a>

## CleanupPlatform

Source/Developer/LowLevelTestsRunner/Private/TestCommon/CoreUtilities.cpp, строка 122 · function

```
void CleanupPlatform()
```

Передаёт управление FPlatformMisc::PlatformTearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает FPlatformMisc::PlatformTearDown()
```

<a id="sym-955051"></a>

## InitEditorThreadPools

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EditorUtilities.cpp, строка 16 · function

```
void InitEditorThreadPools()
```

AST · строки 16–22

```
18 Записывает в GLargeThreadPool значение new FQueuedLowLevelThreadPool()
21 Записывает в GThreadPool значение new FQueuedThreadPoolWrapper(GLargeThreadPool, FPlatformMisc::NumberOfWorkerThreadsToSpawn())
```

<a id="sym-955052"></a>

## InitDerivedDataCache

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EditorUtilities.cpp, строка 24 · function

```
void InitDerivedDataCache()
```

AST · строки 24–35

```
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA && defined(DERIVEDDATACACHE_API)
27   Если (!FPlatformProperties::RequiresCookedData())
30     Вызывает UE::DerivedData::GetCache()
31     Вызывает UE::DerivedData::GetBuild()
32     Вызывает GetDerivedDataCacheRef()
```

<a id="sym-955053"></a>

## InitForWithEditorOnlyData

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EditorUtilities.cpp, строка 37 · function

```
void InitForWithEditorOnlyData()
```

AST · строки 37–48

```
39 Ветка препроцессора — #if WITH_COREUOBJECT
42   Вызывает IPackageResourceManager::Initialize()
44 Ветка препроцессора — #if WITH_EDITOR
46   Вызывает IBulkDataRegistry::Initialize()
```

<a id="sym-955054"></a>

## InitEditor

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EditorUtilities.cpp, строка 50 · function

```
void InitEditor()
```

AST · строки 50–61

```
52 Ветка препроцессора — #if WITH_EDITOR
53   Вызывает FModuleManager::Get().LoadModuleChecked("UnrealEd")
55   Записывает в GIsEditor значение true
56   Записывает в GEngine значение GEditor = NewObject<UEditorEngine>(GetTransientPackage(), UEditorEngine::StaticClass())
58   Вызывает GEngine->ParseCommandline()
59   Вызывает GEditor->InitEditor(&GEngineLoop)
```

<a id="sym-955055"></a>

## InitSlate

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EditorUtilities.cpp, строка 63 · function

```
void InitSlate()
```

AST · строки 63–73

```
65 Вызывает FSlateApplication::Create()
67 Объявляет — TSharedPtr<FSlateRenderer> SlateRenderer = FModuleManager::Get().LoadModuleChecked<ISlateNullRendererModule>("SlateNullRenderer").CreateSlateNullRenderer();
68 Объявляет — TSharedRef<FSlateRenderer> SlateRendererSharedRef = SlateRenderer.ToSharedRef();
71 Объявляет — FSlateApplication& CurrentSlateApp = FSlateApplication::Get();
72 Вызывает CurrentSlateApp.InitializeRenderer(SlateRendererSharedRef)
```

<a id="sym-955056"></a>

## GlobalEngineInitialization::GlobalEngineInitialization

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EngineUtilities.cpp, строка 22 · function

```
GlobalEngineInitialization::GlobalEngineInitialization()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-955057"></a>

## InitAsyncQueues

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EngineUtilities.cpp, строка 28 · function

```
void InitAsyncQueues()
```

AST · строки 28–32

```
30 Вызывает check(!GDistanceFieldAsyncQueue)
31 Записывает в GDistanceFieldAsyncQueue значение new FDistanceFieldAsyncQueue()
```

<a id="sym-955058"></a>

## InitRendering

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EngineUtilities.cpp, строка 34 · function

```
void InitRendering()
```

AST · строки 34–50

```
36 Вызывает FShaderParametersMetadataRegistration::CommitAll()
37 Вызывает FShaderTypeRegistration::CommitAll()
38 Вызывает FShaderParametersMetadata::InitializeAllUniformBufferStructs()
42 Объявляет — const bool bHasEditorToken = false;
43 Вызывает RHIInit(bHasEditorToken)
48 Вызывает RenderUtilsInit()
```

<a id="sym-955059"></a>

## InitEngine

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EngineUtilities.cpp, строка 52 · function

```
void InitEngine()
```

AST · строки 52–63

```
54 Вызывает FModuleManager::Get().LoadModule(TEXT("Engine"))
55 Вызывает FModuleManager::Get().LoadModule(TEXT("RenderCore"))
57 Ветка препроцессора — #if WITH_COREUOBJECT
58   Вызывает FPackageLocalizationManager::Get().InitializeFromLazyCallback([](FPackageLocalizationManager& InPackageLocalizationManager) { InPackageLocalizationManager.InitializeFromCache(MakeShareable(new FEnginePackageLocalizationCache())); })
```

<a id="sym-955060"></a>

## InitEngine::__anone57f5aa50102

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EngineUtilities.cpp, строка 59 · function

```
InitEngine::__anone57f5aa50102(FPackageLocalizationManager& InPackageLocalizationManager)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Вызывает InPackageLocalizationManager.InitializeFromCache(MakeShareable(new FEnginePackageLocalizationCache()))
```

<a id="sym-955061"></a>

## CleanupEngine

Source/Developer/LowLevelTestsRunner/Private/TestCommon/EngineUtilities.cpp, строка 65 · function

```
void CleanupEngine()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-955062"></a>

## InitAllThreadPoolsEditorEx

Source/Developer/LowLevelTestsRunner/Private/TestCommon/Initialization.cpp, строка 18 · function

```
void InitAllThreadPoolsEditorEx(bool MultiThreaded)
```

AST · строки 18–24

```
20 Ветка препроцессора — #if WITH_EDITOR
21   Вызывает InitEditorThreadPools()
23 Вызывает InitAllThreadPools(MultiThreaded)
```

<a id="sym-955063"></a>

## InitStats

Source/Developer/LowLevelTestsRunner/Private/TestCommon/Initialization.cpp, строка 26 · function

```
void InitStats()
```

AST · строки 26–33

```
28 Ветка препроцессора — #if STATS
29   Вызывает FThreadStats::StartThread()
32 Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::StatSystemReady)
```

<a id="sym-955064"></a>

## UsePlatformFileStubIfRequired

Source/Developer/LowLevelTestsRunner/Private/TestCommon/Initialization.cpp, строка 35 · function

```
void UsePlatformFileStubIfRequired()
```

AST · строки 35–45

```
37 Ветка препроцессора — #if UE_LLT_USE_PLATFORM_FILE_STUB
38   Если (IPlatformFile* WrapperFile = FPlatformFileManager::Get().GetPlatformFile(TEXT("LowLevelTestsRunner")))
40     Объявляет — IPlatformFile* CurrentPlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
41     Вызывает WrapperFile->Initialize(CurrentPlatformFile, TEXT(""))
42     Вызывает FPlatformFileManager::Get().SetPlatformFile(*WrapperFile)
```

<a id="sym-955065"></a>

## SaveDefaultPlatformFile

Source/Developer/LowLevelTestsRunner/Private/TestCommon/Initialization.cpp, строка 47 · function

```
void SaveDefaultPlatformFile()
```

AST · строки 47–50

```
49 Записывает в DefaultPlatformFile значение &FPlatformFileManager::Get().GetPlatformFile()
```

<a id="sym-955066"></a>

## UseDefaultPlatformFile

Source/Developer/LowLevelTestsRunner/Private/TestCommon/Initialization.cpp, строка 52 · function

```
void UseDefaultPlatformFile()
```

AST · строки 52–55

```
54 Вызывает FPlatformFileManager::Get().SetPlatformFile(*DefaultPlatformFile)
```

<a id="sym-955067"></a>

## SetProjectNameAndDirectory

Source/Developer/LowLevelTestsRunner/Private/TestCommon/Initialization.cpp, строка 57 · function

```
void SetProjectNameAndDirectory()
```

AST · строки 57–104

```
62 Ветка препроцессора — #ifdef UE_TARGET_NAME
63   Вызывает FCString::Strncpy(GInternalProjectName, TEXT(UE_STRINGIZE(UE_TARGET_NAME)), UE_ARRAY_COUNT(GInternalProjectName))
68 Вызывает FPaths::ProjectDir()
70 Объявляет — FString ProjectFileOrName;
71 Объявляет — FString ProjectDirOverride;
73 Объявляет — bool bIsProjectNamePassed = false;
75 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-project="), ProjectFileOrName)
76 Если (!ProjectFileOrName.IsEmpty())
78   Записывает в bIsProjectNamePassed значение !ProjectFileOrName.EndsWith(TEXT(".uproject"))
81 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-projectdir="), ProjectDirOverride)
82 Если (!ProjectDirOverride.IsEmpty())
84   Если (!ProjectDirOverride.EndsWith(TEXT("/")))
86     Вызывает ProjectDirOverride.Append(TEXT("/"))
90 Если (!bIsProjectNamePassed && ProjectDirOverride.IsEmpty() && !ProjectFileOrName.IsEmpty())
92   Записывает в ProjectDirOverride значение FPaths::GetPath(ProjectFileOrName)
95 Если (!ProjectDirOverride.IsEmpty())
97   Вызывает FPaths::NormalizeDirectoryName(ProjectDirOverride)
98   Если (!ProjectDirOverride.EndsWith(TEXT("/")))
100     Вызывает ProjectDirOverride.Append(TEXT("/"))
102   Вызывает FGenericPlatformMisc::SetOverrideProjectDir(ProjectDirOverride)
```

<a id="sym-955068"></a>

## InitAll

Source/Developer/LowLevelTestsRunner/Private/TestCommon/Initialization.cpp, строка 106 · function

```
void InitAll(bool bAllowLogging,bool bMultithreaded)
```

AST · строки 106–133

```
108 Ветка препроцессора — #if USING_INSTRUMENTATION
109   Вызывает UE::Sanitizer::RaceDetector::Initialize()
110   Вызывает UE::Sanitizer::RaceDetector::ToggleRaceDetection(true)
112 Вызывает SaveDefaultPlatformFile()
113 Вызывает UsePlatformFileStubIfRequired()
114 Вызывает InitAllThreadPools(bMultithreaded)
115 Ветка препроцессора — #if WITH_ENGINE
116   Вызывает InitAsyncQueues()
118 Вызывает InitTaskGraph()
119 Ветка препроцессора — #if WITH_ENGINE
120   Вызывает InitGWarn()
121   Вызывает InitEngine()
123 Ветка препроцессора — #if WITH_EDITOR
124   Вызывает InitDerivedDataCache()
125   Вызывает InitSlate()
126   Вызывает InitForWithEditorOnlyData()
127   Вызывает InitEditor()
129 Ветка препроцессора — #if WITH_COREUOBJECT
130   Вызывает InitCoreUObject()
132 Записывает в GIsRunning значение true
```

<a id="sym-955069"></a>

## CleanupLocalization

Source/Developer/LowLevelTestsRunner/Private/TestCommon/Initialization.cpp, строка 135 · function

```
void CleanupLocalization()
```

AST · строки 135–139

```
137 Вызывает FTextLocalizationManager::TearDown()
138 Вызывает FInternationalization::TearDown()
```

<a id="sym-955070"></a>

## CleanupAll

Source/Developer/LowLevelTestsRunner/Private/TestCommon/Initialization.cpp, строка 141 · function

```
void CleanupAll()
```

AST · строки 141–156

```
143 Ветка препроцессора — #if WITH_ENGINE
144   Вызывает CleanupEngine()
146 Ветка препроцессора — #if WITH_COREUOBJECT
147   Вызывает CleanupCoreUObject()
149 Вызывает CleanupAllThreadPools()
150 Вызывает CleanupTaskGraph()
151 Вызывает CleanupLocalization()
153 Ветка препроцессора — #if USING_INSTRUMENTATION
154   Вызывает UE::Sanitizer::RaceDetector::Shutdown()
```

<a id="sym-955071"></a>

## UE::LowLevelTests::FTestDataReporter::FTestDataReporter

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 35 · function

```
UE::LowLevelTests::FTestDataReporter::FTestDataReporter(ReporterConfig && Config)
```

AST · строки 35–45

```
36 Инициализирует — : StreamingReporterBase(CATCH_MOVE(Config))
38 Записывает в m_preferences.shouldRedirectStdOut значение true
39 Записывает в m_preferences.shouldReportAllAssertions значение true
40 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
43 Вызывает m_objectWriters.emplace(m_stream)
44 Вызывает m_writers.emplace(Writer::Object)
```

<a id="sym-955072"></a>

## UE::LowLevelTests::FTestDataReporter::~FTestDataReporter

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 47 · function

```
UE::LowLevelTests::FTestDataReporter::~FTestDataReporter()
```

AST · строки 47–50

```
48 Операция — m_stream << std::endl << std::flush
49 Вызывает assert(m_writers.empty())
```

<a id="sym-955073"></a>

## UE::LowLevelTests::FTestDataReporter::getDescription

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 52 · function

```
std::string UE::LowLevelTests::FTestDataReporter::getDescription()
```

AST · строки 52–55

```
54 Возвращает "Low Level Tests TestData JSON Reporter"
```

<a id="sym-955074"></a>

## UE::LowLevelTests::FTestDataReporter::testRunStarting

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 57 · function

```
void UE::LowLevelTests::FTestDataReporter::testRunStarting(TestRunInfo const & TestInfo)
```

AST · строки 57–98

```
59 Вызывает StreamingReporterBase::testRunStarting(TestInfo)
61 Записывает в Succeeded значение 0
62 Записывает в SucceededWithWarnings значение 0
63 Записывает в Failed значение 0
64 Записывает в NotRun значение 0
65 Записывает в InProcess значение 0
66 Записывает в TotalDuration значение 0.0f
68 Записывает в ReportCreatedOn значение FDateTime::UtcNow()
70 Объявляет — FString OSMajorVersionString, OSSubVersionString;
71 Вызывает FPlatformMisc::GetOSVersions(OSMajorVersionString, OSSubVersionString)
73 Объявляет — FString OSVersionString = OSMajorVersionString + TEXT(" ") + OSSubVersionString;
76 Вызывает startArray("Devices")
77 Объявляет — auto& DeviceObj = startObject();
78 Вызывает DeviceObj.write("DeviceName").write(TCHAR_TO_UTF8(*FString(FPlatformProcess::ComputerName())))
79 Вызывает DeviceObj.write("InstanceName").write(TCHAR_TO_UTF8(*FApp::GetInstanceName()))
80 Вызывает DeviceObj.write("Platform").write(TCHAR_TO_UTF8(*FString(FPlatformProperties::PlatformName())))
81 Вызывает DeviceObj.write("SessionId").write(TCHAR_TO_UTF8(*LexToString(FApp::GetSessionId())))
82 Вызывает DeviceObj.write("OSVersion").write(TCHAR_TO_UTF8(*OSVersionString))
83 Вызывает DeviceObj.write("Mode").write(TCHAR_TO_UTF8(*FString(FPlatformMisc::GetDefaultDeviceProfileName())))
84 Вызывает DeviceObj.write("CPU").write(TCHAR_TO_UTF8(*FPlatformMisc::GetCPUBrand().TrimStart()))
85 Ветка препроцессора — #if !PLATFORM_ANDROID
86   Вызывает DeviceObj.write("GPU").write(TCHAR_TO_UTF8(*FPlatformMisc::GetPrimaryGPUBrand()))
88 Вызывает DeviceObj.write("RAMInGB").write(FPlatformMemory::GetPhysicalGBRam())
89 Вызывает DeviceObj.write("RHI").write(TCHAR_TO_UTF8(*FApp::GetGraphicsRHI()))
90 Вызывает endObject()
91 Вызывает endArray()
94 Вызывает m_objectWriters.top().write("ReportCreatedOn").write(TCHAR_TO_UTF8(*ReportCreatedOn.ToIso8601()))
97 Вызывает startArray("Tests")
```

<a id="sym-955075"></a>

## UE::LowLevelTests::FTestDataReporter::testRunEnded

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 100 · function

```
void UE::LowLevelTests::FTestDataReporter::testRunEnded(TestRunStats const & TestRunStats)
```

AST · строки 100–118

```
103 Вызывает endArray()
106 Объявляет — auto& rootObj = m_objectWriters.top();
107 Вызывает rootObj.write("Succeeded").write(Succeeded)
108 Вызывает rootObj.write("SucceededWithWarnings").write(SucceededWithWarnings)
109 Вызывает rootObj.write("Failed").write(Failed)
110 Вызывает rootObj.write("NotRun").write(NotRun)
111 Вызывает rootObj.write("InProcess").write(InProcess)
112 Вызывает rootObj.write("TotalDuration").write(TotalDuration)
113 Вызывает rootObj.write("ComparisonExported").write(false)
114 Вызывает rootObj.write("ComparisonExportDirectory").write("")
117 Вызывает endObject()
```

<a id="sym-955076"></a>

## UE::LowLevelTests::FTestDataReporter::testCaseStarting

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 120 · function

```
void UE::LowLevelTests::FTestDataReporter::testCaseStarting(TestCaseInfo const & TestCaseInfo)
```

AST · строки 120–151

```
122 Вызывает Timer.start()
124 Записывает в CurrentTestErrors значение 0
125 Записывает в CurrentTestWarnings значение 0
126 Записывает в CurrentTestStartTime значение FDateTime::UtcNow()
127 Вызывает CurrentTestEntries.Empty()
130 Объявляет — auto& testObj = startObject();
133 Вызывает testObj.write("TestDisplayName").write(TestCaseInfo.name.c_str())
134 Вызывает testObj.write("FullTestPath").write(TestCaseInfo.name.c_str())
137 Объявляет — auto& tagsArray = startArray("Tags");
138 Объявляет — FString TestTags(TestCaseInfo.tagsAsString().c_str());
139 Объявляет — TArray<FString> TagArray;
140 Вызывает TestTags.Replace(TEXT("]"), TEXT("[")).ParseIntoArray(TagArray, TEXT("["))
141 Перебор — for (const FString& TagStr : TagArray)
143   Если (!TagStr.IsEmpty())
145     Вызывает tagsArray.write(TCHAR_TO_UTF8(*TagStr))
148 Вызывает endArray()
150 Операция — InProcess++
```

<a id="sym-955077"></a>

## UE::LowLevelTests::FTestDataReporter::testCaseEnded

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 153 · function

```
void UE::LowLevelTests::FTestDataReporter::testCaseEnded(TestCaseStats const & TestCaseStats)
```

AST · строки 153–225

```
155 Объявляет — double Duration = Timer.getElapsedSeconds();
156 Обновляет TotalDuration операцией += с static_cast<float>(Duration)
158 Операция — InProcess--
161 Объявляет — FString State;
162 Если (TestCaseStats.totals.assertions.allOk())
164   Если (CurrentTestWarnings > 0)
166     Записывает в State значение TEXT("Success")
167     Операция — SucceededWithWarnings++
169   Иначе
171     Записывает в State значение TEXT("Success")
172     Операция — Succeeded++
175 Иначе
177   Записывает в State значение TEXT("Fail")
178   Операция — Failed++
182 Объявляет — auto& testObj = m_objectWriters.top();
183 Вызывает testObj.write("State").write(TCHAR_TO_UTF8(*State))
186 Вызывает startArray("DeviceInstance")
187 Вызывает endArray()
189 Вызывает testObj.write("Duration").write(static_cast<float>(Duration))
190 Вызывает testObj.write("DateTime").write(TCHAR_TO_UTF8(*CurrentTestStartTime.ToIso8601()))
193 Объявляет — auto& entriesArray = startArray("Entries");
194 Перебор — for (const FBufferedEntry& Entry : CurrentTestEntries)
196   Объявляет — auto& entryObj = startObject();
200   Объявляет — auto& eventObj = startObject("Event");
201   Вызывает eventObj.write("Type").write(TCHAR_TO_UTF8(*Entry.Type))
202   Вызывает eventObj.write("Message").write(TCHAR_TO_UTF8(*Entry.Message))
203   Вызывает eventObj.write("Context").write(TCHAR_TO_UTF8(*Entry.Context))
204   Вызывает eventObj.write("Artifact").write(TCHAR_TO_UTF8(*Entry.Artifact))
205   Вызывает endObject()
208   Вызывает entryObj.write("Filename").write(TCHAR_TO_UTF8(*Entry.Filename))
209   Вызывает entryObj.write("LineNumber").write(Entry.LineNumber)
210   Вызывает entryObj.write("Timestamp").write(TCHAR_TO_UTF8(*Entry.Timestamp.ToIso8601()))
212   Вызывает endObject()
214 Вызывает endArray()
216 Вызывает testObj.write("Warnings").write(CurrentTestWarnings)
217 Вызывает testObj.write("Errors").write(CurrentTestErrors)
220 Вызывает startArray("Artifacts")
221 Вызывает endArray()
224 Вызывает endObject()
```

<a id="sym-955078"></a>

## UE::LowLevelTests::FTestDataReporter::skipTest

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 227 · function

```
void UE::LowLevelTests::FTestDataReporter::skipTest(TestCaseInfo const & TestInfo)
```

AST · строки 227–274

```
230 Объявляет — auto& testObj = startObject();
233 Вызывает testObj.write("TestDisplayName").write(TestInfo.name.c_str())
234 Вызывает testObj.write("FullTestPath").write(TestInfo.name.c_str())
238 Объявляет — auto& tagsArray = startArray("Tags");
239 Объявляет — FString TestTags(TestInfo.tagsAsString().c_str());
240 Объявляет — TArray<FString> TagArray;
241 Вызывает TestTags.Replace(TEXT("]"), TEXT("[")).ParseIntoArray(TagArray, TEXT("["))
242 Перебор — for (const FString& TagStr : TagArray)
244   Если (!TagStr.IsEmpty())
246     Вызывает tagsArray.write(TCHAR_TO_UTF8(*TagStr))
249 Вызывает endArray()
252 Вызывает testObj.write("State").write("Skipped")
255 Вызывает startArray("DeviceInstance")
256 Вызывает endArray()
258 Вызывает testObj.write("Duration").write(0.0f)
259 Вызывает testObj.write("DateTime").write(TCHAR_TO_UTF8(*FDateTime::UtcNow().ToIso8601()))
262 Вызывает startArray("Entries")
263 Вызывает endArray()
265 Вызывает testObj.write("Warnings").write(0)
266 Вызывает testObj.write("Errors").write(0)
269 Вызывает startArray("Artifacts")
270 Вызывает endArray()
273 Вызывает endObject()
```

<a id="sym-955079"></a>

## UE::LowLevelTests::FTestDataReporter::assertionEnded

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 276 · function

```
void UE::LowLevelTests::FTestDataReporter::assertionEnded(AssertionStats const & Stats)
```

AST · строки 276–347

```
278 Объявляет — AssertionResult const& Result = Stats.assertionResult;
280 Если (!Result.isOk())
282   Объявляет — FBufferedEntry Entry;
284   Выбор ветви — switch (Result.getResultType())
286     Ветка ResultWas::ThrewException
287     Ветка ResultWas::FatalErrorCondition
288     Ветка ResultWas::ExplicitFailure
289     Ветка ResultWas::ExpressionFailed
290     Ветка ResultWas::DidntThrowException
291       Записывает в Entry.Type значение TEXT("Error")
292       Операция — CurrentTestErrors++
293       Выходит из ближайшего цикла или switch — break;
294     Ветка ResultWas::Warning
295       Записывает в Entry.Type значение TEXT("Warning")
296       Операция — CurrentTestWarnings++
297       Выходит из ближайшего цикла или switch — break;
298     Ветка ResultWas::ExplicitSkip
299       Записывает в Entry.Type значение TEXT("Skipped")
300       Операция — NotRun++
301       Выходит из ближайшего цикла или switch — break;
302     Ветка default
303       Записывает в Entry.Type значение TEXT("Error")
304       Операция — CurrentTestErrors++
305       Выходит из ближайшего цикла или switch — break;
309   Объявляет — TAnsiStringBuilder<1024> MessageBuilder;
310   Если (Stats.totals.assertions.total() > 0)
312     Операция — MessageBuilder << "FAILED:\n"
313     Если (Result.hasExpression())
315       Операция — MessageBuilder << "  " << Result.getExpressionInMacro().c_str() << "\n"
317     Если (Result.hasExpandedExpression())
319       Операция — MessageBuilder << "with expansion:\n" << Result.getExpandedExpression().c_str() << "\n"
323   Если (!Result.getMessage().empty())
325     Операция — MessageBuilder << Result.getMessage().data() << '\n'
328   Перебор — for (auto const& Msg : Stats.infoMessages)
330     Если (Msg.type == ResultWas::Info)
332       Операция — MessageBuilder << Msg.message.data() << '\n'
336   Операция — MessageBuilder << "at " << Result.getSourceInfo().file << '(' << (uint64)Result.getSourceInfo().line << ')'
338   Записывает в Entry.Message значение FString(UTF8_TO_TCHAR(*MessageBuilder))
339   Записывает в Entry.Context значение TEXT("")
340   Записывает в Entry.Artifact значение TEXT("")
341   Записывает в Entry.Filename значение FString(Result.getSourceInfo().file)
342   Записывает в Entry.LineNumber значение static_cast<int32>(Result.getSourceInfo().line)
343   Записывает в Entry.Timestamp значение FDateTime::UtcNow()
345   Вызывает CurrentTestEntries.Add(Entry)
```

<a id="sym-955080"></a>

## UE::LowLevelTests::FTestDataReporter::startArray

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 355 · function

```
JsonArrayWriter & UE::LowLevelTests::FTestDataReporter::startArray()
```

Границы Ctags · строки 355–359

```
356 Вызывает m_arrayWriters.emplace(m_arrayWriters.top().writeArray())
357 Вызывает m_writers.emplace(Writer::Array)
358 Возвращает m_arrayWriters.top()
```

<a id="sym-955081"></a>

## UE::LowLevelTests::FTestDataReporter::startArray

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 360 · function

```
JsonArrayWriter & UE::LowLevelTests::FTestDataReporter::startArray(StringRef key)
```

Границы Ctags · строки 360–365

```
361 Вызывает m_arrayWriters.emplace( m_objectWriters.top().write(key).writeArray())
363 Вызывает m_writers.emplace(Writer::Array)
364 Возвращает m_arrayWriters.top()
```

<a id="sym-955082"></a>

## UE::LowLevelTests::FTestDataReporter::startObject

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 367 · function

```
JsonObjectWriter & UE::LowLevelTests::FTestDataReporter::startObject()
```

Границы Ctags · строки 367–371

```
368 Вызывает m_objectWriters.emplace(m_arrayWriters.top().writeObject())
369 Вызывает m_writers.emplace(Writer::Object)
370 Возвращает m_objectWriters.top()
```

<a id="sym-955083"></a>

## UE::LowLevelTests::FTestDataReporter::startObject

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 372 · function

```
JsonObjectWriter & UE::LowLevelTests::FTestDataReporter::startObject(StringRef key)
```

Границы Ctags · строки 372–377

```
373 Вызывает m_objectWriters.emplace( m_objectWriters.top().write(key).writeObject())
375 Вызывает m_writers.emplace(Writer::Object)
376 Возвращает m_objectWriters.top()
```

<a id="sym-955084"></a>

## UE::LowLevelTests::FTestDataReporter::endObject

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 379 · function

```
void UE::LowLevelTests::FTestDataReporter::endObject()
```

AST · строки 379–383

```
380 Вызывает assert(isInside(Writer::Object))
381 Вызывает m_objectWriters.pop()
382 Вызывает m_writers.pop()
```

<a id="sym-955085"></a>

## UE::LowLevelTests::FTestDataReporter::endArray

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 384 · function

```
void UE::LowLevelTests::FTestDataReporter::endArray()
```

AST · строки 384–388

```
385 Вызывает assert(isInside(Writer::Array))
386 Вызывает m_arrayWriters.pop()
387 Вызывает m_writers.pop()
```

<a id="sym-955086"></a>

## UE::LowLevelTests::FTestDataReporter::isInside

Source/Developer/LowLevelTestsRunner/Private/TestDataReporter.cpp, строка 390 · function

```
bool UE::LowLevelTests::FTestDataReporter::isInside(Writer writer)
```

AST · строки 390–392

```
391 Возвращает !m_writers.empty() && m_writers.top() == writer
```

<a id="sym-955087"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Private/TestHarness.cpp, строка 10 · function

```
std::ostream & operator <<(std::ostream & Stream,const TCHAR * Value)
```

Границы Ctags · строки 10–13

```
12 Возвращает Stream << FUtf8StringView(FTCHARToUTF8(Value))
```

<a id="sym-955088"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Private/TestHarness.cpp, строка 15 · function

```
std::ostream & operator <<(std::ostream & Stream,const FString & Value)
```

Границы Ctags · строки 15–18

```
17 Возвращает Stream << FUtf8StringView(FTCHARToUTF8(Value))
```

<a id="sym-955089"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Private/TestHarness.cpp, строка 20 · function

```
std::ostream & operator <<(std::ostream & Stream,const FAnsiStringView & Value)
```

Границы Ctags · строки 20–23

```
22 Возвращает Stream.write(Value.GetData(), Value.Len())
```

<a id="sym-955090"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Private/TestHarness.cpp, строка 25 · function

```
std::ostream & operator <<(std::ostream & Stream,const FWideStringView & Value)
```

Границы Ctags · строки 25–28

```
27 Возвращает Stream << FUtf8StringView(FTCHARToUTF8(Value))
```

<a id="sym-955091"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Private/TestHarness.cpp, строка 30 · function

```
std::ostream & operator <<(std::ostream & Stream,const FUtf8StringView & Value)
```

Границы Ctags · строки 30–33

```
32 Возвращает Stream.write((const char*)Value.GetData(), Value.Len())
```

<a id="sym-955092"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Private/TestHarness.cpp, строка 35 · function

```
std::ostream & operator <<(std::ostream & Stream,const FAnsiStringBuilderBase & Value)
```

Границы Ctags · строки 35–38

```
37 Возвращает Stream.write(Value.GetData(), Value.Len())
```

<a id="sym-955093"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Private/TestHarness.cpp, строка 40 · function

```
std::ostream & operator <<(std::ostream & Stream,const FWideStringBuilderBase & Value)
```

Границы Ctags · строки 40–43

```
42 Возвращает Stream << FUtf8StringView(FTCHARToUTF8(Value))
```

<a id="sym-955094"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Private/TestHarness.cpp, строка 45 · function

```
std::ostream & operator <<(std::ostream & Stream,const FUtf8StringBuilderBase & Value)
```

Границы Ctags · строки 45–48

```
47 Возвращает Stream << Value.ToView()
```

<a id="sym-955095"></a>

## UE::LowLevelTests::DEFINE_LOG_CATEGORY_STATIC

Source/Developer/LowLevelTestsRunner/Private/TestListeners/EventListener.cpp, строка 20 · prototype

```
UE::LowLevelTests::DEFINE_LOG_CATEGORY_STATIC(LogLowLevelTests,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-955096"></a>

## UE::LowLevelTests::FEventListener::logMessageOnTimeout

Source/Developer/LowLevelTestsRunner/Private/TestListeners/EventListener.cpp, строка 29 · function

```
void UE::LowLevelTests::FEventListener::logMessageOnTimeout()
```

AST · строки 29–50

```
31 Объявляет — std::string CurrentTestLocal;
32 Если (ITestRunner* TestRunner = ITestRunner::Get())
34   Цикл с условием — while (true)
36     Если (CurrentTestLocal != CurrentTest)
38       Записывает в CurrentTestLocal значение CurrentTest
39       Вызывает std::this_thread::sleep_for(std::chrono::minutes(TestRunner->GetTimeoutMinutes()))
40       Вызывает UE_CLOGF(CurrentTestLocal == CurrentTest, LogLowLevelTests, Error, "Timeout detected: Test case \"%s\" has been running for more than %d minute(s)", CurrentTest.c_str(), TestRunner->GetTimeoutMinutes())
44     Иначе
46       Вызывает std::this_thread::sleep_for(std::chrono::seconds(1))
```

<a id="sym-955097"></a>

## UE::LowLevelTests::FEventListener::sectionStarting

Source/Developer/LowLevelTestsRunner/Private/TestListeners/EventListener.cpp, строка 55 · function

```
void UE::LowLevelTests::FEventListener::sectionStarting(const Catch::SectionInfo & SectionInfo)
```

AST с фрагментами · строки 55–67

```
57 Если (ITestRunner* TestRunner = ITestRunner::Get())
59   Если (SectionInfo.name != CurrentTest)
61     Вызывает UE_CLOG(TestRunner->IsDebugMode(), LogLowLevelTests, Display, TEXT("running section \"%hs\" (line %" SIZE_T_FMT ")"), SectionInfo.name.c_str(), SIZE_T(SectionInfo.lineInfo.line))
```

<a id="sym-955098"></a>

## UE::LowLevelTests::FEventListener::testCaseStarting

Source/Developer/LowLevelTestsRunner/Private/TestListeners/EventListener.cpp, строка 69 · function

```
void UE::LowLevelTests::FEventListener::testCaseStarting(const Catch::TestCaseInfo & TestInfo)
```

AST с фрагментами · строки 69–88

```
71 Если (ITestRunner* TestRunner = ITestRunner::Get())
73   Записывает в CurrentTest значение TestInfo.name
75   Если (TimeoutThread == nullptr && TestRunner->GetTimeoutMinutes() > 0)
77     Записывает в TimeoutThread значение new std::thread(&FEventListener::logMessageOnTimeout, this)
80   Записывает в TestStarted значение FDateTime::Now()
81   Вызывает UE_CLOG(TestRunner->IsDebugMode(), LogLowLevelTests, Display, TEXT("Started test case \"%hs\" at %hs(%" SIZE_T_FMT ") with tags %hs"), TestInfo.name.c_str(), TestInfo.lineInfo.file, SIZE_T(TestInfo.lineInfo.line), TestInfo.tagsAsString().c_str())
```

<a id="sym-955099"></a>

## UE::LowLevelTests::FEventListener::testCaseEnded

Source/Developer/LowLevelTestsRunner/Private/TestListeners/EventListener.cpp, строка 90 · function

```
void UE::LowLevelTests::FEventListener::testCaseEnded(const Catch::TestCaseStats & TestCaseStats)
```

AST с фрагментами · строки 90–127

```
92 Если (ITestRunner* TestRunner = ITestRunner::Get())
94   Объявляет — FTimespan Duration = FDateTime::Now() - TestStarted;
96   Объявляет — TStringBuilder<64> DurationText;
97   Объявляет — const int32 Hours = Duration.GetHours();
98   Объявляет — const int32 Minutes = Duration.GetMinutes();
99   Объявляет — const double Seconds = Duration.GetSeconds();
100   Если (Hours > 0)
102     Операция — DurationText << Hours << TEXTVIEW("h ")
104   Если (Hours > 0 || Minutes > 0)
106     Операция — DurationText << Minutes << TEXTVIEW("m ")
108   Если (Hours > 0 || Minutes > 0 || Seconds >= 1.0)
110     Вызывает DurationText.Appendf(TEXT("%.3fs "), Seconds)
112   Иначе
114     Операция — DurationText << Duration.GetFractionMilli() << TEXTVIEW("ms")
117   Вызывает UE_CLOGF(TestRunner->IsDebugMode(), LogLowLevelTests, Display, "Test took %ls", *DurationText)
121   Вызывает UE_CLOG(TestRunner->IsDebugMode() && TestCaseStats.totals.testCases.failed > 0, LogLowLevelTests, Error, TEXT("Failed test case \"%hs\" at %hs(%" SIZE_T_FMT ")"), TestCaseStats.testInfo->name.c_str(), TestCaseStats.testInfo->lineInfo.file, SIZE_T(TestCaseStats.testInfo->lineInfo.line))
```

<a id="sym-955100"></a>

## UE::LowLevelTests::FEventListener::assertionEnded

Source/Developer/LowLevelTestsRunner/Private/TestListeners/EventListener.cpp, строка 129 · function

```
void UE::LowLevelTests::FEventListener::assertionEnded(const Catch::AssertionStats & AssertionStats)
```

AST с фрагментами · строки 129–161

```
131 Если (ITestRunner* TestRunner = ITestRunner::Get())
133   Объявляет — const bool bShouldLogAssertion = TestRunner->HasLogOutput() && !AssertionStats.assertionResult.succeeded();
134   Если (bShouldLogAssertion)
136     Если (AssertionStats.assertionResult.hasExpandedExpression())
138       Вызывает UE_LOG( LogLowLevelTests, Error, TEXT("Assertion \"%hs\" failed with \"%hs\" at %hs(%" SIZE_T_FMT ")"), AssertionStats.assertionResult.getExpression().c_str(), AssertionStats.assertionResult.getExpandedExpression().c_str(), AssertionStats.assertionResult.getSourceInfo().file, SIZE_T(AssertionStats.assertionResult.getSourceInfo().line))
144     Иначе
146       Вызывает UE_LOG( LogLowLevelTests, Error, TEXT("Assertion \"%hs\" failed at %hs(%" SIZE_T_FMT ")"), AssertionStats.assertionResult.getExpression().c_str(), AssertionStats.assertionResult.getSourceInfo().file, SIZE_T(AssertionStats.assertionResult.getSourceInfo().line))
152     Перебор — for (const Catch::MessageInfo& Info : AssertionStats.infoMessages)
154       Вызывает UE_LOG( LogLowLevelTests, Warning, TEXT("Info: \"%hs\" at %hs(%" SIZE_T_FMT ")"), Info.message.c_str(), Info.lineInfo.file, SIZE_T(Info.lineInfo.line))
```

<a id="sym-955101"></a>

## UE::LowLevelTests::CATCH_REGISTER_LISTENER

Source/Developer/LowLevelTestsRunner/Private/TestListeners/EventListener.cpp, строка 164 · prototype

```
UE::LowLevelTests::CATCH_REGISTER_LISTENER(FEventListener)
```

[Одноимённые определения макроса](macros.md#macro-164)

<a id="sym-955102"></a>

## UE::LowLevelTests::ITestRunner::Get

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 35 · function

```
ITestRunner * UE::LowLevelTests::ITestRunner::Get()
```

AST · строки 35–38

```
37 Возвращает GTestRunner
```

<a id="sym-955103"></a>

## UE::LowLevelTests::ITestRunner::ITestRunner

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 40 · function

```
UE::LowLevelTests::ITestRunner::ITestRunner()
```

AST · строки 40–44

```
42 Вызывает check(!GTestRunner)
43 Записывает в GTestRunner значение this
```

<a id="sym-955104"></a>

## UE::LowLevelTests::ITestRunner::~ITestRunner

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 46 · function

```
UE::LowLevelTests::ITestRunner::~ITestRunner()
```

AST · строки 46–50

```
48 Вызывает check(GTestRunner == this)
49 Записывает в GTestRunner значение nullptr
```

<a id="sym-955105"></a>

## UE::LowLevelTests::FTestRunner::FTestRunner

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 55 · prototype

```
UE::LowLevelTests::FTestRunner::FTestRunner()
```

[Разбор связанной реализации](symbols-0956.md#sym-955116)

<a id="sym-955106"></a>

## UE::LowLevelTests::FTestRunner::ParseCommandLine

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 57 · prototype

```
void UE::LowLevelTests::FTestRunner::ParseCommandLine(TConstArrayView<const ANSICHAR * > Args)
```

[Разбор связанной реализации](symbols-0956.md#sym-955117)

<a id="sym-955107"></a>

## UE::LowLevelTests::FTestRunner::SleepOnInit

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 59 · prototype

```
void UE::LowLevelTests::FTestRunner::SleepOnInit() const
```

[Разбор связанной реализации](symbols-0956.md#sym-955118)

<a id="sym-955108"></a>

## UE::LowLevelTests::FTestRunner::GlobalSetup

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 61 · prototype

```
void UE::LowLevelTests::FTestRunner::GlobalSetup()
```

[Разбор связанной реализации](symbols-0956.md#sym-955119)

<a id="sym-955109"></a>

## UE::LowLevelTests::FTestRunner::GlobalTeardown

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 62 · prototype

```
void UE::LowLevelTests::FTestRunner::GlobalTeardown() const
```

[Разбор связанной реализации](symbols-0956.md#sym-955121)

<a id="sym-955110"></a>

## UE::LowLevelTests::FTestRunner::Terminate

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 63 · prototype

```
void UE::LowLevelTests::FTestRunner::Terminate() const
```

[Разбор связанной реализации](symbols-0956.md#sym-955122)

<a id="sym-955111"></a>

## UE::LowLevelTests::FTestRunner::RunCatchSession

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 65 · prototype

```
int32 UE::LowLevelTests::FTestRunner::RunCatchSession() const
```

[Разбор связанной реализации](symbols-0956.md#sym-955123)

<a id="sym-955112"></a>

## UE::LowLevelTests::FTestRunner::HasGlobalSetup

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 67 · function

```
bool UE::LowLevelTests::FTestRunner::HasGlobalSetup() const
```

AST · строки 67–67

```
67 Возвращает bGlobalSetup
```

<a id="sym-955113"></a>

## UE::LowLevelTests::FTestRunner::HasLogOutput

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 68 · function

```
bool UE::LowLevelTests::FTestRunner::HasLogOutput() const
```

AST · строки 68–68

```
68 Возвращает bLogOutput || bDebugMode
```

<a id="sym-955114"></a>

## UE::LowLevelTests::FTestRunner::IsDebugMode

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 69 · function

```
bool UE::LowLevelTests::FTestRunner::IsDebugMode() const
```

AST · строки 69–69

```
69 Возвращает bDebugMode
```

<a id="sym-955115"></a>

## UE::LowLevelTests::FTestRunner::GetTimeoutMinutes

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 71 · function

```
int32 UE::LowLevelTests::FTestRunner::GetTimeoutMinutes() const
```

AST · строки 71–71

```
71 Возвращает TimeoutMinutes
```

<a id="sym-955116"></a>

## UE::LowLevelTests::FTestRunner::FTestRunner

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 87 · function

```
UE::LowLevelTests::FTestRunner::FTestRunner()
```

AST · строки 87–92

```
90 Записывает в GGameThreadId значение FPlatformTLS::GetCurrentThreadId()
91 Записывает в GIsGameThreadIdInitialized значение true
```

<a id="sym-955117"></a>

## UE::LowLevelTests::FTestRunner::ParseCommandLine

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 94 · function

```
void UE::LowLevelTests::FTestRunner::ParseCommandLine(TConstArrayView<const ANSICHAR * > Args)
```

AST · строки 94–188

```
96 Объявляет — bool bExtraArg = false;
98 Перебор — for (FAnsiStringView Arg : Args)
100   Если (bExtraArg)
102     Если (const int32 SpaceIndex = String::FindFirstChar(Arg, ' '); SpaceIndex != INDEX_NONE)
104       Если (const int32 EqualIndex = String::FindFirstChar(Arg, '='); EqualIndex != INDEX_NONE && EqualIndex < SpaceIndex)
106         Вызывает ExtraArgs.Append(Arg.Left(EqualIndex + 1))
107         Вызывает Arg.RightChopInline(EqualIndex + 1)
109       Вызывает ExtraArgs.AppendChar('"').Append(Arg).AppendChar('"').AppendChar(' ')
111     Иначе
113       Вызывает ExtraArgs.Append(Arg).AppendChar(' ')
116   Иначе
116     Если (Arg == ANSITEXTVIEW("--extra-args"))
118       Записывает в bExtraArg значение true
121     Иначе
121       Если (Arg.StartsWith(ANSITEXTVIEW("--sleep=")))
123         Вызывает LexFromString(SleepOnInitSeconds, WriteToString<16>(Arg.RightChop(8)).ToView())
125       Иначе
125         Если (Arg.StartsWith(ANSITEXTVIEW("--timeout=")))
127           Вызывает LexFromString(TimeoutMinutes, WriteToString<16>(Arg.RightChop(10)).ToView())
129         Иначе
129           Если (Arg == ANSITEXTVIEW("--global-setup"))
131             Записывает в bGlobalSetup значение true
133           Иначе
133             Если (Arg == ANSITEXTVIEW("--no-global-setup"))
135               Записывает в bGlobalSetup значение false
137             Иначе
137               Если (Arg == ANSITEXTVIEW("--log"))
139                 Записывает в bLogOutput значение true
141               Иначе
141                 Если (Arg == ANSITEXTVIEW("--no-log"))
143                   Записывает в bLogOutput значение false
145                 Иначе
145                   Если (Arg == ANSITEXTVIEW("--debug"))
147                     Записывает в bDebugMode значение true
149                   Иначе
149                     Если (Arg == ANSITEXTVIEW("--mt"))
151                       Записывает в bMultiThreaded значение true
153                     Иначе
153                       Если (Arg == ANSITEXTVIEW("--no-mt"))
155                         Записывает в bMultiThreaded значение false
157                       Иначе
157                         Если (Arg == ANSITEXTVIEW("--wait"))
159                           Записывает в bWaitForInputToTerminate значение true
161                         Иначе
161                           Если (Arg == ANSITEXTVIEW("--no-wait"))
163                             Записывает в bWaitForInputToTerminate значение false
165                           Иначе
165                             Если (Arg == ANSITEXTVIEW("--attach-to-debugger"))
167                               Записывает в bAttachToDebugger значение true
169                             Иначе
169                               Если (Arg == ANSITEXTVIEW("--waitfordebugger"))
171                                 Записывает в bAttachToDebugger значение true
173                               Иначе
173                                 Если (Arg == ANSITEXTVIEW("--buildmachine"))
175                                   Записывает в GIsBuildMachine значение true
177                                 Иначе
179                                   Вызывает CatchArgs.Add(Arg.GetData())
183 Если (!CatchArgs.Contains(ANSITEXTVIEW("--break")))
186   Вызывает CatchArgs.Add("--break")
```

<a id="sym-955118"></a>

## UE::LowLevelTests::FTestRunner::SleepOnInit

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 190 · function

```
void UE::LowLevelTests::FTestRunner::SleepOnInit() const
```

AST · строки 190–197

```
192 Если (SleepOnInitSeconds)
195   Вызывает FPlatformProcess::Sleep(SleepOnInitSeconds)
```

<a id="sym-955119"></a>

## UE::LowLevelTests::FTestRunner::GlobalSetup

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 199 · function

```
void UE::LowLevelTests::FTestRunner::GlobalSetup()
```

AST · строки 199–256

```
201 Если (bAttachToDebugger)
203   Вызывает FPlatformMisc::LocalPrint(TEXT("Waiting for debugger..."))
204   Цикл с условием — while (!FPlatformMisc::IsDebuggerPresent())
206     Вызывает FPlatformProcess::Sleep(0.1f)
208   Вызывает UE_DEBUG_BREAK()
211 Если (!bGlobalSetup)
213   Завершает вызов без значения
216 Вызывает FCommandLine::Set(*ExtraArgs)
219 Вызывает FPlatformProcess::SetThreadAffinityMask(FPlatformAffinity::GetMainGameMask())
220 Вызывает FPlatformProcess::SetupGameThread()
223 Ветка препроцессора — #if WITH_APPLICATION_CORE
224   Записывает в GError значение FPlatformApplicationMisc::GetErrorOutputDevice()
225   Ветка препроцессора — #else
226     Записывает в GError значение FPlatformOutputDevices::GetError()
227     Вызывает ErrorOutputDevice.SetDeviceError(GError)
228     Записывает в GError значение &ErrorOutputDevice
233 Вызывает FCoreDelegates::OnHandleSystemEnsure.AddLambda([this]() { FString Error = GErrorHist; Catch::AssertionInfo info{ "", CATCH_INTERNAL_LINEINFO, "", Catch::ResultDisposition::Normal }; Catch::AssertionReaction reaction; Catch::getResultCapture().handleMessage(info, Catch::ResultWas::ExplicitFailure, StringCast<ANSICHAR>(*Error).Get(), reaction); })
242 Ветка препроцессора — #if WITH_APPLICATION_CORE
243   Записывает в GWarn значение FPlatformApplicationMisc::GetFeedbackContext()
244   Ветка препроцессора — #else
245     Записывает в GWarn значение FPlatformOutputDevices::GetFeedbackContext()
247 Если (bLogOutput || bDebugMode)
250   Вызывает FPlatformOutputDevices::SetupOutputDevices()
251   Вызывает FLogSuppressionInterface::Get().ProcessConfigAndCommandLine()
254 Вызывает FTestDelegates::GetGlobalPlatformSetup().ExecuteIfBound()
255 Вызывает FTestDelegates::GetGlobalSetup().ExecuteIfBound()
```

<a id="sym-955120"></a>

## UE::LowLevelTests::FTestRunner::GlobalSetup::__anon031770f50102

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 234 · function

```
UE::LowLevelTests::FTestRunner::GlobalSetup::__anon031770f50102()
```

Лямбда AST · строки 234–239

```
233 Захват лямбды — [this]
235 Объявляет — FString Error = GErrorHist;
236 Объявляет — Catch::AssertionInfo info{ "", CATCH_INTERNAL_LINEINFO, "", Catch::ResultDisposition::Normal };
237 Объявляет — Catch::AssertionReaction reaction;
238 Вызывает Catch::getResultCapture().handleMessage(info, Catch::ResultWas::ExplicitFailure, StringCast<ANSICHAR>(*Error).Get(), reaction)
```

<a id="sym-955121"></a>

## UE::LowLevelTests::FTestRunner::GlobalTeardown

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 258 · function

```
void UE::LowLevelTests::FTestRunner::GlobalTeardown() const
```

AST · строки 258–274

```
260 Если (!bGlobalSetup)
262   Завершает вызов без значения
266 Если (GError == &ErrorOutputDevice)
268   Записывает в GError значение ErrorOutputDevice.GetDeviceError()
271 Вызывает FTestDelegates::GetGlobalTeardown().ExecuteIfBound()
273 Вызывает CleanupPlatform()
```

<a id="sym-955122"></a>

## UE::LowLevelTests::FTestRunner::Terminate

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 276 · function

```
void UE::LowLevelTests::FTestRunner::Terminate() const
```

AST · строки 276–285

```
278 Ветка препроцессора — #if PLATFORM_DESKTOP
279   Если (bWaitForInputToTerminate)
281     Операция — std::cout << "Press enter to exit..." << std::endl
282     Вызывает std::cin.ignore()
```

<a id="sym-955123"></a>

## UE::LowLevelTests::FTestRunner::RunCatchSession

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 287 · function

```
int32 UE::LowLevelTests::FTestRunner::RunCatchSession() const
```

AST · строки 287–290

```
289 Возвращает Catch::Session().run(CatchArgs.Num(), CatchArgs.GetData())
```

<a id="sym-955124"></a>

## RunTests

Source/Developer/LowLevelTestsRunner/Private/TestRunner.cpp, строка 294 · function

```
int RunTests(int32 ArgC,const ANSICHAR * ArgV[])
```

AST с фрагментами · строки 294–344

```
296 Ветка препроцессора — #if USING_INSTRUMENTATION
297   Вызывает UE::Sanitizer::RaceDetector::Initialize()
299   Операция — ON_SCOPE_EXIT { UE::Sanitizer::RaceDetector::Shutdown(); }
305 Объявляет — FTaskTagScope Scope(ETaskTag::EGameThread);
307 Объявляет — UE::LowLevelTests::FTestRunner TestRunner;
310 Ветка препроцессора — #ifndef PLATFORM_SKIP_ADDITIONAL_ARGS
312   Объявляет — int32 OverrideArgC = 0;
313   Объявляет — const ANSICHAR** OverrideArgV = ReadAndAppendAdditionalArgs(GetProcessExecutablePath(), &OverrideArgC, ArgV, ArgC);
314   Если (OverrideArgV && OverrideArgC > 1)
316     Записывает в ArgC значение OverrideArgC
317     Записывает в ArgV значение OverrideArgV
322 Вызывает TestRunner.ParseCommandLine(MakeArrayView(ArgV, ArgC))
324 Вызывает TestRunner.SleepOnInit()
326 Вызывает TestRunner.GlobalSetup()
328 Операция — ON_SCOPE_EXIT { TestRunner.GlobalTeardown()
331 Вызывает TestRunner.Terminate()
333 Вызывает FModuleManager::Get().UnloadModulesAtShutdown()
334 Вызывает RequestEngineExit(TEXT("Exiting"))
336 Если (GLog)
338   Вызывает GLog->TearDown()
```

<a id="sym-955125"></a>

## UE::LowLevelTests::FTestRunnerOutputDeviceError::Serialize

Source/Developer/LowLevelTestsRunner/Private/TestRunnerOutputDeviceError.cpp, строка 12 · function

```
void UE::LowLevelTests::FTestRunnerOutputDeviceError::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 12–18

```
14 Объявляет — auto AnsiMessage = StringCast<ANSICHAR>(V);
15 Объявляет — Catch::AssertionHandler catchAssertionHandler("", CATCH_INTERNAL_LINEINFO, AnsiMessage.Get(), Catch::ResultDisposition::Normal);
16 Вызывает catchAssertionHandler.handleMessage(Catch::ResultWas::ExplicitFailure, AnsiMessage.Get())
17 Вызывает catchAssertionHandler.complete()
```

<a id="sym-955126"></a>

## UE::LowLevelTests::FTestRunnerOutputDeviceError::FTestRunnerOutputDeviceError

Source/Developer/LowLevelTestsRunner/Private/TestRunnerOutputDeviceError.h, строка 13 · function

```
UE::LowLevelTests::FTestRunnerOutputDeviceError::FTestRunnerOutputDeviceError(FOutputDeviceError * Error)
```

AST · строки 13–16

```
14 Инициализирует — : DeviceError(Error)
15 Пустое тело функции.
```

<a id="sym-955127"></a>

## UE::LowLevelTests::FTestRunnerOutputDeviceError::FTestRunnerOutputDeviceError

Source/Developer/LowLevelTestsRunner/Private/TestRunnerOutputDeviceError.h, строка 18 · function

```
UE::LowLevelTests::FTestRunnerOutputDeviceError::FTestRunnerOutputDeviceError()
```

AST · строки 18–22

```
19 Инициализирует — : DeviceError(nullptr)
20 Пустое тело функции.
```

<a id="sym-955128"></a>

## UE::LowLevelTests::FTestRunnerOutputDeviceError::HandleError

Source/Developer/LowLevelTestsRunner/Private/TestRunnerOutputDeviceError.h, строка 24 · function

```
void UE::LowLevelTests::FTestRunnerOutputDeviceError::HandleError()
```

AST · строки 24–30

```
26 Если (DeviceError)
28   Вызывает DeviceError->HandleError()
```

<a id="sym-955129"></a>

## UE::LowLevelTests::FTestRunnerOutputDeviceError::Serialize

Source/Developer/LowLevelTestsRunner/Private/TestRunnerOutputDeviceError.h, строка 32 · prototype

```
void UE::LowLevelTests::FTestRunnerOutputDeviceError::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-0956.md#sym-955125)

<a id="sym-955130"></a>

## UE::LowLevelTests::FTestRunnerOutputDeviceError::SetDeviceError

Source/Developer/LowLevelTestsRunner/Private/TestRunnerOutputDeviceError.h, строка 34 · function

```
void UE::LowLevelTests::FTestRunnerOutputDeviceError::SetDeviceError(FOutputDeviceError * Error)
```

Выполняет присваивание DeviceError из Error. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в DeviceError значение Error
```

<a id="sym-955131"></a>

## UE::LowLevelTests::FTestRunnerOutputDeviceError::GetDeviceError

Source/Developer/LowLevelTestsRunner/Private/TestRunnerOutputDeviceError.h, строка 39 · function

```
FOutputDeviceError * UE::LowLevelTests::FTestRunnerOutputDeviceError::GetDeviceError() const
```

AST · строки 39–42

```
41 Возвращает DeviceError
```

<a id="sym-955132"></a>

## UE::LowLevelTests::ITestRunner::Get

Source/Developer/LowLevelTestsRunner/Private/TestRunnerPrivate.h, строка 12 · prototype

```
ITestRunner * UE::LowLevelTests::ITestRunner::Get()
```

[Разбор связанной реализации](symbols-0956.md#sym-955102)

Комментарий исходника

```
Returns the test runner if one is active, otherwise null.
```

<a id="sym-955133"></a>

## UE::LowLevelTests::ITestRunner::HasGlobalSetup

Source/Developer/LowLevelTestsRunner/Private/TestRunnerPrivate.h, строка 15 · prototype

```
bool UE::LowLevelTests::ITestRunner::HasGlobalSetup() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-955134"></a>

## UE::LowLevelTests::ITestRunner::HasLogOutput

Source/Developer/LowLevelTestsRunner/Private/TestRunnerPrivate.h, строка 17 · prototype

```
bool UE::LowLevelTests::ITestRunner::HasLogOutput() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-955135"></a>

## UE::LowLevelTests::ITestRunner::IsDebugMode

Source/Developer/LowLevelTestsRunner/Private/TestRunnerPrivate.h, строка 19 · prototype

```
bool UE::LowLevelTests::ITestRunner::IsDebugMode() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-955136"></a>

## UE::LowLevelTests::ITestRunner::GetTimeoutMinutes

Source/Developer/LowLevelTestsRunner/Private/TestRunnerPrivate.h, строка 21 · prototype

```
int UE::LowLevelTests::ITestRunner::GetTimeoutMinutes() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-955137"></a>

## UE::LowLevelTests::ITestRunner::ITestRunner

Source/Developer/LowLevelTestsRunner/Private/TestRunnerPrivate.h, строка 24 · prototype

```
UE::LowLevelTests::ITestRunner::ITestRunner()
```

[Разбор связанной реализации](symbols-0956.md#sym-955103)

<a id="sym-955138"></a>

## UE::LowLevelTests::ITestRunner::~ITestRunner

Source/Developer/LowLevelTestsRunner/Private/TestRunnerPrivate.h, строка 25 · prototype

```
UE::LowLevelTests::ITestRunner::~ITestRunner()
```

[Разбор связанной реализации](symbols-0956.md#sym-955104)

<a id="sym-955139"></a>

## FPlatformFileStub::FPlatformFileStub

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 12 · function

```
FPlatformFileStub::FPlatformFileStub()
```

AST · строки 12–12

```
12 Инициализирует — : LowerLevel(nullptr)
12 Пустое тело функции.
```

<a id="sym-955140"></a>

## FPlatformFileStub::ShouldBeUsed

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 13 · function

```
bool FPlatformFileStub::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-955141"></a>

## FPlatformFileStub::Initialize

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 14 · function

```
bool FPlatformFileStub::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 14–14

```
14 Записывает в LowerLevel значение Inner
14 Возвращает true
```

<a id="sym-955142"></a>

## FPlatformFileStub::GetLowerLevel

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 15 · function

```
IPlatformFile * FPlatformFileStub::GetLowerLevel()
```

AST · строки 15–15

```
15 Возвращает LowerLevel
```

<a id="sym-955143"></a>

## FPlatformFileStub::SetLowerLevel

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 16 · function

```
void FPlatformFileStub::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание LowerLevel из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–16

```
16 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-955144"></a>

## FPlatformFileStub::GetName

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 17 · function

```
const TCHAR * FPlatformFileStub::GetName() const
```

Возвращает результат TEXT с аргументами "PlatformFileStub". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает TEXT("PlatformFileStub")
```

<a id="sym-955145"></a>

## FPlatformFileStub::FileExists

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 18 · function

```
bool FPlatformFileStub::FileExists(const TCHAR * Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-955146"></a>

## FPlatformFileStub::FileSize

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 19 · function

```
int64 FPlatformFileStub::FileSize(const TCHAR * Filename)
```

AST · строки 19–19

```
19 Возвращает -1LL
```

<a id="sym-955147"></a>

## FPlatformFileStub::DeleteFile

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 20 · function

```
bool FPlatformFileStub::DeleteFile(const TCHAR * Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-955148"></a>

## FPlatformFileStub::IsReadOnly

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 21 · function

```
bool FPlatformFileStub::IsReadOnly(const TCHAR * Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-955149"></a>

## FPlatformFileStub::MoveFile

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 22 · function

```
bool FPlatformFileStub::MoveFile(const TCHAR * To,const TCHAR * From)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-955150"></a>

## FPlatformFileStub::SetReadOnly

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 23 · function

```
bool FPlatformFileStub::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-955151"></a>

## FPlatformFileStub::GetTimeStamp

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 24 · function

```
FDateTime FPlatformFileStub::GetTimeStamp(const TCHAR * Filename)
```

Возвращает результат FDateTime::MinValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FDateTime::MinValue()
```

<a id="sym-955152"></a>

## FPlatformFileStub::SetTimeStamp

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 25 · function

```
void FPlatformFileStub::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-955153"></a>

## FPlatformFileStub::GetAccessTimeStamp

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 26 · function

```
FDateTime FPlatformFileStub::GetAccessTimeStamp(const TCHAR * Filename)
```

Возвращает результат FDateTime::MinValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FDateTime::MinValue()
```

<a id="sym-955154"></a>

## FPlatformFileStub::GetFilenameOnDisk

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 27 · function

```
FString FPlatformFileStub::GetFilenameOnDisk(const TCHAR * Filename)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("")
```

<a id="sym-955155"></a>

## FPlatformFileStub::OpenRead

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 28 · function

```
IFileHandle * FPlatformFileStub::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–28

```
28 Возвращает nullptr
```

<a id="sym-955156"></a>

## FPlatformFileStub::OpenWrite

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 29 · function

```
IFileHandle * FPlatformFileStub::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-955157"></a>

## FPlatformFileStub::DirectoryExists

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 30 · function

```
bool FPlatformFileStub::DirectoryExists(const TCHAR * Directory)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-955158"></a>

## FPlatformFileStub::CreateDirectory

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 31 · function

```
bool FPlatformFileStub::CreateDirectory(const TCHAR * Directory)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-955159"></a>

## FPlatformFileStub::DeleteDirectory

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 32 · function

```
bool FPlatformFileStub::DeleteDirectory(const TCHAR * Directory)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-955160"></a>

## FPlatformFileStub::GetStatData

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 33 · function

```
FFileStatData FPlatformFileStub::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 33–33

```
33 Объявляет — FFileStatData Data;
33 Записывает в Data.bIsValid значение false
33 Возвращает Data
```

<a id="sym-955161"></a>

## FPlatformFileStub::IterateDirectory

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 34 · function

```
bool FPlatformFileStub::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-955162"></a>

## FPlatformFileStub::IterateDirectoryStat

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 35 · function

```
bool FPlatformFileStub::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-955163"></a>

## FPlatformFileModuleStub::GetPlatformFile

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 43 · function

```
IPlatformFile * FPlatformFileModuleStub::GetPlatformFile()
```

AST · строки 43–47

```
45 Объявляет — static TUniquePtr<IPlatformFile> AutoDestroySingleton = MakeUnique<FPlatformFileStub>();
46 Возвращает AutoDestroySingleton.Get()
```

<a id="sym-955164"></a>

## IMPLEMENT_MODULE

Source/Developer/LowLevelTestsRunner/Private/TestStubs/PlatformFileModuleStub.cpp, строка 51 · prototype

```
IMPLEMENT_MODULE(FPlatformFileModuleStub,LowLevelTestsRunner)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-955165"></a>

## UE::LowLevelTests::FUnrealReporter::FUnrealReporter

Source/Developer/LowLevelTestsRunner/Private/UnrealReporter.cpp, строка 30 · function

```
UE::LowLevelTests::FUnrealReporter::FUnrealReporter(Catch::ReporterConfig && Config)
```

AST · строки 30–36

```
31 Инициализирует — : Catch::StreamingReporterBase(CATCH_MOVE(Config)) , Xml(m_stream)
34 Записывает в m_preferences.shouldRedirectStdOut значение true
35 Записывает в m_preferences.shouldReportAllAssertions значение true
```

<a id="sym-955166"></a>

## UE::LowLevelTests::FUnrealReporter::testRunStarting

Source/Developer/LowLevelTestsRunner/Private/UnrealReporter.cpp, строка 38 · function

```
void UE::LowLevelTests::FUnrealReporter::testRunStarting(Catch::TestRunInfo const & TestInfo)
```

AST · строки 38–42

```
40 Вызывает StreamingReporterBase::testRunStarting(TestInfo)
41 Вызывает Xml.startElement("testrun")
```

<a id="sym-955167"></a>

## UE::LowLevelTests::FUnrealReporter::testRunEnded

Source/Developer/LowLevelTestsRunner/Private/UnrealReporter.cpp, строка 44 · function

```
void UE::LowLevelTests::FUnrealReporter::testRunEnded(Catch::TestRunStats const &)
```

Передаёт управление Xml.endElement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Xml.endElement()
```

<a id="sym-955168"></a>

## UE::LowLevelTests::FUnrealReporter::testCaseStarting

Source/Developer/LowLevelTestsRunner/Private/UnrealReporter.cpp, строка 49 · function

```
void UE::LowLevelTests::FUnrealReporter::testCaseStarting(Catch::TestCaseInfo const & TestCaseInfo)
```

AST · строки 49–54

```
51 Вызывает Timer.start()
52 Вызывает Xml.startElement("testcase")
53 Вызывает Xml.writeAttribute("name", TestCaseInfo.name)
```

<a id="sym-955169"></a>

## UE::LowLevelTests::FUnrealReporter::testCaseEnded

Source/Developer/LowLevelTestsRunner/Private/UnrealReporter.cpp, строка 56 · function

```
void UE::LowLevelTests::FUnrealReporter::testCaseEnded(Catch::TestCaseStats const & TestCaseStats)
```

AST · строки 56–74

```
58 Объявляет — using namespace Catch;
59 Объявляет — double Duration = Timer.getElapsedSeconds();
61 Если (bHasFailedOnce)
63   Вызывает Xml.endElement()
65 Записывает в bHasFailedOnce значение false
69 Объявляет — XmlWriter::ScopedElement ResultElement = Xml.scopedElement("result");
70 Вызывает ResultElement.writeAttribute("success", TestCaseStats.totals.assertions.allOk())
71 Вызывает ResultElement.writeAttribute("duration", Duration)
73 Вызывает Xml.endElement()
```

<a id="sym-955170"></a>

## UE::LowLevelTests::FUnrealReporter::skipTest

Source/Developer/LowLevelTestsRunner/Private/UnrealReporter.cpp, строка 76 · function

```
void UE::LowLevelTests::FUnrealReporter::skipTest(Catch::TestCaseInfo const & TestInfo)
```

AST · строки 76–81

```
78 Объявляет — Catch::XmlWriter::ScopedElement TestCaseElement = Xml.scopedElement("testcase");
79 Вызывает TestCaseElement.writeAttribute("name", TestInfo.name)
80 Вызывает TestCaseElement.writeAttribute("skipped", "true")
```

<a id="sym-955171"></a>

## UE::LowLevelTests::FUnrealReporter::getDescription

Source/Developer/LowLevelTestsRunner/Private/UnrealReporter.cpp, строка 83 · function

```
std::string UE::LowLevelTests::FUnrealReporter::getDescription()
```

AST · строки 83–86

```
85 Возвращает "Reporter for LowLevelTests"
```

<a id="sym-955172"></a>

## UE::LowLevelTests::FUnrealReporter::assertionEnded

Source/Developer/LowLevelTestsRunner/Private/UnrealReporter.cpp, строка 88 · function

```
void UE::LowLevelTests::FUnrealReporter::assertionEnded(Catch::AssertionStats const & Stats)
```

AST · строки 88–153

```
90 Объявляет — using namespace Catch;
92 Объявляет — AssertionResult const& Result = Stats.assertionResult;
94 Если (!Result.isOk())
96   Объявляет — const char* ElementName;
97   Выбор ветви — switch (Result.getResultType())
99     Ветка ResultWas::ThrewException
100     Ветка ResultWas::FatalErrorCondition
101     Ветка ResultWas::ExplicitFailure
102     Ветка ResultWas::ExpressionFailed
103     Ветка ResultWas::DidntThrowException
104       Записывает в ElementName значение "failure"
105       Выходит из ближайшего цикла или switch — break;
107     Ветка default
108       Записывает в ElementName значение "internalError"
109       Выходит из ближайшего цикла или switch — break;
112   Если (!bHasFailedOnce)
114     Записывает в bHasFailedOnce значение true
115     Вызывает Xml.startElement(ElementName)
117   Объявляет — TAnsiStringBuilder<1024> Stream;
118   Если (Stats.totals.assertions.total() > 0)
120     Операция — Stream << "FAILED" << ":\n"
121     Если (Result.hasExpression())
123       Операция — Stream << "  " << Result.getExpressionInMacro().c_str() << "\n"
127     Если (Result.hasExpandedExpression())
129       Операция — Stream << "with expansion:\n" << Result.getExpandedExpression().c_str() << "\n"
133   Иначе
135     Операция — Stream << '\n'
138   Если (!Result.getMessage().empty())
140     Операция — Stream << Result.getMessage().data() << '\n'
142   Перебор — for (auto const& Msg : Stats.infoMessages)
144     Если (Msg.type == ResultWas::Info)
146       Операция — Stream << Msg.message.data() << '\n'
150   Операция — Stream << "at " << Result.getSourceInfo().file << '(' << (uint64)Result.getSourceInfo().line << ')'
151   Вызывает Xml.writeText(*Stream, XmlFormatting::Newline)
```

<a id="sym-955173"></a>

## ReadAndAppendAdditionalArgs

Source/Developer/LowLevelTestsRunner/Public/CommandLineUtil.h, строка 12 · prototype

```
const char ** ReadAndAppendAdditionalArgs(const char * FileDir,int * OutNumArgs,const char ** Argv,int Argc)
```

[Разбор связанной реализации](symbols-0955.md#sym-954997)

<a id="sym-955174"></a>

## main

Source/Developer/LowLevelTestsRunner/Public/Platform/IOS/IOSTestRunner.h, строка 7 · prototype

```
int main(int argc,const char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-955175"></a>

## main

Source/Developer/LowLevelTestsRunner/Public/Platform/Linux/LinuxTestRunner.h, строка 7 · prototype

```
int main(int argc,const char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-955176"></a>

## main

Source/Developer/LowLevelTestsRunner/Public/Platform/Mac/MacTestRunner.h, строка 7 · prototype

```
int main(int argc,const char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-955177"></a>

## main

Source/Developer/LowLevelTestsRunner/Public/Platform/Windows/WindowsTestRunner.h, строка 10 · prototype

```
int main(int argc,const char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-955178"></a>

## InitCoreUObject

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUObjectUtilities.h, строка 7 · prototype

```
void InitCoreUObject()
```

[Разбор связанной реализации](symbols-0956.md#sym-955033)

<a id="sym-955179"></a>

## CleanupCoreUObject

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUObjectUtilities.h, строка 9 · prototype

```
void CleanupCoreUObject()
```

[Разбор связанной реализации](symbols-0956.md#sym-955034)

<a id="sym-955180"></a>

## InitGWarn

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 8 · prototype

```
void InitGWarn()
```

[Разбор связанной реализации](symbols-0956.md#sym-955037)

<a id="sym-955181"></a>

## InitIOThreadPool

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 10 · prototype

```
void InitIOThreadPool(bool MultiThreaded=false,int32 StackSize=128* 1024)
```

[Разбор связанной реализации](symbols-0956.md#sym-955038)

<a id="sym-955182"></a>

## InitThreadPool

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 12 · prototype

```
void InitThreadPool(bool MultiThreaded=false,int32 StackSize=128* 1024)
```

[Разбор связанной реализации](symbols-0956.md#sym-955039)

<a id="sym-955183"></a>

## InitBackgroundPriorityThreadPool

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 14 · prototype

```
void InitBackgroundPriorityThreadPool(bool MultiThreaded=false,int32 StackSize=128* 1024)
```

[Разбор связанной реализации](symbols-0956.md#sym-955040)

<a id="sym-955184"></a>

## InitAllThreadPools

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 16 · prototype

```
void InitAllThreadPools(bool MultiThreaded=false)
```

[Разбор связанной реализации](symbols-0956.md#sym-955045)

<a id="sym-955185"></a>

## CleanupThreadPool

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 18 · prototype

```
void CleanupThreadPool()
```

[Разбор связанной реализации](symbols-0956.md#sym-955041)

<a id="sym-955186"></a>

## CleanupIOThreadPool

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 20 · prototype

```
void CleanupIOThreadPool()
```

[Разбор связанной реализации](symbols-0956.md#sym-955042)

<a id="sym-955187"></a>

## CleanupBackgroundPriorityThreadPool

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 22 · prototype

```
void CleanupBackgroundPriorityThreadPool()
```

[Разбор связанной реализации](symbols-0956.md#sym-955043)

<a id="sym-955188"></a>

## CleanupAllThreadPools

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 24 · prototype

```
void CleanupAllThreadPools()
```

[Разбор связанной реализации](symbols-0956.md#sym-955044)

<a id="sym-955189"></a>

## InitTaskGraph

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 26 · prototype

```
void InitTaskGraph(bool MultiThreaded=false,ENamedThreads::Type ThreadToAttach=ENamedThreads::GameThread)
```

[Разбор связанной реализации](symbols-0956.md#sym-955046)

<a id="sym-955190"></a>

## CleanupTaskGraph

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 28 · prototype

```
void CleanupTaskGraph()
```

[Разбор связанной реализации](symbols-0956.md#sym-955047)

<a id="sym-955191"></a>

## InitTaskGraphAndDependencies

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 30 · prototype

```
void InitTaskGraphAndDependencies(bool MultiThreaded=false)
```

[Разбор связанной реализации](symbols-0956.md#sym-955048)

<a id="sym-955192"></a>

## CleanupTaskGraphAndDependencies

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 32 · prototype

```
void CleanupTaskGraphAndDependencies()
```

[Разбор связанной реализации](symbols-0956.md#sym-955049)

<a id="sym-955193"></a>

## CleanupPlatform

Source/Developer/LowLevelTestsRunner/Public/TestCommon/CoreUtilities.h, строка 34 · prototype

```
void CleanupPlatform()
```

[Разбор связанной реализации](symbols-0956.md#sym-955050)

<a id="sym-955194"></a>

## InitAsyncQueues

Source/Developer/LowLevelTestsRunner/Public/TestCommon/EngineUtilities.h, строка 7 · prototype

```
void InitAsyncQueues()
```

[Разбор связанной реализации](symbols-0956.md#sym-955057)

<a id="sym-955195"></a>

## InitRendering

Source/Developer/LowLevelTestsRunner/Public/TestCommon/EngineUtilities.h, строка 8 · prototype

```
void InitRendering()
```

[Разбор связанной реализации](symbols-0956.md#sym-955058)

<a id="sym-955196"></a>

## InitEngine

Source/Developer/LowLevelTestsRunner/Public/TestCommon/EngineUtilities.h, строка 9 · prototype

```
void InitEngine()
```

[Разбор связанной реализации](symbols-0956.md#sym-955059)

<a id="sym-955197"></a>

## CleanupEngine

Source/Developer/LowLevelTestsRunner/Public/TestCommon/EngineUtilities.h, строка 10 · prototype

```
void CleanupEngine()
```

[Разбор связанной реализации](symbols-0956.md#sym-955061)

<a id="sym-955198"></a>

## __anon317fd8f30111::GetStringValueToDisplay

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 20 · function

```
FString __anon317fd8f30111::GetStringValueToDisplay(FStringView Value)
```

AST · строки 20–30

```
22 Если (Value.GetData())
24   Возвращает FString::Printf(TEXT("\"%.*s\""), Value.Len(), Value.GetData())
26 Иначе
28   Возвращает TEXT("nullptr")
```

<a id="sym-955199"></a>

## __anon317fd8f30111::GetStringValueToDisplay

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 32 · function

```
FString __anon317fd8f30111::GetStringValueToDisplay(FUtf8StringView Value)
```

AST · строки 32–42

```
34 Если (Value.GetData())
36   Возвращает FString::Printf(TEXT("\"%s\""), *WriteToString<128>(Value))
38 Иначе
40   Возвращает TEXT("nullptr")
```

<a id="sym-955200"></a>

## __anon317fd8f30111::TestTrue

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 44 · function

```
bool __anon317fd8f30111::TestTrue(const TCHAR * What,bool Value)
```

AST · строки 44–52

```
46 Если (!Value)
48   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be true."), What))
49   Возвращает false
51 Возвращает true
```

<a id="sym-955201"></a>

## __anon317fd8f30111::TestTrue

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 54 · function

```
bool __anon317fd8f30111::TestTrue(const FString & What,bool Value)
```

Возвращает результат TestTrue с аргументами *What, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает TestTrue(*What, Value)
```

<a id="sym-955202"></a>

## __anon317fd8f30111::TestFalse

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 59 · function

```
bool __anon317fd8f30111::TestFalse(const TCHAR * What,bool Value)
```

AST · строки 59–67

```
61 Если (Value)
63   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be false."), What))
64   Возвращает false
66 Возвращает true
```

<a id="sym-955203"></a>

## __anon317fd8f30111::TestFalse

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 69 · function

```
bool __anon317fd8f30111::TestFalse(const FString & What,bool Value)
```

Возвращает результат TestFalse с аргументами *What, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает TestFalse(*What, Value)
```

<a id="sym-955204"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 74 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const int32 Actual,const int32 Expected)
```

AST · строки 74–82

```
76 Если (Actual != Expected)
78   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %d, but it was %d."), What, Expected, Actual))
79   Возвращает false
81 Возвращает true
```

<a id="sym-955205"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 84 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const int64 Actual,const int64 Expected)
```

AST · строки 84–92

```
86 Если (Actual != Expected)
88   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %" "lld" ", but it was %" "lld" "."), What, Expected, Actual))
89   Возвращает false
91 Возвращает true
```

<a id="sym-955206"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 94 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

AST · строки 94–102

```
96 Если (Actual != Expected)
98   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %zu, but it was %zu."), What, Expected, Actual))
99   Возвращает false
101 Возвращает true
```

<a id="sym-955207"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 104 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 104–112

```
106 Если (!FMath::IsNearlyEqual(Actual, Expected, Tolerance))
108   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %f, but it was %f within tolerance %f."), What, Expected, Actual, Tolerance))
109   Возвращает false
111 Возвращает true
```

<a id="sym-955208"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 114 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 114–122

```
116 Если (!FMath::IsNearlyEqual(Actual, Expected, Tolerance))
118   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %f, but it was %f within tolerance %f."), What, Expected, Actual, Tolerance))
119   Возвращает false
121 Возвращает true
```

<a id="sym-955209"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 124 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const FVector Actual,const FVector Expected,float Tolerance)
```

AST · строки 124–132

```
126 Если (!Expected.Equals(Actual, Tolerance))
128   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s within tolerance %f."), What, *Expected.ToString(), *Actual.ToString(), Tolerance))
129   Возвращает false
131 Возвращает true
```

<a id="sym-955210"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 134 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const FTransform Actual,const FTransform Expected,float Tolerance)
```

AST · строки 134–142

```
136 Если (!Expected.Equals(Actual, Tolerance))
138   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s within tolerance %f."), What, *Expected.ToString(), *Actual.ToString(), Tolerance))
139   Возвращает false
141 Возвращает true
```

<a id="sym-955211"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 144 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const FRotator Actual,const FRotator Expected,float Tolerance)
```

AST · строки 144–152

```
146 Если (!Expected.Equals(Actual, Tolerance))
148   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s within tolerance %f."), What, *Expected.ToString(), *Actual.ToString(), Tolerance))
149   Возвращает false
151 Возвращает true
```

<a id="sym-955212"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 154 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const FColor Actual,const FColor Expected)
```

AST · строки 154–162

```
156 Если (Expected != Actual)
158   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *Expected.ToString(), *Actual.ToString()))
159   Возвращает false
161 Возвращает true
```

<a id="sym-955213"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 164 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const FLinearColor Actual,const FLinearColor Expected)
```

AST · строки 164–172

```
166 Если (Expected != Actual)
168   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *Expected.ToString(), *Actual.ToString()))
169   Возвращает false
171 Возвращает true
```

<a id="sym-955214"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 174 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

AST · строки 174–184

```
176 Объявляет — bool bAreEqual = (Actual && Expected) ? (FCString::Stricmp(Actual, Expected) == 0) : (Actual == Expected);
178 Если (!bAreEqual)
180   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
183 Возвращает bAreEqual
```

<a id="sym-955215"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 186 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,FStringView Actual,FStringView Expected)
```

AST · строки 186–195

```
188 Если (Actual.Compare(Expected, ESearchCase::IgnoreCase) != 0)
190   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
191   Возвращает false
194 Возвращает true
```

<a id="sym-955216"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 197 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

AST · строки 197–206

```
199 Если (Actual.Compare(Expected, ESearchCase::IgnoreCase) != 0)
201   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
202   Возвращает false
205 Возвращает true
```

<a id="sym-955217"></a>

## __anon317fd8f30111::TestEqualSensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 208 · function

```
bool __anon317fd8f30111::TestEqualSensitive(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

AST · строки 208–218

```
210 Объявляет — bool bAreEqual = (Actual && Expected) ? (FCString::Strcmp(Actual, Expected) == 0) : (Actual == Expected);
212 Если (!bAreEqual)
214   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
217 Возвращает bAreEqual
```

<a id="sym-955218"></a>

## __anon317fd8f30111::TestEqualSensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 220 · function

```
bool __anon317fd8f30111::TestEqualSensitive(const TCHAR * What,FStringView Actual,FStringView Expected)
```

AST · строки 220–229

```
222 Если (Actual.Compare(Expected, ESearchCase::CaseSensitive) != 0)
224   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
225   Возвращает false
228 Возвращает true
```

<a id="sym-955219"></a>

## __anon317fd8f30111::TestEqualSensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 231 · function

```
bool __anon317fd8f30111::TestEqualSensitive(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

AST · строки 231–240

```
233 Если (Actual.Compare(Expected, ESearchCase::CaseSensitive) != 0)
235   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
236   Возвращает false
239 Возвращает true
```

<a id="sym-955220"></a>

## __anon317fd8f30111::TestEqualInsensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 243 · function

```
bool __anon317fd8f30111::TestEqualInsensitive(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

Возвращает результат TestEqual с аргументами What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает TestEqual(What, Actual, Expected)
```

<a id="sym-955221"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 248 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,const int32 Actual,const int32 Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-955222"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 253 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,const float Actual,const float Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-955223"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 258 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,const double Actual,const double Expected,double Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-955224"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 263 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,const FVector Actual,const FVector Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-955225"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 268 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,const FTransform Actual,const FTransform Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-955226"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 273 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,const FRotator Actual,const FRotator Expected,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает TestEqual(*What, Actual, Expected, Tolerance)
```

<a id="sym-955227"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 278 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,const FColor Actual,const FColor Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-955228"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 283 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,const TCHAR * Actual,const TCHAR * Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-955229"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 288 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,FStringView Actual,FStringView Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-955230"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 293 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,FUtf8StringView Actual,FUtf8StringView Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-955231"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 299 · function

```
bool __anon317fd8f30111::TestEqual(const TCHAR * What,const ValueType & Actual,const ValueType & Expected)
```

AST · строки 299–307

```
301 Если (Actual != Expected)
303   Вызывает FAIL_CHECK(FString::Printf(TEXT("%s: The two values are not equal."), What))
304   Возвращает false
306 Возвращает true
```

<a id="sym-955232"></a>

## __anon317fd8f30111::TestEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 310 · function

```
bool __anon317fd8f30111::TestEqual(const FString & What,const ValueType & Actual,const ValueType & Expected)
```

Возвращает результат TestEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает TestEqual(*What, Actual, Expected)
```

<a id="sym-955233"></a>

## __anon317fd8f30111::TestNotEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 315 · function

```
bool __anon317fd8f30111::TestNotEqual(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

AST · строки 315–325

```
317 Объявляет — bool bAreDifferent = (Actual && Expected) ? (FCString::Stricmp(Actual, Expected) != 0) : (Actual != Expected);
319 Если (!bAreDifferent)
321   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
324 Возвращает bAreDifferent
```

<a id="sym-955234"></a>

## __anon317fd8f30111::TestNotEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 327 · function

```
bool __anon317fd8f30111::TestNotEqual(const TCHAR * What,FStringView Actual,FStringView Expected)
```

AST · строки 327–336

```
329 Если (Actual.Compare(Expected, ESearchCase::IgnoreCase) == 0)
331   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
332   Возвращает false
335 Возвращает true
```

<a id="sym-955235"></a>

## __anon317fd8f30111::TestNotEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 338 · function

```
bool __anon317fd8f30111::TestNotEqual(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

AST · строки 338–347

```
340 Если (Actual.Compare(Expected, ESearchCase::IgnoreCase) == 0)
342   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
343   Возвращает false
346 Возвращает true
```

<a id="sym-955236"></a>

## __anon317fd8f30111::TestNotEqualSensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 349 · function

```
bool __anon317fd8f30111::TestNotEqualSensitive(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

AST · строки 349–359

```
351 Объявляет — bool bAreDifferent = (Actual && Expected) ? (FCString::Strcmp(Actual, Expected) != 0) : (Actual != Expected);
353 Если (!bAreDifferent)
355   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
358 Возвращает bAreDifferent
```

<a id="sym-955237"></a>

## __anon317fd8f30111::TestNotEqualSensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 361 · function

```
bool __anon317fd8f30111::TestNotEqualSensitive(const TCHAR * What,FStringView Actual,FStringView Expected)
```

AST · строки 361–370

```
363 Если (Actual.Compare(Expected, ESearchCase::CaseSensitive) == 0)
365   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
366   Возвращает false
369 Возвращает true
```

<a id="sym-955238"></a>

## __anon317fd8f30111::TestNotEqualSensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 372 · function

```
bool __anon317fd8f30111::TestNotEqualSensitive(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

AST · строки 372–381

```
374 Если (Actual.Compare(Expected, ESearchCase::CaseSensitive) == 0)
376   Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)))
377   Возвращает false
380 Возвращает true
```

<a id="sym-955239"></a>

## __anon317fd8f30111::TestNotEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 383 · function

```
bool __anon317fd8f30111::TestNotEqual(const TCHAR * Description,const ValueType & Actual,const ValueType & Expected)
```

AST · строки 383–391

```
385 Если (Actual == Expected)
387   Вызывает FAIL_CHECK(FString::Printf(TEXT("%s: The two values are equal."), Description))
388   Возвращает false
390 Возвращает true
```

<a id="sym-955240"></a>

## __anon317fd8f30111::TestNotEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 393 · function

```
bool __anon317fd8f30111::TestNotEqual(const FString & What,const TCHAR * Actual,const TCHAR * Expected)
```

Возвращает результат TestNotEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает TestNotEqual(*What, Actual, Expected)
```

<a id="sym-955241"></a>

## __anon317fd8f30111::TestNotEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 398 · function

```
bool __anon317fd8f30111::TestNotEqual(const FString & What,FStringView Actual,FStringView Expected)
```

Возвращает результат TestNotEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает TestNotEqual(*What, Actual, Expected)
```

<a id="sym-955242"></a>

## __anon317fd8f30111::TestNotEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 403 · function

```
bool __anon317fd8f30111::TestNotEqual(const FString & What,FUtf8StringView Actual,FUtf8StringView Expected)
```

Возвращает результат TestNotEqual с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает TestNotEqual(*What, Actual, Expected)
```

<a id="sym-955243"></a>

## __anon317fd8f30111::TestNotEqualSensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 408 · function

```
bool __anon317fd8f30111::TestNotEqualSensitive(const FString & What,const TCHAR * Actual,const TCHAR * Expected)
```

Возвращает результат TestNotEqualSensitive с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает TestNotEqualSensitive(*What, Actual, Expected)
```

<a id="sym-955244"></a>

## __anon317fd8f30111::TestNotEqualSensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 413 · function

```
bool __anon317fd8f30111::TestNotEqualSensitive(const FString & What,FStringView Actual,FStringView Expected)
```

Возвращает результат TestNotEqualSensitive с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает TestNotEqualSensitive(*What, Actual, Expected)
```

<a id="sym-955245"></a>

## __anon317fd8f30111::TestNotEqualSensitive

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 418 · function

```
bool __anon317fd8f30111::TestNotEqualSensitive(const FString & What,FUtf8StringView Actual,FUtf8StringView Expected)
```

Возвращает результат TestNotEqualSensitive с аргументами *What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает TestNotEqualSensitive(*What, Actual, Expected)
```

<a id="sym-955246"></a>

## __anon317fd8f30111::TestNotEqual

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Expectations.h, строка 423 · function

```
bool __anon317fd8f30111::TestNotEqual(const FString & Description,const ValueType & Actual,const ValueType & Expected)
```

Возвращает результат TestNotEqual с аргументами *Description, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает TestNotEqual(*Description, Actual, Expected)
```

<a id="sym-955247"></a>

## SaveDefaultPlatformFile

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 5 · prototype

```
void SaveDefaultPlatformFile()
```

[Разбор связанной реализации](symbols-0956.md#sym-955065)

<a id="sym-955248"></a>

## UsePlatformFileStubIfRequired

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 6 · prototype

```
void UsePlatformFileStubIfRequired()
```

[Разбор связанной реализации](symbols-0956.md#sym-955064)

<a id="sym-955249"></a>

## UseDefaultPlatformFile

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 7 · prototype

```
void UseDefaultPlatformFile()
```

[Разбор связанной реализации](symbols-0956.md#sym-955066)

<a id="sym-955250"></a>

## SetProjectNameAndDirectory

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 9 · prototype

```
void SetProjectNameAndDirectory()
```

[Разбор связанной реализации](symbols-0956.md#sym-955067)

<a id="sym-955251"></a>

## InitAllThreadPoolsEditorEx

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 11 · prototype

```
void InitAllThreadPoolsEditorEx(bool MultiThreaded)
```

[Разбор связанной реализации](symbols-0956.md#sym-955062)

<a id="sym-955252"></a>

## InitOutputDevicesEx

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 13 · prototype

```
void InitOutputDevicesEx()
```

Реализация для этой записи пока не установлена.

<a id="sym-955253"></a>

## InitStats

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 15 · prototype

```
void InitStats()
```

[Разбор связанной реализации](symbols-0956.md#sym-955063)

<a id="sym-955254"></a>

## InitAll

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 17 · prototype

```
void InitAll(bool bAllowLogging,bool bMultithreaded)
```

[Разбор связанной реализации](symbols-0956.md#sym-955068)

<a id="sym-955255"></a>

## CleanupLocalization

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 19 · prototype

```
void CleanupLocalization()
```

[Разбор связанной реализации](symbols-0956.md#sym-955069)

<a id="sym-955256"></a>

## CleanupAll

Source/Developer/LowLevelTestsRunner/Public/TestCommon/Initialization.h, строка 20 · prototype

```
void CleanupAll()
```

[Разбор связанной реализации](symbols-0956.md#sym-955070)

<a id="sym-955257"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 22 · prototype

```
std::ostream & operator <<(std::ostream & Stream,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-0956.md#sym-955087)

<a id="sym-955258"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 23 · prototype

```
std::ostream & operator <<(std::ostream & Stream,const FString & Value)
```

[Разбор связанной реализации](symbols-0956.md#sym-955088)

<a id="sym-955259"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 24 · prototype

```
std::ostream & operator <<(std::ostream & Stream,const FAnsiStringView & Value)
```

[Разбор связанной реализации](symbols-0956.md#sym-955089)

<a id="sym-955260"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 25 · prototype

```
std::ostream & operator <<(std::ostream & Stream,const FWideStringView & Value)
```

[Разбор связанной реализации](symbols-0956.md#sym-955090)

<a id="sym-955261"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 26 · prototype

```
std::ostream & operator <<(std::ostream & Stream,const FUtf8StringView & Value)
```

[Разбор связанной реализации](symbols-0956.md#sym-955091)

<a id="sym-955262"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 27 · prototype

```
std::ostream & operator <<(std::ostream & Stream,const FAnsiStringBuilderBase & Value)
```

[Разбор связанной реализации](symbols-0956.md#sym-955092)

<a id="sym-955263"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 28 · prototype

```
std::ostream & operator <<(std::ostream & Stream,const FWideStringBuilderBase & Value)
```

[Разбор связанной реализации](symbols-0956.md#sym-955093)

<a id="sym-955264"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 29 · prototype

```
std::ostream & operator <<(std::ostream & Stream,const FUtf8StringBuilderBase & Value)
```

[Разбор связанной реализации](symbols-0956.md#sym-955094)

<a id="sym-955265"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 36 · function

```
std::ostream & operator <<(std::ostream & Stream,const TSharedRef<ObjectType,Mode> & Value)
```

Границы Ctags · строки 36–39

```
38 Возвращает Stream << &Value.Get()
```

<a id="sym-955266"></a>

## operator <<

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 42 · function

```
std::ostream & operator <<(std::ostream & Stream,const TSharedPtr<ObjectType,Mode> & Value)
```

Границы Ctags · строки 42–45

```
44 Возвращает Stream << Value.Get()
```

<a id="sym-955267"></a>

## operator ==

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 48 · function

```
bool operator ==(const TMap<KeyT,ValueT> & Left,const TMap<KeyT,ValueT> & Right)
```

AST · строки 48–60

```
50 Объявляет — bool bIsEqual = Left.Num() == Right.Num();
51 Если (bIsEqual)
53   Перебор — for (const auto& Pair : Left)
55     Объявляет — const ValueT* RightValue = Right.Find(Pair.Key);
56     Записывает в bIsEqual значение bIsEqual && RightValue != nullptr && Pair.Value == *RightValue
59 Возвращает bIsEqual
```

<a id="sym-955268"></a>

## Catch::StringMaker::convert

Source/Developer/LowLevelTestsRunner/Public/TestHarness.h, строка 115 · function

```
std::string Catch::StringMaker::convert(const TTuple<KeyType,ValueType> & Value)
```

AST · строки 115–118

```
117 Возвращает "{ " + StringMaker<KeyType>::convert(Value.Key) + " , " + StringMaker<ValueType>::convert(Value.Value) + " }"
```

<a id="sym-955269"></a>

## GetProcessExecutablePath

Source/Developer/LowLevelTestsRunner/Public/TestRunner.h, строка 25 · prototype

```
const char * GetProcessExecutablePath()
```

Реализация для этой записи пока не установлена.

<a id="sym-955270"></a>

## GetProcessExecutablePath

Source/Developer/LowLevelTestsRunner/Public/TestRunner.h, строка 27 · prototype

```
const char * GetProcessExecutablePath()
```

Реализация для этой записи пока не установлена.

<a id="sym-955271"></a>

## GetCacheDirectory

Source/Developer/LowLevelTestsRunner/Public/TestRunner.h, строка 29 · prototype

```
const char * GetCacheDirectory()
```

Реализация для этой записи пока не установлена.

<a id="sym-955272"></a>

## DECLARE_DELEGATE

Source/Developer/LowLevelTestsRunner/Public/TestRunner.h, строка 31 · prototype

```
DECLARE_DELEGATE(FGlobalSetupHandler)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FGlobalSetupHandler). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-955273"></a>

## DECLARE_DELEGATE

Source/Developer/LowLevelTestsRunner/Public/TestRunner.h, строка 32 · prototype

```
DECLARE_DELEGATE(FGlobalPlatformSetupHandler)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FGlobalPlatformSetupHandler). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-955274"></a>

## FTestDelegates::GetGlobalSetup

Source/Developer/LowLevelTestsRunner/Public/TestRunner.h, строка 37 · function

```
FGlobalSetupHandler & FTestDelegates::GetGlobalSetup()
```

Границы Ctags · строки 37–41

```
39 Объявляет — static TUniquePtr<FGlobalSetupHandler> GlobalSetup = MakeUnique<FGlobalSetupHandler>();
40 Возвращает *GlobalSetup.Get()
```

<a id="sym-955275"></a>

## FTestDelegates::GetGlobalTeardown

Source/Developer/LowLevelTestsRunner/Public/TestRunner.h, строка 43 · function

```
FGlobalSetupHandler & FTestDelegates::GetGlobalTeardown()
```

Границы Ctags · строки 43–47

```
45 Объявляет — static TUniquePtr<FGlobalSetupHandler> GlobalTeardown = MakeUnique<FGlobalSetupHandler>();
46 Возвращает *GlobalTeardown.Get()
```

<a id="sym-955276"></a>

## FTestDelegates::GetGlobalPlatformSetup

Source/Developer/LowLevelTestsRunner/Public/TestRunner.h, строка 49 · function

```
FGlobalPlatformSetupHandler & FTestDelegates::GetGlobalPlatformSetup()
```

Границы Ctags · строки 49–53

```
51 Объявляет — static TUniquePtr<FGlobalPlatformSetupHandler> GlobalPlatformSetup = MakeUnique<FGlobalPlatformSetupHandler>();
52 Возвращает *GlobalPlatformSetup.Get()
```

<a id="sym-955277"></a>

## RunTests

Source/Developer/LowLevelTestsRunner/Public/TestRunner.h, строка 56 · prototype

```
int RunTests(int argc,const char * argv[])
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 14](symbols-0955.md#sym-954998) · [строка 50](symbols-0956.md#sym-955026) · [строка 41](symbols-0956.md#sym-955032)

<a id="sym-955278"></a>

## CHECK

Source/Developer/LowLevelTestsRunner/Tests/SelfTests.cpp, строка 14 · prototype

```
CHECK(false)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-955279"></a>

## FMacPlatformEditorModule::StartupModule

Source/Developer/Mac/MacPlatformEditor/Private/MacPlatformEditorModule.cpp, строка 25 · function

```
void FMacPlatformEditorModule::StartupModule()
```

AST · строки 25–54

```
28 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
30 Если (SettingsModule != nullptr)
32   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "Mac", LOCTEXT("MacTargetSettingsName", "Mac"), LOCTEXT("MacTargetSettingsDescription", "Settings for Mac target platform"), GetMutableDefault<UMacTargetSettings>() )
37   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "Xcode", LOCTEXT("XcodeProjectSettingsName", "Xcode Projects"), LOCTEXT("XcodeProjectSettingsDescription", "Settings for Xcode projects"), GetMutableDefault<UXcodeProjectSettings>() )
43   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
44   Вызывает PropertyModule.RegisterCustomClassLayout( "XcodeProjectSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FXcodeProjectSettingsDetailsCustomization::MakeInstance) )
49   Вызывает PropertyModule.RegisterCustomClassLayout( "MacTargetSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FMacTargetSettingsCustomization::MakeInstance) )
```

<a id="sym-955280"></a>

## FMacPlatformEditorModule::ShutdownModule

Source/Developer/Mac/MacPlatformEditor/Private/MacPlatformEditorModule.cpp, строка 56 · function

```
void FMacPlatformEditorModule::ShutdownModule()
```

AST · строки 56–65

```
58 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
60 Если (SettingsModule != nullptr)
62   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "Mac")
63   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "Xcode")
```

<a id="sym-955281"></a>

## IMPLEMENT_MODULE

Source/Developer/Mac/MacPlatformEditor/Private/MacPlatformEditorModule.cpp, строка 69 · prototype

```
IMPLEMENT_MODULE(FMacPlatformEditorModule,MacPlatformEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-955282"></a>

## FMacTargetSettingsCustomization::MakeInstance

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 46 · function

```
TSharedRef<IDetailCustomization> FMacTargetSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMacTargetSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает MakeShareable(new FMacTargetSettingsCustomization)
```

<a id="sym-955283"></a>

## GetSplashFilename

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 61 · function

```
FString GetSplashFilename(EMacImageScope::Type Scope,bool bIsEditorSplash)
```

AST · строки 61–86

```
63 Объявляет — FString Filename;
65 Если (Scope == EMacImageScope::Engine)
67   Записывает в Filename значение FPaths::EngineContentDir()
69 Иначе
71   Записывает в Filename значение FPaths::ProjectContentDir()
74 Если (bIsEditorSplash)
76   Обновляет Filename операцией /= с MacTargetSettingsDetailsConstants::EditorSplashFileName
78 Иначе
80   Обновляет Filename операцией /= с MacTargetSettingsDetailsConstants::GameSplashFileName
83 Записывает в Filename значение FPaths::ConvertRelativePathToFull(Filename)
85 Возвращает Filename
```

<a id="sym-955284"></a>

## GetIconFilename

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 89 · function

```
FString GetIconFilename(EMacImageScope::Type Scope)
```

AST · строки 89–109

```
91 Если (Scope == EMacImageScope::Engine)
93   Объявляет — FString Filename = FPaths::EngineDir() / FString(TEXT("Source/Runtime/Launch/Resources/Mac/UnrealEngine.icns"));
94   Возвращает FPaths::ConvertRelativePathToFull(Filename)
96 Иначе
98   Объявляет — FString Filename = FPaths::ProjectDir() / TEXT("Build/Mac/Application.icns");
99   Если (!FPaths::FileExists(Filename))
101     Объявляет — FString LegacyFilename = FPaths::GameSourceDir() / FString(FApp::GetProjectName()) / FString(TEXT("Resources/Mac")) / FString(FApp::GetProjectName()) + TEXT(".icns");
102     Если (FPaths::FileExists(LegacyFilename))
104       Записывает в Filename значение LegacyFilename
107   Возвращает FPaths::ConvertRelativePathToFull(Filename)
```

<a id="sym-955285"></a>

## GetFriendlyNameFromRHINameMac

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 111 · function

```
FText GetFriendlyNameFromRHINameMac(FName InRHIName)
```

AST · строки 111–174

```
113 Объявляет — FText FriendlyRHIName;
115 Объявляет — const EShaderPlatform Platform = ShaderFormatToLegacyShaderPlatform(InRHIName);
116 Выбор ветви — switch (Platform)
118   Ветка SP_PCD3D_SM5
119     Записывает в FriendlyRHIName значение LOCTEXT("D3DSM5", "Direct3D 11+ (SM5)")
120     Выходит из ближайшего цикла или switch — break;
121   Ветка SP_PCD3D_ES3_1
122     Записывает в FriendlyRHIName значение LOCTEXT("D3DESMobile", "Direct3D (Mobile Preview)")
123     Выходит из ближайшего цикла или switch — break;
124   Ветка SP_OPENGL_PCES3_1
125     Записывает в FriendlyRHIName значение LOCTEXT("OpenGLESMobilePC", "OpenGL (Mobile Preview)")
126     Выходит из ближайшего цикла или switch — break;
127   Ветка SP_OPENGL_ES3_1_ANDROID
128     Записывает в FriendlyRHIName значение LOCTEXT("OpenGLESMobile", "OpenGLES (Mobile)")
129     Выходит из ближайшего цикла или switch — break;
130   Ветка SP_METAL_ES3_1_IOS
131     Записывает в FriendlyRHIName значение LOCTEXT("Metal", "iOS Metal Mobile Renderer (Mobile, Metal 2.4+, iOS 15.0 or later)")
132     Выходит из ближайшего цикла или switch — break;
133   Ветка SP_METAL_SM5_IOS
134     Записывает в FriendlyRHIName значение LOCTEXT("MetalMobileSM5", "iOS Metal Desktop Renderer (SM5, Metal 2.4+, iOS 15.0 or later)")
135     Выходит из ближайшего цикла или switch — break;
136   Ветка SP_METAL_SM6_IOS
137     Записывает в FriendlyRHIName значение LOCTEXT("MetalMobileSM6", "iOS Metal Desktop Renderer (SM6, Metal 3.0+, iOS 18.0 or later)")
138     Выходит из ближайшего цикла или switch — break;
139   Ветка SP_METAL_ES3_1_TVOS
140     Записывает в FriendlyRHIName значение LOCTEXT("MetalTV", "tvOS Metal Mobile Renderer (Mobile, Metal 2.4+, tvOS 15.0 or later)")
141     Выходит из ближайшего цикла или switch — break;
142   Ветка SP_METAL_SM5_TVOS
143     Записывает в FriendlyRHIName значение LOCTEXT("MetalMobileSM5TV", "tvOS Metal Desktop Renderer (SM5, Metal 2.4+, tvOS 15.0 or later)")
144     Выходит из ближайшего цикла или switch — break;
145   Ветка SP_METAL_SM5
146     Записывает в FriendlyRHIName значение LOCTEXT("MetalSM5", "Mac Metal Desktop Renderer (SM5, Metal 2.4+, macOS Monterey 12.0 or later)")
147     Выходит из ближайшего цикла или switch — break;
148   Ветка SP_METAL_SM6
149     Записывает в FriendlyRHIName значение LOCTEXT("MetalSM6", "Mac Metal Desktop Renderer Beta (SM6, Metal 3.0+, macOS 15.0 or later, M2+)")
150     Выходит из ближайшего цикла или switch — break;
151   Ветка SP_METAL_SIM
152     Записывает в FriendlyRHIName значение LOCTEXT("MetalSim", "iOS Metal Simulator Mobile Renderer (Simulator, Metal 2.4+, iOS 15.0 or later)")
153     Выходит из ближайшего цикла или switch — break;
154   Ветка SP_METAL_ES3_1
155     Записывает в FriendlyRHIName значение LOCTEXT("MetalMobile", "Mac Metal High-End Mobile Preview (Mobile Preview)")
156     Выходит из ближайшего цикла или switch — break;
157   Ветка SP_VULKAN_SM5
158   Ветка SP_VULKAN_SM5_ANDROID
159     Записывает в FriendlyRHIName значение LOCTEXT("VulkanSM5", "Vulkan (SM5)")
160     Выходит из ближайшего цикла или switch — break;
161   Ветка SP_VULKAN_SM6
162     Записывает в FriendlyRHIName значение LOCTEXT("VulkanSM6", "Vulkan (SM6)")
163     Выходит из ближайшего цикла или switch — break;
164   Ветка SP_VULKAN_PCES3_1
165   Ветка SP_VULKAN_ES3_1_ANDROID
166     Записывает в FriendlyRHIName значение LOCTEXT("VulkanMobile", "Vulkan (Mobile)")
167     Выходит из ближайшего цикла или switch — break;
168   Ветка default
169     Записывает в FriendlyRHIName значение FText::FromString(InRHIName.ToString())
170     Выходит из ближайшего цикла или switch — break;
173 Возвращает FriendlyRHIName
```

<a id="sym-955286"></a>

## FMacTargetSettingsCustomization::CustomizeDetails

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 176 · function

```
void FMacTargetSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 176–338

```
178 Объявляет — FSimpleDelegate OnUpdateShaderStandardWarning = FSimpleDelegate::CreateSP(this, &FMacTargetSettingsCustomization::UpdateShaderStandardWarning);
180 Объявляет — ITargetPlatformSettings* TargetPlatformSettings = FModuleManager::GetModuleChecked<ITargetPlatformSettingsModule>("MacTargetPlatformSettings").GetTargetPlatformSettings()[0];
183 Записывает в TargetShaderFormatsDetails значение MakeShareable(new FShaderFormatsPropertyDetails(&DetailBuilder, TEXT("TargetedRHIs"), TEXT("Targeted RHIs")))
184 Вызывает TargetShaderFormatsDetails->SetOnUpdateShaderWarning(OnUpdateShaderStandardWarning)
185 Вызывает TargetShaderFormatsDetails->CreateTargetShaderFormatsPropertyView(TargetPlatformSettings, &GetFriendlyNameFromRHINameMac, nullptr, ECategoryPriority::Important)
187 Вызывает UE::ShaderPlatformConfigEditor::AddShaderPlatformConfigs(DetailBuilder, TargetPlatformSettings)
192 Объявляет — IDetailCategoryBuilder& RenderCategory = DetailBuilder.EditCategory(TEXT("Rendering"));
193 Записывает в ShaderVersionPropertyHandle значение DetailBuilder.GetProperty(TEXT("MetalLanguageVersion"))
196 Объявляет — IDetailPropertyRow& ShaderVersionPropertyRow = RenderCategory.AddProperty(ShaderVersionPropertyHandle.ToSharedRef());
197 Операция — ShaderVersionPropertyRow.CustomWidget() .NameContent() [ ShaderVersionPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SComboButton) .OnGetMenuContent(this, &FMacTargetSettingsCustomization::OnGetShaderVersionContent) .ContentPadding(FMargin( 2.0f, 2.0f )) .ButtonContent() [ SNew(STextBlock) .Text(this, &FMacTargetSettingsCustomization::GetShaderVersionDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(2) [ SAssignNew(ShaderVersionWarningTextBox, SErrorText) .AutoWrapText(true) ] ]
230 Вызывает UpdateShaderStandardWarning()
234 Объявляет — const FText EditorSplashDesc(LOCTEXT("EditorSplashLabel", "Editor Splash"));
235 Объявляет — IDetailCategoryBuilder& SplashCategoryBuilder = DetailBuilder.EditCategory(TEXT("Splash"));
236 Объявляет — FDetailWidgetRow& EditorSplashWidgetRow = SplashCategoryBuilder.AddCustomRow(EditorSplashDesc);
238 Объявляет — const FString EditorSplash_TargetImagePath = GetSplashFilename(EMacImageScope::GameOverride, true);
239 Объявляет — const FString EditorSplash_DefaultImagePath = GetSplashFilename(EMacImageScope::Engine, true);
241 Операция — EditorSplashWidgetRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(EditorSplashDesc) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, EditorSplash_DefaultImagePath, EditorSplash_TargetImagePath) .FileDescription(EditorSplashDesc) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FMacTargetSettingsCustomization::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FMacTargetSettingsCustomization::HandlePostExternalIconCopy)) ] ]
270 Объявляет — const FText GameSplashDesc(LOCTEXT("GameSplashLabel", "Game Splash"));
271 Объявляет — FDetailWidgetRow& GameSplashWidgetRow = SplashCategoryBuilder.AddCustomRow(GameSplashDesc);
273 Объявляет — const FString GameSplash_TargetImagePath = GetSplashFilename(EMacImageScope::GameOverride, false);
274 Объявляет — const FString GameSplash_DefaultImagePath = GetSplashFilename(EMacImageScope::Engine, false);
276 Операция — GameSplashWidgetRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(GameSplashDesc) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, GameSplash_DefaultImagePath, GameSplash_TargetImagePath) .FileDescription(GameSplashDesc) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FMacTargetSettingsCustomization::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FMacTargetSettingsCustomization::HandlePostExternalIconCopy)) ] ]
305 Объявляет — IDetailCategoryBuilder& IconsCategoryBuilder = DetailBuilder.EditCategory(TEXT("Icon"));
306 Объявляет — FDetailWidgetRow& GameIconWidgetRow = IconsCategoryBuilder.AddCustomRow(LOCTEXT("GameIconLabel", "Game Icon"));
307 Операция — GameIconWidgetRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("GameIconLabel", "Game Icon")) .Font(DetailBuilder.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, GetIconFilename(EMacImageScope::Engine), GetIconFilename(EMacImageScope::GameOverride)) .FileDescription(GameSplashDesc) .OnPreExternalImageCopy(FOnPreExternalImageCopy::CreateSP(this, &FMacTargetSettingsCustomization::HandlePreExternalIconCopy)) .OnGetPickerPath(FOnGetPickerPath::CreateSP(this, &FMacTargetSettingsCustomization::GetPickerPath)) .OnPostExternalImageCopy(FOnPostExternalImageCopy::CreateSP(this, &FMacTargetSettingsCustomization::HandlePostExternalIconCopy)) ] ]
337 Вызывает AudioPluginWidgetManager.BuildAudioCategory(DetailBuilder, FString(TEXT("Mac")))
```

<a id="sym-955287"></a>

## FMacTargetSettingsCustomization::HandlePreExternalIconCopy

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 341 · function

```
bool FMacTargetSettingsCustomization::HandlePreExternalIconCopy(const FString & InChosenImage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 341–344

```
343 Возвращает true
```

<a id="sym-955288"></a>

## FMacTargetSettingsCustomization::GetPickerPath

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 347 · function

```
FString FMacTargetSettingsCustomization::GetPickerPath()
```

AST · строки 347–350

```
349 Возвращает FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)
```

<a id="sym-955289"></a>

## FMacTargetSettingsCustomization::HandlePostExternalIconCopy

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 353 · function

```
bool FMacTargetSettingsCustomization::HandlePostExternalIconCopy(const FString & InChosenImage)
```

AST · строки 353–357

```
355 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(InChosenImage))
356 Возвращает true
```

<a id="sym-955290"></a>

## FMacTargetSettingsCustomization::OnGetShaderVersionContent

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 364 · function

```
TSharedRef<SWidget> FMacTargetSettingsCustomization::OnGetShaderVersionContent()
```

AST · строки 364–384

```
366 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
368 Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/MacTargetPlatformSettings.EMacMetalShaderStandard"), EFindObjectFlags::ExactClass);
370 Цикл — for (int32 i = 0; i < Enum->GetMaxEnumValue(); i++)
372   Объявляет — bool bValidTargetForCurrentOS = true;
373   Ветка препроцессора — #if PLATFORM_MAC
374     Записывает в bValidTargetForCurrentOS значение FPlatformMisc::MacOSXVersionCompare(GMacTargetSettingsMinOSVers[i][0], GMacTargetSettingsMinOSVers[i][1], GMacTargetSettingsMinOSVers[i][2]) >= 0
376   Если (Enum->IsValidEnumValue(i) && bValidTargetForCurrentOS)
378     Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FMacTargetSettingsCustomization::SetShaderStandard, i));
379     Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByValue(i), TAttribute<FText>(), FSlateIcon(), ItemAction)
383 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-955291"></a>

## FMacTargetSettingsCustomization::GetShaderVersionDesc

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 386 · function

```
FText FMacTargetSettingsCustomization::GetShaderVersionDesc() const
```

AST · строки 386–399

```
388 Объявляет — int32 EnumValue;
389 Вызывает ShaderVersionPropertyHandle->GetValue(EnumValue)
391 Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/MacTargetPlatformSettings.EMacMetalShaderStandard"), EFindObjectFlags::ExactClass);
393 Если (EnumValue < Enum->GetMaxEnumValue() && Enum->IsValidEnumValue(EnumValue))
395   Возвращает Enum->GetDisplayNameTextByValue((uint8)EnumValue)
398 Возвращает FText::GetEmpty()
```

<a id="sym-955292"></a>

## FMacTargetSettingsCustomization::SetShaderStandard

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 401 · function

```
void FMacTargetSettingsCustomization::SetShaderStandard(int32 Value)
```

AST · строки 401–416

```
403 Если (ShaderVersionPropertyHandle->IsValidHandle())
405   Объявляет — FPropertyAccess::Result Res = ShaderVersionPropertyHandle->SetValue(Value);
406   Вызывает check(Res == FPropertyAccess::Success)
409 Вызывает ShaderVersionWarningTextBox->SetError(TEXT(""))
410 Если (Value < 5 && Value != 0)
412   Объявляет — FString EngineIdentifier = FEngineVersion::Current().ToString(EVersionComponent::Minor);
414   Вызывает ShaderVersionWarningTextBox->SetError(FString::Printf(TEXT("Minimum Metal Version is 2.2 in UE %s"), *EngineIdentifier))
```

<a id="sym-955293"></a>

## FMacTargetSettingsCustomization::UpdateShaderStandardWarning

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.cpp, строка 418 · function

```
void FMacTargetSettingsCustomization::UpdateShaderStandardWarning()
```

AST · строки 418–431

```
421 Объявляет — uint8 EnumValue = 0;
423 Если (ShaderVersionPropertyHandle->IsValidHandle())
425   Вызывает ShaderVersionPropertyHandle->GetValue(EnumValue)
426   Если (EnumValue < 7 && EnumValue != 0)
428     Вызывает SetShaderStandard(0)
```

<a id="sym-955294"></a>

## FMacTargetSettingsCustomization::MakeInstance

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FMacTargetSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0956.md#sym-955282)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-955295"></a>

## FMacTargetSettingsCustomization::CustomizeDetails

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.h, строка 25 · prototype

```
void FMacTargetSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0956.md#sym-955286)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-955296"></a>

## FMacTargetSettingsCustomization::HandlePreExternalIconCopy

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.h, строка 29 · prototype

```
bool FMacTargetSettingsCustomization::HandlePreExternalIconCopy(const FString & InChosenImage)
```

[Разбор связанной реализации](symbols-0956.md#sym-955287)

Комментарий исходника

```
Delegate handler for before an icon is copied
```

<a id="sym-955297"></a>

## FMacTargetSettingsCustomization::GetPickerPath

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.h, строка 32 · prototype

```
FString FMacTargetSettingsCustomization::GetPickerPath()
```

[Разбор связанной реализации](symbols-0956.md#sym-955288)

Комментарий исходника

```
Delegate handler to get the path to start picking from
```

<a id="sym-955298"></a>

## FMacTargetSettingsCustomization::HandlePostExternalIconCopy

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.h, строка 35 · prototype

```
bool FMacTargetSettingsCustomization::HandlePostExternalIconCopy(const FString & InChosenImage)
```

[Разбор связанной реализации](symbols-0956.md#sym-955289)

Комментарий исходника

```
Delegate handler to set the path to start picking from
```

<a id="sym-955299"></a>

## FMacTargetSettingsCustomization::OnGetShaderVersionContent

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.h, строка 38 · prototype

```
TSharedRef<SWidget> FMacTargetSettingsCustomization::OnGetShaderVersionContent()
```

[Разбор связанной реализации](symbols-0956.md#sym-955290)

Комментарий исходника

```
Delegate handler to get the list of shader standards
```

<a id="sym-955300"></a>

## FMacTargetSettingsCustomization::GetShaderVersionDesc

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.h, строка 41 · prototype

```
FText FMacTargetSettingsCustomization::GetShaderVersionDesc() const
```

[Разбор связанной реализации](symbols-0956.md#sym-955291)

Комментарий исходника

```
Delegate handler to get the description of the shader standard
```

<a id="sym-955301"></a>

## FMacTargetSettingsCustomization::SetShaderStandard

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.h, строка 44 · prototype

```
void FMacTargetSettingsCustomization::SetShaderStandard(int32 Value)
```

[Разбор связанной реализации](symbols-0956.md#sym-955292)

Комментарий исходника

```
Delegate handler to set the new max. shader standard
```

<a id="sym-955302"></a>

## FMacTargetSettingsCustomization::UpdateShaderStandardWarning

Source/Developer/Mac/MacPlatformEditor/Private/MacTargetSettingsCustomization.h, строка 47 · prototype

```
void FMacTargetSettingsCustomization::UpdateShaderStandardWarning()
```

[Разбор связанной реализации](symbols-0956.md#sym-955293)

Комментарий исходника

```
Delegate to update the shader standard warning
```

<a id="sym-955303"></a>

## FXcodeProjectSettingsDetailsCustomization::MakeInstance

Source/Developer/Mac/MacPlatformEditor/Private/XcodeProjectSettingsDetailsCustomization.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FXcodeProjectSettingsDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FXcodeProjectSettingsDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable(new FXcodeProjectSettingsDetailsCustomization)
```

<a id="sym-955304"></a>

## FXcodeProjectSettingsDetailsCustomization::CustomizeDetails

Source/Developer/Mac/MacPlatformEditor/Private/XcodeProjectSettingsDetailsCustomization.cpp, строка 26 · function

```
void FXcodeProjectSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 26–106

```
28 Записывает в TemplateMacPlist значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UXcodeProjectSettings, TemplateMacPlist))
29 Записывает в TemplateIOSPlist значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UXcodeProjectSettings, TemplateIOSPlist))
30 Записывает в PremadeMacEntitlements значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UXcodeProjectSettings, PremadeMacEntitlements))
31 Записывает в ShippingMacEntitlements значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UXcodeProjectSettings, ShippingSpecificMacEntitlements))
32 Записывает в PremadeIOSEntitlements значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UXcodeProjectSettings, PremadeIOSEntitlements))
33 Записывает в ShippingIOSEntitlements значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UXcodeProjectSettings, ShippingSpecificIOSEntitlements))
35 Объявляет — IDetailCategoryBuilder& PlistCategory = DetailLayout.EditCategory(TEXT("Plist Files"));
36 Операция — PlistCategory.AddCustomRow(LOCTEXT("InfoPlist", "Info.plist"), false) .WholeRowWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 5, 0, 10)) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("RestoreInfoPlist", "Restore Info.plist to default")) .ToolTipText(LOCTEXT("RestoreInfoPlistTooltip", "Revert to use default templates copied from Engine")) .OnClicked(this, &FXcodeProjectSettingsDetailsCustomization::OnRestorePlistClicked) ] ]
51 Объявляет — IDetailCategoryBuilder& ShipEntitlementCategory = DetailLayout.EditCategory(TEXT("Entitlements"));
52 Операция — ShipEntitlementCategory.AddCustomRow(LOCTEXT("Entitlement", "Entitlement"), false) .WholeRowWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 5, 0, 10)) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("RestoreEntitlements", "Restore entitlements to default")) .ToolTipText(LOCTEXT("RestoreEntitlementsTooltip", "Revert to use default entitlements copied from Engine")) .OnClicked(this, &FXcodeProjectSettingsDetailsCustomization::OnRestoreEntitlementClicked) ] ]
67 Вызывает DetailLayout.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap) { int32 SortOrder = Pair.Value->GetSortOrder(); const FName CategoryName = Pair.Key; if (CategoryName == "Xcode") { SortOrder = 0; } else if(CategoryName == "Plist Files") { SortOrder = 1; } else if(CategoryName == "Entitlements") { SortOrder = 2; } else if(CategoryName == "Code Signing") { SortOrder = 3; } else if(CategoryName == "Privacy Manifests") { SortOrder = 4; } else { // Unknown category, should explicitly set order ensureMsgf(false, TEXT("Unknown category %s in XcodeProjectSttings"), *CategoryName.ToString()); SortOrder = 999; } Pair.Value->SetSortOrder(SortOrder); } return; })
```

<a id="sym-955305"></a>

## FXcodeProjectSettingsDetailsCustomization::CustomizeDetails::__anon97ea7f9b0102

Source/Developer/Mac/MacPlatformEditor/Private/XcodeProjectSettingsDetailsCustomization.cpp, строка 68 · function

```
FXcodeProjectSettingsDetailsCustomization::CustomizeDetails::__anon97ea7f9b0102(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 68–105

```
67 Захват лямбды — []
69 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap)
71   Объявляет — int32 SortOrder = Pair.Value->GetSortOrder();
72   Объявляет — const FName CategoryName = Pair.Key;
74   Если (CategoryName == "Xcode")
76     Записывает в SortOrder значение 0
78   Иначе
78     Если (CategoryName == "Plist Files")
80       Записывает в SortOrder значение 1
82     Иначе
82       Если (CategoryName == "Entitlements")
84         Записывает в SortOrder значение 2
86       Иначе
86         Если (CategoryName == "Code Signing")
88           Записывает в SortOrder значение 3
90         Иначе
90           Если (CategoryName == "Privacy Manifests")
92             Записывает в SortOrder значение 4
94           Иначе
97             Вызывает ensureMsgf(false, TEXT("Unknown category %s in XcodeProjectSttings"), *CategoryName.ToString())
98             Записывает в SortOrder значение 999
101   Вызывает Pair.Value->SetSortOrder(SortOrder)
104 Завершает вызов без значения
```

<a id="sym-955306"></a>

## FXcodeProjectSettingsDetailsCustomization::RestoreDefault

Source/Developer/Mac/MacPlatformEditor/Private/XcodeProjectSettingsDetailsCustomization.cpp, строка 108 · function

```
void FXcodeProjectSettingsDetailsCustomization::RestoreDefault(const FStringView & SubFolder,const TCHAR * Filename,TSharedPtr<IPropertyHandle> Property)
```

AST · строки 108–123

```
110 Объявляет — FText ErrorMessage;
112 Если (!SourceControlHelpers::CopyFileUnderSourceControl(FPaths::ProjectDir() + SubFolder + Filename, FPaths::EngineDir() + SubFolder + Filename, FText::FromString(Filename), /*out*/ ErrorMessage))
117   Объявляет — FNotificationInfo Info(ErrorMessage);
118   Записывает в Info.ExpireDuration значение 3.0f
119   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
122 Вызывает Property->SetValueFromFormattedString(TEXT("(FilePath=\"/Game/") + (FString)SubFolder + Filename + TEXT("\")"))
```

<a id="sym-955307"></a>

## FXcodeProjectSettingsDetailsCustomization::OnRestorePlistClicked

Source/Developer/Mac/MacPlatformEditor/Private/XcodeProjectSettingsDetailsCustomization.cpp, строка 126 · function

```
FReply FXcodeProjectSettingsDetailsCustomization::OnRestorePlistClicked()
```

AST · строки 126–134

```
128 Вызывает RestoreDefault(kDefaultMacResourcesFolder, TEXT("Info.Template.plist"), TemplateMacPlist)
131 Вызывает TemplateIOSPlist->SetValueFromFormattedString(TEXT("(FilePath=\"/Game/") + (FString)kDefaultIOSGeneratedFolder + TEXT("Info.Template.plist\")"))
133 Возвращает FReply::Handled()
```

<a id="sym-955308"></a>

## FXcodeProjectSettingsDetailsCustomization::OnRestoreEntitlementClicked

Source/Developer/Mac/MacPlatformEditor/Private/XcodeProjectSettingsDetailsCustomization.cpp, строка 136 · function

```
FReply FXcodeProjectSettingsDetailsCustomization::OnRestoreEntitlementClicked()
```

AST · строки 136–147

```
138 Объявляет — const UXcodeProjectSettings* Settings = GetDefault<UXcodeProjectSettings>();
140 Вызывает RestoreDefault(kDefaultMacResourcesFolder, TEXT("Sandbox.Server.entitlements"), PremadeMacEntitlements)
141 Вызывает RestoreDefault(kDefaultMacResourcesFolder, TEXT("Sandbox.NoNet.entitlements"), ShippingMacEntitlements)
143 Вызывает PremadeIOSEntitlements->SetValueFromFormattedString(TEXT("(FilePath=\"\")"))
144 Вызывает ShippingIOSEntitlements->SetValueFromFormattedString(TEXT("(FilePath=\"\")"))
146 Возвращает FReply::Handled()
```

<a id="sym-955309"></a>

## FXcodeProjectSettingsDetailsCustomization::MakeInstance

Source/Developer/Mac/MacPlatformEditor/Public/XcodeProjectSettingsDetailsCustomization.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FXcodeProjectSettingsDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0956.md#sym-955303)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-955310"></a>

## FXcodeProjectSettingsDetailsCustomization::CustomizeDetails

Source/Developer/Mac/MacPlatformEditor/Public/XcodeProjectSettingsDetailsCustomization.h, строка 23 · prototype

```
void FXcodeProjectSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0956.md#sym-955304)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-955311"></a>

## FXcodeProjectSettingsDetailsCustomization::OnRestorePlistClicked

Source/Developer/Mac/MacPlatformEditor/Public/XcodeProjectSettingsDetailsCustomization.h, строка 26 · prototype

```
FReply FXcodeProjectSettingsDetailsCustomization::OnRestorePlistClicked()
```

[Разбор связанной реализации](symbols-0956.md#sym-955307)

<a id="sym-955312"></a>

## FXcodeProjectSettingsDetailsCustomization::OnRestoreEntitlementClicked

Source/Developer/Mac/MacPlatformEditor/Public/XcodeProjectSettingsDetailsCustomization.h, строка 27 · prototype

```
FReply FXcodeProjectSettingsDetailsCustomization::OnRestoreEntitlementClicked()
```

[Разбор связанной реализации](symbols-0956.md#sym-955308)

<a id="sym-955313"></a>

## FXcodeProjectSettingsDetailsCustomization::RestoreDefault

Source/Developer/Mac/MacPlatformEditor/Public/XcodeProjectSettingsDetailsCustomization.h, строка 37 · prototype

```
void FXcodeProjectSettingsDetailsCustomization::RestoreDefault(const FStringView & SubFolder,const TCHAR * Filename,TSharedPtr<IPropertyHandle> Property)
```

[Разбор связанной реализации](symbols-0956.md#sym-955306)

<a id="sym-955314"></a>

## FMacTargetPlatformModule::GetTargetPlatforms

Source/Developer/Mac/MacTargetPlatform/Private/MacTargetPlatformModule.cpp, строка 18 · function

```
void FMacTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-955315"></a>

## FMacTargetPlatformModule::GetTargetPlatforms

Source/Developer/Mac/MacTargetPlatform/Private/MacTargetPlatformModule.cpp, строка 22 · function

```
void FMacTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms,TArray<ITargetPlatformSettings * > TargetPlatformSettings,TArray<ITargetPlatformControls * > TargetPlatformControls)
```

AST · строки 22–28

```
24 Перебор — for (ITargetPlatformControls* TargetPlatformControlsIt : TargetPlatformControls)
26   Вызывает TargetPlatforms.Add(new FTargetPlatformMerged(TargetPlatformControlsIt->GetTargetPlatformSettings(), TargetPlatformControlsIt))
```

<a id="sym-955316"></a>

## FMacTargetPlatformModule::StartupModule

Source/Developer/Mac/MacTargetPlatform/Private/MacTargetPlatformModule.cpp, строка 34 · function

```
void FMacTargetPlatformModule::StartupModule()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-955317"></a>

## FMacTargetPlatformModule::ShutdownModule

Source/Developer/Mac/MacTargetPlatform/Private/MacTargetPlatformModule.cpp, строка 38 · function

```
void FMacTargetPlatformModule::ShutdownModule()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-955318"></a>

## IMPLEMENT_MODULE

Source/Developer/Mac/MacTargetPlatform/Private/MacTargetPlatformModule.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FMacTargetPlatformModule,MacTargetPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-955319"></a>

## FMacTargetPlatformControlsModule::GetTargetPlatformControls

Source/Developer/Mac/MacTargetPlatformControls/Private/MacTargetPlatformControlsModule.cpp, строка 27 · function

```
void FMacTargetPlatformControlsModule::GetTargetPlatformControls(TArray<ITargetPlatformControls * > & TargetPlatforms,FName & PlatformSettingsModuleName)
```

AST · строки 27–55

```
29 Объявляет — TMap<FString, ITargetPlatformSettings*> PlatformNameToPlatformSettings;
30 Объявляет — IMacTargetPlatformSettingsModule* ModuleSettings = FModuleManager::GetModulePtr<IMacTargetPlatformSettingsModule>(PlatformSettingsModuleName);
31 Если (ModuleSettings != nullptr)
33   Объявляет — TMap<FString, ITargetPlatformSettings*> OutMap;
34   Вызывает ModuleSettings->GetPlatformSettingsMaps(OutMap)
35   Объявляет — ITargetPlatformControls* GameTP = new TGenericMacTargetPlatformControls<false, false, false>(OutMap[FMacPlatformProperties<false, false, false>::PlatformName()]);
36   Объявляет — ITargetPlatformControls* EditorTP = new TGenericMacTargetPlatformControls<true, false, false>(OutMap[FMacPlatformProperties<true, false, false>::PlatformName()]);
37   Объявляет — ITargetPlatformControls* ServerTP = new TGenericMacTargetPlatformControls<false, true, false>(OutMap[FMacPlatformProperties<false, true, false>::PlatformName()]);
38   Объявляет — ITargetPlatformControls* ClientTP = new TGenericMacTargetPlatformControls<false, false, true>(OutMap[FMacPlatformProperties<false, false, true>::PlatformName()]);
39   Вызывает TargetPlatforms.Add(GameTP)
40   Вызывает TargetPlatforms.Add(EditorTP)
41   Вызывает TargetPlatforms.Add(ServerTP)
42   Вызывает TargetPlatforms.Add(ClientTP)
43   Ветка препроцессора — #if WITH_ENGINE
45     Объявляет — bool bSupportCookedEditor;
46     Если (GConfig->GetBool(TEXT("CookedEditorSettings"), TEXT("bSupportCookedEditor"), bSupportCookedEditor, GGameIni) && bSupportCookedEditor)
48       Объявляет — ITargetPlatformControls* CookedEditorTP = new TCookedEditorTargetPlatformControls<FMacEditorTargetPlatformControlsParent>(ModuleSettings->GetCookedEditorPlatformSettings());
49       Объявляет — ITargetPlatformControls* CookedCookerTP = new TCookedCookerTargetPlatformControls<FMacEditorTargetPlatformControlsParent>(ModuleSettings->GetCookedCookerPlatformSettings());
50       Вызывает TargetPlatforms.Add(CookedEditorTP)
51       Вызывает TargetPlatforms.Add(CookedCookerTP)
```

<a id="sym-955320"></a>

## FMacTargetPlatformControlsModule::StartupModule

Source/Developer/Mac/MacTargetPlatformControls/Private/MacTargetPlatformControlsModule.cpp, строка 61 · function

```
void FMacTargetPlatformControlsModule::StartupModule()
```

AST · строки 61–64

```
62 Пустое тело функции.
```

<a id="sym-955321"></a>

## FMacTargetPlatformControlsModule::ShutdownModule

Source/Developer/Mac/MacTargetPlatformControls/Private/MacTargetPlatformControlsModule.cpp, строка 66 · function

```
void FMacTargetPlatformControlsModule::ShutdownModule()
```

AST · строки 66–69

```
67 Пустое тело функции.
```

<a id="sym-955322"></a>

## FLocalMacTargetDevice::Reboot

Source/Developer/Mac/MacTargetPlatformControls/Private/MacTargetPlatformControlsModule.cpp, строка 75 · function

```
bool FLocalMacTargetDevice::Reboot(bool bReconnect)
```

AST с фрагментами · строки 75–83

```
77 Ветка препроцессора — #if PLATFORM_MAC
78   Объявляет — NSAppleScript* Script = [[NSAppleScript alloc] initWithSource:@"tell application \"System Events\" to restart"];
79   Объявляет — NSDictionary* ErrorDict = [NSDictionary dictionary]; [Script executeAndReturnError: &ErrorDict];
82 Возвращает true
```

<a id="sym-955323"></a>

## IMPLEMENT_MODULE

Source/Developer/Mac/MacTargetPlatformControls/Private/MacTargetPlatformControlsModule.cpp, строка 89 · prototype

```
IMPLEMENT_MODULE(FMacTargetPlatformControlsModule,MacTargetPlatformControls)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-955324"></a>

## TGenericMacTargetPlatformControls::TGenericMacTargetPlatformControls

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 35 · function

```
TGenericMacTargetPlatformControls::TGenericMacTargetPlatformControls(ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 35–42

```
36 Инициализирует — : TSuper(TargetPlatformSettings)
38 Ветка препроцессора — #if PLATFORM_MAC
40   Записывает в LocalDevice значение MakeShareable(new FLocalMacTargetDevice(*this))
```

<a id="sym-955325"></a>

## TGenericMacTargetPlatformControls::EnableDeviceCheck

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 48 · function

```
void TGenericMacTargetPlatformControls::EnableDeviceCheck(bool OnOff)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-955326"></a>

## TGenericMacTargetPlatformControls::GetAllDevices

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 50 · function

```
void TGenericMacTargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

AST · строки 50–57

```
52 Вызывает OutDevices.Reset()
53 Если (LocalDevice.IsValid())
55   Вызывает OutDevices.Add(LocalDevice)
```

<a id="sym-955327"></a>

## TGenericMacTargetPlatformControls::GenerateStreamingInstallManifest

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 59 · function

```
bool TGenericMacTargetPlatformControls::GenerateStreamingInstallManifest(const TMultiMap<FString,int32> & PakchunkMap,const TSet<int32> & PakchunkIndicesInUse) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-955328"></a>

## TGenericMacTargetPlatformControls::GetDefaultDevice

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 64 · function

```
ITargetDevicePtr TGenericMacTargetPlatformControls::GetDefaultDevice() const
```

AST · строки 64–72

```
66 Если (LocalDevice.IsValid())
68   Возвращает LocalDevice
71 Возвращает nullptr
```

<a id="sym-955329"></a>

## TGenericMacTargetPlatformControls::GetDevice

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 74 · function

```
ITargetDevicePtr TGenericMacTargetPlatformControls::GetDevice(const FTargetDeviceId & DeviceId)
```

AST · строки 74–82

```
76 Если (LocalDevice.IsValid() && (DeviceId == LocalDevice->GetId()))
78   Возвращает LocalDevice
81 Возвращает NULL
```

<a id="sym-955330"></a>

## TGenericMacTargetPlatformControls::GetPlatformSpecificProjectAnalytics

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 85 · function

```
void TGenericMacTargetPlatformControls::GetPlatformSpecificProjectAnalytics(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

AST · строки 85–90

```
87 Вызывает TSuper::GetPlatformSpecificProjectAnalytics(AnalyticsParamArray)
89 Вызывает TSuper::AppendAnalyticsEventConfigArray(AnalyticsParamArray, TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("TargetedRHIs"), GEngineIni)
```

<a id="sym-955331"></a>

## TGenericMacTargetPlatformControls::GetTextureFormats

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 94 · function

```
void TGenericMacTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 94–101

```
96 Если (!IS_DEDICATED_SERVER)
99   Вызывает GetDefaultTextureFormatNamePerLayer(OutFormats.AddDefaulted_GetRef(), this->GetTargetPlatformSettings(), this, Texture, true, 4, true)
```

<a id="sym-955332"></a>

## TGenericMacTargetPlatformControls::SupportsLQCompressionTextureFormat

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 103 · function

```
bool TGenericMacTargetPlatformControls::SupportsLQCompressionTextureFormat() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-955333"></a>

## TGenericMacTargetPlatformControls::CanSupportRemoteShaderCompile

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 105 · function

```
bool TGenericMacTargetPlatformControls::CanSupportRemoteShaderCompile() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–108

```
107 Возвращает true
```

<a id="sym-955334"></a>

## TGenericMacTargetPlatformControls::GetShaderCompilerDependencies

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 110 · function

```
void TGenericMacTargetPlatformControls::GetShaderCompilerDependencies(TArray<FString> & OutDependencies) const
```

AST · строки 110–114

```
112 Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/ShaderConductor/Mac/libdxcompiler.dylib"))
113 Вызывает FTargetPlatformControlsBase::AddDependencySCArrayHelper(OutDependencies, TEXT("Binaries/ThirdParty/ShaderConductor/Mac/libShaderConductor.dylib"))
```

<a id="sym-955335"></a>

## TGenericMacTargetPlatformControls::SupportsVariants

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 119 · function

```
bool TGenericMacTargetPlatformControls::SupportsVariants() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–122

```
121 Возвращает true
```

<a id="sym-955336"></a>

## TGenericMacTargetPlatformControls::GetVariantPriority

Source/Developer/Mac/MacTargetPlatformControls/Public/GenericMacTargetPlatformControls.h, строка 125 · function

```
float TGenericMacTargetPlatformControls::GetVariantPriority() const
```

Возвращает результат TProperties::GetVariantPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает TProperties::GetVariantPriority()
```

<a id="sym-955337"></a>

## FLocalMacTargetDevice::FLocalMacTargetDevice

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 28 · function

```
FLocalMacTargetDevice::FLocalMacTargetDevice(const ITargetPlatformControls & InTargetPlatformControls)
```

AST · строки 28–30

```
29 Инициализирует — : TargetPlatformControls(InTargetPlatformControls)
30 Пустое тело функции.
```

<a id="sym-955338"></a>

## FLocalMacTargetDevice::Connect

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 35 · function

```
bool FLocalMacTargetDevice::Connect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-955339"></a>

## FLocalMacTargetDevice::Disconnect

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 40 · function

```
void FLocalMacTargetDevice::Disconnect()
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-955340"></a>

## FLocalMacTargetDevice::GetDeviceType

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 43 · function

```
ETargetDeviceTypes FLocalMacTargetDevice::GetDeviceType() const
```

AST · строки 43–46

```
45 Возвращает ETargetDeviceTypes::Desktop
```

<a id="sym-955341"></a>

## FLocalMacTargetDevice::GetId

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 48 · function

```
FTargetDeviceId FLocalMacTargetDevice::GetId() const
```

AST · строки 48–51

```
50 Возвращает FTargetDeviceId(TargetPlatformControls.PlatformName(), GetName())
```

<a id="sym-955342"></a>

## FLocalMacTargetDevice::GetName

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 53 · function

```
FString FLocalMacTargetDevice::GetName() const
```

Возвращает результат FPlatformProcess::ComputerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FPlatformProcess::ComputerName()
```

<a id="sym-955343"></a>

## FLocalMacTargetDevice::GetOperatingSystemName

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 58 · function

```
FString FLocalMacTargetDevice::GetOperatingSystemName()
```

Возвращает результат TEXT с аргументами "macOS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("macOS")
```

<a id="sym-955344"></a>

## FLocalMacTargetDevice::GetProcessSnapshot

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 63 · function

```
int32 FLocalMacTargetDevice::GetProcessSnapshot(TArray<FTargetDeviceProcessInfo> & OutProcessInfos)
```

AST · строки 63–67

```
66 Возвращает 0
```

<a id="sym-955345"></a>

## FLocalMacTargetDevice::GetPlatformSettings

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 69 · function

```
const class ITargetPlatformSettings & FLocalMacTargetDevice::GetPlatformSettings() const
```

Границы Ctags · строки 69–72

```
71 Возвращает *(TargetPlatformControls.GetTargetPlatformSettings())
```

<a id="sym-955346"></a>

## FLocalMacTargetDevice::GetPlatformControls

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 73 · function

```
const class ITargetPlatformControls & FLocalMacTargetDevice::GetPlatformControls() const
```

Границы Ctags · строки 73–76

```
75 Возвращает TargetPlatformControls
```

<a id="sym-955347"></a>

## FLocalMacTargetDevice::IsConnected

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 78 · function

```
bool FLocalMacTargetDevice::IsConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-955348"></a>

## FLocalMacTargetDevice::IsDefault

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 83 · function

```
bool FLocalMacTargetDevice::IsDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-955349"></a>

## FLocalMacTargetDevice::PowerOff

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 88 · function

```
bool FLocalMacTargetDevice::PowerOff(bool Force)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-955350"></a>

## FLocalMacTargetDevice::PowerOn

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 93 · function

```
bool FLocalMacTargetDevice::PowerOn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–96

```
95 Возвращает false
```

<a id="sym-955351"></a>

## FLocalMacTargetDevice::Reboot

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 98 · prototype

```
bool FLocalMacTargetDevice::Reboot(bool bReconnect=false)
```

[Разбор связанной реализации](symbols-0956.md#sym-955322)

<a id="sym-955352"></a>

## FLocalMacTargetDevice::SupportsFeature

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 100 · function

```
bool FLocalMacTargetDevice::SupportsFeature(ETargetDeviceFeatures Feature) const
```

AST · строки 100–116

```
102 Выбор ветви — switch (Feature)
104   Ветка ETargetDeviceFeatures::MultiLaunch
105     Возвращает true
108   Ветка ETargetDeviceFeatures::ProcessSnapshot
109     Возвращает false
111   Ветка ETargetDeviceFeatures::Reboot
112     Возвращает true
115 Возвращает false
```

<a id="sym-955353"></a>

## FLocalMacTargetDevice::SetUserCredentials

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 118 · function

```
void FLocalMacTargetDevice::SetUserCredentials(const FString & UserName,const FString & UserPassword)
```

AST · строки 118–120

```
119 Пустое тело функции.
```

<a id="sym-955354"></a>

## FLocalMacTargetDevice::GetUserCredentials

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 122 · function

```
bool FLocalMacTargetDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–125

```
124 Возвращает false
```

<a id="sym-955355"></a>

## FLocalMacTargetDevice::TerminateProcess

Source/Developer/Mac/MacTargetPlatformControls/Public/LocalMacTargetDevice.h, строка 127 · function

```
bool FLocalMacTargetDevice::TerminateProcess(const int64 ProcessId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–130

```
129 Возвращает false
```

<a id="sym-955356"></a>

## UMacTargetSettings::OverrideConfigSection

Source/Developer/Mac/MacTargetPlatformSettings/Classes/MacTargetSettings.h, строка 166 · function

```
void UMacTargetSettings::OverrideConfigSection(FString & InOutSectionName)
```

AST · строки 166–169

```
168 Записывает в InOutSectionName значение TEXT("/Script/MacTargetPlatform.MacTargetSettings")
```

<a id="sym-955357"></a>

## UMacTargetSettings::PostEditChangeProperty

Source/Developer/Mac/MacTargetPlatformSettings/Classes/MacTargetSettings.h, строка 172 · function

```
void UMacTargetSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 172–178

```
174 Если (TargetedRHIs.Num() == 0)
176   Вызывает TargetedRHIs.Add(TEXT("SF_METAL_SM5"))
```

<a id="sym-955358"></a>

## UXcodeProjectSettings::ShouldDisableIOSSettings

Source/Developer/Mac/MacTargetPlatformSettings/Classes/XcodeProjectSettings.h, строка 33 · function

```
bool UXcodeProjectSettings::ShouldDisableIOSSettings()
```

AST · строки 33–41

```
35 Ветка препроцессора — #if PLATFORM_MAC
36   Возвращает true
37   Ветка препроцессора — #else
39     Возвращает false
```

<a id="sym-955359"></a>

## UXcodeProjectSettings::OverrideConfigSection

Source/Developer/Mac/MacTargetPlatformSettings/Classes/XcodeProjectSettings.h, строка 183 · function

```
void UXcodeProjectSettings::OverrideConfigSection(FString & InOutSectionName)
```

AST · строки 183–186

```
185 Записывает в InOutSectionName значение TEXT("/Script/MacTargetPlatform.XcodeProjectSettings")
```

<a id="sym-955360"></a>

## UMacTargetSettings::UMacTargetSettings

Source/Developer/Mac/MacTargetPlatformSettings/Private/MacTargetPlatformClasses.cpp, строка 14 · function

```
UMacTargetSettings::UMacTargetSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–16

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-955361"></a>

## UXcodeProjectSettings::UXcodeProjectSettings

Source/Developer/Mac/MacTargetPlatformSettings/Private/MacTargetPlatformClasses.cpp, строка 21 · function

```
UXcodeProjectSettings::UXcodeProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–23

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-955362"></a>

## FMacTargetPlatformSettingsModule::GetTargetPlatformSettings

Source/Developer/Mac/MacTargetPlatformSettings/Private/MacTargetPlatformSettingsModule.cpp, строка 28 · function

```
void FMacTargetPlatformSettingsModule::GetTargetPlatformSettings(TArray<ITargetPlatformSettings * > & TargetPlatforms)
```

AST · строки 28–60

```
31 Объявляет — ITargetPlatformSettings* GameTP = new TGenericMacTargetPlatformSettings<false, false, false>();
32 Вызывает TargetPlatforms.Add(GameTP)
33 Вызывает PlatformNameToPlatformSettings.Add(FMacPlatformProperties<false, false, false>::PlatformName(), GameTP)
35 Объявляет — ITargetPlatformSettings* EditorTP = new TGenericMacTargetPlatformSettings<true, false, false>();
36 Вызывает TargetPlatforms.Add(EditorTP)
37 Вызывает PlatformNameToPlatformSettings.Add(FMacPlatformProperties<true, false, false>::PlatformName(), EditorTP)
39 Объявляет — ITargetPlatformSettings* ServerTP = new TGenericMacTargetPlatformSettings<false, true, false>();
40 Вызывает TargetPlatforms.Add(ServerTP)
41 Вызывает PlatformNameToPlatformSettings.Add(FMacPlatformProperties<false, true, false>::PlatformName(), ServerTP)
43 Объявляет — ITargetPlatformSettings* ClientTP = new TGenericMacTargetPlatformSettings<false, false, true>();
44 Вызывает TargetPlatforms.Add(ClientTP)
45 Вызывает PlatformNameToPlatformSettings.Add(FMacPlatformProperties<false, false, true>::PlatformName(), ClientTP)
47 Ветка препроцессора — #if WITH_ENGINE && COOKEDEDITOR_WITH_MACTARGETPLATFORM
49   Объявляет — bool bSupportCookedEditor;
50   Если (GConfig->GetBool(TEXT("CookedEditorSettings"), TEXT("bSupportCookedEditor"), bSupportCookedEditor, GGameIni) && bSupportCookedEditor)
52     Объявляет — ITargetPlatformSettings* CookedEditorTP = new TCookedEditorTargetPlatformSettings<FMacEditorTargetPlatformSettingsParent>();
53     Объявляет — ITargetPlatformSettings* CookedCookerTP = new TCookedCookerTargetPlatformSettings<FMacEditorTargetPlatformSettingsParent>();
54     Записывает в PlatformSettingsCookedEditor значение CookedEditorTP
55     Записывает в PlatformSettingsCookedCooker значение CookedCookerTP
56     Вызывает TargetPlatforms.Add(CookedEditorTP)
57     Вызывает TargetPlatforms.Add(CookedCookerTP)
```

<a id="sym-955363"></a>

## FMacTargetPlatformSettingsModule::GetPlatformSettingsMaps

Source/Developer/Mac/MacTargetPlatformSettings/Private/MacTargetPlatformSettingsModule.cpp, строка 62 · function

```
void FMacTargetPlatformSettingsModule::GetPlatformSettingsMaps(TMap<FString,ITargetPlatformSettings * > & OutMap)
```

Выполняет присваивание OutMap из PlatformNameToPlatformSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в OutMap значение PlatformNameToPlatformSettings
```

<a id="sym-955364"></a>

## FMacTargetPlatformSettingsModule::GetCookedEditorPlatformSettings

Source/Developer/Mac/MacTargetPlatformSettings/Private/MacTargetPlatformSettingsModule.cpp, строка 67 · function

```
ITargetPlatformSettings * FMacTargetPlatformSettingsModule::GetCookedEditorPlatformSettings()
```

AST · строки 67–70

```
69 Возвращает PlatformSettingsCookedEditor
```

<a id="sym-955365"></a>

## FMacTargetPlatformSettingsModule::GetCookedCookerPlatformSettings

Source/Developer/Mac/MacTargetPlatformSettings/Private/MacTargetPlatformSettingsModule.cpp, строка 72 · function

```
ITargetPlatformSettings * FMacTargetPlatformSettingsModule::GetCookedCookerPlatformSettings()
```

AST · строки 72–75

```
74 Возвращает PlatformSettingsCookedCooker
```

<a id="sym-955366"></a>

## FMacTargetPlatformSettingsModule::StartupModule

Source/Developer/Mac/MacTargetPlatformSettings/Private/MacTargetPlatformSettingsModule.cpp, строка 81 · function

```
void FMacTargetPlatformSettingsModule::StartupModule()
```

AST · строки 81–125

```
83 Ветка препроцессора — #if WITH_ENGINE
84   Записывает в TargetSettings значение NewObject<UMacTargetSettings>(GetTransientPackage(), "MacTargetSettings", RF_Standalone)
87   Вызывает GConfig->GetArray(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("TargetedRHIs"), TargetSettings->TargetedRHIs, GEngineIni)
89   Если (!GConfig->GetInt(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("MetalLanguageVersion"), TargetSettings->MetalLanguageVersion, GEngineIni))
91     Записывает в TargetSettings->MetalLanguageVersion значение 0
94   Если (!GConfig->GetBool(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("UseFastIntrinsics"), TargetSettings->UseFastIntrinsics, GEngineIni))
96     Записывает в TargetSettings->UseFastIntrinsics значение false
99   Если (!GConfig->GetBool(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("EnableMathOptimisations"), TargetSettings->EnableMathOptimisations, GEngineIni))
101     Записывает в TargetSettings->EnableMathOptimisations значение true
104   Вызывает TargetSettings->AddToRoot()
106   Записывает в ProjectSettings значение NewObject<UXcodeProjectSettings>(GetTransientPackage(), "XcodeProjectSettings", RF_Standalone)
107   Вызывает ProjectSettings->AddToRoot()
109   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
111   Если (SettingsModule != nullptr)
113     Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "Mac", LOCTEXT("MacTargetSettingsName", "Mac"), LOCTEXT("MacTargetSettingsDescription", "Settings and resources for Mac platform"), TargetSettings )
118     Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "Xcode", LOCTEXT("XcodeProjectSettingsName", "Xcode Projects"), LOCTEXT("XcodeProjectSettingsDescription", "Settings for Xcode projects"), ProjectSettings )
```

<a id="sym-955367"></a>

## FMacTargetPlatformSettingsModule::ShutdownModule

Source/Developer/Mac/MacTargetPlatformSettings/Private/MacTargetPlatformSettingsModule.cpp, строка 127 · function

```
void FMacTargetPlatformSettingsModule::ShutdownModule()
```

AST · строки 127–150

```
129 Ветка препроцессора — #if WITH_ENGINE
130   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
132   Если (SettingsModule != nullptr)
134     Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "Mac")
135     Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "Xcode")
138   Если (!GExitPurge)
141     Вызывает TargetSettings->RemoveFromRoot()
142     Вызывает ProjectSettings->RemoveFromRoot()
144   Иначе
146     Записывает в TargetSettings значение NULL
147     Записывает в ProjectSettings значение NULL
```

<a id="sym-955368"></a>

## IMPLEMENT_MODULE

Source/Developer/Mac/MacTargetPlatformSettings/Private/MacTargetPlatformSettingsModule.cpp, строка 170 · prototype

```
IMPLEMENT_MODULE(FMacTargetPlatformSettingsModule,MacTargetPlatformSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-955369"></a>

## TGenericMacTargetPlatformSettings::TGenericMacTargetPlatformSettings

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 36 · function

```
TGenericMacTargetPlatformSettings::TGenericMacTargetPlatformSettings()
```

AST · строки 36–42

```
38 Ветка препроцессора — #if WITH_ENGINE
39   Записывает в TextureLODSettings значение nullptr
40   Вызывает StaticMeshLODSettings.Initialize(this)
```

<a id="sym-955370"></a>

## TGenericMacTargetPlatformSettings::SupportsFeature

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 48 · function

```
bool TGenericMacTargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

AST · строки 48–89

```
51 Если (Feature == ETargetPlatformFeatures::Packaging)
53   Возвращает (HAS_EDITOR_DATA || !IS_DEDICATED_SERVER)
56 Если (Feature == ETargetPlatformFeatures::CanCookPackages)
58   Возвращает HAS_EDITOR_DATA
61 Если (Feature == ETargetPlatformFeatures::MobileRendering)
63   Объявляет — static bool bEnableMobileRenderingFeatureOnMac = false;
65   Ветка препроцессора — #if WITH_ENGINE
66     Объявляет — static bool bHasCachedValue = false;
67     Если (!bHasCachedValue)
69       Объявляет — TArray<FName> TargetedShaderFormats;
70       Вызывает GetAllTargetedShaderFormats(TargetedShaderFormats)
72       Перебор — for (const FName& Format : TargetedShaderFormats)
74         Если (IsMobilePlatform(ShaderFormatToLegacyShaderPlatform(Format)))
76           Записывает в bEnableMobileRenderingFeatureOnMac значение true
77           Выходит из ближайшего цикла или switch — break;
81       Записывает в bHasCachedValue значение true
85   Возвращает bEnableMobileRenderingFeatureOnMac
88 Возвращает TSuper::SupportsFeature(Feature)
```

<a id="sym-955371"></a>

## TGenericMacTargetPlatformSettings::GetAllPossibleShaderFormats

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 91 · function

```
void TGenericMacTargetPlatformSettings::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 91–103

```
94 Если (!IS_DEDICATED_SERVER)
96   Объявляет — static FName NAME_SF_METAL_SM5(TEXT("SF_METAL_SM5"));
97   Вызывает OutFormats.AddUnique(NAME_SF_METAL_SM5)
98   Объявляет — static FName NAME_SF_METAL_SM6(TEXT("SF_METAL_SM6"));
99   Вызывает OutFormats.AddUnique(NAME_SF_METAL_SM6)
100   Объявляет — static FName NAME_SF_METAL_ES3_1(TEXT("SF_METAL_ES3_1"));
101   Вызывает OutFormats.AddUnique(NAME_SF_METAL_ES3_1)
```

<a id="sym-955372"></a>

## TGenericMacTargetPlatformSettings::GetAllTargetedShaderFormats

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 105 · function

```
void TGenericMacTargetPlatformSettings::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 105–128

```
108 Объявляет — TArray<FString>TargetedShaderFormats;
109 Вызывает GConfig->GetArray(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("TargetedRHIs"), TargetedShaderFormats, GEngineIni)
112 Объявляет — TArray<FName> PossibleShaderFormats;
113 Вызывает GetAllPossibleShaderFormats(PossibleShaderFormats)
115 Цикл — for (int32 ShaderFormatIdx = TargetedShaderFormats.Num() - 1; ShaderFormatIdx >= 0; ShaderFormatIdx--)
117   Объявляет — FString ShaderFormat = TargetedShaderFormats[ShaderFormatIdx];
118   Если (PossibleShaderFormats.Contains(FName(*ShaderFormat)) == false)
120     Вызывает TargetedShaderFormats.RemoveAt(ShaderFormatIdx)
124 Перебор — for(const FString& ShaderFormat : TargetedShaderFormats)
126   Вызывает OutFormats.AddUnique(FName(*ShaderFormat))
```

<a id="sym-955373"></a>

## TGenericMacTargetPlatformSettings::GetStaticMeshLODSettings

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 131 · function

```
const class FStaticMeshLODSettings & TGenericMacTargetPlatformSettings::GetStaticMeshLODSettings() const
```

Границы Ctags · строки 131–134

```
133 Возвращает StaticMeshLODSettings
```

<a id="sym-955374"></a>

## TGenericMacTargetPlatformSettings::GetTextureLODSettings

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 136 · function

```
const UTextureLODSettings & TGenericMacTargetPlatformSettings::GetTextureLODSettings() const
```

Границы Ctags · строки 136–139

```
138 Возвращает *TextureLODSettings
```

<a id="sym-955375"></a>

## TGenericMacTargetPlatformSettings::RegisterTextureLODSettings

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 141 · function

```
void TGenericMacTargetPlatformSettings::RegisterTextureLODSettings(const UTextureLODSettings * InTextureLODSettings)
```

Выполняет присваивание TextureLODSettings из InTextureLODSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в TextureLODSettings значение InTextureLODSettings
```

<a id="sym-955376"></a>

## TGenericMacTargetPlatformSettings::UsesRayTracing

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 148 · function

```
bool TGenericMacTargetPlatformSettings::UsesRayTracing() const
```

AST · строки 148–154

```
150 Объявляет — bool bEnableRayTracing = false;
151 Вызывает GConfig->GetBool(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("bEnableRayTracing"), bEnableRayTracing, GEngineIni)
153 Возвращает bEnableRayTracing
```

<a id="sym-955377"></a>

## TGenericMacTargetPlatformSettings::GetRayTracingMode

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 156 · function

```
ERayTracingRuntimeMode TGenericMacTargetPlatformSettings::GetRayTracingMode() const
```

AST · строки 156–164

```
158 Если (!TTargetPlatformSettingsBase<TProperties>::UsesRayTracing())
160   Возвращает ERayTracingRuntimeMode::Disabled
163 Возвращает TTargetPlatformSettingsBase<TProperties>::ParseRuntimeRayTracingMode(TEXT("/Script/MacTargetPlatform.MacTargetSettings"))
```

<a id="sym-955378"></a>

## TGenericMacTargetPlatformSettings::IsRunningPlatform

Source/Developer/Mac/MacTargetPlatformSettings/Public/GenericMacTargetPlatformSettings.h, строка 169 · function

```
bool TGenericMacTargetPlatformSettings::IsRunningPlatform() const
```

AST · строки 169–173

```
172 Возвращает PLATFORM_MAC && !UE_SERVER && !UE_GAME && WITH_EDITOR && HAS_EDITOR_DATA
```

<a id="sym-955379"></a>

## IMacTargetPlatformSettingsModule::GetPlatformSettingsMaps

Source/Developer/Mac/MacTargetPlatformSettings/Public/IMacTargetPlatformSettingsModule.h, строка 15 · prototype

```
void IMacTargetPlatformSettingsModule::GetPlatformSettingsMaps(TMap<FString,ITargetPlatformSettings * > & OutMap)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-955380"></a>

## IMacTargetPlatformSettingsModule::GetCookedEditorPlatformSettings

Source/Developer/Mac/MacTargetPlatformSettings/Public/IMacTargetPlatformSettingsModule.h, строка 16 · prototype

```
ITargetPlatformSettings * IMacTargetPlatformSettingsModule::GetCookedEditorPlatformSettings()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-955381"></a>

## IMacTargetPlatformSettingsModule::GetCookedCookerPlatformSettings

Source/Developer/Mac/MacTargetPlatformSettings/Public/IMacTargetPlatformSettingsModule.h, строка 17 · prototype

```
ITargetPlatformSettings * IMacTargetPlatformSettingsModule::GetCookedCookerPlatformSettings()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-955382"></a>

## UE::Mass::Test::Coverage::FArchetype_VersionedHandleInvalidation::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassArchetypeTest.cpp, строка 20 · function

```
bool UE::Mass::Test::Coverage::FArchetype_VersionedHandleInvalidation::InstantTest()
```

AST · строки 20–40

```
22 Вызывает CA_ASSUME(EntityManager)
24 Объявляет — TArray<FMassEntityHandle> Entities;
25 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 10, Entities)
28 Объявляет — FMassArchetypeVersionedHandle VersionedHandle(IntsArchetype);
30 Вызывает AITEST_TRUE("Versioned handle is valid initially", VersionedHandle.IsValid())
33 Вызывает EntityManager->DestroyEntity(Entities[0])
34 Вызывает EntityManager->DestroyEntity(Entities[5])
37 Вызывает AITEST_FALSE("Versioned handle is NOT up to date after entity destruction", VersionedHandle.IsUpToDate())
39 Возвращает true
```

<a id="sym-955383"></a>

## UE::Mass::Test::Coverage::FArchetype_SharedFragmentPerChunkStorage::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassArchetypeTest.cpp, строка 46 · function

```
bool UE::Mass::Test::Coverage::FArchetype_SharedFragmentPerChunkStorage::InstantTest()
```

AST · строки 46–92

```
48 Вызывает CA_ASSUME(EntityManager)
51 Объявляет — FMassArchetypeCompositionDescriptor Composition;
52 Вызывает Composition.Add<FTestFragment_Int>()
53 Вызывает Composition.Add<FTestConstSharedFragment_Int>()
54 Объявляет — const FMassArchetypeHandle Archetype = EntityManager->CreateArchetype(Composition);
58 Объявляет — FMassArchetypeSharedFragmentValues SharedValuesA;
59 Вызывает SharedValuesA.Add(FConstSharedStruct::Make<FTestConstSharedFragment_Int>(42))
60 Объявляет — FMassArchetypeSharedFragmentValues SharedValuesB;
61 Вызывает SharedValuesB.Add(FConstSharedStruct::Make<FTestConstSharedFragment_Int>(99))
63 Объявляет — TArray<FMassEntityHandle> EntitiesA;
64 Вызывает EntityManager->BatchCreateEntities(Archetype, SharedValuesA, 5, EntitiesA)
65 Объявляет — TArray<FMassEntityHandle> EntitiesB;
66 Вызывает EntityManager->BatchCreateEntities(Archetype, SharedValuesB, 5, EntitiesB)
69 Объявляет — const FMassArchetypeHandle ArchA = EntityManager->GetArchetypeForEntity(EntitiesA[0]);
70 Объявляет — const FMassArchetypeHandle ArchB = EntityManager->GetArchetypeForEntity(EntitiesB[0]);
71 Вызывает AITEST_EQUAL("Different shared values produce SAME archetype", ArchA, ArchB)
74 Объявляет — FMassEntityQuery Query(EntityManager);
75 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
76 Вызывает Query.AddConstSharedRequirement<FTestConstSharedFragment_Int>()
78 Объявляет — TSet<int32> ObservedSharedValues;
79 Объявляет — FMassExecutionContext ExecutionContext(*EntityManager);
80 Вызывает Query.ForEachEntityChunk(ExecutionContext, [&ObservedSharedValues](FMassExecutionContext& Context) { const FTestConstSharedFragment_Int& SharedFrag = Context.GetConstSharedFragment<FTestConstSharedFragment_Int>(); ObservedSharedValues.Add(SharedFrag.Value); })
87 Вызывает AITEST_EQUAL("Query observed 2 distinct shared values across chunks", ObservedSharedValues.Num(), 2)
88 Вызывает AITEST_TRUE("Observed value 42", ObservedSharedValues.Contains(42))
89 Вызывает AITEST_TRUE("Observed value 99", ObservedSharedValues.Contains(99))
91 Возвращает true
```

<a id="sym-955384"></a>

## UE::Mass::Test::Coverage::FArchetype_SharedFragmentPerChunkStorage::InstantTest::__anon2033e2f30102

Source/Developer/MassEntityTestSuite/Private/Coverage/MassArchetypeTest.cpp, строка 82 · function

```
UE::Mass::Test::Coverage::FArchetype_SharedFragmentPerChunkStorage::InstantTest::__anon2033e2f30102(FMassExecutionContext& Context)
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [&ObservedSharedValues]
83 Объявляет — const FTestConstSharedFragment_Int& SharedFrag = Context.GetConstSharedFragment<FTestConstSharedFragment_Int>();
84 Вызывает ObservedSharedValues.Add(SharedFrag.Value)
```

<a id="sym-955385"></a>

## UE::Mass::Test::Coverage::FCommands_CancelCommands::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassCommandBufferTest.cpp, строка 18 · function

```
bool UE::Mass::Test::Coverage::FCommands_CancelCommands::InstantTest()
```

AST · строки 18–42

```
20 Вызывает CA_ASSUME(EntityManager)
22 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
25 Вызывает EntityManager->Defer().AddFragment<FTestFragment_Int>(Entity)
26 Вызывает EntityManager->Defer().AddTag<FTestTag_A>(Entity)
29 Вызывает EntityManager->Defer().CancelCommands()
32 Вызывает EntityManager->FlushCommands()
35 Вызывает AITEST_EQUAL("Entity still in original archetype", EntityManager->GetArchetypeForEntity(Entity), FloatsArchetype)
37 Объявляет — FMassEntityView View(*EntityManager, Entity);
38 Вызывает AITEST_NULL("FTestFragment_Int should NOT be present", View.GetFragmentDataPtr<FTestFragment_Int>())
39 Вызывает AITEST_FALSE("FTestTag_A should NOT be present", View.HasTag<FTestTag_A>())
41 Возвращает true
```

<a id="sym-955386"></a>

## UE::Mass::Test::Coverage::FCommands_MoveAppend::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassCommandBufferTest.cpp, строка 48 · function

```
bool UE::Mass::Test::Coverage::FCommands_MoveAppend::InstantTest()
```

AST · строки 48–80

```
50 Вызывает CA_ASSUME(EntityManager)
52 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(EmptyArchetype);
58 Объявляет — FMassCommandBuffer SeparateBuffer;
59 Вызывает SeparateBuffer.AddFragment<FTestFragment_Int>(Entity)
61 Вызывает AITEST_TRUE("Separate buffer has pending commands", SeparateBuffer.HasPendingCommands())
64 Вызывает EntityManager->Defer().AddFragment<FTestFragment_Float>(Entity)
67 Вызывает EntityManager->Defer().MoveAppend(SeparateBuffer)
69 Вызывает AITEST_FALSE("Separate buffer is empty after MoveAppend", SeparateBuffer.HasPendingCommands())
70 Вызывает AITEST_TRUE("Deferred buffer has pending commands after MoveAppend", EntityManager->Defer().HasPendingCommands())
73 Вызывает EntityManager->FlushCommands()
75 Объявляет — FMassEntityView View(*EntityManager, Entity);
76 Вызывает AITEST_NOT_NULL("Entity has FTestFragment_Float after flush", View.GetFragmentDataPtr<FTestFragment_Float>())
77 Вызывает AITEST_NOT_NULL("Entity has FTestFragment_Int after flush", View.GetFragmentDataPtr<FTestFragment_Int>())
79 Возвращает true
```

<a id="sym-955387"></a>

## UE::Mass::Test::Coverage::FCommands_HasPendingCommands::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassCommandBufferTest.cpp, строка 86 · function

```
bool UE::Mass::Test::Coverage::FCommands_HasPendingCommands::InstantTest()
```

AST · строки 86–102

```
88 Вызывает CA_ASSUME(EntityManager)
90 Вызывает AITEST_FALSE("No pending commands initially", EntityManager->Defer().HasPendingCommands())
92 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
93 Вызывает EntityManager->Defer().AddTag<FTestTag_A>(Entity)
95 Вызывает AITEST_TRUE("Has pending commands after AddTag", EntityManager->Defer().HasPendingCommands())
97 Вызывает EntityManager->FlushCommands()
99 Вызывает AITEST_FALSE("No pending commands after flush", EntityManager->Defer().HasPendingCommands())
101 Возвращает true
```

<a id="sym-955388"></a>

## UE::Mass::Test::Coverage::FComposition_Difference::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassCompositionDescriptorTest.cpp, строка 17 · function

```
bool UE::Mass::Test::Coverage::FComposition_Difference::InstantTest()
```

AST · строки 17–48

```
20 Объявляет — FMassArchetypeCompositionDescriptor A;
21 Вызывает A.Add<FTestFragment_Float>()
22 Вызывает A.Add<FTestFragment_Int>()
23 Вызывает A.Add<FTestTag_A>()
26 Объявляет — FMassArchetypeCompositionDescriptor B;
27 Вызывает B.Add<FTestFragment_Int>()
28 Вызывает B.Add<FTestFragment_Bool>()
29 Вызывает B.Add<FTestTag_A>()
30 Вызывает B.Add<FTestTag_B>()
33 Объявляет — const FMassArchetypeCompositionDescriptor AMinusB = A.CalculateDifference(B);
34 Вызывает AITEST_TRUE("A-B contains FragFloat", AMinusB.Contains<FTestFragment_Float>())
35 Вызывает AITEST_FALSE("A-B does not contain FragInt", AMinusB.Contains<FTestFragment_Int>())
36 Вызывает AITEST_FALSE("A-B does not contain TagA", AMinusB.Contains<FTestTag_A>())
37 Вызывает AITEST_FALSE("A-B does not contain FragBool", AMinusB.Contains<FTestFragment_Bool>())
38 Вызывает AITEST_EQUAL("A-B has 1 stored type", AMinusB.CountStoredTypes(), 1)
41 Объявляет — const FMassArchetypeCompositionDescriptor BMinusA = B.CalculateDifference(A);
42 Вызывает AITEST_TRUE("B-A contains FragBool", BMinusA.Contains<FTestFragment_Bool>())
43 Вызывает AITEST_TRUE("B-A contains TagB", BMinusA.Contains<FTestTag_B>())
44 Вызывает AITEST_FALSE("B-A does not contain FragInt", BMinusA.Contains<FTestFragment_Int>())
45 Вызывает AITEST_EQUAL("B-A has 2 stored types", BMinusA.CountStoredTypes(), 2)
47 Возвращает true
```

<a id="sym-955389"></a>

## UE::Mass::Test::Coverage::FComposition_HasAll::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassCompositionDescriptorTest.cpp, строка 54 · function

```
bool UE::Mass::Test::Coverage::FComposition_HasAll::InstantTest()
```

AST · строки 54–77

```
56 Объявляет — FMassArchetypeCompositionDescriptor Full;
57 Вызывает Full.Add<FTestFragment_Float>()
58 Вызывает Full.Add<FTestFragment_Int>()
59 Вызывает Full.Add<FTestTag_A>()
61 Объявляет — FMassArchetypeCompositionDescriptor Subset;
62 Вызывает Subset.Add<FTestFragment_Float>()
63 Вызывает Subset.Add<FTestTag_A>()
65 Объявляет — FMassArchetypeCompositionDescriptor NonSubset;
66 Вызывает NonSubset.Add<FTestFragment_Float>()
67 Вызывает NonSubset.Add<FTestFragment_Bool>()
69 Вызывает AITEST_TRUE("Full HasAll of valid subset", Full.HasAll(Subset))
70 Вызывает AITEST_FALSE("Full does NOT HasAll of non-subset", Full.HasAll(NonSubset))
73 Объявляет — FMassArchetypeCompositionDescriptor Empty;
74 Вызывает AITEST_TRUE("Full HasAll of empty", Full.HasAll(Empty))
76 Возвращает true
```

<a id="sym-955390"></a>

## UE::Mass::Test::Coverage::FComposition_CountStoredTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassCompositionDescriptorTest.cpp, строка 83 · function

```
bool UE::Mass::Test::Coverage::FComposition_CountStoredTypes::InstantTest()
```

AST · строки 83–98

```
85 Объявляет — FMassArchetypeCompositionDescriptor Desc;
86 Вызывает AITEST_EQUAL("Empty composition has 0 types", Desc.CountStoredTypes(), 0)
88 Вызывает Desc.Add<FTestFragment_Float>()
89 Вызывает Desc.Add<FTestFragment_Int>()
90 Вызывает Desc.Add<FTestFragment_Bool>()
91 Вызывает Desc.Add<FTestTag_A>()
92 Вызывает Desc.Add<FTestTag_B>()
93 Вызывает Desc.Add<FTestSharedFragment_Int>()
95 Вызывает AITEST_EQUAL("Composition with 3 fragments + 2 tags + 1 shared = 6 types", Desc.CountStoredTypes(), 6)
97 Возвращает true
```

<a id="sym-955391"></a>

## UE::Mass::Test::Coverage::FManager_EntityCompaction::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityManagerTest.cpp, строка 20 · function

```
bool UE::Mass::Test::Coverage::FManager_EntityCompaction::InstantTest()
```

AST · строки 20–65

```
22 Вызывает CA_ASSUME(EntityManager)
24 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(IntsArchetype);
26 Объявляет — const int32 TotalEntities = EntitiesPerChunk * 3;
27 Объявляет — TArray<FMassEntityHandle> Entities;
28 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, TotalEntities, Entities)
31 Цикл — for (int32 i = 0; i < TotalEntities; ++i)
33   Записывает в EntityManager->GetFragmentDataChecked<FTestFragment_Int>(Entities[i]).Value значение i
37 Объявляет — TArray<FMassEntityHandle> SurvivorEntities;
38 Цикл — for (int32 i = 0; i < TotalEntities; ++i)
40   Если (i % 2 == 0)
42     Вызывает EntityManager->DestroyEntity(Entities[i])
44   Иначе
46     Вызывает SurvivorEntities.Add(Entities[i])
50 Объявляет — const int32 SurvivorCount = SurvivorEntities.Num();
53 Вызывает EntityManager->DoEntityCompaction(TNumericLimits<double>::Max())
56 Цикл — for (int32 i = 0; i < SurvivorCount; ++i)
58   Вызывает AITEST_TRUE("Survivor entity is still valid", EntityManager->IsEntityValid(SurvivorEntities[i]))
59   Объявляет — const int32 OriginalIndex = i * 2 + 1;
60   Объявляет — const int32 ActualValue = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(SurvivorEntities[i]).Value;
61   Вызывает AITEST_EQUAL("Data integrity after compaction", ActualValue, OriginalIndex)
64 Возвращает true
```

<a id="sym-955392"></a>

## UE::Mass::Test::Coverage::FManager_SwapTagsForEntity::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityManagerTest.cpp, строка 72 · function

```
bool UE::Mass::Test::Coverage::FManager_SwapTagsForEntity::InstantTest()
```

AST · строки 72–96

```
74 Вызывает CA_ASSUME(EntityManager)
76 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(IntsArchetype);
79 Вызывает EntityManager->AddTagToEntity(Entity, FTestTag_A::StaticStruct())
81 Объявляет — FMassEntityView View(*EntityManager, Entity);
82 Вызывает AITEST_TRUE("Entity has TagA before swap", View.HasTag<FTestTag_A>())
83 Вызывает AITEST_FALSE("Entity does not have TagB before swap", View.HasTag<FTestTag_B>())
87 Вызывает EntityManager->SwapTagsForEntity(Entity, FTestTag_A::StaticStruct(), FTestTag_B::StaticStruct())
90 Объявляет — FMassEntityView View(*EntityManager, Entity);
91 Вызывает AITEST_FALSE("Entity does not have TagA after swap", View.HasTag<FTestTag_A>())
92 Вызывает AITEST_TRUE("Entity has TagB after swap", View.HasTag<FTestTag_B>())
95 Возвращает true
```

<a id="sym-955393"></a>

## UE::Mass::Test::Coverage::FManager_ArchetypeTraversal::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityManagerTest.cpp, строка 102 · function

```
bool UE::Mass::Test::Coverage::FManager_ArchetypeTraversal::InstantTest()
```

AST · строки 102–126

```
104 Вызывает CA_ASSUME(EntityManager)
107 Вызывает EntityManager->CreateEntity(FloatsArchetype)
108 Вызывает EntityManager->CreateEntity(IntsArchetype)
109 Вызывает EntityManager->CreateEntity(FloatsIntsArchetype)
112 Объявляет — TArray<const UScriptStruct*> CollectedTypes;
113 Вызывает FMassEntityManager::ForEachArchetypeFragmentType(FloatsIntsArchetype, [&CollectedTypes](const UScriptStruct* FragmentType) { CollectedTypes.Add(FragmentType); })
118 Вызывает AITEST_EQUAL("FloatsInts archetype has 2 fragment types", CollectedTypes.Num(), 2)
120 Объявляет — const bool bHasFloat = CollectedTypes.Contains(FTestFragment_Float::StaticStruct());
121 Объявляет — const bool bHasInt = CollectedTypes.Contains(FTestFragment_Int::StaticStruct());
122 Вызывает AITEST_TRUE("Contains FTestFragment_Float", bHasFloat)
123 Вызывает AITEST_TRUE("Contains FTestFragment_Int", bHasInt)
125 Возвращает true
```

<a id="sym-955394"></a>

## UE::Mass::Test::Coverage::FManager_ArchetypeTraversal::InstantTest::__anonfe7087a60102

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityManagerTest.cpp, строка 114 · function

```
UE::Mass::Test::Coverage::FManager_ArchetypeTraversal::InstantTest::__anonfe7087a60102(const UScriptStruct* FragmentType)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [&CollectedTypes]
115 Вызывает CollectedTypes.Add(FragmentType)
```

<a id="sym-955395"></a>

## UE::Mass::Test::Coverage::FManager_BatchAddElements::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityManagerTest.cpp, строка 132 · function

```
bool UE::Mass::Test::Coverage::FManager_BatchAddElements::InstantTest()
```

AST · строки 132–156

```
134 Вызывает CA_ASSUME(EntityManager)
136 Объявляет — const int32 NumEntities = 100;
137 Объявляет — TArray<FMassEntityHandle> Entities;
138 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, NumEntities, Entities)
141 Перебор — for (const FMassEntityHandle& Entity : Entities)
143   Вызывает AITEST_EQUAL("Initial archetype is Floats", EntityManager->GetArchetypeForEntity(Entity), FloatsArchetype)
147 Вызывает EntityManager->BatchAddElementToEntities(Entities, FTestFragment_Int::StaticStruct())
150 Перебор — for (const FMassEntityHandle& Entity : Entities)
152   Вызывает AITEST_EQUAL("Migrated to FloatsInts archetype", EntityManager->GetArchetypeForEntity(Entity), FloatsIntsArchetype)
155 Возвращает true
```

<a id="sym-955396"></a>

## UE::Mass::Test::Coverage::FManager_BatchRemoveElements::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityManagerTest.cpp, строка 162 · function

```
bool UE::Mass::Test::Coverage::FManager_BatchRemoveElements::InstantTest()
```

AST · строки 162–180

```
164 Вызывает CA_ASSUME(EntityManager)
166 Объявляет — const int32 NumEntities = 100;
167 Объявляет — TArray<FMassEntityHandle> Entities;
168 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, NumEntities, Entities)
171 Вызывает EntityManager->BatchRemoveElementFromEntities(Entities, FTestFragment_Int::StaticStruct())
174 Перебор — for (const FMassEntityHandle& Entity : Entities)
176   Вызывает AITEST_EQUAL("Migrated to Floats archetype", EntityManager->GetArchetypeForEntity(Entity), FloatsArchetype)
179 Возвращает true
```

<a id="sym-955397"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_Basic::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 19 · function

```
bool UE::Mass::Test::Coverage::FQuery_ChunkFilter_Basic::InstantTest()
```

AST · строки 19–77

```
21 Вызывает CA_ASSUME(EntityManager)
24 Объявляет — const UScriptStruct* Types[] = { FTestFragment_Int::StaticStruct(), FTestChunkFragment_Int::StaticStruct() };
25 Объявляет — const FMassArchetypeHandle Archetype = EntityManager->CreateArchetype(MakeArrayView(Types));
28 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(Archetype);
29 Объявляет — const int32 NumChunks = 3;
30 Объявляет — const int32 TotalEntities = EntitiesPerChunk * NumChunks;
31 Объявляет — TArray<FMassEntityHandle> Entities;
32 Вызывает EntityManager->BatchCreateEntities(Archetype, TotalEntities, Entities)
35 Объявляет — FMassEntityQuery Query(EntityManager);
36 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
37 Вызывает Query.AddChunkRequirement<FTestChunkFragment_Int>(EMassFragmentAccess::ReadWrite)
42 Объявляет — int32 ChunkIndex = 0;
43 Объявляет — FMassExecutionContext SetupContext(*EntityManager);
44 Вызывает Query.ForEachEntityChunk(SetupContext, [&ChunkIndex](FMassExecutionContext& Context) { FTestChunkFragment_Int& ChunkFrag = Context.GetMutableChunkFragment<FTestChunkFragment_Int>(); ChunkFrag.Value = ChunkIndex; ChunkIndex++; })
53 Объявляет — const int32 Threshold = 0;
54 Вызывает Query.SetChunkFilter([Threshold](const FMassExecutionContext& Context) -> bool { const FTestChunkFragment_Int& ChunkFrag = Context.GetChunkFragment<FTestChunkFragment_Int>(); return ChunkFrag.Value > Threshold; })
60 Вызывает AITEST_TRUE("HasChunkFilter returns true after SetChunkFilter", Query.HasChunkFilter())
63 Объявляет — int32 FilteredEntityCount = 0;
65 Объявляет — FMassExecutionContext FilterContext(*EntityManager);
66 Вызывает Query.ForEachEntityChunk(FilterContext, [&FilteredEntityCount](FMassExecutionContext& Context) { FilteredEntityCount += Context.GetNumEntities(); })
73 Объявляет — const int32 ExpectedEntities = EntitiesPerChunk * (NumChunks - 1);
74 Вызывает AITEST_EQUAL("Only entities in chunks passing filter were visited", FilteredEntityCount, ExpectedEntities)
76 Возвращает true
```

<a id="sym-955398"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_Basic::InstantTest::__anon322543410102

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 45 · function

```
UE::Mass::Test::Coverage::FQuery_ChunkFilter_Basic::InstantTest::__anon322543410102(FMassExecutionContext& Context)
```

Лямбда AST · строки 45–49

```
44 Захват лямбды — [&ChunkIndex]
46 Объявляет — FTestChunkFragment_Int& ChunkFrag = Context.GetMutableChunkFragment<FTestChunkFragment_Int>();
47 Записывает в ChunkFrag.Value значение ChunkIndex
48 Операция — ChunkIndex++
```

<a id="sym-955399"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_Basic::InstantTest::__anon322543410202

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 55 · function

```
bool UE::Mass::Test::Coverage::FQuery_ChunkFilter_Basic::InstantTest::__anon322543410202(const FMassExecutionContext& Context)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — [Threshold]
56 Объявляет — const FTestChunkFragment_Int& ChunkFrag = Context.GetChunkFragment<FTestChunkFragment_Int>();
57 Возвращает ChunkFrag.Value > Threshold
```

<a id="sym-955400"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_Basic::InstantTest::__anon322543410302

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 67 · function

```
UE::Mass::Test::Coverage::FQuery_ChunkFilter_Basic::InstantTest::__anon322543410302(FMassExecutionContext& Context)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&FilteredEntityCount]
68 Обновляет FilteredEntityCount операцией += с Context.GetNumEntities()
```

<a id="sym-955401"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 83 · function

```
bool UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest()
```

AST · строки 83–143

```
85 Вызывает CA_ASSUME(EntityManager)
87 Объявляет — const UScriptStruct* Types[] = { FTestFragment_Int::StaticStruct(), FTestChunkFragment_Int::StaticStruct() };
88 Объявляет — const FMassArchetypeHandle Archetype = EntityManager->CreateArchetype(MakeArrayView(Types));
90 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(Archetype);
91 Объявляет — const int32 TotalEntities = EntitiesPerChunk * 2;
92 Объявляет — TArray<FMassEntityHandle> Entities;
93 Вызывает EntityManager->BatchCreateEntities(Archetype, TotalEntities, Entities)
95 Объявляет — FMassEntityQuery Query(EntityManager);
96 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
97 Вызывает Query.AddChunkRequirement<FTestChunkFragment_Int>(EMassFragmentAccess::ReadWrite)
101 Объявляет — int32 ChunkIndex = 0;
102 Объявляет — FMassExecutionContext SetupContext(*EntityManager);
103 Вызывает Query.ForEachEntityChunk(SetupContext, [&ChunkIndex](FMassExecutionContext& Context) { Context.GetMutableChunkFragment<FTestChunkFragment_Int>().Value = ChunkIndex++; })
109 Вызывает AITEST_FALSE("No chunk filter initially", Query.HasChunkFilter())
112 Вызывает Query.SetChunkFilter([](const FMassExecutionContext& Context) -> bool { return Context.GetChunkFragment<FTestChunkFragment_Int>().Value > 0; })
116 Вызывает AITEST_TRUE("Has chunk filter after set", Query.HasChunkFilter())
118 Объявляет — int32 FilteredCount = 0;
120 Объявляет — FMassExecutionContext ExecContext(*EntityManager);
121 Вызывает Query.ForEachEntityChunk(ExecContext, [&FilteredCount](FMassExecutionContext& Context) { FilteredCount += Context.GetNumEntities(); })
126 Вызывает AITEST_EQUAL("Filtered count is one chunk", FilteredCount, EntitiesPerChunk)
129 Вызывает Query.ClearChunkFilter()
130 Вызывает AITEST_FALSE("No chunk filter after clear", Query.HasChunkFilter())
132 Объявляет — int32 UnfilteredCount = 0;
134 Объявляет — FMassExecutionContext ExecContext(*EntityManager);
135 Вызывает Query.ForEachEntityChunk(ExecContext, [&UnfilteredCount](FMassExecutionContext& Context) { UnfilteredCount += Context.GetNumEntities(); })
140 Вызывает AITEST_EQUAL("Unfiltered count is all entities", UnfilteredCount, TotalEntities)
142 Возвращает true
```

<a id="sym-955402"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest::__anon322543410402

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 104 · function

```
UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest::__anon322543410402(FMassExecutionContext& Context)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [&ChunkIndex]
105 Записывает в Context.GetMutableChunkFragment<FTestChunkFragment_Int>().Value значение ChunkIndex++
```

<a id="sym-955403"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest::__anon322543410502

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 113 · function

```
bool UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest::__anon322543410502(const FMassExecutionContext& Context)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Возвращает Context.GetChunkFragment<FTestChunkFragment_Int>().Value > 0
```

<a id="sym-955404"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest::__anon322543410602

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 122 · function

```
UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest::__anon322543410602(FMassExecutionContext& Context)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&FilteredCount]
123 Обновляет FilteredCount операцией += с Context.GetNumEntities()
```

<a id="sym-955405"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest::__anon322543410702

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 136 · function

```
UE::Mass::Test::Coverage::FQuery_ChunkFilter_Clear::InstantTest::__anon322543410702(FMassExecutionContext& Context)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&UnfilteredCount]
137 Обновляет UnfilteredCount операцией += с Context.GetNumEntities()
```

<a id="sym-955406"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_WithCollections::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 149 · function

```
bool UE::Mass::Test::Coverage::FQuery_ChunkFilter_WithCollections::InstantTest()
```

AST · строки 149–202

```
151 Вызывает CA_ASSUME(EntityManager)
153 Объявляет — const UScriptStruct* Types[] = { FTestFragment_Int::StaticStruct(), FTestChunkFragment_Int::StaticStruct() };
154 Объявляет — const FMassArchetypeHandle Archetype = EntityManager->CreateArchetype(MakeArrayView(Types));
156 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(Archetype);
157 Объявляет — const int32 TotalEntities = EntitiesPerChunk * 3;
158 Объявляет — TArray<FMassEntityHandle> Entities;
159 Вызывает EntityManager->BatchCreateEntities(Archetype, TotalEntities, Entities)
161 Объявляет — FMassEntityQuery Query(EntityManager);
162 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
163 Вызывает Query.AddChunkRequirement<FTestChunkFragment_Int>(EMassFragmentAccess::ReadWrite)
167 Объявляет — int32 ChunkIndex = 0;
168 Объявляет — FMassExecutionContext SetupContext(*EntityManager);
169 Вызывает Query.ForEachEntityChunk(SetupContext, [&ChunkIndex](FMassExecutionContext& Context) { Context.GetMutableChunkFragment<FTestChunkFragment_Int>().Value = ChunkIndex++; })
176 Объявляет — TArray<FMassEntityHandle> SubsetEntities(Entities.GetData(), EntitiesPerChunk * 2);
177 Объявляет — FMassArchetypeEntityCollection Collection(Archetype, SubsetEntities, FMassArchetypeEntityCollection::NoDuplicates);
180 Вызывает Query.SetChunkFilter([](const FMassExecutionContext& Context) -> bool { return Context.GetChunkFragment<FTestChunkFragment_Int>().Value > 0; })
186 Объявляет — int32 VisitedCount = 0;
188 Объявляет — FMassExecutionContext ExecContext(*EntityManager);
189 Объявляет — TArray<FMassArchetypeEntityCollection> Collections;
190 Вызывает Collections.Add(MoveTemp(Collection))
191 Вызывает Query.ForEachEntityChunkInCollections(MakeArrayView(Collections), ExecContext, [&VisitedCount](FMassExecutionContext& Context) { VisitedCount += Context.GetNumEntities(); })
198 Вызывает AITEST_EQUAL("Only entities in collection AND passing chunk filter were visited", VisitedCount, EntitiesPerChunk)
200 Вызывает Query.ClearChunkFilter()
201 Возвращает true
```

<a id="sym-955407"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_WithCollections::InstantTest::__anon322543410802

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 170 · function

```
UE::Mass::Test::Coverage::FQuery_ChunkFilter_WithCollections::InstantTest::__anon322543410802(FMassExecutionContext& Context)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [&ChunkIndex]
171 Записывает в Context.GetMutableChunkFragment<FTestChunkFragment_Int>().Value значение ChunkIndex++
```

<a id="sym-955408"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_WithCollections::InstantTest::__anon322543410902

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 181 · function

```
bool UE::Mass::Test::Coverage::FQuery_ChunkFilter_WithCollections::InstantTest::__anon322543410902(const FMassExecutionContext& Context)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — []
182 Возвращает Context.GetChunkFragment<FTestChunkFragment_Int>().Value > 0
```

<a id="sym-955409"></a>

## UE::Mass::Test::Coverage::FQuery_ChunkFilter_WithCollections::InstantTest::__anon322543410a02

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityQueryTest.cpp, строка 192 · function

```
UE::Mass::Test::Coverage::FQuery_ChunkFilter_WithCollections::InstantTest::__anon322543410a02(FMassExecutionContext& Context)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [&VisitedCount]
193 Обновляет VisitedCount операцией += с Context.GetNumEntities()
```

<a id="sym-955410"></a>

## UE::Mass::Test::Coverage::FEntityView_TypeErasedFragmentAccess::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityViewCoverageTest.cpp, строка 18 · function

```
bool UE::Mass::Test::Coverage::FEntityView_TypeErasedFragmentAccess::InstantTest()
```

AST · строки 18–41

```
20 Вызывает CA_ASSUME(EntityManager)
22 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(IntsArchetype);
23 Объявляет — FMassEntityView View(*EntityManager, Entity);
26 Объявляет — FTestFragment_Int& TypedRef = View.GetFragmentData<FTestFragment_Int>();
29 Объявляет — FStructView StructView = View.GetFragmentDataStruct(FTestFragment_Int::StaticStruct());
31 Вызывает AITEST_TRUE("Type-erased view is valid", StructView.IsValid())
32 Вызывает AITEST_EQUAL("Type-erased pointer matches typed pointer", StructView.GetMemory(), reinterpret_cast<const uint8*>(&TypedRef))
36 Объявляет — FTestFragment_Int* ErasedPtr = StructView.GetPtr<FTestFragment_Int>();
37 Вызывает AITEST_NOT_NULL("Can cast type-erased view back to typed", ErasedPtr)
38 Вызывает AITEST_EQUAL("Values match", ErasedPtr->Value, TypedRef.Value)
40 Возвращает true
```

<a id="sym-955411"></a>

## UE::Mass::Test::Coverage::FEntityView_TypeErasedSharedAccess::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassEntityViewCoverageTest.cpp, строка 47 · function

```
bool UE::Mass::Test::Coverage::FEntityView_TypeErasedSharedAccess::InstantTest()
```

AST · строки 47–86

```
49 Вызывает CA_ASSUME(EntityManager)
52 Объявляет — FMassArchetypeCompositionDescriptor Composition;
53 Вызывает Composition.Add<FTestFragment_Int>()
54 Вызывает Composition.Add<FTestSharedFragment_Int>()
55 Вызывает Composition.Add<FTestConstSharedFragment_Int>()
57 Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
58 Объявляет — const FSharedStruct SharedInt = FSharedStruct::Make<FTestSharedFragment_Int>(42);
59 Вызывает SharedValues.Add(SharedInt)
60 Объявляет — const FConstSharedStruct ConstSharedInt = FConstSharedStruct::Make<FTestConstSharedFragment_Int>(99);
61 Вызывает SharedValues.Add(ConstSharedInt)
62 Вызывает SharedValues.Sort()
65 Объявляет — const FMassArchetypeHandle Archetype = EntityManager->CreateArchetype(Composition);
66 Объявляет — TArray<FMassEntityHandle> Entities;
67 Вызывает EntityManager->BatchCreateEntities(Archetype, SharedValues, 1, Entities)
68 Объявляет — const FMassEntityHandle Entity = Entities[0];
69 Объявляет — FMassEntityView View(*EntityManager, Entity);
72 Объявляет — FConstStructView ConstSharedView = View.GetConstSharedFragmentDataStruct(FTestConstSharedFragment_Int::StaticStruct());
73 Вызывает AITEST_TRUE("Const shared type-erased view is valid", ConstSharedView.IsValid())
74 Объявляет — const FTestConstSharedFragment_Int* ConstData = ConstSharedView.GetPtr<FTestConstSharedFragment_Int>();
75 Вызывает AITEST_NOT_NULL("Const shared data is accessible", ConstData)
76 Вызывает AITEST_EQUAL("Const shared value matches", ConstData->Value, 99)
79 Объявляет — FStructView SharedView = View.GetSharedFragmentDataStruct(FTestSharedFragment_Int::StaticStruct());
80 Вызывает AITEST_TRUE("Shared type-erased view is valid", SharedView.IsValid())
81 Объявляет — FTestSharedFragment_Int* SharedData = SharedView.GetPtr<FTestSharedFragment_Int>();
82 Вызывает AITEST_NOT_NULL("Shared data is accessible", SharedData)
83 Вызывает AITEST_EQUAL("Shared value matches", SharedData->Value, 42)
85 Возвращает true
```

<a id="sym-955412"></a>

## UE::Mass::Test::Coverage::FExecutionContext_SubsystemAccessChecked::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassExecutionContextTest.cpp, строка 21 · function

```
bool UE::Mass::Test::Coverage::FExecutionContext_SubsystemAccessChecked::InstantTest()
```

AST · строки 21–49

```
23 Вызывает CA_ASSUME(EntityManager)
25 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
27 Объявляет — FMassEntityQuery Query(EntityManager);
28 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
29 Вызывает Query.AddSubsystemRequirement<UMassTestWorldSubsystem>(EMassFragmentAccess::ReadWrite)
30 Вызывает Query.AddSubsystemRequirement<UMassTestEngineSubsystem>(EMassFragmentAccess::ReadOnly)
32 Объявляет — bool bWorldSubsystemAccessSucceeded = false;
33 Объявляет — bool bEngineSubsystemAccessSucceeded = false;
35 Объявляет — FMassExecutionContext ExecutionContext = EntityManager->CreateExecutionContext(/*DeltaSeconds=*/0);
36 Вызывает Query.ForEachEntityChunk(ExecutionContext, [&bWorldSubsystemAccessSucceeded, &bEngineSubsystemAccessSucceeded](FMassExecutionContext& Context) { UMassTestWorldSubsystem& WorldSubsystem = Context.GetMutableSubsystemChecked<UMassTestWorldSubsystem>(); bWorldSubsystemAccessSucceeded = true; const UMassTestEngineSubsystem& EngineSubsystem = Context.GetSubsystemChecked<UMassTestEngineSubsystem>(); bEngineSubsystemAccessSucceeded = true; })
45 Вызывает AITEST_TRUE("World subsystem access via GetMutableSubsystemChecked succeeded", bWorldSubsystemAccessSucceeded)
46 Вызывает AITEST_TRUE("Engine subsystem access via GetSubsystemChecked succeeded", bEngineSubsystemAccessSucceeded)
48 Возвращает true
```

<a id="sym-955413"></a>

## UE::Mass::Test::Coverage::FExecutionContext_SubsystemAccessChecked::InstantTest::__anon380c8aa70102

Source/Developer/MassEntityTestSuite/Private/Coverage/MassExecutionContextTest.cpp, строка 37 · function

```
UE::Mass::Test::Coverage::FExecutionContext_SubsystemAccessChecked::InstantTest::__anon380c8aa70102(FMassExecutionContext& Context)
```

Лямбда AST · строки 37–43

```
36 Захват лямбды — [&bWorldSubsystemAccessSucceeded, &bEngineSubsystemAccessSucceeded]
38 Объявляет — UMassTestWorldSubsystem& WorldSubsystem = Context.GetMutableSubsystemChecked<UMassTestWorldSubsystem>();
39 Записывает в bWorldSubsystemAccessSucceeded значение true
41 Объявляет — const UMassTestEngineSubsystem& EngineSubsystem = Context.GetSubsystemChecked<UMassTestEngineSubsystem>();
42 Записывает в bEngineSubsystemAccessSucceeded значение true
```

<a id="sym-955414"></a>

## UE::Mass::Test::Coverage::FExecutionContext_AuxData::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassExecutionContextTest.cpp, строка 55 · function

```
bool UE::Mass::Test::Coverage::FExecutionContext_AuxData::InstantTest()
```

AST · строки 55–97

```
57 Вызывает CA_ASSUME(EntityManager)
59 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(IntsArchetype);
62 Объявляет — UMassTestProcessorBase* ObserverProcessor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
63 Вызывает ObserverProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
64 Вызывает ObserverProcessor->EntityQuery.AddTagRequirement<FTestTag_A>(EMassFragmentPresence::All)
66 Объявляет — bool bAuxDataValid = false;
67 Объявляет — EMassObservedOperation ObservedOp = EMassObservedOperation::MAX;
68 Объявляет — const UScriptStruct* ObservedType = nullptr;
70 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [&bAuxDataValid, &ObservedOp, &ObservedType](FMassExecutionContext& Context) { const FInstancedStruct& AuxData = Context.GetAuxData(); if (AuxData.IsValid()) { const FMassObserverExecutionContext* ObserverContext = AuxData.GetPtr<FMassObserverExecutionContext>(); if (ObserverContext) { bAuxDataValid = true; ObservedOp = ObserverContext->GetOperationType(); ObservedType = ObserverContext->GetCurrentType(); } } }
85 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
86 Вызывает ObserverManager.AddObserverInstance(FTestTag_A::StaticStruct(), EMassObservedOperationFlags::Add, ObserverProcessor)
89 Вызывает EntityManager->Defer().AddTag<FTestTag_A>(Entity)
90 Вызывает EntityManager->FlushCommands()
92 Вызывает AITEST_TRUE("AuxData contained valid FMassObserverExecutionContext", bAuxDataValid)
93 Вызывает AITEST_EQUAL("Observed operation was AddElement", ObservedOp, EMassObservedOperation::AddElement)
94 Вызывает AITEST_EQUAL("Observed type was FTestTag_A", ObservedType, FTestTag_A::StaticStruct())
96 Возвращает true
```

<a id="sym-955415"></a>

## UE::Mass::Test::Coverage::FExecutionContext_AuxData::InstantTest::__anon380c8aa70202

Source/Developer/MassEntityTestSuite/Private/Coverage/MassExecutionContextTest.cpp, строка 71 · function

```
UE::Mass::Test::Coverage::FExecutionContext_AuxData::InstantTest::__anon380c8aa70202(FMassExecutionContext& Context)
```

Лямбда AST · строки 71–83

```
70 Захват лямбды — [&bAuxDataValid, &ObservedOp, &ObservedType]
72 Объявляет — const FInstancedStruct& AuxData = Context.GetAuxData();
73 Если (AuxData.IsValid())
75   Объявляет — const FMassObserverExecutionContext* ObserverContext = AuxData.GetPtr<FMassObserverExecutionContext>();
76   Если (ObserverContext)
78     Записывает в bAuxDataValid значение true
79     Записывает в ObservedOp значение ObserverContext->GetOperationType()
80     Записывает в ObservedType значение ObserverContext->GetCurrentType()
```

<a id="sym-955416"></a>

## UE::Mass::Test::Coverage::FExecutionContext_MidExecutionFlush::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassExecutionContextTest.cpp, строка 103 · function

```
bool UE::Mass::Test::Coverage::FExecutionContext_MidExecutionFlush::InstantTest()
```

AST · строки 103–136

```
105 Вызывает CA_ASSUME(EntityManager)
108 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
110 Объявляет — FMassEntityQuery Query(EntityManager);
111 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
113 Объявляет — bool bFlushCalled = false;
115 Объявляет — bool bHasFragmentAfterFlush = false;
116 Объявляет — FMassExecutionContext ExecutionContext = EntityManager->CreateExecutionContext(/*DeltaSeconds=*/0);
117 Вызывает Query.ForEachEntityChunk(ExecutionContext, [&bFlushCalled, &bHasFragmentAfterFlush, this](FMassExecutionContext& Context) { // Defer adding Int fragment to a different entity (not the one being iterated) // and flush mid-execution const FMassEntityHandle NewEntity = EntityManager->CreateEntity(EmptyArchetype); Context.Defer().AddFragment<FTestFragment_Int>(NewEntity); Context.FlushDeferred(); bFlushCalled = true; // Check if the deferred command executed - new entity should now have FTestFragment_Int bHasFragmentAfterFlush = EntityManager->GetArchetypeForEntity(NewEntity).IsValid() && FMassEntityView(*EntityManager, NewEntity).GetFragmentDataPtr<FTestFragment_Int>() != nullptr; })
131 Вызывает AITEST_TRUE("Deferred AddFragment executed after FlushDeferred", bHasFragmentAfterFlush)
133 Вызывает AITEST_TRUE("FlushDeferred was called during iteration", bFlushCalled)
135 Возвращает true
```

<a id="sym-955417"></a>

## UE::Mass::Test::Coverage::FExecutionContext_MidExecutionFlush::InstantTest::__anon380c8aa70302

Source/Developer/MassEntityTestSuite/Private/Coverage/MassExecutionContextTest.cpp, строка 118 · function

```
UE::Mass::Test::Coverage::FExecutionContext_MidExecutionFlush::InstantTest::__anon380c8aa70302(FMassExecutionContext& Context)
```

Лямбда AST · строки 118–129

```
117 Захват лямбды — [&bFlushCalled, &bHasFragmentAfterFlush, this]
121 Объявляет — const FMassEntityHandle NewEntity = EntityManager->CreateEntity(EmptyArchetype);
122 Вызывает Context.Defer().AddFragment<FTestFragment_Int>(NewEntity)
123 Вызывает Context.FlushDeferred()
124 Записывает в bFlushCalled значение true
127 Записывает в bHasFragmentAfterFlush значение EntityManager->GetArchetypeForEntity(NewEntity).IsValid() && FMassEntityView(*EntityManager, NewEntity).GetFragmentDataPtr<FTestFragment_Int>() != nullptr
```

<a id="sym-955418"></a>

## UE::Mass::Test::Coverage::FObserver_BatchElementNotification::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassObserverProcessorTest.cpp, строка 18 · function

```
bool UE::Mass::Test::Coverage::FObserver_BatchElementNotification::InstantTest()
```

AST · строки 18–47

```
20 Вызывает CA_ASSUME(EntityManager)
23 Объявляет — const int32 NumEntities = 50;
24 Объявляет — TArray<FMassEntityHandle> Entities;
25 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, NumEntities, Entities)
28 Объявляет — UMassTestProcessorBase* ObserverProcessor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
29 Вызывает ObserverProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
30 Вызывает ObserverProcessor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
32 Объявляет — int32 ObservedEntityCount = 0;
33 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [&ObservedEntityCount](FMassExecutionContext& Context) { ObservedEntityCount += Context.GetNumEntities(); }
38 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
39 Вызывает ObserverManager.AddObserverInstance(FTestFragment_Float::StaticStruct(), EMassObservedOperationFlags::Add, ObserverProcessor)
42 Вызывает EntityManager->BatchAddElementToEntities(Entities, FTestFragment_Float::StaticStruct())
44 Вызывает AITEST_EQUAL("Observer processed all entities from batch add", ObservedEntityCount, NumEntities)
46 Возвращает true
```

<a id="sym-955419"></a>

## UE::Mass::Test::Coverage::FObserver_BatchElementNotification::InstantTest::__anon45ff9c160102

Source/Developer/MassEntityTestSuite/Private/Coverage/MassObserverProcessorTest.cpp, строка 34 · function

```
UE::Mass::Test::Coverage::FObserver_BatchElementNotification::InstantTest::__anon45ff9c160102(FMassExecutionContext& Context)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [&ObservedEntityCount]
35 Обновляет ObservedEntityCount операцией += с Context.GetNumEntities()
```

<a id="sym-955420"></a>

## UE::Mass::Test::Coverage::FObserver_FlushOrdering::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassObserverProcessorTest.cpp, строка 53 · function

```
bool UE::Mass::Test::Coverage::FObserver_FlushOrdering::InstantTest()
```

AST · строки 53–97

```
55 Вызывает CA_ASSUME(EntityManager)
57 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(IntsArchetype);
60 Объявляет — TArray<FString> FiringOrder;
63 Объявляет — UMassTestProcessorBase* AddObserver = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
64 Вызывает AddObserver->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
65 Вызывает AddObserver->EntityQuery.AddTagRequirement<FTestTag_A>(EMassFragmentPresence::All)
66 Записывает в AddObserver->ForEachEntityChunkExecutionFunction значение [&FiringOrder](FMassExecutionContext& Context) { FiringOrder.Add(TEXT("Add")); }
72 Объявляет — UMassTestProcessorBase* RemoveObserver = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
73 Вызывает RemoveObserver->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
74 Записывает в RemoveObserver->ForEachEntityChunkExecutionFunction значение [&FiringOrder](FMassExecutionContext& Context) { FiringOrder.Add(TEXT("Remove")); }
79 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
80 Вызывает ObserverManager.AddObserverInstance(FTestTag_A::StaticStruct(), EMassObservedOperationFlags::Add, AddObserver)
81 Вызывает ObserverManager.AddObserverInstance(FTestTag_A::StaticStruct(), EMassObservedOperationFlags::Remove, RemoveObserver)
84 Вызывает EntityManager->Defer().AddTag<FTestTag_A>(Entity)
85 Вызывает EntityManager->Defer().RemoveTag<FTestTag_A>(Entity)
86 Вызывает EntityManager->FlushCommands()
89 Вызывает AITEST_EQUAL("Both observers fired", FiringOrder.Num(), 2)
90 Если (FiringOrder.Num() == 2)
92   Вызывает AITEST_EQUAL("Add observer fired first", FiringOrder[0], TEXT("Add"))
93   Вызывает AITEST_EQUAL("Remove observer fired second", FiringOrder[1], TEXT("Remove"))
96 Возвращает true
```

<a id="sym-955421"></a>

## UE::Mass::Test::Coverage::FObserver_FlushOrdering::InstantTest::__anon45ff9c160202

Source/Developer/MassEntityTestSuite/Private/Coverage/MassObserverProcessorTest.cpp, строка 67 · function

```
UE::Mass::Test::Coverage::FObserver_FlushOrdering::InstantTest::__anon45ff9c160202(FMassExecutionContext& Context)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&FiringOrder]
68 Вызывает FiringOrder.Add(TEXT("Add"))
```

<a id="sym-955422"></a>

## UE::Mass::Test::Coverage::FObserver_FlushOrdering::InstantTest::__anon45ff9c160302

Source/Developer/MassEntityTestSuite/Private/Coverage/MassObserverProcessorTest.cpp, строка 75 · function

```
UE::Mass::Test::Coverage::FObserver_FlushOrdering::InstantTest::__anon45ff9c160302(FMassExecutionContext& Context)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&FiringOrder]
76 Вызывает FiringOrder.Add(TEXT("Remove"))
```

<a id="sym-955423"></a>

## UE::Mass::Test::Coverage::FProcessor_DynamicMarking::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorConfigTest.cpp, строка 20 · function

```
bool UE::Mass::Test::Coverage::FProcessor_DynamicMarking::InstantTest()
```

AST · строки 20–46

```
22 Вызывает CA_ASSUME(EntityManager)
24 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
25 Вызывает AITEST_FALSE("Processor is not dynamic by default", Processor->IsDynamic())
27 Вызывает Processor->MarkAsDynamic()
28 Вызывает AITEST_TRUE("Processor is dynamic after MarkAsDynamic", Processor->IsDynamic())
31 Вызывает EntityManager->CreateEntity(FloatsArchetype)
32 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
34 Объявляет — int32 ExecutionCount = 0;
35 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&ExecutionCount](FMassExecutionContext& Context) { ++ExecutionCount; }
40 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, 0.f);
41 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
43 Вызывает AITEST_EQUAL("Dynamic processor executed successfully", ExecutionCount, 1)
45 Возвращает true
```

<a id="sym-955424"></a>

## UE::Mass::Test::Coverage::FProcessor_DynamicMarking::InstantTest::__anon396f98440102

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorConfigTest.cpp, строка 36 · function

```
UE::Mass::Test::Coverage::FProcessor_DynamicMarking::InstantTest::__anon396f98440102(FMassExecutionContext& Context)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&ExecutionCount]
37 Операция — ++ExecutionCount
```

<a id="sym-955425"></a>

## UE::Mass::Test::Coverage::FProcessor_QueryBasedPruning::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorConfigTest.cpp, строка 52 · function

```
bool UE::Mass::Test::Coverage::FProcessor_QueryBasedPruning::InstantTest()
```

AST · строки 52–76

```
54 Вызывает CA_ASSUME(EntityManager)
57 Вызывает EntityManager->CreateEntity(FloatsArchetype)
60 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
61 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Bool>(EMassFragmentAccess::ReadOnly)
63 Объявляет — int32 ExecutionCount = 0;
64 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&ExecutionCount](FMassExecutionContext& Context) { ++ExecutionCount; }
70 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, 0.f);
71 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
73 Вызывает AITEST_EQUAL("Processor with no matching entities did not execute", ExecutionCount, 0)
75 Возвращает true
```

<a id="sym-955426"></a>

## UE::Mass::Test::Coverage::FProcessor_QueryBasedPruning::InstantTest::__anon396f98440202

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorConfigTest.cpp, строка 65 · function

```
UE::Mass::Test::Coverage::FProcessor_QueryBasedPruning::InstantTest::__anon396f98440202(FMassExecutionContext& Context)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [&ExecutionCount]
66 Операция — ++ExecutionCount
```

<a id="sym-955427"></a>

## UE::Mass::Test::Coverage::FProcessor_InitialState::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorCoverageTest.cpp, строка 20 · function

```
bool UE::Mass::Test::Coverage::FProcessor_InitialState::InstantTest()
```

AST · строки 20–28

```
22 Вызывает CA_ASSUME(EntityManager)
24 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
25 Вызывает AITEST_TRUE("Newly created processor is active by default", Processor->IsActive())
27 Возвращает true
```

<a id="sym-955428"></a>

## UE::Mass::Test::Coverage::FProcessor_ActiveInactive::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorCoverageTest.cpp, строка 34 · function

```
bool UE::Mass::Test::Coverage::FProcessor_ActiveInactive::InstantTest()
```

AST · строки 34–70

```
36 Вызывает CA_ASSUME(EntityManager)
38 Вызывает EntityManager->CreateEntity(FloatsArchetype)
40 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
41 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
43 Объявляет — int32 ExecutionCount = 0;
44 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&ExecutionCount](FMassExecutionContext& Context) { ++ExecutionCount; }
50 Вызывает Processor->MakeInactive()
51 Вызывает AITEST_FALSE("Processor is not active after MakeInactive", Processor->IsActive())
54 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, 0.f);
55 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
57 Вызывает AITEST_EQUAL("Inactive processor did not execute", ExecutionCount, 0)
60 Вызывает Processor->MakeActive()
61 Вызывает AITEST_TRUE("Processor is active after MakeActive", Processor->IsActive())
64 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, 0.f);
65 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
67 Вызывает AITEST_EQUAL("Active processor executed once", ExecutionCount, 1)
69 Возвращает true
```

<a id="sym-955429"></a>

## UE::Mass::Test::Coverage::FProcessor_ActiveInactive::InstantTest::__anon46e52f1a0102

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorCoverageTest.cpp, строка 45 · function

```
UE::Mass::Test::Coverage::FProcessor_ActiveInactive::InstantTest::__anon46e52f1a0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [&ExecutionCount]
46 Операция — ++ExecutionCount
```

<a id="sym-955430"></a>

## UE::Mass::Test::Coverage::FProcessor_OneShot::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorCoverageTest.cpp, строка 76 · function

```
bool UE::Mass::Test::Coverage::FProcessor_OneShot::InstantTest()
```

AST · строки 76–110

```
78 Вызывает CA_ASSUME(EntityManager)
80 Вызывает EntityManager->CreateEntity(FloatsArchetype)
82 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
83 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
85 Объявляет — int32 ExecutionCount = 0;
86 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&ExecutionCount](FMassExecutionContext& Context) { ++ExecutionCount; }
91 Вызывает Processor->MakeOneShot()
92 Вызывает AITEST_TRUE("OneShot processor is active before first execution", Processor->IsActive())
96 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, 0.f);
97 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
99 Вызывает AITEST_EQUAL("OneShot processor executed on first run", ExecutionCount, 1)
100 Вызывает AITEST_FALSE("OneShot processor is inactive after first execution", Processor->IsActive())
104 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, 0.f);
105 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
107 Вызывает AITEST_EQUAL("OneShot processor did not execute on second run", ExecutionCount, 1)
109 Возвращает true
```

<a id="sym-955431"></a>

## UE::Mass::Test::Coverage::FProcessor_OneShot::InstantTest::__anon46e52f1a0202

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorCoverageTest.cpp, строка 87 · function

```
UE::Mass::Test::Coverage::FProcessor_OneShot::InstantTest::__anon46e52f1a0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [&ExecutionCount]
88 Операция — ++ExecutionCount
```

<a id="sym-955432"></a>

## UE::Mass::Test::Coverage::FProcessor_OneShotReactivation::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorCoverageTest.cpp, строка 116 · function

```
bool UE::Mass::Test::Coverage::FProcessor_OneShotReactivation::InstantTest()
```

AST · строки 116–151

```
118 Вызывает CA_ASSUME(EntityManager)
120 Вызывает EntityManager->CreateEntity(FloatsArchetype)
122 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
123 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
125 Объявляет — int32 ExecutionCount = 0;
126 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&ExecutionCount](FMassExecutionContext& Context) { ++ExecutionCount; }
132 Вызывает Processor->MakeOneShot()
134 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, 0.f);
135 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
137 Вызывает AITEST_EQUAL("Executed once", ExecutionCount, 1)
138 Вызывает AITEST_FALSE("Inactive after oneshot", Processor->IsActive())
141 Вызывает Processor->MakeActive()
142 Вызывает AITEST_TRUE("Active after reactivation", Processor->IsActive())
145 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, 0.f);
146 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
148 Вызывает AITEST_EQUAL("Executed again after reactivation", ExecutionCount, 2)
150 Возвращает true
```

<a id="sym-955433"></a>

## UE::Mass::Test::Coverage::FProcessor_OneShotReactivation::InstantTest::__anon46e52f1a0302

Source/Developer/MassEntityTestSuite/Private/Coverage/MassProcessorCoverageTest.cpp, строка 127 · function

```
UE::Mass::Test::Coverage::FProcessor_OneShotReactivation::InstantTest::__anon46e52f1a0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [&ExecutionCount]
128 Операция — ++ExecutionCount
```

<a id="sym-955434"></a>

## UE::Mass::Test::Coverage::FCoverageRelationTestBase::MakeRelationType

Source/Developer/MassEntityTestSuite/Private/Coverage/MassRelationCoverageTest.cpp, строка 23 · function

```
TNotNull<UScriptStruct * > UE::Mass::Test::Coverage::FCoverageRelationTestBase::MakeRelationType(FName TypeName)
```

AST · строки 23–29

```
25 Объявляет — UScriptStruct* NewStruct = NewObject<UScriptStruct>(UScriptStruct::StaticClass(), FName(*FString::Printf(TEXT("CoverageRelation_%s"), *TypeName.ToString())), RF_Public);
27 Вызывает NewStruct->SetSuperStruct(FMassRelation::StaticStruct())
28 Возвращает NewStruct
```

<a id="sym-955435"></a>

## UE::Mass::Test::Coverage::FCoverageRelationTestBase::CreateRelationTraits

Source/Developer/MassEntityTestSuite/Private/Coverage/MassRelationCoverageTest.cpp, строка 31 · function

```
UE::Mass::FRelationTypeTraits UE::Mass::Test::Coverage::FCoverageRelationTestBase::CreateRelationTraits(TNotNull<UScriptStruct * > RelationType)
```

AST · строки 31–37

```
33 Объявляет — UE::Mass::FRelationTypeTraits Traits(RelationType);
34 Записывает в Traits.RoleTraits[static_cast<uint8>(UE::Mass::ERelationRole::Object)].DestructionPolicy значение UE::Mass::ERemovalPolicy::CleanUp
35 Записывает в Traits.RoleTraits[static_cast<uint8>(UE::Mass::ERelationRole::Subject)].DestructionPolicy значение UE::Mass::ERemovalPolicy::CleanUp
36 Возвращает Traits
```

<a id="sym-955436"></a>

## UE::Mass::Test::Coverage::FCoverageRelationTestBase::SetUp

Source/Developer/MassEntityTestSuite/Private/Coverage/MassRelationCoverageTest.cpp, строка 39 · function

```
bool UE::Mass::Test::Coverage::FCoverageRelationTestBase::SetUp()
```

AST · строки 39–52

```
41 Если (FEntityTestBase::SetUp())
43   Записывает в RelationTypeA значение MakeRelationType(TEXT("TypeA"))
44   Записывает в RelationHandleA значение EntityManager->GetTypeManager().RegisterType(CreateRelationTraits(RelationTypeA))
46   Записывает в RelationTypeB значение MakeRelationType(TEXT("TypeB"))
47   Записывает в RelationHandleB значение EntityManager->GetTypeManager().RegisterType(CreateRelationTraits(RelationTypeB))
49   Записывает в RelationManagerPtr значение &EntityManager->GetRelationManager()
51 Возвращает RelationHandleA.IsValid() && RelationHandleB.IsValid()
```

<a id="sym-955437"></a>

## UE::Mass::Test::Coverage::FRelation_RoleEntities::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassRelationCoverageTest.cpp, строка 57 · function

```
bool UE::Mass::Test::Coverage::FRelation_RoleEntities::InstantTest()
```

AST · строки 57–86

```
59 Вызывает CA_ASSUME(EntityManager)
61 Объявляет — const FMassEntityHandle SubjectEntity = EntityManager->CreateEntity(IntsArchetype);
62 Объявляет — const FMassEntityHandle ObjectEntity = EntityManager->CreateEntity(FloatsArchetype);
64 Объявляет — const FMassEntityHandle RelationEntity = RelationManagerPtr->CreateRelationInstance(RelationHandleA, SubjectEntity, ObjectEntity);
65 Вызывает EntityManager->FlushCommands()
67 Вызывает AITEST_TRUE("Relation entity created", RelationEntity.IsValid())
70 Объявляет — TArray<FMassEntityHandle> Subjects = RelationManagerPtr->GetRelationSubjects(RelationHandleA, ObjectEntity);
71 Вызывает AITEST_EQUAL("One subject found for ObjectEntity", Subjects.Num(), 1)
72 Если (Subjects.Num() > 0)
74   Вызывает AITEST_EQUAL("Subject is correct entity", Subjects[0], SubjectEntity)
78 Объявляет — TArray<FMassEntityHandle> Objects = RelationManagerPtr->GetRelationObjects(RelationHandleA, SubjectEntity);
79 Вызывает AITEST_EQUAL("One object found for SubjectEntity", Objects.Num(), 1)
80 Если (Objects.Num() > 0)
82   Вызывает AITEST_EQUAL("Object is correct entity", Objects[0], ObjectEntity)
85 Возвращает true
```

<a id="sym-955438"></a>

## UE::Mass::Test::Coverage::FRelation_MultiType::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassRelationCoverageTest.cpp, строка 92 · function

```
bool UE::Mass::Test::Coverage::FRelation_MultiType::InstantTest()
```

AST · строки 92–121

```
94 Вызывает CA_ASSUME(EntityManager)
96 Объявляет — const FMassEntityHandle EntityA = EntityManager->CreateEntity(IntsArchetype);
97 Объявляет — const FMassEntityHandle EntityB = EntityManager->CreateEntity(FloatsArchetype);
98 Объявляет — const FMassEntityHandle EntityC = EntityManager->CreateEntity(IntsArchetype);
101 Вызывает RelationManagerPtr->CreateRelationInstance(RelationHandleA, EntityA, EntityB)
102 Вызывает RelationManagerPtr->CreateRelationInstance(RelationHandleB, EntityA, EntityC)
103 Вызывает EntityManager->FlushCommands()
106 Объявляет — TArray<FMassEntityHandle> ObjectsA = RelationManagerPtr->GetRelationObjects(RelationHandleA, EntityA);
107 Вызывает AITEST_EQUAL("One TypeA relation object", ObjectsA.Num(), 1)
108 Если (ObjectsA.Num() > 0)
110   Вызывает AITEST_EQUAL("TypeA object is EntityB", ObjectsA[0], EntityB)
113 Объявляет — TArray<FMassEntityHandle> ObjectsB = RelationManagerPtr->GetRelationObjects(RelationHandleB, EntityA);
114 Вызывает AITEST_EQUAL("One TypeB relation object", ObjectsB.Num(), 1)
115 Если (ObjectsB.Num() > 0)
117   Вызывает AITEST_EQUAL("TypeB object is EntityC", ObjectsB[0], EntityC)
120 Возвращает true
```

<a id="sym-955439"></a>

## UE::Mass::Test::Coverage::FRelation_DataAccess::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassRelationCoverageTest.cpp, строка 127 · function

```
bool UE::Mass::Test::Coverage::FRelation_DataAccess::InstantTest()
```

AST · строки 127–144

```
129 Вызывает CA_ASSUME(EntityManager)
131 Объявляет — const FMassEntityHandle SubjectEntity = EntityManager->CreateEntity(IntsArchetype);
132 Объявляет — const FMassEntityHandle ObjectEntity = EntityManager->CreateEntity(FloatsArchetype);
134 Вызывает RelationManagerPtr->CreateRelationInstance(RelationHandleA, SubjectEntity, ObjectEntity)
135 Вызывает EntityManager->FlushCommands()
137 Объявляет — const bool bIsSubject = RelationManagerPtr->IsSubjectOfRelation(RelationHandleA, SubjectEntity, ObjectEntity);
138 Вызывает AITEST_TRUE("SubjectEntity is subject of relation to ObjectEntity", bIsSubject)
140 Объявляет — const bool bIsNotSubject = RelationManagerPtr->IsSubjectOfRelation(RelationHandleA, ObjectEntity, SubjectEntity);
141 Вызывает AITEST_FALSE("ObjectEntity is NOT subject of relation to SubjectEntity", bIsNotSubject)
143 Возвращает true
```

<a id="sym-955440"></a>

## UE::Mass::Test::Coverage::FSerialization_EntityHandleRoundTrip::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassSerializationCoverageTest.cpp, строка 17 · function

```
bool UE::Mass::Test::Coverage::FSerialization_EntityHandleRoundTrip::InstantTest()
```

AST · строки 17–38

```
19 Вызывает CA_ASSUME(EntityManager)
21 Объявляет — const FMassEntityHandle Original = EntityManager->CreateEntity(IntsArchetype);
22 Вызывает AITEST_TRUE("Original handle is valid", Original.IsSet())
25 Объявляет — const uint64 Number = Original.AsNumber();
26 Объявляет — const FMassEntityHandle Reconstructed = FMassEntityHandle::FromNumber(Number);
28 Вызывает AITEST_EQUAL("Reconstructed handle equals original", Reconstructed, Original)
29 Вызывает AITEST_TRUE("Reconstructed handle is valid", EntityManager->IsEntityValid(Reconstructed))
32 Объявляет — FTestFragment_Int& OriginalData = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(Original);
33 Записывает в OriginalData.Value значение 777
34 Объявляет — const FTestFragment_Int& ReconstructedData = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(Reconstructed);
35 Вызывает AITEST_EQUAL("Both handles reference the same entity data", ReconstructedData.Value, 777)
37 Возвращает true
```

<a id="sym-955441"></a>

## UE::Mass::Test::Coverage::FSharedValues_Replace::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassSharedFragmentValuesTest.cpp, строка 17 · function

```
bool UE::Mass::Test::Coverage::FSharedValues_Replace::InstantTest()
```

AST · строки 17–40

```
19 Вызывает CA_ASSUME(EntityManager)
21 Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
22 Объявляет — const FSharedStruct OriginalShared = FSharedStruct::Make<FTestSharedFragment_Int>(10);
23 Вызывает SharedValues.Add(OriginalShared)
26 Объявляет — const FTestSharedFragment_Int* Data = SharedValues.GetSharedFragmentStruct(FTestSharedFragment_Int::StaticStruct()).GetPtr<FTestSharedFragment_Int>();
27 Вызывает AITEST_NOT_NULL("Original shared data accessible", Data)
28 Вызывает AITEST_EQUAL("Original value is 10", Data->Value, 10)
31 Объявляет — const FSharedStruct ReplacementShared = FSharedStruct::Make<FTestSharedFragment_Int>(42);
32 Вызывает SharedValues.ReplaceSharedFragments(MakeArrayView(&ReplacementShared, 1))
35 Объявляет — const FTestSharedFragment_Int* ReplacedData = SharedValues.GetSharedFragmentStruct(FTestSharedFragment_Int::StaticStruct()).GetPtr<FTestSharedFragment_Int>();
36 Вызывает AITEST_NOT_NULL("Replaced shared data accessible", ReplacedData)
37 Вызывает AITEST_EQUAL("Replaced value is 42", ReplacedData->Value, 42)
39 Возвращает true
```

<a id="sym-955442"></a>

## UE::Mass::Test::Coverage::FSharedValues_DoesMatchComposition::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassSharedFragmentValuesTest.cpp, строка 46 · function

```
bool UE::Mass::Test::Coverage::FSharedValues_DoesMatchComposition::InstantTest()
```

AST · строки 46–69

```
48 Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
49 Объявляет — const FSharedStruct SharedInt = FSharedStruct::Make<FTestSharedFragment_Int>(1);
50 Вызывает SharedValues.Add(SharedInt)
51 Объявляет — const FConstSharedStruct ConstSharedInt = FConstSharedStruct::Make<FTestConstSharedFragment_Int>(2);
52 Вызывает SharedValues.Add(ConstSharedInt)
55 Объявляет — FMassArchetypeCompositionDescriptor MatchingDesc;
56 Вызывает MatchingDesc.Add<FTestSharedFragment_Int>()
57 Вызывает MatchingDesc.Add<FTestConstSharedFragment_Int>()
59 Вызывает AITEST_TRUE("Matches composition with same shared types", SharedValues.DoesMatchComposition(MatchingDesc))
62 Объявляет — FMassArchetypeCompositionDescriptor PartialDesc;
63 Вызывает PartialDesc.Add<FTestSharedFragment_Int>()
66 Вызывает AITEST_FALSE("Does not match composition with missing type", SharedValues.DoesMatchComposition(PartialDesc))
68 Возвращает true
```

<a id="sym-955443"></a>

## UE::Mass::Test::Coverage::FSharedValues_CreateCombined::InstantTest

Source/Developer/MassEntityTestSuite/Private/Coverage/MassSharedFragmentValuesTest.cpp, строка 75 · function

```
bool UE::Mass::Test::Coverage::FSharedValues_CreateCombined::InstantTest()
```

AST · строки 75–106

```
78 Объявляет — FMassArchetypeSharedFragmentValues Original;
79 Объявляет — const FConstSharedStruct ConstSharedInt = FConstSharedStruct::Make<FTestConstSharedFragment_Int>(10);
80 Вызывает Original.Add(ConstSharedInt)
83 Объявляет — FMassArchetypeSharedFragmentValues Modification;
84 Объявляет — const FConstSharedStruct ConstSharedFloat = FConstSharedStruct::Make<FTestConstSharedFragment_Float>(3.14f);
85 Вызывает Modification.Add(ConstSharedFloat)
88 Объявляет — FMassElementBitSet NewComposition;
89 Вызывает NewComposition.Add(FTestConstSharedFragment_Int::StaticStruct())
90 Вызывает NewComposition.Add(FTestConstSharedFragment_Float::StaticStruct())
92 Объявляет — FMassArchetypeSharedFragmentValues Combined = FMassArchetypeSharedFragmentValues::CreateCombined( Original, NewComposition, &Modification);
96 Объявляет — const FTestConstSharedFragment_Int* IntData = Combined.GetConstSharedFragmentStruct( FTestConstSharedFragment_Int::StaticStruct()).GetPtr<FTestConstSharedFragment_Int>();
98 Вызывает AITEST_NOT_NULL("Combined has original const shared int", IntData)
99 Вызывает AITEST_EQUAL("Original value preserved", IntData->Value, 10)
101 Объявляет — const FTestConstSharedFragment_Float* FloatData = Combined.GetConstSharedFragmentStruct( FTestConstSharedFragment_Float::StaticStruct()).GetPtr<FTestConstSharedFragment_Float>();
103 Вызывает AITEST_NOT_NULL("Combined has added const shared float", FloatData)
105 Возвращает true
```

<a id="sym-955444"></a>

## UE::Mass::Test::__anon387a75850102

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 19 · function

```
UE::Mass::Test::__anon387a75850102(const FArchetypeGroupID A, const FArchetypeGroupID B)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — []
20 Возвращает A > B
```

<a id="sym-955445"></a>

## UE::Mass::Test::FArchetypeGroup_SingleLevelQuery::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 25 · function

```
bool UE::Mass::Test::FArchetypeGroup_SingleLevelQuery::InstantTest()
```

AST · строки 25–77

```
27 Объявляет — const int32 NumEntities = 100;
29 Объявляет — FArchetypeGroupType GroupType = EntityManager->FindOrAddArchetypeGroupType(TEXT("TestGroup"));
31 Объявляет — TArray<FMassEntityHandle> Entities;
32 Объявляет — TArray<FMassEntityHandle> VerifyEntities;
34 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, NumEntities, Entities)
37 Объявляет — FMassEntityQuery EntityQuery(EntityManager);
38 Вызывает EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
40 Объявляет — FMassExecutionContext ExecutionContext = EntityManager->CreateExecutionContext(0);
41 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&VerifyEntities](const FMassExecutionContext& Context) { VerifyEntities.Append(Context.GetEntities()); })
46 Вызывает AITEST_TRUE("Assumptions re order of entity processing is correct", Algo::Compare(Entities, VerifyEntities))
49 Цикл — for (int32 EntityIndex = 0; EntityIndex < Entities.Num(); ++EntityIndex)
51   Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType, EntityIndex), MakeArrayView(&Entities[EntityIndex], 1))
55 Вызывает EntityQuery.GroupBy(GroupType)
57 Вызывает VerifyEntities.Reset()
58 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&VerifyEntities](const FMassExecutionContext& Context) { VerifyEntities.Append(Context.GetEntities()); })
62 Вызывает AITEST_TRUE("After grouping the order is expected to remain the same", Algo::Compare(Entities, VerifyEntities))
64 Вызывает EntityQuery.ResetGrouping()
66 Вызывает EntityQuery.GroupBy(GroupType, DescendingGroupSorter)
68 Вызывает VerifyEntities.Reset()
69 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&VerifyEntities](const FMassExecutionContext& Context) { // note that we're inserting at index 0 to end up with the ascending order of entities in the VerifyEntities array for ease of comparison VerifyEntities.Insert(Context.GetEntities()[0], 0); })
74 Вызывает AITEST_TRUE("After descending grouping the order matches expectations", Algo::Compare(Entities, VerifyEntities))
76 Возвращает true
```

<a id="sym-955446"></a>

## UE::Mass::Test::FArchetypeGroup_SingleLevelQuery::InstantTest::__anon387a75850202

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 42 · function

```
UE::Mass::Test::FArchetypeGroup_SingleLevelQuery::InstantTest::__anon387a75850202(const FMassExecutionContext& Context)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [&VerifyEntities]
43 Вызывает VerifyEntities.Append(Context.GetEntities())
```

<a id="sym-955447"></a>

## UE::Mass::Test::FArchetypeGroup_SingleLevelQuery::InstantTest::__anon387a75850302

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 59 · function

```
UE::Mass::Test::FArchetypeGroup_SingleLevelQuery::InstantTest::__anon387a75850302(const FMassExecutionContext& Context)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [&VerifyEntities]
60 Вызывает VerifyEntities.Append(Context.GetEntities())
```

<a id="sym-955448"></a>

## UE::Mass::Test::FArchetypeGroup_SingleLevelQuery::InstantTest::__anon387a75850402

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 70 · function

```
UE::Mass::Test::FArchetypeGroup_SingleLevelQuery::InstantTest::__anon387a75850402(const FMassExecutionContext& Context)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [&VerifyEntities]
72 Вызывает VerifyEntities.Insert(Context.GetEntities()[0], 0)
```

<a id="sym-955449"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::SetUp

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 93 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::SetUp()
```

AST · строки 93–109

```
95 Если (FEntityTestBase::SetUp())
97   Вызывает EntityQuery.Initialize(EntityManager.ToSharedRef())
98   Вызывает EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
100   Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { TArray<TArray<const int32>> ExpectedEntityIndices = {{ 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15 }}; return TestDefaultOrder(ExecutionContext, ExpectedEntityIndices); })
106   Возвращает true
108 Возвращает false
```

<a id="sym-955450"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::SetUp::__anon387a75850502

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 101 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::SetUp::__anon387a75850502(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [this]
102 Объявляет — TArray<TArray<const int32>> ExpectedEntityIndices = {{ 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15 }};
103 Возвращает TestDefaultOrder(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955451"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 111 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::InstantTest()
```

AST · строки 111–140

```
113 Объявляет — const int32 GroupsNum = GroupSizes.Num();
115 Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupsNum; ++GroupIndex)
117   Объявляет — const FName GroupTypeName(*FString::Printf(TEXT("TestGroup_%d"), GroupIndex));
118   Вызывает GroupTypes.Add(EntityManager->FindOrAddArchetypeGroupType(GroupTypeName))
121 Вызывает AITEST_NOT_EQUAL(TEXT("Two differently named group types are not expected to be equal"), GroupTypes[0], GroupTypes[1])
123 Объявляет — TArray<FMassEntityHandle> VerifyEntities;
124 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, NumEntities, Entities)
126 Вызывает AssignGroups()
128 Объявляет — FMassExecutionContext ExecutionContext = EntityManager->CreateExecutionContext(0);
130 Объявляет — int32 TestIndex = 0;
131 Объявляет — bool bResult = true;
132 Цикл с условием — while(bResult && TestIndex < Tests.Num())
134   Записывает в bResult значение Tests[TestIndex++](ExecutionContext)
139 Возвращает bResult
```

<a id="sym-955452"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::AssignGroups

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 142 · function

```
void UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::AssignGroups()
```

AST · строки 142–163

```
144 Объявляет — auto GroupAssigner = [this](auto&& Self, const int32 GroupIndex, TArrayView<FMassEntityHandle> EntitiesView) -> void { const int32 GroupsNum = GroupSizes.Num(); if (GroupIndex < GroupsNum) { const FArchetypeGroupType& GroupType = GroupTypes[GroupIndex]; const int32 GroupSize = GroupSizes[GroupIndex]; int32 SubGroupIndex = 0; for (int32 EntityIndex = 0; EntityIndex < EntitiesView.Num(); EntityIndex += GroupSize, ++SubGroupIndex) { const int32 ThisGroupSize = FMath::Min(EntitiesView.Num() - EntityIndex, GroupSize); TArrayView<FMassEntityHandle> SubEntities = MakeArrayView(&EntitiesView[EntityIndex], ThisGroupSize); EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType, SubGroupIndex), SubEntities); Self(Self, GroupIndex + 1, SubEntities); } } };
162 Вызывает GroupAssigner(GroupAssigner, 0, Entities)
```

<a id="sym-955453"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::AssignGroups::__anon387a75850602

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 145 · function

```
void UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::AssignGroups::__anon387a75850602(auto&& Self, const int32 GroupIndex, TArrayView<FMassEntityHandle> EntitiesView)
```

Лямбда AST · строки 145–160

```
144 Захват лямбды — [this]
146 Объявляет — const int32 GroupsNum = GroupSizes.Num();
147 Если (GroupIndex < GroupsNum)
149   Объявляет — const FArchetypeGroupType& GroupType = GroupTypes[GroupIndex];
150   Объявляет — const int32 GroupSize = GroupSizes[GroupIndex];
151   Объявляет — int32 SubGroupIndex = 0;
152   Цикл — for (int32 EntityIndex = 0; EntityIndex < EntitiesView.Num(); EntityIndex += GroupSize, ++SubGroupIndex)
154     Объявляет — const int32 ThisGroupSize = FMath::Min(EntitiesView.Num() - EntityIndex, GroupSize);
155     Объявляет — TArrayView<FMassEntityHandle> SubEntities = MakeArrayView(&EntitiesView[EntityIndex], ThisGroupSize);
156     Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType, SubGroupIndex), SubEntities)
157     Вызывает Self(Self, GroupIndex + 1, SubEntities)
```

<a id="sym-955454"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::TestDefaultOrder

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 165 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::TestDefaultOrder(FMassExecutionContext & ExecutionContext,TArray<TArray<const int32>> & ExpectedEntityIndices)
```

AST · строки 165–174

```
167 Вызывает EntityQuery.ResetGrouping()
168 Перебор — for (const FArchetypeGroupType& GroupType : GroupTypes)
170   Вызывает EntityQuery.GroupBy(GroupType)
173 Возвращает TestRaw(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955455"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::Test1

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 176 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::Test1(FMassExecutionContext & ExecutionContext,TArray<TArray<const int32>> & ExpectedEntityIndices)
```

AST · строки 176–185

```
179 Вызывает EntityQuery.ResetGrouping()
180 Вызывает EntityQuery.GroupBy(GroupTypes[0])
181 Вызывает EntityQuery.GroupBy(GroupTypes[1], DescendingGroupSorter)
182 Вызывает EntityQuery.GroupBy(GroupTypes[2])
184 Возвращает TestRaw(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955456"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::Test2

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 187 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::Test2(FMassExecutionContext & ExecutionContext,TArray<TArray<const int32>> & ExpectedEntityIndices)
```

AST · строки 187–196

```
190 Вызывает EntityQuery.ResetGrouping()
191 Вызывает EntityQuery.GroupBy(GroupTypes[0])
192 Вызывает EntityQuery.GroupBy(GroupTypes[1])
193 Вызывает EntityQuery.GroupBy(GroupTypes[2], DescendingGroupSorter)
195 Возвращает TestRaw(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955457"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::Test3

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 198 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::Test3(FMassExecutionContext & ExecutionContext,TArray<TArray<const int32>> & ExpectedEntityIndices)
```

AST · строки 198–207

```
201 Вызывает EntityQuery.ResetGrouping()
202 Вызывает EntityQuery.GroupBy(GroupTypes[1], DescendingGroupSorter)
203 Вызывает EntityQuery.GroupBy(GroupTypes[0], DescendingGroupSorter)
204 Вызывает EntityQuery.GroupBy(GroupTypes[2])
206 Возвращает TestRaw(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955458"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::TestRaw

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 210 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::TestRaw(FMassExecutionContext & ExecutionContext,TArray<TArray<const int32>> & ExpectedEntityIndices)
```

AST · строки 210–248

```
212 Объявляет — TArray<FMassEntityHandle> VerifyEntities;
214 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&VerifyEntities](const FMassExecutionContext& Context) { VerifyEntities.Append(Context.GetEntities()); })
219 Если (ExpectedEntityIndices.Num() == 1)
222   Цикл — for (int32 ResultIndex = 0; ResultIndex < VerifyEntities.Num(); ++ResultIndex)
224     Вызывает AITEST_EQUAL("Expected results vs received", VerifyEntities[ResultIndex], Entities[ExpectedEntityIndices[0][ResultIndex]])
227 Иначе
229   Объявляет — TArray<FMassEntityHandle> EntitySet;
230   Объявляет — int32 ResultIndex = 0;
231   Цикл — for (int32 SetIndex = 0; SetIndex < ExpectedEntityIndices.Num(); ++SetIndex)
233     Перебор — for (const int32 EntityIndex : ExpectedEntityIndices[SetIndex])
235       Вызывает EntitySet.Add(Entities[EntityIndex])
238     Объявляет — const int32 SetSize = ExpectedEntityIndices[SetIndex].Num();
239     Цикл — for (int32 SetIterator = 0; SetIterator < SetSize; ++SetIterator, ++ResultIndex)
241       Вызывает AITEST_TRUE("Result in expected set", EntitySet.Find(VerifyEntities[ResultIndex]) != INDEX_NONE)
243     Вызывает EntitySet.Reset()
247 Возвращает true
```

<a id="sym-955459"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::TestRaw::__anon387a75850702

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 215 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQueryBase::TestRaw::__anon387a75850702(const FMassExecutionContext& Context)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [&VerifyEntities]
216 Вызывает VerifyEntities.Append(Context.GetEntities())
```

<a id="sym-955460"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_A::SetUp

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 253 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_A::SetUp()
```

AST · строки 253–298

```
255 Записывает в GroupSizes значение { 8, 4, 2 }
276 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { // here's what we expect to see with the TestGroup_1 group sorted in descending order TArray<TArray<const int32>> ExpectedEntityIndices = {{ 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11 }}; return Test1(ExecutionContext, ExpectedEntityIndices); })
283 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { // here's what we expect to see with the TestGroup_1 group sorted in descending order TArray<TArray<const int32>> ExpectedEntityIndices = {{ 2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13 }}; return Test2(ExecutionContext, ExpectedEntityIndices); })
290 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { // here's what we expect to see with the TestGroup_1 group sorted in descending order TArray<TArray<const int32>> ExpectedEntityIndices = {{ 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3 }}; return Test3(ExecutionContext, ExpectedEntityIndices); })
297 Возвращает FArchetypeGroup_MultiLevelQueryBase::SetUp()
```

<a id="sym-955461"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_A::SetUp::__anon387a75850802

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 277 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_A::SetUp::__anon387a75850802(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 277–281

```
276 Захват лямбды — [this]
279 Объявляет — TArray<TArray<const int32>> ExpectedEntityIndices = {{ 4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11 }};
280 Возвращает Test1(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955462"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_A::SetUp::__anon387a75850902

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 284 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_A::SetUp::__anon387a75850902(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 284–288

```
283 Захват лямбды — [this]
286 Объявляет — TArray<TArray<const int32>> ExpectedEntityIndices = {{ 2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13 }};
287 Возвращает Test2(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955463"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_A::SetUp::__anon387a75850a02

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 291 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_A::SetUp::__anon387a75850a02(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 291–295

```
290 Захват лямбды — [this]
293 Объявляет — TArray<TArray<const int32>> ExpectedEntityIndices = {{ 12, 13, 14, 15, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3 }};
294 Возвращает Test3(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955464"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_B::SetUp

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 304 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_B::SetUp()
```

AST · строки 304–349

```
306 Записывает в GroupSizes значение { 5, 3, 1 }
327 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { // here's what we expect to see with the TestGroup_1 group sorted in descending order TArray<TArray<const int32>> ExpectedEntityIndices = {{ 3, 4, 0, 1, 2, 8, 9, 5, 6, 7, 13, 14, 10, 11, 12, 15 }}; return Test1(ExecutionContext, ExpectedEntityIndices); })
334 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { // here's what we expect to see with the TestGroup_1 group sorted in descending order TArray<TArray<const int32>> ExpectedEntityIndices = {{ 2, 1, 0, 4, 3, 7, 6, 5, 9, 8, 12, 11, 10, 14, 13, 15 }}; return Test2(ExecutionContext, ExpectedEntityIndices); })
341 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { // here's what we expect to see with the TestGroup_1 group sorted in descending order TArray<TArray<const int32>> ExpectedEntityIndices = {{ 13, 14, 8, 9, 3, 4, 15, 10, 11, 12, 5, 6, 7, 0, 1, 2 }}; return Test3(ExecutionContext, ExpectedEntityIndices); })
348 Возвращает FArchetypeGroup_MultiLevelQueryBase::SetUp()
```

<a id="sym-955465"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_B::SetUp::__anon387a75850b02

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 328 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_B::SetUp::__anon387a75850b02(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 328–332

```
327 Захват лямбды — [this]
330 Объявляет — TArray<TArray<const int32>> ExpectedEntityIndices = {{ 3, 4, 0, 1, 2, 8, 9, 5, 6, 7, 13, 14, 10, 11, 12, 15 }};
331 Возвращает Test1(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955466"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_B::SetUp::__anon387a75850c02

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 335 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_B::SetUp::__anon387a75850c02(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 335–339

```
334 Захват лямбды — [this]
337 Объявляет — TArray<TArray<const int32>> ExpectedEntityIndices = {{ 2, 1, 0, 4, 3, 7, 6, 5, 9, 8, 12, 11, 10, 14, 13, 15 }};
338 Возвращает Test2(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955467"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_B::SetUp::__anon387a75850d02

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 342 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_B::SetUp::__anon387a75850d02(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 342–346

```
341 Захват лямбды — [this]
344 Объявляет — TArray<TArray<const int32>> ExpectedEntityIndices = {{ 13, 14, 8, 9, 3, 4, 15, 10, 11, 12, 5, 6, 7, 0, 1, 2 }};
345 Возвращает Test3(ExecutionContext, ExpectedEntityIndices)
```

<a id="sym-955468"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::AssignGroups

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 357 · function

```
void UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::AssignGroups()
```

AST · строки 357–372

```
359 Объявляет — const int32 GroupsNum = GroupSizes.Num();
360 Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupsNum; ++GroupIndex)
362   Объявляет — const int32 GroupSize = GroupSizes[GroupIndex];
363   Объявляет — int32 SubGroupIndex = 0;
364   Цикл — for (int32 EntityIndex = 0; EntityIndex < Entities.Num(); EntityIndex += GroupSize)
366     Объявляет — const int32 SubgroupSize = FMath::Min(Entities.Num() - EntityIndex, GroupSize);
368     Объявляет — TArrayView<FMassEntityHandle> SubEntities = MakeArrayView(&Entities[EntityIndex], SubgroupSize);
369     Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupTypes[GroupIndex], SubGroupIndex++), SubEntities)
```

<a id="sym-955469"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 374 · function

```
bool UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp()
```

AST · строки 374–488

```
376 Если (FArchetypeGroup_MultiLevelQueryBase::SetUp() == false)
378   Возвращает false
381 Записывает в GroupSizes значение { 3, 4, 6 }
401 Записывает в OderedSets значение { /*[0]*/ { 0, 1, 2} /*[1]*/, { 3 } /*[2]*/, { 4, 5 } /*[3]*/, { 6, 7 } /*[4]*/, { 8 } /*[5]*/, { 9, 10, 11 } /*[6]*/, { 12, 13, 14 } /*[7]*/, { 15 } }
414 Вызывает Tests.Reset()
415 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { EntityQuery.ResetGrouping(); for (const FArchetypeGroupType& GroupType : GroupTypes) { EntityQuery.GroupBy(GroupType); } return TestRaw(ExecutionContext, OderedSets); })
426 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { // here's what we expect to see with the TestGroup_1 group sorted in descending order //TArray<TArray<const int32>> ExpectedEntityIndices = {{ 0, 1, 2, 4, 5, 3, 8, 6, 7, 9, 10, 11, 12, 13, 14, 15 }}; TArray<TArray<const int32>> ExpectedSets = { OderedSets[0] , OderedSets[2] , OderedSets[1] , OderedSets[4] , OderedSets[3] , OderedSets[5] , OderedSets[6] , OderedSets[7] }; return Test1(ExecutionContext, ExpectedSets); })
443 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { return Test2(ExecutionContext, OderedSets); })
448 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { // here's what we expect to see with the TestGroup_1 group sorted in descending order //TArray<TArray<const int32>> ExpectedEntityIndices = {{ 15, 12, 13, 14, 9, 10, 11, 8, 6, 7, 4, 5, 3, 0, 1, 2 }}; TArray<TArray<const int32>> ExpectedSets = { OderedSets[7] , OderedSets[6] , OderedSets[5] , OderedSets[4] , OderedSets[3] , OderedSets[2] , OderedSets[1] , OderedSets[0] }; return Test3(ExecutionContext, ExpectedSets); })
465 Вызывает Tests.Add([this](FMassExecutionContext& ExecutionContext) { EntityQuery.ResetGrouping(); EntityQuery.GroupBy(GroupTypes[2], DescendingGroupSorter); EntityQuery.GroupBy(GroupTypes[0]); EntityQuery.GroupBy(GroupTypes[1], DescendingGroupSorter); //TArray<TArray<const int32>> ExpectedEntityIndices = {{ 12, 13, 14, 15, 8, 6, 7, 9, 10, 11, 0, 1, 2, 4, 5, 3 }}; TArray<TArray<const int32>> ExpectedSets = { OderedSets[6] , OderedSets[7] , OderedSets[4] , OderedSets[3] , OderedSets[5] , OderedSets[0] , OderedSets[2] , OderedSets[1] }; return TestRaw(ExecutionContext, ExpectedSets); })
487 Возвращает true
```

<a id="sym-955470"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75850e02

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 416 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75850e02(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 416–424

```
415 Захват лямбды — [this]
417 Вызывает EntityQuery.ResetGrouping()
418 Перебор — for (const FArchetypeGroupType& GroupType : GroupTypes)
420   Вызывает EntityQuery.GroupBy(GroupType)
423 Возвращает TestRaw(ExecutionContext, OderedSets)
```

<a id="sym-955471"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75850f02

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 427 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75850f02(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 427–441

```
426 Захват лямбды — [this]
430 Объявляет — TArray<TArray<const int32>> ExpectedSets = { OderedSets[0] , OderedSets[2] , OderedSets[1] , OderedSets[4] , OderedSets[3] , OderedSets[5] , OderedSets[6] , OderedSets[7] };
440 Возвращает Test1(ExecutionContext, ExpectedSets)
```

<a id="sym-955472"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75851002

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 444 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75851002(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [this]
445 Возвращает Test2(ExecutionContext, OderedSets)
```

<a id="sym-955473"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75851102

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 449 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75851102(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 449–463

```
448 Захват лямбды — [this]
452 Объявляет — TArray<TArray<const int32>> ExpectedSets = { OderedSets[7] , OderedSets[6] , OderedSets[5] , OderedSets[4] , OderedSets[3] , OderedSets[2] , OderedSets[1] , OderedSets[0] };
462 Возвращает Test3(ExecutionContext, ExpectedSets)
```

<a id="sym-955474"></a>

## UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75851202

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 466 · function

```
UE::Mass::Test::FArchetypeGroup_MultiLevelQuery_Complex::SetUp::__anon387a75851202(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 466–485

```
465 Захват лямбды — [this]
467 Вызывает EntityQuery.ResetGrouping()
468 Вызывает EntityQuery.GroupBy(GroupTypes[2], DescendingGroupSorter)
469 Вызывает EntityQuery.GroupBy(GroupTypes[0])
470 Вызывает EntityQuery.GroupBy(GroupTypes[1], DescendingGroupSorter)
473 Объявляет — TArray<TArray<const int32>> ExpectedSets = { OderedSets[6] , OderedSets[7] , OderedSets[4] , OderedSets[3] , OderedSets[5] , OderedSets[0] , OderedSets[2] , OderedSets[1] };
484 Возвращает TestRaw(ExecutionContext, ExpectedSets)
```

<a id="sym-955475"></a>

## UE::Mass::Test::FArchetypeGroup_ApplicationOrder::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 495 · function

```
bool UE::Mass::Test::FArchetypeGroup_ApplicationOrder::InstantTest()
```

AST · строки 495–517

```
497 Объявляет — uint32 ArbitraryNumber = 1677;
499 Объявляет — FArchetypeGroupType GroupType1 = EntityManager->FindOrAddArchetypeGroupType(TEXT("TestGroup1"));
500 Объявляет — FArchetypeGroupType GroupType2 = EntityManager->FindOrAddArchetypeGroupType(TEXT("TestGroup2"));
502 Объявляет — TArray<FMassEntityHandle> Entities;
503 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 2, Entities)
505 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType1, ArbitraryNumber), MakeArrayView(&Entities[0], 1))
506 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType2, ArbitraryNumber), MakeArrayView(&Entities[0], 1))
508 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType2, ArbitraryNumber), MakeArrayView(&Entities[1], 1))
509 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType1, ArbitraryNumber), MakeArrayView(&Entities[1], 1))
511 Объявляет — FMassArchetypeHandle Archetype0 = EntityManager->GetArchetypeForEntity(Entities[0]);
512 Объявляет — FMassArchetypeHandle Archetype1 = EntityManager->GetArchetypeForEntity(Entities[1]);
514 Вызывает AITEST_EQUAL("Final archetype target is independent of order of entity grouping", Archetype0, Archetype1)
516 Возвращает true
```

<a id="sym-955476"></a>

## UE::Mass::Test::FArchetypeGroup_Equivalence::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 523 · function

```
bool UE::Mass::Test::FArchetypeGroup_Equivalence::InstantTest()
```

AST · строки 523–547

```
525 Объявляет — uint32 ArbitraryNumber = 1677;
527 Объявляет — FArchetypeGroupType GroupType1 = EntityManager->FindOrAddArchetypeGroupType(TEXT("TestGroup1"));
528 Объявляет — FArchetypeGroupType GroupType2 = EntityManager->FindOrAddArchetypeGroupType(TEXT("TestGroup2"));
530 Объявляет — TArray<FMassEntityHandle> Entities;
531 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 2, Entities)
534 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType1, ArbitraryNumber), MakeArrayView(&Entities[0], 1))
537 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType1, ArbitraryNumber), MakeArrayView(&Entities[1], 1))
538 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType2, ArbitraryNumber), MakeArrayView(&Entities[1], 1))
539 Вызывает EntityManager->RemoveEntityFromGroupType(Entities[1], GroupType2)
541 Объявляет — FMassArchetypeHandle Archetype0 = EntityManager->GetArchetypeForEntity(Entities[0]);
542 Объявляет — FMassArchetypeHandle Archetype1 = EntityManager->GetArchetypeForEntity(Entities[1]);
544 Вызывает AITEST_EQUAL("The archetypes with groups created directly and with groups modifications", Archetype0, Archetype1)
546 Возвращает true
```

<a id="sym-955477"></a>

## UE::Mass::Test::FArchetypeGroup_NewArchetype::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 554 · function

```
bool UE::Mass::Test::FArchetypeGroup_NewArchetype::InstantTest()
```

AST · строки 554–579

```
556 Объявляет — uint32 ArbitraryNumber = 1677;
558 Объявляет — FArchetypeGroupType GroupType = EntityManager->FindOrAddArchetypeGroupType(TEXT("TestGroup"));
560 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(IntsArchetype);
562 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType, ArbitraryNumber), MakeArrayView(&Entity, 1))
563 Объявляет — FMassArchetypeHandle ArchetypeGroup0 = EntityManager->GetArchetypeForEntity(Entity);
564 Вызывает AITEST_NOT_EQUAL("Adding an entity to a group of any type makes it change archetypes", ArchetypeGroup0, IntsArchetype)
566 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType, ArbitraryNumber + 1), MakeArrayView(&Entity, 1))
567 Объявляет — FMassArchetypeHandle ArchetypeGroup1 = EntityManager->GetArchetypeForEntity(Entity);
568 Вызывает AITEST_NOT_EQUAL("Switching an entity to a different instance of the given group type makes it change archetypes", ArchetypeGroup0, ArchetypeGroup1)
570 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType, ArbitraryNumber), MakeArrayView(&Entity, 1))
571 Объявляет — FMassArchetypeHandle ArchetypeGroup0B = EntityManager->GetArchetypeForEntity(Entity);
572 Вызывает AITEST_EQUAL("Switching an entity to back to the original group instance makes it change archetypes back to the previous one", ArchetypeGroup0, ArchetypeGroup0B)
574 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupType, ArbitraryNumber), MakeArrayView(&Entity, 1))
575 Объявляет — FMassArchetypeHandle ArchetypeGroup0C = EntityManager->GetArchetypeForEntity(Entity);
576 Вызывает AITEST_EQUAL("Attempting to add an entity to a group it's already in results in noop", ArchetypeGroup0, ArchetypeGroup0C)
578 Возвращает true
```

<a id="sym-955478"></a>

## UE::Mass::Test::FArchetypeGroup_NonGroupChange::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 585 · function

```
bool UE::Mass::Test::FArchetypeGroup_NonGroupChange::InstantTest()
```

AST · строки 585–606

```
587 Объявляет — uint32 ArbitraryNumber = 1677;
589 Объявляет — FArchetypeGroupType GroupType = EntityManager->FindOrAddArchetypeGroupType(TEXT("TestGroup"));
590 Объявляет — const FArchetypeGroupHandle TargetGroupHandle(GroupType, ArbitraryNumber);
592 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(IntsArchetype);
594 Вызывает EntityManager->BatchGroupEntities(TargetGroupHandle, MakeArrayView(&Entity, 1))
595 Объявляет — FMassArchetypeHandle ArchetypeGroup = EntityManager->GetArchetypeForEntity(Entity);
597 Вызывает EntityManager->AddTagToEntity(Entity, FTestTag_A::StaticStruct())
599 Объявляет — FMassArchetypeHandle ArchetypeTagGroup = EntityManager->GetArchetypeForEntity(Entity);
600 Вызывает AITEST_NOT_EQUAL("The archetype before and after the move", ArchetypeGroup, ArchetypeTagGroup)
602 Объявляет — const FArchetypeGroupHandle FinalGroupHandle = EntityManager->GetGroupForEntity(Entity, GroupType);
603 Вызывает AITEST_EQUAL("Entity's group handle before and after tagging", TargetGroupHandle, FinalGroupHandle)
605 Возвращает true
```

<a id="sym-955479"></a>

## UE::Mass::Test::FArchetypeGroup_Remove::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassArchetypeGroupTest.cpp, строка 613 · function

```
bool UE::Mass::Test::FArchetypeGroup_Remove::InstantTest()
```

AST · строки 613–655

```
615 Объявляет — constexpr uint32 ArbitraryNumber = 1677;
616 Объявляет — const FArchetypeGroupType GroupTypeA = EntityManager->FindOrAddArchetypeGroupType(TEXT("TestGroupA"));
617 Объявляет — const FArchetypeGroupType GroupTypeB = EntityManager->FindOrAddArchetypeGroupType(TEXT("TestGroupB"));
618 Объявляет — const FMassArchetypeHandle OriginalArchetype = IntsArchetype;
620 Объявляет — TArray<FMassEntityHandle> Entities;
621 Вызывает EntityManager->BatchCreateEntities(OriginalArchetype, 2, Entities)
623 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupTypeA, ArbitraryNumber), Entities)
624 Объявляет — const FMassArchetypeHandle ArchetypeGroupA = EntityManager->GetArchetypeForEntity(Entities[0]);
625 Вызывает EntityManager->BatchGroupEntities(FArchetypeGroupHandle(GroupTypeB, ArbitraryNumber), Entities)
626 Объявляет — const FMassArchetypeHandle ArchetypeGroupAB = EntityManager->GetArchetypeForEntity(Entities[0]);
629 Вызывает EntityManager->RemoveEntityFromGroupType(Entities[0], GroupTypeA)
630 Объявляет — const FMassArchetypeHandle ArchetypeGroupNoA = EntityManager->GetArchetypeForEntity(Entities[0]);
632 Объявляет — const FArchetypeGroups& GroupsNoA = EntityManager->GetGroupsForArchetype(ArchetypeGroupNoA);
633 Вызывает AITEST_TRUE("After removing group A from AB entity it's still in group B", GroupsNoA.ContainsType(GroupTypeB))
634 Вызывает AITEST_FALSE("After removing group A from AB entity it's still in group A", GroupsNoA.ContainsType(GroupTypeA))
636 Вызывает EntityManager->RemoveEntityFromGroupType(Entities[0], GroupTypeB)
637 Объявляет — const FMassArchetypeHandle ArchetypeNoGroups = EntityManager->GetArchetypeForEntity(Entities[0]);
638 Вызывает AITEST_EQUAL("The archetype after removing the entity from both groups; and the original archetype, scenario 1", ArchetypeNoGroups, OriginalArchetype)
642 Вызывает EntityManager->RemoveEntityFromGroupType(Entities[1], GroupTypeB)
643 Объявляет — const FMassArchetypeHandle ArchetypeGroupNoB = EntityManager->GetArchetypeForEntity(Entities[1]);
645 Объявляет — const FArchetypeGroups& GroupsNoB = EntityManager->GetGroupsForArchetype(ArchetypeGroupNoB);
646 Вызывает AITEST_FALSE("After removing group B from AB entity it's still in group B", GroupsNoB.ContainsType(GroupTypeB))
647 Вызывает AITEST_TRUE("After removing group B from AB entity it's still in group A", GroupsNoB.ContainsType(GroupTypeA))
649 Вызывает EntityManager->RemoveEntityFromGroupType(Entities[1], GroupTypeA)
650 Объявляет — const FMassArchetypeHandle ArchetypeNoGroups = EntityManager->GetArchetypeForEntity(Entities[1]);
651 Вызывает AITEST_EQUAL("The archetype after removing the entity from both groups; and the original archetype, scenario 2", ArchetypeNoGroups, OriginalArchetype)
654 Возвращает true
```

<a id="sym-955480"></a>

## UE::Mass::Test::ChildOfRelation::MakeRelationType

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 19 · function

```
TNotNull<UScriptStruct * > UE::Mass::Test::ChildOfRelation::MakeRelationType(FName TypeName)
```

AST · строки 19–25

```
21 Объявляет — UScriptStruct* NewStruct = NewObject<UScriptStruct>(UScriptStruct::StaticClass(), FName(*FString::Printf(TEXT("Relation_%s"), *TypeName.ToString())), RF_Public);
22 Вызывает NewStruct->SetSuperStruct(FMassRelation::StaticStruct())
24 Возвращает NewStruct
```

<a id="sym-955481"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBase::BuildHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 45 · prototype

```
void UE::Mass::Test::ChildOfRelation::FChildOfBase::BuildHierarchy()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-955482"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBase::ReparentEntity

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 46 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOfBase::ReparentEntity(const int32 ChildIndex,const int32 ParentIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-955483"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBase::DeleteEntity

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 50 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOfBase::DeleteEntity(const int32 EntityIndex)
```

AST · строки 50–54

```
52 Вызывает EntityManager->DestroyEntity(CreatedEntities[EntityIndex])
53 Возвращает true
```

<a id="sym-955484"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBase::SetUpRelationHandle

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 56 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOfBase::SetUpRelationHandle()
```

AST · строки 56–60

```
58 Записывает в RelationTypeHandle значение EntityManager->GetTypeManager().GetRelationTypeHandle(FMassChildOfRelation::StaticStruct())
59 Вызывает ensure(RelationTypeHandle == UE::Mass::Relations::ChildOfHandle)
```

<a id="sym-955485"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBase::SetUp

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 62 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOfBase::SetUp()
```

AST · строки 62–90

```
64 Вызывает check(StructureType != EStructure::MAX)
65 Выбор ветви — switch (StructureType)
67   Ветка EStructure::String
68     Записывает в NumEntities значение 5
69     Выходит из ближайшего цикла или switch — break;
70   Ветка EStructure::Tree
71     Записывает в NumEntities значение 8
72     Выходит из ближайшего цикла или switch — break;
75 Если (Super::SetUp())
77   Вызывает SetUpRelationHandle()
78   Записывает в RelationManager значение &EntityManager->GetRelationManager()
80   Записывает в Processor значение NewTestProcessor<UMassTestProcessorBase>(EntityManager)
81   Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
82   Вызывает Processor->EntityQuery.AddRequirement<FMassChildOfFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
83   Вызывает Processor->EntityQuery.GroupBy(EntityManager->GetTypeManager().GetRelationTypeChecked(RelationTypeHandle).RegisteredGroupType)
85   Вызывает BuildHierarchy()
87   Возвращает true
89 Возвращает false
```

<a id="sym-955486"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBase::ExecuteTestProcessor

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 92 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOfBase::ExecuteTestProcessor(TArray<int32> & Scratchpad)
```

AST · строки 92–135

```
94 Вызывает Scratchpad.Reset()
95 Вызывает Scratchpad.AddUninitialized(CreatedEntities.Num())
96 Цикл — for (int32 EntityIndex = 0; EntityIndex < CreatedEntities.Num(); ++EntityIndex)
98   Записывает в Scratchpad[EntityIndex] значение -1
101 Вызывает EntityManager->FlushCommands()
103 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [RelationManager = RelationManager, CreatedEntitiesView = MakeArrayView(CreatedEntities), &Scratchpad](FMassExecutionContext& Context) { // @todo should this be the right way to fetch parents? TConstArrayView<FMassChildOfFragment> Parents = Context.GetFragmentView<FMassChildOfFragment>(); if (Parents.Num()) { for (auto EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { // get parent const FMassEntityHandle ParentHandle = Parents[EntityIt].Parent; if (ParentHandle.IsValid()) { const int32 EntityGlobalIndex = CreatedEntitiesView.Find(Context.GetEntity(EntityIt)); const int32 ParentGlobalIndex = CreatedEntitiesView.Find(ParentHandle); check(EntityGlobalIndex != INDEX_NONE && ParentGlobalIndex != INDEX_NONE); Scratchpad[EntityGlobalIndex] = Scratchpad[ParentGlobalIndex] * 10 + EntityGlobalIndex; } } } else { // no-parent for (int32 EntityIndex = 0; EntityIndex < Context.GetNumEntities(); ++EntityIndex) { const int32 EntityGlobalIndex = CreatedEntitiesView.Find(Context.GetEntity(EntityIndex)); check(EntityGlobalIndex != INDEX_NONE); Scratchpad[EntityGlobalIndex] = EntityGlobalIndex; } } }
134 Вызывает Processor->TestExecute(EntityManager)
```

<a id="sym-955487"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBase::ExecuteTestProcessor::__anonf25c442a0102

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 104 · function

```
UE::Mass::Test::ChildOfRelation::FChildOfBase::ExecuteTestProcessor::__anonf25c442a0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 104–132

```
103 Захват лямбды — [RelationManager = RelationManager, CreatedEntitiesView = MakeArrayView(CreatedEntities), &Scratchpad]
106 Объявляет — TConstArrayView<FMassChildOfFragment> Parents = Context.GetFragmentView<FMassChildOfFragment>();
107 Если (Parents.Num())
109   Цикл — for (auto EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
112     Объявляет — const FMassEntityHandle ParentHandle = Parents[EntityIt].Parent;
113     Если (ParentHandle.IsValid())
115       Объявляет — const int32 EntityGlobalIndex = CreatedEntitiesView.Find(Context.GetEntity(EntityIt));
116       Объявляет — const int32 ParentGlobalIndex = CreatedEntitiesView.Find(ParentHandle);
117       Вызывает check(EntityGlobalIndex != INDEX_NONE && ParentGlobalIndex != INDEX_NONE)
118       Записывает в Scratchpad[EntityGlobalIndex] значение Scratchpad[ParentGlobalIndex] * 10 + EntityGlobalIndex
122 Иначе
125   Цикл — for (int32 EntityIndex = 0; EntityIndex < Context.GetNumEntities(); ++EntityIndex)
127     Объявляет — const int32 EntityGlobalIndex = CreatedEntitiesView.Find(Context.GetEntity(EntityIndex));
128     Вызывает check(EntityGlobalIndex != INDEX_NONE)
129     Записывает в Scratchpad[EntityGlobalIndex] значение EntityGlobalIndex
```

<a id="sym-955488"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBase::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 137 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOfBase::InstantTest()
```

AST · строки 137–300

```
139 Объявляет — TArray<int32> Scratchpad;
140 Вызывает ExecuteTestProcessor(Scratchpad)
142 Объявляет — TArray<int32> ExpectedValues;
144 Выбор ветви — switch (StructureType)
146   Ветка EStructure::String
153     Записывает в ExpectedValues значение { 0, 1, 12, 123, 1234 }
154     Выходит из ближайшего цикла или switch — break;
156   Ветка EStructure::Tree
166     Записывает в ExpectedValues значение { 0, 1, 2, 13, 14, 15, 26, 27 }
167     Выходит из ближайшего цикла или switch — break;
169 Вызывает AITEST_TRUE("Processing hierarchy produces expected results", Algo::Compare(Scratchpad, ExpectedValues))
171 Если (bAPISupportsReparenting == false)
174   Возвращает true
178 Вызывает AITEST_TRUE("Reparenting leaf node.", ReparentEntity(CreatedEntities.Num() - 1, 0))
179 Выбор ветви — switch (StructureType)
181   Ветка EStructure::String
188     Записывает в ExpectedValues значение { 0, 1, 12, 123, 4 }
189     Выходит из ближайшего цикла или switch — break;
191   Ветка EStructure::Tree
201     Записывает в ExpectedValues значение { 0, 1, 2, 13, 14, 15, 26, 7 }
202     Выходит из ближайшего цикла или switch — break;
204 Вызывает ExecuteTestProcessor(Scratchpad)
205 Вызывает AITEST_TRUE("Reparenting a leaf produces expected results", Algo::Compare(Scratchpad, ExpectedValues))
207 Вызывает AITEST_TRUE("Reparenting a mid-node to a leaf node.", ReparentEntity(2, 4))
208 Выбор ветви — switch (StructureType)
210   Ветка EStructure::String
217     Записывает в ExpectedValues значение { 0, 1, 42, 423, 4 }
218     Выходит из ближайшего цикла или switch — break;
220   Ветка EStructure::Tree
230     Записывает в ExpectedValues значение { 0, 1, 142, 13, 14, 15, 1426, 7 }
231     Выходит из ближайшего цикла или switch — break;
233 Вызывает ExecuteTestProcessor(Scratchpad)
234 Вызывает AITEST_TRUE("Reparenting a subtree to a leaf produces expected results", Algo::Compare(Scratchpad, ExpectedValues))
236 Вызывает AITEST_TRUE("Deleting a leaf node", DeleteEntity(3))
237 Выбор ветви — switch (StructureType)
239   Ветка EStructure::String
245     Записывает в ExpectedValues значение { 0, 1, 42, -1, 4 }
246     Выходит из ближайшего цикла или switch — break;
248   Ветка EStructure::Tree
257     Записывает в ExpectedValues значение { 0, 1, 142, -1, 14, 15, 1426, 7 }
258     Выходит из ближайшего цикла или switch — break;
260 Вызывает ExecuteTestProcessor(Scratchpad)
261 Вызывает AITEST_TRUE("Delete a leaf node produces expected results", Algo::Compare(Scratchpad, ExpectedValues))
263 Вызывает AITEST_TRUE("Deleting mid-level node", DeleteEntity(4))
264 Выбор ветви — switch (StructureType)
266   Ветка EStructure::String
270     Записывает в ExpectedValues значение { 0, 1, -1, -1, -1 }
271     Выходит из ближайшего цикла или switch — break;
273   Ветка EStructure::Tree
279     Записывает в ExpectedValues значение { 0, 1, -1, -1, -1, 15, -1, 7 }
280     Выходит из ближайшего цикла или switch — break;
282 Вызывает ExecuteTestProcessor(Scratchpad)
283 Вызывает AITEST_TRUE("Delete a mid-level node produces expected results", Algo::Compare(Scratchpad, ExpectedValues))
285 Вызывает AITEST_TRUE("Deleting mid-level node", DeleteEntity(0))
286 Выбор ветви — switch (StructureType)
288   Ветка EStructure::String
289     Записывает в ExpectedValues значение { -1, -1, -1, -1, -1 }
290     Выходит из ближайшего цикла или switch — break;
292   Ветка EStructure::Tree
293     Записывает в ExpectedValues значение { -1, -1, -1, -1, -1, -1, -1, -1 }
294     Выходит из ближайшего цикла или switch — break;
296 Вызывает ExecuteTestProcessor(Scratchpad)
297 Вызывает AITEST_TRUE("Delete a top-level node produces expected results", Algo::Compare(Scratchpad, ExpectedValues))
299 Возвращает true
```

<a id="sym-955489"></a>

## UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_StringHierarchy::FChildOf_IndividualAPI_StringHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 305 · function

```
UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_StringHierarchy::FChildOf_IndividualAPI_StringHierarchy()
```

Выполняет присваивание StructureType из EStructure::String. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в StructureType значение EStructure::String
```

<a id="sym-955490"></a>

## UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_StringHierarchy::BuildHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 310 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_StringHierarchy::BuildHierarchy()
```

AST · строки 310–324

```
312 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, {}, NumEntities, CreatedEntities)
314 Цикл — for (int32 Index = 0; Index < CreatedEntities.Num(); ++Index)
316   Объявляет — FTestFragment_Int& IndexCounterFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(CreatedEntities[Index]);
317   Записывает в IndexCounterFragment.Value значение Index
320 Цикл — for (int32 ChildIndex = 1; ChildIndex < CreatedEntities.Num(); ++ChildIndex)
322   Вызывает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[ChildIndex], CreatedEntities[ChildIndex - 1])
```

<a id="sym-955491"></a>

## UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_StringHierarchy::ReparentEntity

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 326 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_StringHierarchy::ReparentEntity(const int32 ChildIndex,const int32 ParentIndex)
```

AST · строки 326–329

```
328 Возвращает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[ChildIndex], CreatedEntities[ParentIndex]).IsValid()
```

<a id="sym-955492"></a>

## UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_TreeHierarchy::FChildOf_IndividualAPI_TreeHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 335 · function

```
UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_TreeHierarchy::FChildOf_IndividualAPI_TreeHierarchy()
```

Выполняет присваивание StructureType из EStructure::Tree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в StructureType значение EStructure::Tree
```

<a id="sym-955493"></a>

## UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_TreeHierarchy::BuildHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 340 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_TreeHierarchy::BuildHierarchy()
```

AST · строки 340–364

```
342 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, {}, NumEntities, CreatedEntities)
344 Цикл — for (int32 Index = 0; Index < CreatedEntities.Num(); ++Index)
346   Объявляет — FTestFragment_Int& IndexCounterFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(CreatedEntities[Index]);
347   Записывает в IndexCounterFragment.Value значение Index
351 Вызывает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[1], CreatedEntities[0])
353 Вызывает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[2], CreatedEntities[0])
355 Вызывает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[3], CreatedEntities[1])
357 Вызывает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[4], CreatedEntities[1])
359 Вызывает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[5], CreatedEntities[1])
361 Вызывает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[6], CreatedEntities[2])
363 Вызывает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[7], CreatedEntities[2])
```

<a id="sym-955494"></a>

## UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_TreeHierarchy::ReparentEntity

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 366 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOf_IndividualAPI_TreeHierarchy::ReparentEntity(const int32 ChildIndex,const int32 ParentIndex)
```

AST · строки 366–369

```
368 Возвращает RelationManager->CreateRelationInstance(RelationTypeHandle, CreatedEntities[ChildIndex], CreatedEntities[ParentIndex]).IsValid()
```

<a id="sym-955495"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfEntityBuilder_StringHierarchy::FChildOfEntityBuilder_StringHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 375 · function

```
UE::Mass::Test::ChildOfRelation::FChildOfEntityBuilder_StringHierarchy::FChildOfEntityBuilder_StringHierarchy()
```

AST · строки 375–379

```
377 Записывает в StructureType значение EStructure::String
378 Записывает в bAPISupportsReparenting значение false
```

<a id="sym-955496"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfEntityBuilder_StringHierarchy::BuildHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 381 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOfEntityBuilder_StringHierarchy::BuildHierarchy()
```

AST · строки 381–394

```
383 Объявляет — FEntityBuilder Builder = EntityManager->MakeEntityBuilder();
385 Объявляет — FTestFragment_Int& IndexCounterFragment = Builder.Add_GetRef<FTestFragment_Int>(CreatedEntities.Num());
386 Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
388 Цикл — for (int32 ChildIndex = 0; ChildIndex < 4; ++ChildIndex)
390   Вызывает Builder.AddRelation(RelationTypeHandle, CreatedEntities.Last())
391   Записывает в IndexCounterFragment.Value значение CreatedEntities.Num()
392   Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
```

<a id="sym-955497"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfEntityBuilder_TreeHierarchy::FChildOfEntityBuilder_TreeHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 400 · function

```
UE::Mass::Test::ChildOfRelation::FChildOfEntityBuilder_TreeHierarchy::FChildOfEntityBuilder_TreeHierarchy()
```

AST · строки 400–404

```
402 Записывает в StructureType значение EStructure::Tree
403 Записывает в bAPISupportsReparenting значение false
```

<a id="sym-955498"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfEntityBuilder_TreeHierarchy::BuildHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 406 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOfEntityBuilder_TreeHierarchy::BuildHierarchy()
```

AST · строки 406–440

```
408 Объявляет — FEntityBuilder Builder = EntityManager->MakeEntityBuilder();
410 Объявляет — FTestFragment_Int& IndexCounterFragment = Builder.Add_GetRef<FTestFragment_Int>(CreatedEntities.Num());
412 Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
414 Вызывает Builder.AddRelation(RelationTypeHandle, CreatedEntities.Last())
416 Записывает в IndexCounterFragment.Value значение CreatedEntities.Num()
417 Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
419 Записывает в IndexCounterFragment.Value значение CreatedEntities.Num()
420 Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
422 Вызывает Builder.AddRelation(RelationTypeHandle, CreatedEntities[1])
424 Записывает в IndexCounterFragment.Value значение CreatedEntities.Num()
425 Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
427 Записывает в IndexCounterFragment.Value значение CreatedEntities.Num()
428 Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
430 Записывает в IndexCounterFragment.Value значение CreatedEntities.Num()
431 Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
433 Вызывает Builder.AddRelation(RelationTypeHandle, CreatedEntities[2])
435 Записывает в IndexCounterFragment.Value значение CreatedEntities.Num()
436 Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
438 Записывает в IndexCounterFragment.Value значение CreatedEntities.Num()
439 Вызывает CreatedEntities.Add(Builder.CommitAndReprepare())
```

<a id="sym-955499"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBatchAPI_Tree::FChildOfBatchAPI_Tree

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 446 · function

```
UE::Mass::Test::ChildOfRelation::FChildOfBatchAPI_Tree::FChildOfBatchAPI_Tree()
```

Выполняет присваивание StructureType из EStructure::Tree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 446–449

```
448 Записывает в StructureType значение EStructure::Tree
```

<a id="sym-955500"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBatchAPI_Tree::BuildHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 451 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOfBatchAPI_Tree::BuildHierarchy()
```

AST · строки 451–471

```
453 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, {}, NumEntities, CreatedEntities)
455 Цикл — for (int32 Index = 0; Index < CreatedEntities.Num(); ++Index)
457   Объявляет — FTestFragment_Int& IndexCounterFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(CreatedEntities[Index]);
458   Записывает в IndexCounterFragment.Value значение Index
462 Вызывает EntityManager->BatchCreateRelations(RelationTypeHandle, MakeArrayView(&CreatedEntities[1], 1), MakeArrayView(&CreatedEntities[0], 1))
463 Вызывает EntityManager->BatchCreateRelations(RelationTypeHandle, MakeArrayView(&CreatedEntities[2], 1), MakeArrayView(&CreatedEntities[0], 1))
465 Вызывает EntityManager->BatchCreateRelations(RelationTypeHandle, MakeArrayView(&CreatedEntities[3], 1), MakeArrayView(&CreatedEntities[1], 1))
466 Вызывает EntityManager->BatchCreateRelations(RelationTypeHandle, MakeArrayView(&CreatedEntities[4], 1), MakeArrayView(&CreatedEntities[1], 1))
467 Вызывает EntityManager->BatchCreateRelations(RelationTypeHandle, MakeArrayView(&CreatedEntities[5], 1), MakeArrayView(&CreatedEntities[1], 1))
469 Вызывает EntityManager->BatchCreateRelations(RelationTypeHandle, MakeArrayView(&CreatedEntities[6], 1), MakeArrayView(&CreatedEntities[2], 1))
470 Вызывает EntityManager->BatchCreateRelations(RelationTypeHandle, MakeArrayView(&CreatedEntities[7], 1), MakeArrayView(&CreatedEntities[2], 1))
```

<a id="sym-955501"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBatchAPI_Tree::ReparentEntity

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 473 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOfBatchAPI_Tree::ReparentEntity(const int32 ChildIndex,const int32 ParentIndex)
```

AST · строки 473–476

```
475 Возвращает EntityManager->BatchCreateRelations(RelationTypeHandle, MakeArrayView(&CreatedEntities[ChildIndex], 1), MakeArrayView(&CreatedEntities[ParentIndex], 1))
```

<a id="sym-955502"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfCommands_StringHierarchy::FChildOfCommands_StringHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 482 · function

```
UE::Mass::Test::ChildOfRelation::FChildOfCommands_StringHierarchy::FChildOfCommands_StringHierarchy()
```

Выполняет присваивание StructureType из EStructure::String. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 482–485

```
484 Записывает в StructureType значение EStructure::String
```

<a id="sym-955503"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfCommands_StringHierarchy::BuildHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 487 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOfCommands_StringHierarchy::BuildHierarchy()
```

AST · строки 487–503

```
489 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, {}, NumEntities, CreatedEntities)
491 Цикл — for (int32 Index = 0; Index < CreatedEntities.Num(); ++Index)
493   Объявляет — FTestFragment_Int& IndexCounterFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(CreatedEntities[Index]);
494   Записывает в IndexCounterFragment.Value значение Index
495   Если (Index > 0)
498     Вызывает EntityManager->Defer().PushCommand<FMassCommandMakeRelation<FMassChildOfRelation>>(CreatedEntities[Index], CreatedEntities[Index-1])
502 Вызывает EntityManager->FlushCommands()
```

<a id="sym-955504"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfCommands_StringHierarchy::ReparentEntity

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 505 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOfCommands_StringHierarchy::ReparentEntity(const int32 ChildIndex,const int32 ParentIndex)
```

AST · строки 505–509

```
507 Вызывает EntityManager->Defer().PushCommand<FMassCommandMakeRelation<FMassChildOfRelation>>(CreatedEntities[ChildIndex], CreatedEntities[ParentIndex])
508 Возвращает true
```

<a id="sym-955505"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfCommands_StringHierarchy::DeleteEntity

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 511 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOfCommands_StringHierarchy::DeleteEntity(const int32 EntityIndex)
```

AST · строки 511–515

```
513 Вызывает EntityManager->Defer().DestroyEntity(CreatedEntities[EntityIndex])
514 Возвращает true
```

<a id="sym-955506"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfCommands_TreeHierarchy::FChildOfCommands_TreeHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 521 · function

```
UE::Mass::Test::ChildOfRelation::FChildOfCommands_TreeHierarchy::FChildOfCommands_TreeHierarchy()
```

Выполняет присваивание StructureType из EStructure::Tree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 521–524

```
523 Записывает в StructureType значение EStructure::Tree
```

<a id="sym-955507"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfCommands_TreeHierarchy::BuildHierarchy

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 526 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOfCommands_TreeHierarchy::BuildHierarchy()
```

AST · строки 526–544

```
528 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, {}, NumEntities, CreatedEntities)
530 Цикл — for (int32 Index = 0; Index < CreatedEntities.Num(); ++Index)
532   Объявляет — FTestFragment_Int& IndexCounterFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(CreatedEntities[Index]);
533   Записывает в IndexCounterFragment.Value значение Index
537 Вызывает EntityManager->Defer().PushCommand<FMassCommandMakeRelation<FMassChildOfRelation>>(MakeArrayView(&CreatedEntities[1], 2), MakeArrayView(&CreatedEntities[0], 1))
539 Вызывает EntityManager->Defer().PushCommand<FMassCommandMakeRelation<FMassChildOfRelation>>(MakeArrayView(&CreatedEntities[3], 3), MakeArrayView(&CreatedEntities[1], 1))
541 Вызывает EntityManager->Defer().PushCommand<FMassCommandMakeRelation<FMassChildOfRelation>>(MakeArrayView(&CreatedEntities[6], 2), MakeArrayView(&CreatedEntities[2], 1))
543 Вызывает EntityManager->FlushCommands()
```

<a id="sym-955508"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfCommands_TreeHierarchy::ReparentEntity

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 546 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOfCommands_TreeHierarchy::ReparentEntity(const int32 ChildIndex,const int32 ParentIndex)
```

AST · строки 546–551

```
548 Вызывает EntityManager->Defer().PushCommand<FMassCommandMakeRelation<FMassChildOfRelation>>(CreatedEntities[ChildIndex], CreatedEntities[ParentIndex])
549 Вызывает EntityManager->FlushCommands()
550 Возвращает true
```

<a id="sym-955509"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfCommands_TreeHierarchy::DeleteEntity

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 553 · function

```
bool UE::Mass::Test::ChildOfRelation::FChildOfCommands_TreeHierarchy::DeleteEntity(const int32 EntityIndex)
```

AST · строки 553–557

```
555 Вызывает EntityManager->Defer().DestroyEntity(CreatedEntities[EntityIndex])
556 Возвращает true
```

<a id="sym-955510"></a>

## UE::Mass::Test::ChildOfRelation::FChildOfBatchAPI_Tree_NoMapping::SetUpRelationHandle

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 563 · function

```
void UE::Mass::Test::ChildOfRelation::FChildOfBatchAPI_Tree_NoMapping::SetUpRelationHandle()
```

AST · строки 563–571

```
565 Объявляет — UScriptStruct* MaplessRelationType = MakeRelationType("ChildOfNoMapping");
566 Объявляет — FRelationTypeTraits RelationTraits(EntityManager->GetTypeManager().GetRelationTypeChecked(UE::Mass::Relations::ChildOfHandle), MaplessRelationType);
567 Записывает в RelationTraits.RoleTraits[static_cast<uint8>(ERelationRole::Subject)].RequiresExternalMapping значение EExternalMappingRequired::No
569 Вызывает CA_ASSUME(MaplessRelationType)
570 Записывает в RelationTypeHandle значение EntityManager->GetTypeManager().RegisterType(MoveTemp(RelationTraits))
```

<a id="sym-955511"></a>

## UE::Mass::Test::ChildOfRelation::FSetChildAsParent::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChildOfRelationTest.cpp, строка 579 · function

```
bool UE::Mass::Test::ChildOfRelation::FSetChildAsParent::InstantTest()
```

AST · строки 579–602

```
581 Объявляет — FTypeHandle RelationTypeHandle = EntityManager->GetTypeManager().GetRelationTypeHandle(FMassChildOfRelation::StaticStruct());
583 Объявляет — TArray<FMassEntityHandle> CreatedEntities;
584 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, {}, 2, CreatedEntities)
586 Объявляет — UE::Mass::FRelationManager& RelationManager = EntityManager->GetRelationManager();
587 Вызывает RelationManager.CreateRelationInstance(RelationTypeHandle, CreatedEntities[0], CreatedEntities[1])
588 Вызывает EntityManager->FlushCommands()
591 Вызывает RelationManager.CreateRelationInstance(RelationTypeHandle, CreatedEntities[1], CreatedEntities[0])
592 Вызывает EntityManager->FlushCommands()
594 Объявляет — TArray<FMassEntityHandle> ParentSubjects = RelationManager.GetRelationSubjects(RelationTypeHandle, CreatedEntities[0]);
595 Объявляет — TArray<FMassEntityHandle> ParentObjects = RelationManager.GetRelationSubjects(RelationTypeHandle, CreatedEntities[0]);
596 Объявляет — TArray<FMassEntityHandle> ChildSubjects = RelationManager.GetRelationSubjects(RelationTypeHandle, CreatedEntities[1]);
597 Объявляет — TArray<FMassEntityHandle> ChildObjects = RelationManager.GetRelationSubjects(RelationTypeHandle, CreatedEntities[1]);
601 Возвращает true
```

<a id="sym-955512"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollectionTestBase::SetUp

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 27 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollectionTestBase::SetUp()
```

AST · строки 27–34

```
29 Вызывает FEntityTestBase::SetUp()
31 Объявляет — const int32 Count = 100;
32 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, Count, Entities)
33 Возвращает true
```

<a id="sym-955513"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollectionTestBase::TearDown

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 36 · function

```
void FMassArchetypeEntityCollectionTest::FArchetypeEntityCollectionTestBase::TearDown()
```

AST · строки 36–40

```
38 Вызывает Entities.Reset()
39 Вызывает FEntityTestBase::TearDown()
```

<a id="sym-955514"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateBasic::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 45 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateBasic::InstantTest()
```

AST · строки 45–81

```
47 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet;
50 Вызывает EntitiesSubSet.Add(Entities[99])
51 Вызывает EntitiesSubSet.Add(Entities[97])
52 Вызывает EntitiesSubSet.Add(Entities[98])
55 Вызывает EntitiesSubSet.Add(Entities[20])
56 Вызывает EntitiesSubSet.Add(Entities[22])
57 Вызывает EntitiesSubSet.Add(Entities[21])
60 Вызывает EntitiesSubSet.Add(Entities[18])
63 Вызывает EntitiesSubSet.Add(Entities[10])
64 Вызывает EntitiesSubSet.Add(Entities[13])
65 Вызывает EntitiesSubSet.Add(Entities[11])
66 Вызывает EntitiesSubSet.Add(Entities[12])
68 Объявляет — FMassArchetypeEntityCollection EntityCollection(FloatsArchetype, EntitiesSubSet, FMassArchetypeEntityCollection::NoDuplicates);
69 Объявляет — FMassArchetypeEntityCollection::FConstEntityRangeArrayView Ranges = EntityCollection.GetRanges();
70 Вызывает AITEST_EQUAL("The predicted sub-chunk count should match", Ranges.Num(), 4)
71 Вызывает AITEST_EQUAL("The [10-13] chunk should be first and start at 10", Ranges[0].SubchunkStart, 10)
72 Вызывает AITEST_EQUAL("The [10-13] chunk should be first and have a length of 4", Ranges[0].Length, 4)
73 Вызывает AITEST_EQUAL("The [18] chunk should be second and start at 18", Ranges[1].SubchunkStart, 18)
74 Вызывает AITEST_EQUAL("The [18] chunk should be second and have a length of 1", Ranges[1].Length, 1)
75 Вызывает AITEST_EQUAL("The [20-22] chunk should be third and start at 20", Ranges[2].SubchunkStart, 20)
76 Вызывает AITEST_EQUAL("The [20-22] chunk should be third and have a length of 3", Ranges[2].Length, 3)
77 Вызывает AITEST_EQUAL("The [97-99] chunk should be third and start at 97", Ranges[3].SubchunkStart, 97)
78 Вызывает AITEST_EQUAL("The [97-99] chunk should be third and have a length of 3", Ranges[3].Length, 3)
80 Возвращает true
```

<a id="sym-955515"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateOrderInvariant::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 87 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateOrderInvariant::InstantTest()
```

AST · строки 87–106

```
89 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet(&Entities[10], 30);
90 Вызывает EntitiesSubSet.RemoveAt(10, EAllowShrinking::No)
92 Объявляет — FMassArchetypeEntityCollection CollectionFromOrdered(FloatsArchetype, EntitiesSubSet, FMassArchetypeEntityCollection::NoDuplicates);
94 Объявляет — FRandomStream Rand(0);
95 Вызывает ShuffleDataWithRandomStream(Rand, EntitiesSubSet)
97 Объявляет — FMassArchetypeEntityCollection CollectionFromRandom(FloatsArchetype, EntitiesSubSet, FMassArchetypeEntityCollection::NoDuplicates);
99 Вызывает AITEST_TRUE("The resulting chunk collection should be the same regardless of the order of input entities", CollectionFromOrdered.IsSame(CollectionFromRandom))
102 Объявляет — FMassArchetypeEntityCollection::FConstEntityRangeArrayView Ranges = CollectionFromOrdered.GetRanges();
103 Вызывает AITEST_EQUAL("The result should contain two chunks", Ranges.Num(), 2)
105 Возвращает true
```

<a id="sym-955516"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateCrossChunk::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 112 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateCrossChunk::InstantTest()
```

AST · строки 112–137

```
114 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
115   Объявляет — TArray<FMassEntityHandle> Entities;
116   Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsArchetype);
118   Объявляет — const int32 SpillOver = 10;
119   Объявляет — const int32 Count = EntitiesPerChunk + SpillOver;
120   Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, Count, Entities)
122   Объявляет — TArray<FMassEntityHandle> EntitiesSubCollection;
123   Вызывает EntitiesSubCollection.Add(Entities[EntitiesPerChunk])
124   Цикл — for (int i = 1; i < SpillOver; ++i)
126     Вызывает EntitiesSubCollection.Add(Entities[EntitiesPerChunk + i])
127     Вызывает EntitiesSubCollection.Add(Entities[EntitiesPerChunk - i])
130   Объявляет — FMassArchetypeEntityCollection EntityCollection(FloatsArchetype, EntitiesSubCollection, FMassArchetypeEntityCollection::NoDuplicates);
131   Объявляет — FMassArchetypeEntityCollection::FConstEntityRangeArrayView Ranges = EntityCollection.GetRanges();
132   Вызывает AITEST_EQUAL("The given continuous range should get split in two", Ranges.Num(), 2)
133   Вызывает AITEST_EQUAL("The part in first archetype\'s chunk should contain 9 elements", Ranges[0].Length, 9)
134   Вызывает AITEST_EQUAL("The part in second archetype\'s chunk should contain 10 elements", Ranges[1].Length, 10)
136 Возвращает true
```

<a id="sym-955517"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateWithDuplicatesTrivial::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 143 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateWithDuplicatesTrivial::InstantTest()
```

AST · строки 143–155

```
145 Объявляет — TArray<FMassEntityHandle> EntitiesWithDuplicates;
146 Вызывает EntitiesWithDuplicates.Add(Entities[2])
147 Вызывает EntitiesWithDuplicates.Add(Entities[2])
149 Объявляет — FMassArchetypeEntityCollection EntityCollection(FloatsArchetype, EntitiesWithDuplicates, FMassArchetypeEntityCollection::FoldDuplicates);
150 Объявляет — FMassArchetypeEntityCollection::FConstEntityRangeArrayView Ranges = EntityCollection.GetRanges();
151 Вызывает AITEST_EQUAL("The result should have a single subchunk", Ranges.Num(), 1)
152 Вызывает AITEST_EQUAL("The resulting subchunk should be of length 1", Ranges[0].Length, 1)
154 Возвращает true
```

<a id="sym-955518"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateWithDuplicates::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 161 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateWithDuplicates::InstantTest()
```

AST · строки 161–177

```
163 Объявляет — TArray<FMassEntityHandle> EntitiesWithDuplicates;
164 Вызывает EntitiesWithDuplicates.Add(Entities[0])
165 Вызывает EntitiesWithDuplicates.Add(Entities[0])
166 Вызывает EntitiesWithDuplicates.Add(Entities[0])
167 Вызывает EntitiesWithDuplicates.Add(Entities[1])
168 Вызывает EntitiesWithDuplicates.Add(Entities[2])
169 Вызывает EntitiesWithDuplicates.Add(Entities[2])
171 Объявляет — FMassArchetypeEntityCollection EntityCollection(FloatsArchetype, EntitiesWithDuplicates, FMassArchetypeEntityCollection::FoldDuplicates);
172 Объявляет — FMassArchetypeEntityCollection::FConstEntityRangeArrayView Ranges = EntityCollection.GetRanges();
173 Вызывает AITEST_EQUAL("The result should have a single subchunk", Ranges.Num(), 1)
174 Вызывает AITEST_EQUAL("The resulting subchunk should be of length 3", Ranges[0].Length, 3)
176 Возвращает true
```

<a id="sym-955519"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateWithInvalidDuplicates::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 183 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateWithInvalidDuplicates::InstantTest()
```

AST · строки 183–221

```
186 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet;
188 Вызывает EntitiesSubSet.Add(FMassEntityHandle())
189 Вызывает EntitiesSubSet.Add(Entities[0])
190 Вызывает EntitiesSubSet.Add(Entities[0])
191 Вызывает EntitiesSubSet.Add(FMassEntityHandle())
193 Объявляет — FMassArchetypeEntityCollection Collection(FloatsArchetype, EntitiesSubSet, FMassArchetypeEntityCollection::FoldDuplicates);
196 Вызывает AITEST_EQUAL(TEXT("We expect only a single resulting range"), Collection.GetRanges().Num(), 1)
197 Вызывает AITEST_EQUAL(TEXT("We expect only a single entity in the resulting range"), Collection.GetRanges()[0].SubchunkStart, 0)
198 Вызывает AITEST_EQUAL(TEXT("We expect only a single entity in the resulting range"), Collection.GetRanges()[0].Length, 1)
202 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet;
204 Вызывает EntitiesSubSet.Add(Entities[4])
205 Вызывает EntitiesSubSet.Add(FMassEntityHandle())
206 Вызывает EntitiesSubSet.Add(FMassEntityHandle())
207 Вызывает EntitiesSubSet.Add(Entities[3])
208 Вызывает EntitiesSubSet.Add(FMassEntityHandle())
209 Вызывает EntitiesSubSet.Add(Entities[1])
211 Объявляет — FMassArchetypeEntityCollection Collection(FloatsArchetype, EntitiesSubSet, FMassArchetypeEntityCollection::FoldDuplicates);
214 Вызывает AITEST_EQUAL(TEXT("We expect two resulting range"), Collection.GetRanges().Num(), 2)
215 Вызывает AITEST_EQUAL(TEXT("We expect the first range to consist of a single entity"), Collection.GetRanges()[0].Length, 1)
216 Вызывает AITEST_EQUAL(TEXT("We expect the second range to consist of a two entities"), Collection.GetRanges()[1].Length, 2)
220 Возвращает true
```

<a id="sym-955520"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateWithInvalidDuplicatesWithPayload::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 227 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_CreateWithInvalidDuplicatesWithPayload::InstantTest()
```

AST · строки 227–259

```
229 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet;
230 Объявляет — TArray<FTestFragment_Int> Payload;
232 Вызывает EntitiesSubSet.Add(FMassEntityHandle())
233 Вызывает Payload.Add(FTestFragment_Int(int32(2)))
235 Вызывает EntitiesSubSet.Add(Entities[0])
236 Вызывает Payload.Add(FTestFragment_Int(int32(0)))
238 Вызывает EntitiesSubSet.Add(Entities[0])
239 Вызывает Payload.Add(FTestFragment_Int(int32(1)))
241 Вызывает EntitiesSubSet.Add(FMassEntityHandle())
242 Вызывает Payload.Add(FTestFragment_Int(int32(3)))
245 Объявляет — FStructArrayView PaloadView(Payload);
246 Объявляет — TArray<FMassArchetypeEntityCollectionWithPayload> Result;
248 Вызывает MASS_SCOPED_ENSURE_TEST("Invalid entity handle passed in", 2)
249 Вызывает FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(*EntityManager, EntitiesSubSet, FMassArchetypeEntityCollection::FoldDuplicates , FMassGenericPayloadView(MakeArrayView(&PaloadView, 1)), Result)
253 Вызывает AITEST_EQUAL(TEXT("We expect only a single result"), Result.Num(), 1)
254 Вызывает AITEST_EQUAL(TEXT("We expect only a single resulting range"), Result[0].GetEntityCollection().GetRanges().Num(), 1)
255 Вызывает AITEST_EQUAL(TEXT("We expect only a single entity in the resulting range"), Result[0].GetEntityCollection().GetRanges()[0].SubchunkStart, 0)
256 Вызывает AITEST_EQUAL(TEXT("We expect only a single entity in the resulting range"), Result[0].GetEntityCollection().GetRanges()[0].Length, 1)
258 Возвращает true
```

<a id="sym-955521"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_WithPayloadBase::SetUp

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 266 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_WithPayloadBase::SetUp()
```

AST · строки 266–274

```
269 Вызывает FEntityTestBase::SetUp()
271 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsArchetype);
272 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, EntitiesPerChunk * 2, Entities)
273 Возвращает true
```

<a id="sym-955522"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_TrivialDuplicatesWithPayload::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 279 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_TrivialDuplicatesWithPayload::InstantTest()
```

AST · строки 279–303

```
281 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsArchetype);
282 Объявляет — const int32 TotalCount = Entities.Num();
283 Объявляет — const int32 SubSetCount = int(0.6 * Entities.Num());
284 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet;
285 Объявляет — TArray<FTestFragment_Int> Payload;
287 Вызывает EntitiesSubSet.Add(Entities[EntitiesPerChunk + 20])
288 Вызывает Payload.Add(FTestFragment_Int(int32(0)))
289 Вызывает EntitiesSubSet.Add(Entities[EntitiesPerChunk + 20])
290 Вызывает Payload.Add(FTestFragment_Int(int32(1)))
293 Объявляет — FStructArrayView PaloadView(Payload);
294 Объявляет — TArray<FMassArchetypeEntityCollectionWithPayload> Result;
295 Вызывает FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(*EntityManager, EntitiesSubSet, FMassArchetypeEntityCollection::FoldDuplicates , FMassGenericPayloadView(MakeArrayView(&PaloadView, 1)), Result)
298 Вызывает AITEST_EQUAL(TEXT("We expect only a single result"), Result.Num(), 1)
299 Вызывает AITEST_EQUAL(TEXT("We expect only a single resulting range"), Result[0].GetEntityCollection().GetRanges().Num(), 1)
300 Вызывает AITEST_EQUAL(TEXT("We expect only a single entity in the resulting range"), Result[0].GetEntityCollection().GetRanges()[0].Length, 1)
302 Возвращает true
```

<a id="sym-955523"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_MultiDuplicatesWithPayload::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 310 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_MultiDuplicatesWithPayload::InstantTest()
```

AST · строки 310–346

```
312 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsArchetype);
313 Объявляет — const int32 TotalCount = Entities.Num();
314 Объявляет — const int32 SubSetCount = int(0.6 * Entities.Num());
315 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet;
316 Объявляет — TArray<FTestFragment_Int> Payload;
318 Объявляет — constexpr int32 NumUniques = 3;
319 Объявляет — constexpr int32 NumDuplicatesEach = 4;
320 Объявляет — int32 FragmentValue = 0;
321 Цикл — for (int32 Iteration = 0; Iteration < NumDuplicatesEach; ++Iteration, ++FragmentValue)
323   Цикл — for (int32 Unique = 0; Unique < NumUniques; ++Unique)
325     Вызывает EntitiesSubSet.Add(Entities[EntitiesPerChunk + 20 + Unique])
326     Вызывает Payload.Add(FTestFragment_Int(Unique))
331 Объявляет — FStructArrayView PaloadView(Payload);
332 Объявляет — TArray<FMassArchetypeEntityCollectionWithPayload> Result;
333 Вызывает FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(*EntityManager, EntitiesSubSet, FMassArchetypeEntityCollection::FoldDuplicates , FMassGenericPayloadView(MakeArrayView(&PaloadView, 1)), Result)
336 Вызывает AITEST_EQUAL(TEXT("We expect only a single result"), Result.Num(), 1)
337 Вызывает AITEST_EQUAL(TEXT("We expect only a single resulting range"), Result[0].GetEntityCollection().GetRanges().Num(), 1)
338 Вызывает AITEST_EQUAL(TEXT("We expect exatly NumUniques entities in the resulting range"), Result[0].GetEntityCollection().GetRanges()[0].Length, NumUniques)
339 Объявляет — const FMassGenericPayloadViewSlice& PayloadSlice = Result[0].GetPayload();
340 Цикл — for (int32 Unique = 0; Unique < NumUniques; ++Unique)
342   Вызывает AITEST_EQUAL("The surviving payload value should match the expected", PayloadSlice[0].GetAt<FTestFragment_Int>(Unique).Value, Unique)
345 Возвращает true
```

<a id="sym-955524"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_WithPayload::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 352 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_WithPayload::InstantTest()
```

AST · строки 352–390

```
354 Объявляет — const int32 TotalCount = Entities.Num();
355 Объявляет — const int32 SubSetCount = int(0.6 * Entities.Num());
356 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet;
357 Объявляет — TArray<FTestFragment_Int> Payload;
359 Объявляет — TArray<int32> Indices;
360 Вызывает Indices.AddUninitialized(TotalCount)
361 Цикл — for (int32 i = 0; i < Indices.Num(); ++i)
363   Записывает в Indices[i] значение i
366 Вызывает FMath::SRandInit(TotalCount)
367 Вызывает Algo::RandomShuffle(Indices)
368 Вызывает Indices.SetNum(SubSetCount)
370 Перебор — for (int32 i : Indices)
372   Вызывает EntitiesSubSet.Add(Entities[i])
373   Вызывает Payload.Add(FTestFragment_Int(i))
377 Объявляет — FStructArrayView PaloadView(Payload);
378 Объявляет — TArray<FMassArchetypeEntityCollectionWithPayload> Result;
379 Вызывает FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(*EntityManager, EntitiesSubSet, FMassArchetypeEntityCollection::FoldDuplicates , FMassGenericPayloadView(MakeArrayView(&PaloadView, 1)), Result)
384 Цикл — for (int i = 1; i < Payload.Num(); ++i)
386   Вызывает AITEST_TRUE("Items in Payload should be arranged in an ascending manner", Payload[i].Value >= Payload[i-1].Value)
389 Возвращает true
```

<a id="sym-955525"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_Destroy::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 396 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_Destroy::InstantTest()
```

AST · строки 396–418

```
398 Вызывает CA_ASSUME(EntityManager)
399 Объявляет — const FMassArchetypeHandle SourceArchetype = FloatsArchetype;
400 Объявляет — const int32 EntitiesPerChunk = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntitiesPerChunk();
401 Объявляет — const int32 NumChunks = 3;
402 Объявляет — const int32 EntityCount = NumChunks * EntitiesPerChunk;
403 Объявляет — TArray<FMassEntityHandle> Entities;
404 Вызывает EntityManager->BatchCreateEntities(SourceArchetype, {}, EntityCount, Entities)
406 Вызывает AITEST_EQUAL("Entity creation generated expected number of entities", EntityCount, FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntities())
408 Объявляет — FMassEntityQuery Query(EntityManager);
409 Вызывает Query.CacheArchetypes()
410 Объявляет — FMassArchetypeEntityCollection Collection(SourceArchetype);
411 Вызывает AITEST_EQUAL("Created collection has expected number of ranges (matching number of chunks created" , Collection.GetRanges().Num(), NumChunks)
414 Вызывает EntityManager->BatchDestroyEntityChunks(Collection)
415 Вызывает AITEST_EQUAL("Entity destruction destroyed all entities", FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntities(), 0)
417 Возвращает true
```

<a id="sym-955526"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_Execute::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 424 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_Execute::InstantTest()
```

AST · строки 424–452

```
426 Вызывает CA_ASSUME(EntityManager)
427 Объявляет — const FMassArchetypeHandle SourceArchetype = FloatsArchetype;
428 Объявляет — const int32 EntitiesPerChunk = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntitiesPerChunk();
429 Объявляет — const int32 NumChunks = 3;
430 Объявляет — const int32 EntityCount = NumChunks * EntitiesPerChunk;
431 Объявляет — TArray<FMassEntityHandle> Entities;
432 Вызывает EntityManager->BatchCreateEntities(SourceArchetype, {}, EntityCount, Entities)
433 Объявляет — FMassArchetypeEntityCollection Collection(SourceArchetype);
435 Вызывает AITEST_EQUAL("Entity creation generated expected number of entities", EntityCount, FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntities())
437 Объявляет — int32 ProcessedEntitiesCount = 0;
438 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
439 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&ProcessedEntitiesCount](FMassExecutionContext& Context) { ProcessedEntitiesCount += Context.GetNumEntities(); }
443 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
445 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*DeltaSeconds=*/0.f);
446 Вызывает UE::Mass::Executor::RunProcessorsView(MakeArrayView((UMassProcessor**)&Processor, 1), ProcessingContext, MakeConstArrayView(&Collection, 1))
448 Вызывает AITEST_EQUAL("Number of entities processed matches expectations" , ProcessedEntitiesCount, EntityCount)
451 Возвращает true
```

<a id="sym-955527"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_Execute::InstantTest::__anone234dbf80102

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 440 · function

```
FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_Execute::InstantTest::__anone234dbf80102(FMassExecutionContext& Context)
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [&ProcessedEntitiesCount]
441 Обновляет ProcessedEntitiesCount операцией += с Context.GetNumEntities()
```

<a id="sym-955528"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_BatchMove::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 458 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_BatchMove::InstantTest()
```

AST · строки 458–484

```
460 Вызывает CA_ASSUME(EntityManager)
461 Объявляет — const FMassArchetypeHandle SourceArchetype = FloatsArchetype;
462 Объявляет — const int32 EntitiesPerChunk = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntitiesPerChunk();
463 Объявляет — const int32 NumChunks = 3;
464 Объявляет — const int32 EntityCount = NumChunks * EntitiesPerChunk;
465 Объявляет — TArray<FMassEntityHandle> Entities;
466 Вызывает EntityManager->BatchCreateEntities(SourceArchetype, {}, EntityCount, Entities)
467 Объявляет — FMassArchetypeEntityCollection Collection(SourceArchetype);
469 Объявляет — const UScriptStruct* AddedTag = FTestTag_A::StaticStruct();
471 Вызывает AITEST_EQUAL("Entity creation generated expected number of entities", EntityCount, FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntities())
472 Вызывает check(EntityCount == Entities.Num())
474 Вызывает EntityManager->BatchChangeTagsForEntities(MakeArrayView(&Collection, 1), FMassTagBitSet(AddedTag), {})
476 Объявляет — const FMassArchetypeHandle NewArchetype = EntityManager->GetArchetypeForEntity(Entities[0]);
477 Вызывает AITEST_NOT_EQUAL("Entities have changed their host archetype", NewArchetype, SourceArchetype)
479 Объявляет — const FMassArchetypeHandle ExpectedArchetype = EntityManager->CreateArchetype(SourceArchetype, MakeArrayView(&AddedTag, 1));
480 Вызывает AITEST_EQUAL("The new archetype matches expectations", NewArchetype, ExpectedArchetype)
481 Вызывает AITEST_EQUAL("All the entities have been moved to the expected archetype", EntityManager->DebugGetArchetypeEntitiesCount(NewArchetype), EntityCount)
483 Возвращает true
```

<a id="sym-955529"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_BatchSetFragmentValues::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 490 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ZeroLength_BatchSetFragmentValues::InstantTest()
```

AST · строки 490–516

```
492 Вызывает CA_ASSUME(EntityManager)
493 Объявляет — const FMassArchetypeHandle SourceArchetype = FloatsArchetype;
494 Объявляет — const int32 EntitiesPerChunk = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntitiesPerChunk();
495 Объявляет — const int32 NumChunks = 3;
496 Объявляет — const int32 EntityCount = NumChunks * EntitiesPerChunk;
497 Объявляет — TArray<FMassEntityHandle> Entities;
498 Вызывает EntityManager->BatchCreateEntities(SourceArchetype, {}, EntityCount, Entities)
500 Вызывает AITEST_EQUAL("Entity creation generated expected number of entities", EntityCount, FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntities())
501 Вызывает check(EntityCount == Entities.Num())
503 Объявляет — FMassArchetypeEntityCollectionWithPayload EntityCollectionWithEmptyPayload{FMassArchetypeEntityCollection(SourceArchetype)};
505 Объявляет — const FMassFragmentBitSet AddedFragmentsBitSet(FTestFragment_Int::StaticStruct());
506 Вызывает EntityManager->BatchAddFragmentInstancesForEntities(MakeArrayView(&EntityCollectionWithEmptyPayload, 1), AddedFragmentsBitSet)
508 Объявляет — const FMassArchetypeHandle NewArchetype = EntityManager->GetArchetypeForEntity(Entities[0]);
509 Вызывает AITEST_NOT_EQUAL("Entities have changed their host archetype", NewArchetype, SourceArchetype)
511 Объявляет — const FMassArchetypeHandle ExpectedArchetype = FloatsIntsArchetype;
512 Вызывает AITEST_EQUAL("The new archetype matches expectations", NewArchetype, ExpectedArchetype)
513 Вызывает AITEST_EQUAL("All the entities have been moved to the expected archetype", EntityManager->DebugGetArchetypeEntitiesCount(NewArchetype), EntityCount)
515 Возвращает true
```

<a id="sym-955530"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ExportHandles_Created::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 522 · function

```
bool FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ExportHandles_Created::InstantTest()
```

AST · строки 522–548

```
524 Вызывает CA_ASSUME(EntityManager)
525 Объявляет — const FMassArchetypeHandle SourceArchetype = FloatsArchetype;
526 Объявляет — const int32 EntitiesPerChunk = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(SourceArchetype).GetNumEntitiesPerChunk();
527 Объявляет — const int32 NumChunks = 3;
528 Объявляет — const int32 EntityCount = NumChunks * EntitiesPerChunk;
529 Объявляет — TArray<FMassEntityHandle> Entities;
530 Вызывает EntityManager->BatchCreateEntities(SourceArchetype, {}, EntityCount, Entities)
533 Объявляет — FRandomStream RandomStream(0);
534 Объявляет — const int32 RemainingCount = Algo::StableRemoveIf(Entities, [&RandomStream](const FMassEntityHandle& Element) { return RandomStream.FRand() < 0.5f; });
538 Вызывает Entities.SetNum(RemainingCount)
540 Объявляет — FMassArchetypeEntityCollection Collection(SourceArchetype, Entities, FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates);
542 Объявляет — TArray<FMassEntityHandle> ExportedHandles;
543 Вызывает Collection.ExportEntityHandles(ExportedHandles)
545 Вызывает AITEST_TRUE("Exported handles are the same as the input data", Algo::Compare(ExportedHandles, Entities))
547 Возвращает true
```

<a id="sym-955531"></a>

## FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ExportHandles_Created::InstantTest::__anone234dbf80202

Source/Developer/MassEntityTestSuite/Private/MassChunkCollectionTest.cpp, строка 535 · function

```
FMassArchetypeEntityCollectionTest::FArchetypeEntityCollection_ExportHandles_Created::InstantTest::__anone234dbf80202(const FMassEntityHandle& Element)
```

Лямбда AST · строки 535–537

```
534 Захват лямбды — [&RandomStream]
536 Возвращает RandomStream.FRand() < 0.5f
```

<a id="sym-955532"></a>

## FMassCommandsTest::FCommands_FragmentInstanceList::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 24 · function

```
bool FMassCommandsTest::FCommands_FragmentInstanceList::InstantTest()
```

AST · строки 24–60

```
26 Объявляет — const int32 Count = 5;
27 Объявляет — TArray<FMassEntityHandle> IntEntities;
28 Объявляет — TArray<FMassEntityHandle> FloatEntities;
29 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, IntEntities)
30 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, Count, FloatEntities)
32 Цикл — for (int i = 0; i < Count; ++i)
34   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances>(IntEntities[i], FTestFragment_Int(i), FTestFragment_Float((float)i))
35   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances>(FloatEntities[i], FTestFragment_Int(i), FTestFragment_Float((float)i))
38 Вызывает EntityManager->FlushCommands()
40 Объявляет — auto TestEntities = [this](const TArray<FMassEntityHandle>& Entities) -> bool { // all entities should have ended up in the same archetype, FloatsIntsArchetype for (int i = 0; i < Entities.Num(); ++i) { AITEST_EQUAL(TEXT("All entities should have ended up in the same archetype"), EntityManager->GetArchetypeForEntity(Entities[i]), FloatsIntsArchetype); FMassEntityView View(FloatsIntsArchetype, Entities[i]); AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Int>().Value, i); AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Float>().Value, float(i)); } return true; };
53 Если (!TestEntities(IntEntities) || !TestEntities(FloatEntities))
55   Возвращает false
59 Возвращает true
```

<a id="sym-955533"></a>

## FMassCommandsTest::FCommands_FragmentInstanceList::InstantTest::__anon98661c650102

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 40 · function

```
bool FMassCommandsTest::FCommands_FragmentInstanceList::InstantTest::__anon98661c650102(const TArray<FMassEntityHandle>& Entities)
```

Лямбда AST · строки 40–51

```
40 Захват лямбды — [this]
42 Цикл — for (int i = 0; i < Entities.Num(); ++i)
44   Вызывает AITEST_EQUAL(TEXT("All entities should have ended up in the same archetype"), EntityManager->GetArchetypeForEntity(Entities[i]), FloatsIntsArchetype)
46   Объявляет — FMassEntityView View(FloatsIntsArchetype, Entities[i]);
47   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Int>().Value, i)
48   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Float>().Value, float(i))
50 Возвращает true
```

<a id="sym-955534"></a>

## FMassCommandsTest::FCommands_FragmentMemoryCleanup::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 67 · function

```
bool FMassCommandsTest::FCommands_FragmentMemoryCleanup::InstantTest()
```

AST · строки 67–124

```
69 Объявляет — const UScriptStruct* ArrayFragmentTypes[] = { FTestFragment_Array::StaticStruct(), FTestFragment_Int::StaticStruct() };
73 Объявляет — const FMassArchetypeHandle ArrayArchetype = EntityManager->CreateArchetype(MakeArrayView(ArrayFragmentTypes, 1));
74 Объявляет — const FMassArchetypeHandle ArrayIntArchetype = EntityManager->CreateArchetype(MakeArrayView(ArrayFragmentTypes, 2));
75 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(ArrayArchetype);
76 Объявляет — const int32 Count = static_cast<int32>(static_cast<float>(EntitiesPerChunk) * 2.5f);
78 Объявляет — TArray<FMassEntityHandle> Entities;
79 Вызывает EntityManager->BatchCreateEntities(ArrayArchetype, Count, Entities)
81 Вызывает AITEST_EQUAL(TEXT("All entities created should be in ArrayArchetype"), EntityManager->DebugGetArchetypeEntitiesCount(ArrayArchetype), Entities.Num())
83 Объявляет — TArray<int32> EntitiesWithArray;
84 Цикл — for (int EntityIndex = 0; EntityIndex < Count; ++EntityIndex)
86   Если (FMath::FRand() < 0.2)
88     Объявляет — FTestFragment_Array A;
89     Вызывает A.Value.Add(EntityIndex)
90     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances>(Entities[EntityIndex], A)
91     Вызывает EntityManager->Defer().AddFragment<FTestFragment_Int>(Entities[EntityIndex])
92     Вызывает EntitiesWithArray.Add(EntityIndex)
96 Вызывает EntityManager->FlushCommands()
98 Перебор — for (int32 EntityIndex : EntitiesWithArray)
100   Объявляет — FMassEntityView View(ArrayIntArchetype, Entities[EntityIndex]);
101   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Array>().Value.Num(), 1)
102   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Array>().Value[0], EntityIndex)
106 Цикл — for (int EntityIndex = 0; EntityIndex < Count; ++EntityIndex)
108   Если (FMath::FRand() < 0.5)
110     Вызывает EntityManager->Defer().AddFragment<FTestFragment_Float>(Entities[EntityIndex])
114 Вызывает EntityManager->FlushCommands()
116 Перебор — for (int32 EntityIndex : EntitiesWithArray)
118   Объявляет — FMassEntityView View(*EntityManager, Entities[EntityIndex]);
119   Вызывает AITEST_EQUAL(TEXT("Potentially moved array fragment should have predicted values"), View.GetFragmentData<FTestFragment_Array>().Value.Num(), 1)
120   Вызывает AITEST_EQUAL(TEXT("Potentially moved array fragment should have predicted values"), View.GetFragmentData<FTestFragment_Array>().Value[0], EntityIndex)
123 Возвращает true
```

<a id="sym-955535"></a>

## FMassCommandsTest::FCommands_BuildEntitiesWithFragments::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 131 · function

```
bool FMassCommandsTest::FCommands_BuildEntitiesWithFragments::InstantTest()
```

AST · строки 131–155

```
133 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsIntsArchetype);
134 Объявляет — const int32 Count = static_cast<int32>(static_cast<float>(EntitiesPerChunk) * 2.5f);
136 Объявляет — TArray<FMassEntityHandle> Entities;
137 Цикл — for (int i = 0; i < Count; ++i)
139   Вызывает Entities.Add(EntityManager->ReserveEntity())
140   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances>(Entities.Last(), FTestFragment_Int(i), FTestFragment_Float((float)i))
143 Вызывает AITEST_EQUAL(TEXT("All entities created should be in ArrayArchetype"), EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), 0)
144 Вызывает EntityManager->FlushCommands()
145 Вызывает AITEST_EQUAL(TEXT("All entities created should be in ArrayArchetype"), EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), Entities.Num())
147 Цикл — for (int i = 0; i < Entities.Num(); ++i)
149   Объявляет — FMassEntityView View(FloatsIntsArchetype, Entities[i]);
150   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Int>().Value, i)
151   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Float>().Value, (float)i)
154 Возвращает true
```

<a id="sym-955536"></a>

## FMassCommandsTest::FCommands_BuildEntitiesInHoles::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 161 · function

```
bool FMassCommandsTest::FCommands_BuildEntitiesInHoles::InstantTest()
```

AST · строки 161–191

```
163 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsIntsArchetype);
164 Объявляет — const int32 Count = static_cast<int32>(static_cast<float>(EntitiesPerChunk) * 1.25f) * 2;
166 Объявляет — TArray<FMassEntityHandle> Entities;
167 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, Count, Entities)
168 Вызывает FMath::SRandInit(0)
169 Вызывает Algo::RandomShuffle(Entities)
170 Вызывает EntityManager->BatchDestroyEntities(MakeArrayView(Entities.GetData(), Entities.Num()/2))
172 Вызывает Entities.Reset()
173 Цикл — for (int i = 0; i < EntitiesPerChunk; ++i)
175   Вызывает Entities.Add(EntityManager->ReserveEntity())
176   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances>(Entities.Last(), FTestFragment_Int(i), FTestFragment_Float((float)i))
179 Вызывает AITEST_EQUAL(TEXT("All entities created should be in ArrayArchetype"), EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), Count / 2)
180 Вызывает EntityManager->FlushCommands()
181 Вызывает AITEST_EQUAL(TEXT("All entities created should be in ArrayArchetype"), EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), Count / 2 + Entities.Num())
183 Цикл — for (int i = 0; i < Entities.Num(); ++i)
185   Объявляет — FMassEntityView View(FloatsIntsArchetype, Entities[i]);
186   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Int>().Value, i)
187   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Float>().Value, (float)i)
190 Возвращает true
```

<a id="sym-955537"></a>

## FMassCommandsTest::FCommands_BuildEntitiesWithFragmentInstances::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 197 · function

```
bool FMassCommandsTest::FCommands_BuildEntitiesWithFragmentInstances::InstantTest()
```

AST · строки 197–221

```
199 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsIntsArchetype);
200 Объявляет — const int32 Count = static_cast<int32>(static_cast<float>(EntitiesPerChunk) * 2.5f);
202 Объявляет — TArray<FMassEntityHandle> Entities;
203 Цикл — for (int i = 0; i < Count; ++i)
205   Вызывает Entities.Add(EntityManager->ReserveEntity())
206   Вызывает EntityManager->Defer().PushCommand<FMassCommandBuildEntity>(Entities.Last(), FTestFragment_Int(i), FTestFragment_Float((float)i))
209 Вызывает AITEST_EQUAL(TEXT("All entities created should be in ArrayArchetype"), EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), 0)
210 Вызывает EntityManager->FlushCommands()
211 Вызывает AITEST_EQUAL(TEXT("All entities created should be in ArrayArchetype"), EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), Entities.Num())
213 Цикл — for (int i = 0; i < Entities.Num(); ++i)
215   Объявляет — FMassEntityView View(FloatsIntsArchetype, Entities[i]);
216   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Int>().Value, i)
217   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Float>().Value, (float)i)
220 Возвращает true
```

<a id="sym-955538"></a>

## FMassCommandsTest::FCommands_DeferredFunction::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 227 · function

```
bool FMassCommandsTest::FCommands_DeferredFunction::InstantTest()
```

AST · строки 227–257

```
229 Объявляет — constexpr int32 Count = 5;
230 Объявляет — const int32 Offset = 1000;
232 Объявляет — TArray<FMassEntityHandle> Entities;
233 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
235 Объявляет — int i = 0;
236 Перебор — for (FMassEntityHandle Entity : Entities)
238   Объявляет — FMassEntityView View(IntsArchetype, Entity);
239   Записывает в View.GetFragmentData<FTestFragment_Int>().Value значение Offset + i++
241   Вызывает EntityManager->Defer().PushCommand<FMassDeferredSetCommand>([Entity, Archetype = IntsArchetype, Offset](FMassEntityManager&) { FMassEntityView View(Archetype, Entity); View.GetFragmentData<FTestFragment_Int>().Value -= Offset; })
248 Вызывает EntityManager->FlushCommands()
250 Цикл — for (i = 0; i < Entities.Num(); ++i)
252   Объявляет — FMassEntityView View(IntsArchetype, Entities[i]);
253   Вызывает AITEST_EQUAL(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Int>().Value, i)
256 Возвращает true
```

<a id="sym-955539"></a>

## FMassCommandsTest::FCommands_DeferredFunction::InstantTest::__anon98661c650202

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 242 · function

```
FMassCommandsTest::FCommands_DeferredFunction::InstantTest::__anon98661c650202(FMassEntityManager&)
```

Лямбда AST · строки 242–245

```
241 Захват лямбды — [Entity, Archetype = IntsArchetype, Offset]
243 Объявляет — FMassEntityView View(Archetype, Entity);
244 Обновляет View.GetFragmentData<FTestFragment_Int>().Value операцией -= с Offset
```

<a id="sym-955540"></a>

## FMassCommandsTest::FCommands_PushWhileFlushing::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 264 · function

```
bool FMassCommandsTest::FCommands_PushWhileFlushing::InstantTest()
```

AST · строки 264–311

```
266 Объявляет — constexpr int32 Count = 5;
275 Объявляет — TArray<FMassEntityHandle> Entities;
276 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
277 Перебор — for (const FMassEntityHandle& EntityHandle : Entities)
279   Вызывает AITEST_NULL(TEXT("None of the freshly created entities is expexted to contain a float fragment") , EntityManager->GetFragmentDataPtr<FTestFragment_Float>(EntityHandle))
284 Объявляет — UMassTestProcessorBase* ObserverProcessor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
285 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [](FMassExecutionContext& Context) { for (const FMassEntityHandle& EntityHandle : Context.GetEntities()) { Context.GetEntityManagerChecked().Defer().AddFragment<FTestFragment_Float>(EntityHandle); } }
292 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
293 Вызывает ObserverManager.AddObserverInstance(FTestTag_A::StaticStruct(), EMassObservedOperationFlags::Add, ObserverProcessor)
295 Вызывает EntityManager->Defer().PushCommand<FMassCommandAddTag<FTestTag_A>>(Entities)
296 Перебор — for (const FMassEntityHandle& EntityHandle : Entities)
298   Вызывает AITEST_NULL(TEXT("Pushing the AddTag command should not result in adding the float fragment") , EntityManager->GetFragmentDataPtr<FTestFragment_Float>(EntityHandle))
302 Вызывает EntityManager->FlushCommands()
304 Перебор — for (const FMassEntityHandle& EntityHandle : Entities)
306   Вызывает AITEST_NOT_NULL(TEXT("After flushing all the observed entities should have the float fragment") , EntityManager->GetFragmentDataPtr<FTestFragment_Float>(EntityHandle))
310 Возвращает true
```

<a id="sym-955541"></a>

## FMassCommandsTest::FCommands_PushWhileFlushing::InstantTest::__anon98661c650302

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 286 · function

```
FMassCommandsTest::FCommands_PushWhileFlushing::InstantTest::__anon98661c650302(FMassExecutionContext& Context)
```

Лямбда AST · строки 286–291

```
285 Захват лямбды — []
287 Перебор — for (const FMassEntityHandle& EntityHandle : Context.GetEntities())
289   Вызывает Context.GetEntityManagerChecked().Defer().AddFragment<FTestFragment_Float>(EntityHandle)
```

<a id="sym-955542"></a>

## FMassCommandsTest::FCommands_MoveHandleArrays::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 317 · function

```
bool FMassCommandsTest::FCommands_MoveHandleArrays::InstantTest()
```

AST · строки 317–343

```
319 Объявляет — const int32 EntitiesPerChunk = EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsIntsArchetype);
320 Объявляет — const int32 Count = static_cast<int32>(static_cast<float>(EntitiesPerChunk) * 2.5f);
322 Объявляет — TArray<FMassEntityHandle> Entities;
323 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
324 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, Count, Entities)
326 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
327 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
328 Вызывает EntityManager->BatchChangeTagsForEntities(EntityCollections, FMassTagBitSet(FTestTag_A::StaticStruct()), FMassTagBitSet())
331 Вызывает AITEST_TRUE("Original archetypes are empty after adding a tag to all entities" , EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) == 0 && EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype) == 0)
335 Вызывает EntityManager->Defer().PushCommand<FMassCommandRemoveTag<FTestTag_A>>(MoveTemp(Entities))
336 Вызывает EntityManager->FlushCommands()
338 Вызывает AITEST_TRUE("All the entities moved back to the original archetypes" , EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) == Count && EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype) == Count)
342 Возвращает true
```

<a id="sym-955543"></a>

## FMassCommandsTest::FCommands_AddElement_OnlyTags::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 352 · function

```
bool FMassCommandsTest::FCommands_AddElement_OnlyTags::InstantTest()
```

AST · строки 352–378

```
354 Объявляет — const int32 Count = 5;
355 Объявляет — TArray<FMassEntityHandle> Entities;
356 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
358 Перебор — for (const FMassEntityHandle& Entity : Entities)
360   Вызывает AITEST_FALSE(TEXT("Entity should not have TagA before the command"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
363 Объявляет — FMassCommandAddElement& Command = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestTag_A::StaticStruct());
364 Перебор — for (const FMassEntityHandle& Entity : Entities)
366   Вызывает Command.Add(Entity)
369 Вызывает EntityManager->FlushCommands()
371 Перебор — for (const FMassEntityHandle& Entity : Entities)
373   Вызывает AITEST_TRUE(TEXT("Entity should have TagA after flushing"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
374   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
377 Возвращает true
```

<a id="sym-955544"></a>

## FMassCommandsTest::FCommands_AddElement_OnlyFragments::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 384 · function

```
bool FMassCommandsTest::FCommands_AddElement_OnlyFragments::InstantTest()
```

AST · строки 384–410

```
386 Объявляет — const int32 Count = 5;
387 Объявляет — TArray<FMassEntityHandle> Entities;
388 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
390 Перебор — for (const FMassEntityHandle& Entity : Entities)
392   Вызывает AITEST_FALSE(TEXT("Entity should not have FTestFragment_Float before the command"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
395 Объявляет — FMassCommandAddElement& Command = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestFragment_Float::StaticStruct());
396 Перебор — for (const FMassEntityHandle& Entity : Entities)
398   Вызывает Command.Add(Entity)
401 Вызывает EntityManager->FlushCommands()
403 Перебор — for (const FMassEntityHandle& Entity : Entities)
405   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Float after flushing"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
406   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
409 Возвращает true
```

<a id="sym-955545"></a>

## FMassCommandsTest::FCommands_RemoveElement_OnlyTags::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 416 · function

```
bool FMassCommandsTest::FCommands_RemoveElement_OnlyTags::InstantTest()
```

AST · строки 416–444

```
418 Объявляет — const int32 Count = 5;
419 Объявляет — const FMassArchetypeHandle IntsTagAArchetype = EntityManager->CreateArchetype({ FTestFragment_Int::StaticStruct(), FTestTag_A::StaticStruct() });
421 Объявляет — TArray<FMassEntityHandle> Entities;
422 Вызывает EntityManager->BatchCreateEntities(IntsTagAArchetype, Count, Entities)
424 Перебор — for (const FMassEntityHandle& Entity : Entities)
426   Вызывает AITEST_TRUE(TEXT("Entity should have TagA before removal"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
429 Объявляет — FMassCommandRemoveElement& Command = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestTag_A::StaticStruct());
430 Перебор — for (const FMassEntityHandle& Entity : Entities)
432   Вызывает Command.Add(Entity)
435 Вызывает EntityManager->FlushCommands()
437 Перебор — for (const FMassEntityHandle& Entity : Entities)
439   Вызывает AITEST_FALSE(TEXT("Entity should no longer have TagA after flushing"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
440   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
443 Возвращает true
```

<a id="sym-955546"></a>

## FMassCommandsTest::FCommands_RemoveElement_OnlyFragments::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 450 · function

```
bool FMassCommandsTest::FCommands_RemoveElement_OnlyFragments::InstantTest()
```

AST · строки 450–477

```
452 Объявляет — const int32 Count = 5;
453 Объявляет — TArray<FMassEntityHandle> Entities;
454 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, Count, Entities)
456 Перебор — for (const FMassEntityHandle& Entity : Entities)
458   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Float before removal"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
461 Объявляет — FMassCommandRemoveElement& Command = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestFragment_Float::StaticStruct());
462 Перебор — for (const FMassEntityHandle& Entity : Entities)
464   Вызывает Command.Add(Entity)
467 Вызывает EntityManager->FlushCommands()
469 Перебор — for (const FMassEntityHandle& Entity : Entities)
471   Вызывает AITEST_FALSE(TEXT("Entity should no longer have FTestFragment_Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
472   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
473   Вызывает AITEST_EQUAL(TEXT("Entity should have moved to IntsArchetype"), EntityManager->GetArchetypeForEntity(Entity), IntsArchetype)
476 Возвращает true
```

<a id="sym-955547"></a>

## FMassCommandsTest::FCommands_RemoveElement_OnlyConstSharedFragments::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 483 · function

```
bool FMassCommandsTest::FCommands_RemoveElement_OnlyConstSharedFragments::InstantTest()
```

AST · строки 483–517

```
485 Объявляет — const int32 Count = 5;
486 Объявляет — TArray<FMassEntityHandle> Entities;
487 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
490 Объявляет — FTestConstSharedFragment_Int SharedFragmentInstance(42);
491 Объявляет — FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(SharedFragmentInstance);
492 Перебор — for (const FMassEntityHandle& Entity : Entities)
494   Вызывает EntityManager->AddConstSharedFragmentToEntity(Entity, ConstSharedStruct)
497 Перебор — for (const FMassEntityHandle& Entity : Entities)
499   Вызывает AITEST_TRUE(TEXT("Entity should have const shared fragment before removal"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
502 Объявляет — FMassCommandRemoveElement& Command = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestConstSharedFragment_Int::StaticStruct());
503 Перебор — for (const FMassEntityHandle& Entity : Entities)
505   Вызывает Command.Add(Entity)
508 Вызывает EntityManager->FlushCommands()
510 Перебор — for (const FMassEntityHandle& Entity : Entities)
512   Вызывает AITEST_FALSE(TEXT("Entity should no longer have const shared fragment"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
513   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
516 Возвращает true
```

<a id="sym-955548"></a>

## FMassCommandsTest::FCommands_RemoveElement_MixedTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 523 · function

```
bool FMassCommandsTest::FCommands_RemoveElement_MixedTypes::InstantTest()
```

AST · строки 523–584

```
525 Объявляет — constexpr int32 Count = 5;
526 Объявляет — const FMassArchetypeHandle FloatsIntsTagAArchetype = EntityManager->CreateArchetype( { FTestFragment_Int::StaticStruct(), FTestFragment_Float::StaticStruct(), FTestTag_A::StaticStruct() });
529 Объявляет — TArray<FMassEntityHandle> Entities;
530 Вызывает EntityManager->BatchCreateEntities(FloatsIntsTagAArchetype, Count, Entities)
533 Объявляет — FTestConstSharedFragment_Int ConstSharedInstance(42);
534 Объявляет — FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(ConstSharedInstance);
535 Перебор — for (const FMassEntityHandle& Entity : Entities)
537   Вызывает EntityManager->AddConstSharedFragmentToEntity(Entity, ConstSharedStruct)
541 Объявляет — FTestSharedFragment_Int SharedInstance(99);
542 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make(SharedInstance);
543 Объявляет — FMassArchetypeSharedFragmentValues SharedFragmentValues;
544 Вызывает SharedFragmentValues.Add(SharedStruct)
546 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
547 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
548 Вызывает EntityManager->BatchAddSharedFragmentsForEntities(EntityCollections, SharedFragmentValues)
550 Перебор — for (const FMassEntityHandle& Entity : Entities)
552   Вызывает AITEST_TRUE(TEXT("Entity should have all elements before removal"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()) && EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()) && EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()) && EntityManager->DoesEntityHaveElement(Entity, FTestSharedFragment_Int::StaticStruct()))
560 Объявляет — FMassCommandRemoveElement& RemoveFragmentCmd = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestFragment_Float::StaticStruct());
561 Объявляет — FMassCommandRemoveElement& RemoveTagCmd = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestTag_A::StaticStruct());
562 Объявляет — FMassCommandRemoveElement& RemoveConstSharedCmd = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestConstSharedFragment_Int::StaticStruct());
563 Объявляет — FMassCommandRemoveElement& RemoveSharedCmd = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestSharedFragment_Int::StaticStruct());
564 Перебор — for (const FMassEntityHandle& Entity : Entities)
566   Вызывает RemoveFragmentCmd.Add(Entity)
567   Вызывает RemoveTagCmd.Add(Entity)
568   Вызывает RemoveConstSharedCmd.Add(Entity)
569   Вызывает RemoveSharedCmd.Add(Entity)
572 Вызывает EntityManager->FlushCommands()
574 Перебор — for (const FMassEntityHandle& Entity : Entities)
576   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
577   Вызывает AITEST_FALSE(TEXT("Entity should no longer have FTestFragment_Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
578   Вызывает AITEST_FALSE(TEXT("Entity should no longer have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
579   Вызывает AITEST_FALSE(TEXT("Entity should no longer have const shared"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
580   Вызывает AITEST_FALSE(TEXT("Entity should no longer have shared"), EntityManager->DoesEntityHaveElement(Entity, FTestSharedFragment_Int::StaticStruct()))
583 Возвращает true
```

<a id="sym-955549"></a>

## FMassCommandsTest::FCommands_AddRemoveElement_MixedTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 590 · function

```
bool FMassCommandsTest::FCommands_AddRemoveElement_MixedTypes::InstantTest()
```

AST · строки 590–633

```
592 Объявляет — constexpr int32 Count = 5;
593 Объявляет — const FMassArchetypeHandle IntsTagAArchetype = EntityManager->CreateArchetype({ FTestFragment_Int::StaticStruct(), FTestTag_A::StaticStruct() });
595 Объявляет — TArray<FMassEntityHandle> Entities;
596 Вызывает EntityManager->BatchCreateEntities(IntsTagAArchetype, Count, Entities)
599 Объявляет — FTestConstSharedFragment_Int SharedFragmentInstance(42);
600 Объявляет — FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(SharedFragmentInstance);
601 Перебор — for (const FMassEntityHandle& Entity : Entities)
603   Вызывает EntityManager->AddConstSharedFragmentToEntity(Entity, ConstSharedStruct)
607 Объявляет — FMassCommandAddElement& AddFragmentCmd = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestFragment_Float::StaticStruct());
608 Объявляет — FMassCommandAddElement& AddTagCmd = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestTag_B::StaticStruct());
610 Объявляет — FMassCommandRemoveElement& RemoveTagCmd = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestTag_A::StaticStruct());
611 Объявляет — FMassCommandRemoveElement& RemoveSharedCmd = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestConstSharedFragment_Int::StaticStruct());
613 Перебор — for (const FMassEntityHandle& Entity : Entities)
615   Вызывает AddFragmentCmd.Add(Entity)
616   Вызывает AddTagCmd.Add(Entity)
617   Вызывает RemoveTagCmd.Add(Entity)
618   Вызывает RemoveSharedCmd.Add(Entity)
621 Вызывает EntityManager->FlushCommands()
623 Перебор — for (const FMassEntityHandle& Entity : Entities)
625   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
626   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
627   Вызывает AITEST_TRUE(TEXT("Entity should have TagB"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_B::StaticStruct()))
628   Вызывает AITEST_FALSE(TEXT("Entity should no longer have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
629   Вызывает AITEST_FALSE(TEXT("Entity should no longer have const shared fragment"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
632 Возвращает true
```

<a id="sym-955550"></a>

## FMassCommandsTest::FCommands_RemoveElement_OnlySharedFragments::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 639 · function

```
bool FMassCommandsTest::FCommands_RemoveElement_OnlySharedFragments::InstantTest()
```

AST · строки 639–675

```
641 Объявляет — constexpr int32 Count = 5;
642 Объявляет — TArray<FMassEntityHandle> Entities;
643 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
646 Объявляет — FTestSharedFragment_Int SharedFragmentInstance(42);
647 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make(SharedFragmentInstance);
648 Объявляет — FMassArchetypeSharedFragmentValues SharedFragmentValues;
649 Вызывает SharedFragmentValues.Add(SharedStruct)
651 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
652 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
653 Вызывает EntityManager->BatchAddSharedFragmentsForEntities(EntityCollections, SharedFragmentValues)
655 Перебор — for (const FMassEntityHandle& Entity : Entities)
657   Вызывает AITEST_TRUE(TEXT("Entity should have shared fragment before removal"), EntityManager->DoesEntityHaveElement(Entity, FTestSharedFragment_Int::StaticStruct()))
660 Объявляет — FMassCommandRemoveElement& Command = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElement>(FTestSharedFragment_Int::StaticStruct());
661 Перебор — for (const FMassEntityHandle& Entity : Entities)
663   Вызывает Command.Add(Entity)
666 Вызывает EntityManager->FlushCommands()
668 Перебор — for (const FMassEntityHandle& Entity : Entities)
670   Вызывает AITEST_FALSE(TEXT("Entity should no longer have shared fragment"), EntityManager->DoesEntityHaveElement(Entity, FTestSharedFragment_Int::StaticStruct()))
671   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
674 Возвращает true
```

<a id="sym-955551"></a>

## FMassCommandsTest::FCommands_AddElement_RejectsSharedFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 681 · function

```
bool FMassCommandsTest::FCommands_AddElement_RejectsSharedFragment::InstantTest()
```

AST · строки 681–696

```
683 Объявляет — constexpr int32 Count = 1;
684 Объявляет — TArray<FMassEntityHandle> Entities;
685 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
687 Объявляет — FMassCommandAddElement& Command = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestSharedFragment_Int::StaticStruct());
688 Вызывает Command.Add(Entities[0])
691 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("Only tags, fragments, and sparse elements can be added via this API"), Count)
692 Вызывает EntityManager->FlushCommands()
695 Возвращает true
```

<a id="sym-955552"></a>

## FMassCommandsTest::FCommands_AddElement_RejectsConstSharedFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 702 · function

```
bool FMassCommandsTest::FCommands_AddElement_RejectsConstSharedFragment::InstantTest()
```

AST · строки 702–717

```
704 Объявляет — constexpr int32 Count = 1;
705 Объявляет — TArray<FMassEntityHandle> Entities;
706 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
708 Объявляет — FMassCommandAddElement& Command = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestConstSharedFragment_Int::StaticStruct());
709 Вызывает Command.Add(Entities[0])
712 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("Only tags, fragments, and sparse elements can be added via this API"), Count)
713 Вызывает EntityManager->FlushCommands()
716 Возвращает true
```

<a id="sym-955553"></a>

## FMassCommandsTest::FCommands_BatchChangeComposition_RemovesSharedFragments::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 723 · function

```
bool FMassCommandsTest::FCommands_BatchChangeComposition_RemovesSharedFragments::InstantTest()
```

AST · строки 723–763

```
725 Объявляет — constexpr int32 Count = 5;
726 Объявляет — const FMassArchetypeHandle IntsTagAArchetype = EntityManager->CreateArchetype( { FTestFragment_Int::StaticStruct(), FTestTag_A::StaticStruct() });
729 Объявляет — TArray<FMassEntityHandle> Entities;
730 Вызывает EntityManager->BatchCreateEntities(IntsTagAArchetype, Count, Entities)
733 Объявляет — FTestConstSharedFragment_Int ConstSharedInstance(42);
734 Объявляет — FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(ConstSharedInstance);
735 Перебор — for (const FMassEntityHandle& Entity : Entities)
737   Вызывает EntityManager->AddConstSharedFragmentToEntity(Entity, ConstSharedStruct)
740 Перебор — for (const FMassEntityHandle& Entity : Entities)
742   Вызывает AITEST_TRUE(TEXT("Entity should have const shared before removal"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
743   Вызывает AITEST_TRUE(TEXT("Entity should have TagA before removal"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
747 Объявляет — FMassElementBitSet ElementsToRemove;
748 Вызывает ElementsToRemove.Add(FTestTag_A::StaticStruct())
749 Вызывает ElementsToRemove.Add(FTestConstSharedFragment_Int::StaticStruct())
751 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
752 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
753 Вызывает EntityManager->BatchChangeCompositionForEntities(EntityCollections, FMassElementBitSet(), ElementsToRemove)
755 Перебор — for (const FMassEntityHandle& Entity : Entities)
757   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
758   Вызывает AITEST_FALSE(TEXT("Entity should no longer have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
759   Вызывает AITEST_FALSE(TEXT("Entity should no longer have const shared"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
762 Возвращает true
```

<a id="sym-955554"></a>

## FMassCommandsTest::FCommands_RemoveElements_TemplatedMixedTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 772 · function

```
bool FMassCommandsTest::FCommands_RemoveElements_TemplatedMixedTypes::InstantTest()
```

AST · строки 772–814

```
774 Объявляет — constexpr int32 Count = 5;
775 Объявляет — const FMassArchetypeHandle IntsFloatsTagAArchetype = EntityManager->CreateArchetype( { FTestFragment_Int::StaticStruct(), FTestFragment_Float::StaticStruct(), FTestTag_A::StaticStruct() });
778 Объявляет — TArray<FMassEntityHandle> Entities;
779 Вызывает EntityManager->BatchCreateEntities(IntsFloatsTagAArchetype, Count, Entities)
782 Объявляет — FTestConstSharedFragment_Int ConstSharedInstance(42);
783 Объявляет — FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(ConstSharedInstance);
784 Перебор — for (const FMassEntityHandle& Entity : Entities)
786   Вызывает EntityManager->AddConstSharedFragmentToEntity(Entity, ConstSharedStruct)
790 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
791 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
792 Вызывает EntityManager->BatchAddSparseElementToEntities(EntityCollections, FTestFragment_SparseInt::StaticStruct())
794 Перебор — for (const FMassEntityHandle& Entity : Entities)
796   Вызывает AITEST_TRUE(TEXT("Entity should have sparse before removal"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
800 Вызывает EntityManager->Defer().PushCommand<FMassCommandRemoveElements<FTestFragment_Float, FTestTag_A, FTestConstSharedFragment_Int, FTestFragment_SparseInt>>(Entities)
802 Вызывает EntityManager->FlushCommands()
804 Перебор — for (const FMassEntityHandle& Entity : Entities)
806   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
807   Вызывает AITEST_FALSE(TEXT("Entity should no longer have FTestFragment_Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
808   Вызывает AITEST_FALSE(TEXT("Entity should no longer have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
809   Вызывает AITEST_FALSE(TEXT("Entity should no longer have const shared"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
810   Вызывает AITEST_FALSE(TEXT("Entity should no longer have sparse"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
813 Возвращает true
```

<a id="sym-955555"></a>

## FMassCommandsTest::FCommands_RemoveElements_RuntimeMixedTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 820 · function

```
bool FMassCommandsTest::FCommands_RemoveElements_RuntimeMixedTypes::InstantTest()
```

AST · строки 820–862

```
822 Объявляет — constexpr int32 Count = 5;
823 Объявляет — const FMassArchetypeHandle IntsFloatsTagAArchetype = EntityManager->CreateArchetype( { FTestFragment_Int::StaticStruct(), FTestFragment_Float::StaticStruct(), FTestTag_A::StaticStruct() });
826 Объявляет — TArray<FMassEntityHandle> Entities;
827 Вызывает EntityManager->BatchCreateEntities(IntsFloatsTagAArchetype, Count, Entities)
830 Объявляет — FTestConstSharedFragment_Int ConstSharedInstance(42);
831 Объявляет — FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(ConstSharedInstance);
832 Перебор — for (const FMassEntityHandle& Entity : Entities)
834   Вызывает EntityManager->AddConstSharedFragmentToEntity(Entity, ConstSharedStruct)
838 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
839 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
840 Вызывает EntityManager->BatchAddSparseElementToEntities(EntityCollections, FTestFragment_SparseInt::StaticStruct())
843 Объявляет — const UScriptStruct* ElementTypes[] = { FTestFragment_Float::StaticStruct(), FTestTag_A::StaticStruct(), FTestConstSharedFragment_Int::StaticStruct(), FTestFragment_SparseInt::StaticStruct() };
847 Объявляет — FMassCommandRemoveElementList& Cmd = EntityManager->Defer().PushUniqueCommand<FMassCommandRemoveElementList>(ElementTypes);
848 Вызывает Cmd.Add(Entities)
850 Вызывает EntityManager->FlushCommands()
852 Перебор — for (const FMassEntityHandle& Entity : Entities)
854   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
855   Вызывает AITEST_FALSE(TEXT("Entity should no longer have FTestFragment_Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
856   Вызывает AITEST_FALSE(TEXT("Entity should no longer have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
857   Вызывает AITEST_FALSE(TEXT("Entity should no longer have const shared"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
858   Вызывает AITEST_FALSE(TEXT("Entity should no longer have sparse"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
861 Возвращает true
```

<a id="sym-955556"></a>

## FMassCommandsTest::FCommands_RemoveElements_ConvenienceMethod::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 868 · function

```
bool FMassCommandsTest::FCommands_RemoveElements_ConvenienceMethod::InstantTest()
```

AST · строки 868–905

```
870 Объявляет — constexpr int32 Count = 5;
871 Объявляет — const FMassArchetypeHandle IntsFloatsTagAArchetype = EntityManager->CreateArchetype( { FTestFragment_Int::StaticStruct(), FTestFragment_Float::StaticStruct(), FTestTag_A::StaticStruct() });
874 Объявляет — TArray<FMassEntityHandle> Entities;
875 Вызывает EntityManager->BatchCreateEntities(IntsFloatsTagAArchetype, Count, Entities)
878 Объявляет — FTestConstSharedFragment_Int ConstSharedInstance(42);
879 Объявляет — FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(ConstSharedInstance);
880 Перебор — for (const FMassEntityHandle& Entity : Entities)
882   Вызывает EntityManager->AddConstSharedFragmentToEntity(Entity, ConstSharedStruct)
886 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
887 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
888 Вызывает EntityManager->BatchAddSparseElementToEntities(EntityCollections, FTestFragment_SparseInt::StaticStruct())
891 Вызывает EntityManager->Defer().RemoveElements<FTestFragment_Float, FTestTag_A, FTestConstSharedFragment_Int, FTestFragment_SparseInt>(Entities)
893 Вызывает EntityManager->FlushCommands()
895 Перебор — for (const FMassEntityHandle& Entity : Entities)
897   Вызывает AITEST_TRUE(TEXT("Entity should still have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
898   Вызывает AITEST_FALSE(TEXT("Entity should no longer have FTestFragment_Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
899   Вызывает AITEST_FALSE(TEXT("Entity should no longer have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
900   Вызывает AITEST_FALSE(TEXT("Entity should no longer have const shared"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
901   Вызывает AITEST_FALSE(TEXT("Entity should no longer have sparse"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
904 Возвращает true
```

<a id="sym-955557"></a>

## FMassCommandsTest::FCommands_AddElement_RejectsChunkFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 914 · function

```
bool FMassCommandsTest::FCommands_AddElement_RejectsChunkFragment::InstantTest()
```

AST · строки 914–929

```
916 Объявляет — constexpr int32 Count = 1;
917 Объявляет — TArray<FMassEntityHandle> Entities;
918 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
920 Объявляет — FMassCommandAddElement& Cmd = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestChunkFragment_Int::StaticStruct());
921 Вызывает Cmd.Add(Entities[0])
924 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("chunk fragments require dedicated APIs"), Count)
925 Вызывает EntityManager->FlushCommands()
928 Возвращает true
```

<a id="sym-955558"></a>

## FMassCommandsTest::FCommands_BatchChangeComposition_RejectsSharedAdd::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 935 · function

```
bool FMassCommandsTest::FCommands_BatchChangeComposition_RejectsSharedAdd::InstantTest()
```

AST · строки 935–953

```
937 Объявляет — constexpr int32 Count = 1;
938 Объявляет — TArray<FMassEntityHandle> Entities;
939 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
941 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
942 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
944 Объявляет — FMassElementBitSet SharedBits;
945 Вызывает SharedBits.Add(FTestConstSharedFragment_Int::StaticStruct())
948 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("ElementsToAdd contains shared, chunk, or sparse element types"), Count)
949 Вызывает EntityManager->BatchChangeCompositionForEntities(EntityCollections, SharedBits, FMassElementBitSet())
952 Возвращает true
```

<a id="sym-955559"></a>

## FMassCommandsTest::FCommands_BatchChangeComposition_RejectsSparseAdd::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 959 · function

```
bool FMassCommandsTest::FCommands_BatchChangeComposition_RejectsSparseAdd::InstantTest()
```

AST · строки 959–977

```
961 Объявляет — constexpr int32 Count = 1;
962 Объявляет — TArray<FMassEntityHandle> Entities;
963 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
965 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
966 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
968 Объявляет — FMassElementBitSet SparseBits;
969 Вызывает SparseBits.Add(FTestFragment_SparseInt::StaticStruct())
972 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("ElementsToAdd contains shared, chunk, or sparse element types"), Count)
973 Вызывает EntityManager->BatchChangeCompositionForEntities(EntityCollections, SparseBits, FMassElementBitSet())
976 Возвращает true
```

<a id="sym-955560"></a>

## FMassCommandsTest::FCommands_AddElementsWithSharedFragments_AllTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 983 · function

```
bool FMassCommandsTest::FCommands_AddElementsWithSharedFragments_AllTypes::InstantTest()
```

AST · строки 983–1014

```
985 Объявляет — constexpr int32 Count = 5;
986 Объявляет — TArray<FMassEntityHandle> Entities;
987 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
990 Объявляет — const FTestConstSharedFragment_Int ConstSharedInstance(42);
991 Объявляет — const FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(ConstSharedInstance);
994 Перебор — for (const FMassEntityHandle& Entity : Entities)
996   Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
997   Вызывает SharedValues.Add(ConstSharedStruct)
998   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddElementsWithSharedFragments<FTestFragment_Float, FTestTag_A, FTestFragment_SparseInt>>( Entity, MoveTemp(SharedValues))
1002 Вызывает EntityManager->FlushCommands()
1004 Перебор — for (const FMassEntityHandle& Entity : Entities)
1006   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
1007   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1008   Вызывает AITEST_TRUE(TEXT("Entity should have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1009   Вызывает AITEST_TRUE(TEXT("Entity should have const shared"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
1010   Вызывает AITEST_TRUE(TEXT("Entity should have sparse"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
1013 Возвращает true
```

<a id="sym-955561"></a>

## FMassCommandsTest::FCommands_AddElementList_AllTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1020 · function

```
bool FMassCommandsTest::FCommands_AddElementList_AllTypes::InstantTest()
```

AST · строки 1020–1045

```
1022 Объявляет — constexpr int32 Count = 5;
1023 Объявляет — TArray<FMassEntityHandle> Entities;
1024 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
1027 Объявляет — const TArray<const UScriptStruct*> ElementTypes = { FTestFragment_Float::StaticStruct(), FTestTag_A::StaticStruct(), FTestFragment_SparseInt::StaticStruct() };
1028 Объявляет — FMassCommandAddElementList& Command = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElementList>(ElementTypes);
1029 Перебор — for (const FMassEntityHandle& Entity : Entities)
1031   Вызывает Command.Add(Entity)
1034 Вызывает EntityManager->FlushCommands()
1036 Перебор — for (const FMassEntityHandle& Entity : Entities)
1038   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Int (original)"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
1039   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Float (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1040   Вызывает AITEST_TRUE(TEXT("Entity should have TagA (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1041   Вызывает AITEST_TRUE(TEXT("Entity should have sparse (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
1044 Возвращает true
```

<a id="sym-955562"></a>

## FMassCommandsTest::FCommands_AddFragmentInstances_AllTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1051 · function

```
bool FMassCommandsTest::FCommands_AddFragmentInstances_AllTypes::InstantTest()
```

AST · строки 1051–1079

```
1053 Объявляет — constexpr int32 Count = 5;
1054 Объявляет — TArray<FMassEntityHandle> Entities;
1055 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
1058 Перебор — for (const FMassEntityHandle& Entity : Entities)
1060   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances<FTestFragment_Float, FTestTag_A, FTestFragment_SparseInt, FTestTag_SparseA>>( Entity, FTestFragment_Float(2.5f), FTestTag_A(), FTestFragment_SparseInt(77), FTestTag_SparseA())
1064 Вызывает EntityManager->FlushCommands()
1066 Перебор — for (const FMassEntityHandle& Entity : Entities)
1068   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Int (original)"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
1069   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Float (added with value)"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1070   Вызывает AITEST_TRUE(TEXT("Entity should have TagA (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1071   Вызывает AITEST_TRUE(TEXT("Entity should have SparseInt (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
1072   Вызывает AITEST_TRUE(TEXT("Entity should have SparseTagA (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_SparseA::StaticStruct()))
1074   Объявляет — const FMassEntityView EntityView(*EntityManager, Entity);
1075   Вызывает AITEST_EQUAL(TEXT("Float fragment value should be 2.5f"), EntityView.GetFragmentData<FTestFragment_Float>().Value, 2.5f)
1078 Возвращает true
```

<a id="sym-955563"></a>

## FMassCommandsTest::FCommands_BuildEntity_AllTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1085 · function

```
bool FMassCommandsTest::FCommands_BuildEntity_AllTypes::InstantTest()
```

AST · строки 1085–1119

```
1087 Объявляет — constexpr int32 Count = 5;
1088 Объявляет — TArray<FMassEntityHandle> Entities;
1089 Вызывает Entities.Reserve(Count)
1090 Цикл — for (int32 i = 0; i < Count; ++i)
1092   Вызывает Entities.Add(EntityManager->ReserveEntity())
1096 Перебор — for (const FMassEntityHandle& Entity : Entities)
1098   Вызывает EntityManager->Defer().PushCommand<FMassCommandBuildEntity<FTestFragment_Int, FTestFragment_Float, FTestTag_A, FTestFragment_SparseInt, FTestTag_SparseA>>( Entity, FTestFragment_Int(10), FTestFragment_Float(1.5f), FTestTag_A(), FTestFragment_SparseInt(88), FTestTag_SparseA())
1102 Вызывает EntityManager->FlushCommands()
1104 Перебор — for (const FMassEntityHandle& Entity : Entities)
1106   Вызывает AITEST_TRUE(TEXT("Entity should be valid"), EntityManager->IsEntityValid(Entity))
1107   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
1108   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1109   Вызывает AITEST_TRUE(TEXT("Entity should have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1110   Вызывает AITEST_TRUE(TEXT("Entity should have SparseInt"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
1111   Вызывает AITEST_TRUE(TEXT("Entity should have SparseTagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_SparseA::StaticStruct()))
1113   Объявляет — const FMassEntityView EntityView(*EntityManager, Entity);
1114   Вызывает AITEST_EQUAL(TEXT("Int value should be 10"), EntityView.GetFragmentData<FTestFragment_Int>().Value, 10)
1115   Вызывает AITEST_EQUAL(TEXT("Float value should be 1.5f"), EntityView.GetFragmentData<FTestFragment_Float>().Value, 1.5f)
1118 Возвращает true
```

<a id="sym-955564"></a>

## FMassCommandsTest::FCommands_AddFragmentInstancesWithSharedFragments_AllTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1125 · function

```
bool FMassCommandsTest::FCommands_AddFragmentInstancesWithSharedFragments_AllTypes::InstantTest()
```

AST · строки 1125–1160

```
1127 Объявляет — constexpr int32 Count = 5;
1128 Объявляет — TArray<FMassEntityHandle> Entities;
1129 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
1131 Объявляет — const FTestConstSharedFragment_Int ConstSharedInstance(42);
1132 Объявляет — const FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(ConstSharedInstance);
1135 Перебор — for (const FMassEntityHandle& Entity : Entities)
1137   Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
1138   Вызывает SharedValues.Add(ConstSharedStruct)
1139   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstancesWithSharedFragments<FMassArchetypeSharedFragmentValues, FTestFragment_Float, FTestTag_A, FTestFragment_SparseInt, FTestTag_SparseA>>( Entity, MoveTemp(SharedValues), FTestFragment_Float(3.14f), FTestTag_A(), FTestFragment_SparseInt(55), FTestTag_SparseA())
1143 Вызывает EntityManager->FlushCommands()
1145 Перебор — for (const FMassEntityHandle& Entity : Entities)
1147   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Int (original)"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
1148   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Float (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1149   Вызывает AITEST_TRUE(TEXT("Entity should have TagA (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1150   Вызывает AITEST_TRUE(TEXT("Entity should have SparseInt (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
1151   Вызывает AITEST_TRUE(TEXT("Entity should have SparseTagA (added)"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_SparseA::StaticStruct()))
1152   Вызывает AITEST_TRUE(TEXT("Entity should have const shared"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
1154   Объявляет — const FMassEntityView EntityView(*EntityManager, Entity);
1155   Вызывает AITEST_EQUAL(TEXT("Float value should be 3.14f"), EntityView.GetFragmentData<FTestFragment_Float>().Value, 3.14f)
1156   Вызывает AITEST_EQUAL(TEXT("Const shared value should be 42"), EntityView.GetConstSharedFragmentData<FTestConstSharedFragment_Int>().Value, 42)
1159 Возвращает true
```

<a id="sym-955565"></a>

## FMassCommandsTest::FCommands_BuildEntityWithSharedFragments_AllTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1166 · function

```
bool FMassCommandsTest::FCommands_BuildEntityWithSharedFragments_AllTypes::InstantTest()
```

AST · строки 1166–1205

```
1168 Объявляет — constexpr int32 Count = 5;
1169 Объявляет — TArray<FMassEntityHandle> Entities;
1170 Вызывает Entities.Reserve(Count)
1171 Цикл — for (int32 i = 0; i < Count; ++i)
1173   Вызывает Entities.Add(EntityManager->ReserveEntity())
1176 Объявляет — const FTestConstSharedFragment_Int ConstSharedInstance(99);
1177 Объявляет — const FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(ConstSharedInstance);
1180 Перебор — for (const FMassEntityHandle& Entity : Entities)
1182   Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
1183   Вызывает SharedValues.Add(ConstSharedStruct)
1184   Вызывает EntityManager->Defer().PushCommand<FMassCommandBuildEntityWithSharedFragments<FMassArchetypeSharedFragmentValues, FTestFragment_Int, FTestTag_A, FTestFragment_SparseInt, FTestTag_SparseA>>( Entity, MoveTemp(SharedValues), FTestFragment_Int(7), FTestTag_A(), FTestFragment_SparseInt(33), FTestTag_SparseA())
1188 Вызывает EntityManager->FlushCommands()
1190 Перебор — for (const FMassEntityHandle& Entity : Entities)
1192   Вызывает AITEST_TRUE(TEXT("Entity should be valid"), EntityManager->IsEntityValid(Entity))
1193   Вызывает AITEST_TRUE(TEXT("Entity should have FTestFragment_Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
1194   Вызывает AITEST_TRUE(TEXT("Entity should have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1195   Вызывает AITEST_TRUE(TEXT("Entity should have SparseInt"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
1196   Вызывает AITEST_TRUE(TEXT("Entity should have SparseTagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_SparseA::StaticStruct()))
1197   Вызывает AITEST_TRUE(TEXT("Entity should have const shared"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
1199   Объявляет — const FMassEntityView EntityView(*EntityManager, Entity);
1200   Вызывает AITEST_EQUAL(TEXT("Int value should be 7"), EntityView.GetFragmentData<FTestFragment_Int>().Value, 7)
1201   Вызывает AITEST_EQUAL(TEXT("Const shared value should be 99"), EntityView.GetConstSharedFragmentData<FTestConstSharedFragment_Int>().Value, 99)
1204 Возвращает true
```

<a id="sym-955566"></a>

## FMassCommandsTest::DEFINE_LOG_CATEGORY_STATIC

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1215 · prototype

```
FMassCommandsTest::DEFINE_LOG_CATEGORY_STATIC(LogMassCommandsBench,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

Комментарий исходника

```
----------------------------------------------------------------------//
Benchmarks: Separate vs Mixed-Element Commands
Each iteration runs the Mixed arm first, then the Separate arm. Mixed therefore
always operates on a colder cache; Separate benefits from archetype tables and
allocator pools already warmed by the Mixed run. Results reflect this ordering bias.
----------------------------------------------------------------------//
```

<a id="sym-955567"></a>

## FMassCommandsTest::__anon98661c650411::TimedFlush

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1222 · function

```
double FMassCommandsTest::__anon98661c650411::TimedFlush(const TSharedPtr<FMassEntityManager> & EntityManager)
```

AST · строки 1222–1228

```
1224 Объявляет — const double Start = FPlatformTime::Seconds();
1225 Вызывает EntityManager->FlushCommands()
1226 Объявляет — const double End = FPlatformTime::Seconds();
1227 Возвращает (End - Start) * 1000.0
```

<a id="sym-955568"></a>

## FMassCommandsTest::FBench_AddElements_SeparateVsMixed::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1233 · function

```
bool FMassCommandsTest::FBench_AddElements_SeparateVsMixed::InstantTest()
```

AST · строки 1233–1291

```
1235 Объявляет — double MixedTotal = 0.0;
1236 Объявляет — double SeparateTotal = 0.0;
1238 Цикл — for (int32 Iter = 0; Iter < BenchIterations; ++Iter)
1242   Объявляет — TArray<FMassEntityHandle> Entities;
1243   Вызывает EntityManager->BatchCreateEntities(IntsArchetype, BenchEntityCount, Entities)
1244   Перебор — for (const FMassEntityHandle& Entity : Entities)
1246     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddElements<FTestFragment_Float, FTestTag_A, FTestFragment_SparseInt>>(Entity)
1248   Обновляет MixedTotal операцией += с TimedFlush(EntityManager)
1249   Вызывает EntityManager->BatchDestroyEntities(Entities)
1253   Объявляет — TArray<FMassEntityHandle> Entities;
1254   Вызывает EntityManager->BatchCreateEntities(IntsArchetype, BenchEntityCount, Entities)
1255   Объявляет — FMassCommandAddElement& CmdFloat = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestFragment_Float::StaticStruct());
1256   Объявляет — FMassCommandAddElement& CmdTag = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestTag_A::StaticStruct());
1257   Объявляет — FMassCommandAddElement& CmdSparse = EntityManager->Defer().PushUniqueCommand<FMassCommandAddElement>(FTestFragment_SparseInt::StaticStruct());
1258   Перебор — for (const FMassEntityHandle& Entity : Entities)
1260     Вызывает CmdFloat.Add(Entity)
1261     Вызывает CmdTag.Add(Entity)
1262     Вызывает CmdSparse.Add(Entity)
1264   Обновляет SeparateTotal операцией += с TimedFlush(EntityManager)
1265   Вызывает EntityManager->BatchDestroyEntities(Entities)
1269 Объявляет — const double SeparateAvg = SeparateTotal / BenchIterations;
1270 Объявляет — const double MixedAvg = MixedTotal / BenchIterations;
1271 Объявляет — const double DeltaPct = SeparateAvg > 0.0 ? ((MixedAvg - SeparateAvg) / SeparateAvg) * 100.0 : 0.0;
1272 Вызывает UE_LOG(LogMassCommandsBench, Log, TEXT("AddElements: separate %.3f ms, mixed %.3f ms, delta: %+.1f%%"), SeparateAvg, MixedAvg, DeltaPct)
1276 Объявляет — TArray<FMassEntityHandle> Entities;
1277 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 5, Entities)
1278 Перебор — for (const FMassEntityHandle& Entity : Entities)
1280   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddElements<FTestFragment_Float, FTestTag_A, FTestFragment_SparseInt>>(Entity)
1282 Вызывает EntityManager->FlushCommands()
1283 Перебор — for (const FMassEntityHandle& Entity : Entities)
1285   Вызывает AITEST_TRUE(TEXT("Should have Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1286   Вызывает AITEST_TRUE(TEXT("Should have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1287   Вызывает AITEST_TRUE(TEXT("Should have Sparse"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_SparseInt::StaticStruct()))
1290 Возвращает true
```

<a id="sym-955569"></a>

## FMassCommandsTest::FBench_AddFragmentInstances_SeparateVsMixed::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1297 · function

```
bool FMassCommandsTest::FBench_AddFragmentInstances_SeparateVsMixed::InstantTest()
```

AST · строки 1297–1352

```
1299 Объявляет — double MixedTotal = 0.0;
1300 Объявляет — double SeparateTotal = 0.0;
1302 Цикл — for (int32 Iter = 0; Iter < BenchIterations; ++Iter)
1306   Объявляет — TArray<FMassEntityHandle> Entities;
1307   Вызывает EntityManager->BatchCreateEntities(IntsArchetype, BenchEntityCount, Entities)
1308   Перебор — for (const FMassEntityHandle& Entity : Entities)
1310     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances<FTestFragment_Float, FTestTag_A>>(Entity, FTestFragment_Float(3.14f), FTestTag_A())
1312   Обновляет MixedTotal операцией += с TimedFlush(EntityManager)
1313   Вызывает EntityManager->BatchDestroyEntities(Entities)
1317   Объявляет — TArray<FMassEntityHandle> Entities;
1318   Вызывает EntityManager->BatchCreateEntities(IntsArchetype, BenchEntityCount, Entities)
1319   Перебор — for (const FMassEntityHandle& Entity : Entities)
1321     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances<FTestFragment_Float>>(Entity, FTestFragment_Float(3.14f))
1322     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddElements<FTestTag_A>>(Entity)
1324   Обновляет SeparateTotal операцией += с TimedFlush(EntityManager)
1325   Вызывает EntityManager->BatchDestroyEntities(Entities)
1329 Объявляет — const double SeparateAvg = SeparateTotal / BenchIterations;
1330 Объявляет — const double MixedAvg = MixedTotal / BenchIterations;
1331 Объявляет — const double DeltaPct = SeparateAvg > 0.0 ? ((MixedAvg - SeparateAvg) / SeparateAvg) * 100.0 : 0.0;
1332 Вызывает UE_LOG(LogMassCommandsBench, Log, TEXT("AddFragmentInstances: separate %.3f ms, mixed %.3f ms, delta: %+.1f%%"), SeparateAvg, MixedAvg, DeltaPct)
1336 Объявляет — TArray<FMassEntityHandle> Entities;
1337 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 5, Entities)
1338 Перебор — for (const FMassEntityHandle& Entity : Entities)
1340   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances<FTestFragment_Float, FTestTag_A>>(Entity, FTestFragment_Float(3.14f), FTestTag_A())
1342 Вызывает EntityManager->FlushCommands()
1343 Перебор — for (const FMassEntityHandle& Entity : Entities)
1345   Вызывает AITEST_TRUE(TEXT("Should have Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1346   Вызывает AITEST_TRUE(TEXT("Should have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1347   Объявляет — const FMassEntityView View(*EntityManager, Entity);
1348   Вызывает AITEST_EQUAL(TEXT("Float value"), View.GetFragmentData<FTestFragment_Float>().Value, 3.14f)
1351 Возвращает true
```

<a id="sym-955570"></a>

## FMassCommandsTest::FBench_AddFragmentInstancesWithShared_DeferredVsMixed::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1358 · function

```
bool FMassCommandsTest::FBench_AddFragmentInstancesWithShared_DeferredVsMixed::InstantTest()
```

AST · строки 1358–1429

```
1360 Объявляет — const FTestConstSharedFragment_Int ConstSharedInstance(42);
1361 Объявляет — const FConstSharedStruct ConstSharedStruct = EntityManager->GetOrCreateConstSharedFragment(ConstSharedInstance);
1363 Объявляет — double MixedTotal = 0.0;
1364 Объявляет — double SeparateTotal = 0.0;
1366 Цикл — for (int32 Iter = 0; Iter < BenchIterations; ++Iter)
1370   Объявляет — TArray<FMassEntityHandle> Entities;
1371   Вызывает EntityManager->BatchCreateEntities(IntsArchetype, BenchEntityCount, Entities)
1372   Перебор — for (const FMassEntityHandle& Entity : Entities)
1374     Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
1375     Вызывает SharedValues.Add(ConstSharedStruct)
1376     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstancesWithSharedFragments<FMassArchetypeSharedFragmentValues, FTestFragment_Float>>( Entity, MoveTemp(SharedValues), FTestFragment_Float(3.14f))
1379   Обновляет MixedTotal операцией += с TimedFlush(EntityManager)
1380   Вызывает EntityManager->BatchDestroyEntities(Entities)
1384   Объявляет — TArray<FMassEntityHandle> Entities;
1385   Вызывает EntityManager->BatchCreateEntities(IntsArchetype, BenchEntityCount, Entities)
1386   Перебор — for (const FMassEntityHandle& Entity : Entities)
1388     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances<FTestFragment_Float>>(Entity, FTestFragment_Float(3.14f))
1389     Вызывает EntityManager->Defer().PushCommand<FMassDeferredAddCommand>([Entity, ConstSharedStruct](FMassEntityManager& InEntityManager) { if (InEntityManager.IsEntityValid(Entity)) { InEntityManager.AddConstSharedFragmentToEntity(Entity, ConstSharedStruct); } })
1397   Обновляет SeparateTotal операцией += с TimedFlush(EntityManager)
1398   Вызывает EntityManager->BatchDestroyEntities(Entities)
1402 Объявляет — const double SeparateAvg = SeparateTotal / BenchIterations;
1403 Объявляет — const double MixedAvg = MixedTotal / BenchIterations;
1404 Объявляет — const double DeltaPct = SeparateAvg > 0.0 ? ((MixedAvg - SeparateAvg) / SeparateAvg) * 100.0 : 0.0;
1405 Вызывает UE_LOG(LogMassCommandsBench, Log, TEXT("AddFragmentInstances+Shared: separate %.3f ms, mixed %.3f ms, delta: %+.1f%%"), SeparateAvg, MixedAvg, DeltaPct)
1409 Объявляет — TArray<FMassEntityHandle> Entities;
1410 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 5, Entities)
1411 Перебор — for (const FMassEntityHandle& Entity : Entities)
1413   Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
1414   Вызывает SharedValues.Add(ConstSharedStruct)
1415   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstancesWithSharedFragments<FMassArchetypeSharedFragmentValues, FTestFragment_Float>>( Entity, MoveTemp(SharedValues), FTestFragment_Float(3.14f))
1418 Вызывает EntityManager->FlushCommands()
1419 Перебор — for (const FMassEntityHandle& Entity : Entities)
1421   Вызывает AITEST_TRUE(TEXT("Should have Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1422   Вызывает AITEST_TRUE(TEXT("Should have ConstShared"), EntityManager->DoesEntityHaveElement(Entity, FTestConstSharedFragment_Int::StaticStruct()))
1423   Объявляет — const FMassEntityView View(*EntityManager, Entity);
1424   Вызывает AITEST_EQUAL(TEXT("Float value"), View.GetFragmentData<FTestFragment_Float>().Value, 3.14f)
1425   Вызывает AITEST_EQUAL(TEXT("Shared value"), View.GetConstSharedFragmentData<FTestConstSharedFragment_Int>().Value, 42)
1428 Возвращает true
```

<a id="sym-955571"></a>

## FMassCommandsTest::FBench_AddFragmentInstancesWithShared_DeferredVsMixed::InstantTest::__anon98661c650502

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1390 · function

```
FMassCommandsTest::FBench_AddFragmentInstancesWithShared_DeferredVsMixed::InstantTest::__anon98661c650502(FMassEntityManager& InEntityManager)
```

Лямбда AST · строки 1390–1395

```
1389 Захват лямбды — [Entity, ConstSharedStruct]
1391 Если (InEntityManager.IsEntityValid(Entity))
1393   Вызывает InEntityManager.AddConstSharedFragmentToEntity(Entity, ConstSharedStruct)
```

<a id="sym-955572"></a>

## FMassCommandsTest::FBench_BuildEntity_SeparateVsMixed::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1435 · function

```
bool FMassCommandsTest::FBench_BuildEntity_SeparateVsMixed::InstantTest()
```

AST · строки 1435–1498

```
1437 Объявляет — double MixedTotal = 0.0;
1438 Объявляет — double SeparateTotal = 0.0;
1440 Цикл — for (int32 Iter = 0; Iter < BenchIterations; ++Iter)
1444   Объявляет — TArray<FMassEntityHandle> Entities;
1445   Вызывает Entities.Reserve(BenchEntityCount)
1446   Цикл — for (int32 i = 0; i < BenchEntityCount; ++i)
1446     Вызывает Entities.Add(EntityManager->ReserveEntity())
1447   Перебор — for (const FMassEntityHandle& Entity : Entities)
1449     Вызывает EntityManager->Defer().PushCommand<FMassCommandBuildEntity<FTestFragment_Int, FTestFragment_Float, FTestTag_A>>( Entity, FTestFragment_Int(10), FTestFragment_Float(2.5f), FTestTag_A())
1452   Обновляет MixedTotal операцией += с TimedFlush(EntityManager)
1453   Вызывает EntityManager->BatchDestroyEntities(Entities)
1457   Объявляет — TArray<FMassEntityHandle> Entities;
1458   Вызывает Entities.Reserve(BenchEntityCount)
1459   Цикл — for (int32 i = 0; i < BenchEntityCount; ++i)
1459     Вызывает Entities.Add(EntityManager->ReserveEntity())
1460   Перебор — for (const FMassEntityHandle& Entity : Entities)
1462     Вызывает EntityManager->Defer().PushCommand<FMassCommandBuildEntity<FTestFragment_Int, FTestFragment_Float>>( Entity, FTestFragment_Int(10), FTestFragment_Float(2.5f))
1464     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddElements<FTestTag_A>>(Entity)
1466   Обновляет SeparateTotal операцией += с TimedFlush(EntityManager)
1467   Вызывает EntityManager->BatchDestroyEntities(Entities)
1471 Объявляет — const double SeparateAvg = SeparateTotal / BenchIterations;
1472 Объявляет — const double MixedAvg = MixedTotal / BenchIterations;
1473 Объявляет — const double DeltaPct = SeparateAvg > 0.0 ? ((MixedAvg - SeparateAvg) / SeparateAvg) * 100.0 : 0.0;
1474 Вызывает UE_LOG(LogMassCommandsBench, Log, TEXT("BuildEntity: separate %.3f ms, mixed %.3f ms, delta: %+.1f%%"), SeparateAvg, MixedAvg, DeltaPct)
1478 Объявляет — TArray<FMassEntityHandle> Entities;
1479 Вызывает Entities.Reserve(5)
1480 Цикл — for (int32 i = 0; i < 5; ++i)
1480   Вызывает Entities.Add(EntityManager->ReserveEntity())
1481 Перебор — for (const FMassEntityHandle& Entity : Entities)
1483   Вызывает EntityManager->Defer().PushCommand<FMassCommandBuildEntity<FTestFragment_Int, FTestFragment_Float, FTestTag_A>>( Entity, FTestFragment_Int(10), FTestFragment_Float(2.5f), FTestTag_A())
1486 Вызывает EntityManager->FlushCommands()
1487 Перебор — for (const FMassEntityHandle& Entity : Entities)
1489   Вызывает AITEST_TRUE(TEXT("Should have Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
1490   Вызывает AITEST_TRUE(TEXT("Should have Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1491   Вызывает AITEST_TRUE(TEXT("Should have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1492   Объявляет — const FMassEntityView View(*EntityManager, Entity);
1493   Вызывает AITEST_EQUAL(TEXT("Int value"), View.GetFragmentData<FTestFragment_Int>().Value, 10)
1494   Вызывает AITEST_EQUAL(TEXT("Float value"), View.GetFragmentData<FTestFragment_Float>().Value, 2.5f)
1497 Возвращает true
```

<a id="sym-955573"></a>

## FMassCommandsTest::FBench_AddElements_SingleVsMultiType::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1513 · function

```
bool FMassCommandsTest::FBench_AddElements_SingleVsMultiType::InstantTest()
```

AST · строки 1513–1571

```
1515 Объявляет — double MultiTotal = 0.0;
1516 Объявляет — double SingleTotal = 0.0;
1521 Объявляет — const FMassArchetypeHandle IntsTagAArchetype = EntityManager->CreateArchetype( {FTestFragment_Int::StaticStruct(), FTestTag_A::StaticStruct()});
1524 Цикл — for (int32 Iter = 0; Iter < BenchIterations; ++Iter)
1528   Объявляет — TArray<FMassEntityHandle> Entities;
1529   Вызывает EntityManager->BatchCreateEntities(IntsTagAArchetype, BenchEntityCount, Entities)
1530   Перебор — for (const FMassEntityHandle& Entity : Entities)
1532     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddElements<FTestFragment_Float, FTestTag_A>>(Entity)
1534   Обновляет MultiTotal операцией += с TimedFlush(EntityManager)
1535   Вызывает EntityManager->BatchDestroyEntities(Entities)
1539   Объявляет — TArray<FMassEntityHandle> Entities;
1540   Вызывает EntityManager->BatchCreateEntities(IntsTagAArchetype, BenchEntityCount, Entities)
1541   Перебор — for (const FMassEntityHandle& Entity : Entities)
1543     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddElements<FTestFragment_Float>>(Entity)
1545   Обновляет SingleTotal операцией += с TimedFlush(EntityManager)
1546   Вызывает EntityManager->BatchDestroyEntities(Entities)
1550 Объявляет — const double SingleAvg = SingleTotal / BenchIterations;
1551 Объявляет — const double MultiAvg = MultiTotal / BenchIterations;
1552 Объявляет — const double OverheadPct = SingleAvg > 0.0 ? ((MultiAvg - SingleAvg) / SingleAvg) * 100.0 : 0.0;
1553 Вызывает UE_LOG(LogMassCommandsBench, Log, TEXT("AddElements parity: single-type %.3f ms, multi-type %.3f ms, overhead: %+.1f%%"), SingleAvg, MultiAvg, OverheadPct)
1557 Объявляет — TArray<FMassEntityHandle> Entities;
1558 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 5, Entities)
1559 Перебор — for (const FMassEntityHandle& Entity : Entities)
1561   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddElements<FTestFragment_Float, FTestTag_A>>(Entity)
1563 Вызывает EntityManager->FlushCommands()
1564 Перебор — for (const FMassEntityHandle& Entity : Entities)
1566   Вызывает AITEST_TRUE(TEXT("Should have Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1567   Вызывает AITEST_TRUE(TEXT("Should have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1570 Возвращает true
```

<a id="sym-955574"></a>

## FMassCommandsTest::FBench_RemoveElements_SingleVsMultiType::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1577 · function

```
bool FMassCommandsTest::FBench_RemoveElements_SingleVsMultiType::InstantTest()
```

AST · строки 1577–1637

```
1579 Объявляет — double MultiTotal = 0.0;
1580 Объявляет — double SingleTotal = 0.0;
1582 Цикл — for (int32 Iter = 0; Iter < BenchIterations; ++Iter)
1588   Объявляет — TArray<FMassEntityHandle> Entities;
1589   Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, BenchEntityCount, Entities)
1590   Перебор — for (const FMassEntityHandle& Entity : Entities)
1592     Вызывает EntityManager->Defer().PushCommand<FMassCommandRemoveElements<FTestFragment_Float, FTestTag_A>>(Entity)
1594   Обновляет MultiTotal операцией += с TimedFlush(EntityManager)
1595   Вызывает EntityManager->BatchDestroyEntities(Entities)
1599   Объявляет — TArray<FMassEntityHandle> Entities;
1600   Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, BenchEntityCount, Entities)
1601   Перебор — for (const FMassEntityHandle& Entity : Entities)
1603     Вызывает EntityManager->Defer().PushCommand<FMassCommandRemoveElements<FTestFragment_Float>>(Entity)
1605   Обновляет SingleTotal операцией += с TimedFlush(EntityManager)
1606   Вызывает EntityManager->BatchDestroyEntities(Entities)
1610 Объявляет — const double SingleAvg = SingleTotal / BenchIterations;
1611 Объявляет — const double MultiAvg = MultiTotal / BenchIterations;
1612 Объявляет — const double OverheadPct = SingleAvg > 0.0 ? ((MultiAvg - SingleAvg) / SingleAvg) * 100.0 : 0.0;
1613 Вызывает UE_LOG(LogMassCommandsBench, Log, TEXT("RemoveElements parity: single-type %.3f ms, multi-type %.3f ms, overhead: %+.1f%%"), SingleAvg, MultiAvg, OverheadPct)
1617 Объявляет — TArray<FMassEntityHandle> Entities;
1618 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, 5, Entities)
1619 Перебор — for (const FMassEntityHandle& Entity : Entities)
1621   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddElements<FTestTag_A>>(Entity)
1623 Вызывает EntityManager->FlushCommands()
1624 Перебор — for (const FMassEntityHandle& Entity : Entities)
1626   Вызывает EntityManager->Defer().PushCommand<FMassCommandRemoveElements<FTestFragment_Float, FTestTag_A>>(Entity)
1628 Вызывает EntityManager->FlushCommands()
1629 Перебор — for (const FMassEntityHandle& Entity : Entities)
1631   Вызывает AITEST_FALSE(TEXT("Should not have Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1632   Вызывает AITEST_FALSE(TEXT("Should not have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1633   Вызывает AITEST_TRUE(TEXT("Should still have Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
1636 Возвращает true
```

<a id="sym-955575"></a>

## FMassCommandsTest::FBench_AddFragmentInstances_SingleVsMultiType::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1643 · function

```
bool FMassCommandsTest::FBench_AddFragmentInstances_SingleVsMultiType::InstantTest()
```

AST · строки 1643–1706

```
1645 Объявляет — double MultiTotal = 0.0;
1646 Объявляет — double SingleTotal = 0.0;
1653 Объявляет — const FMassArchetypeHandle IntsTagAArchetype = EntityManager->CreateArchetype( {FTestFragment_Int::StaticStruct(), FTestTag_A::StaticStruct()});
1656 Цикл — for (int32 Iter = 0; Iter < BenchIterations; ++Iter)
1661   Объявляет — TArray<FMassEntityHandle> Entities;
1662   Вызывает EntityManager->BatchCreateEntities(IntsTagAArchetype, BenchEntityCount, Entities)
1663   Перебор — for (const FMassEntityHandle& Entity : Entities)
1665     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances<FTestFragment_Float, FTestTag_A>>(Entity, FTestFragment_Float(3.14f), FTestTag_A())
1667   Обновляет MultiTotal операцией += с TimedFlush(EntityManager)
1668   Вызывает EntityManager->BatchDestroyEntities(Entities)
1672   Объявляет — TArray<FMassEntityHandle> Entities;
1673   Вызывает EntityManager->BatchCreateEntities(IntsTagAArchetype, BenchEntityCount, Entities)
1674   Перебор — for (const FMassEntityHandle& Entity : Entities)
1676     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances<FTestFragment_Float>>(Entity, FTestFragment_Float(3.14f))
1678   Обновляет SingleTotal операцией += с TimedFlush(EntityManager)
1679   Вызывает EntityManager->BatchDestroyEntities(Entities)
1683 Объявляет — const double SingleAvg = SingleTotal / BenchIterations;
1684 Объявляет — const double MultiAvg = MultiTotal / BenchIterations;
1685 Объявляет — const double OverheadPct = SingleAvg > 0.0 ? ((MultiAvg - SingleAvg) / SingleAvg) * 100.0 : 0.0;
1686 Вызывает UE_LOG(LogMassCommandsBench, Log, TEXT("AddFragmentInstances parity: single-type %.3f ms, multi-type %.3f ms, overhead: %+.1f%%"), SingleAvg, MultiAvg, OverheadPct)
1690 Объявляет — TArray<FMassEntityHandle> Entities;
1691 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 5, Entities)
1692 Перебор — for (const FMassEntityHandle& Entity : Entities)
1694   Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances<FTestFragment_Float, FTestTag_A>>(Entity, FTestFragment_Float(3.14f), FTestTag_A())
1696 Вызывает EntityManager->FlushCommands()
1697 Перебор — for (const FMassEntityHandle& Entity : Entities)
1699   Вызывает AITEST_TRUE(TEXT("Should have Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1700   Вызывает AITEST_TRUE(TEXT("Should have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1701   Объявляет — const FMassEntityView View(*EntityManager, Entity);
1702   Вызывает AITEST_EQUAL(TEXT("Float value"), View.GetFragmentData<FTestFragment_Float>().Value, 3.14f)
1705 Возвращает true
```

<a id="sym-955576"></a>

## FMassCommandsTest::FBench_BuildEntity_SingleVsMultiType::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCommandsTest.cpp, строка 1712 · function

```
bool FMassCommandsTest::FBench_BuildEntity_SingleVsMultiType::InstantTest()
```

AST · строки 1712–1779

```
1714 Объявляет — double MultiTotal = 0.0;
1715 Объявляет — double SingleTotal = 0.0;
1722 Цикл — for (int32 Iter = 0; Iter < BenchIterations; ++Iter)
1726   Объявляет — TArray<FMassEntityHandle> Entities;
1727   Вызывает Entities.Reserve(BenchEntityCount)
1728   Цикл — for (int32 i = 0; i < BenchEntityCount; ++i)
1728     Вызывает Entities.Add(EntityManager->ReserveEntity())
1729   Перебор — for (const FMassEntityHandle& Entity : Entities)
1731     Вызывает EntityManager->Defer().PushCommand<FMassCommandBuildEntity<FTestFragment_Int, FTestFragment_Float, FTestTag_A>>( Entity, FTestFragment_Int(10), FTestFragment_Float(2.5f), FTestTag_A())
1734   Обновляет MultiTotal операцией += с TimedFlush(EntityManager)
1735   Вызывает EntityManager->BatchDestroyEntities(Entities)
1739   Объявляет — TArray<FMassEntityHandle> Entities;
1740   Вызывает Entities.Reserve(BenchEntityCount)
1741   Цикл — for (int32 i = 0; i < BenchEntityCount; ++i)
1741     Вызывает Entities.Add(EntityManager->ReserveEntity())
1742   Перебор — for (const FMassEntityHandle& Entity : Entities)
1744     Вызывает EntityManager->Defer().PushCommand<FMassCommandBuildEntity<FTestFragment_Int, FTestFragment_Float>>( Entity, FTestFragment_Int(10), FTestFragment_Float(2.5f))
1747   Обновляет SingleTotal операцией += с TimedFlush(EntityManager)
1748   Вызывает EntityManager->BatchDestroyEntities(Entities)
1752 Объявляет — const double SingleAvg = SingleTotal / BenchIterations;
1753 Объявляет — const double MultiAvg = MultiTotal / BenchIterations;
1754 Объявляет — const double OverheadPct = SingleAvg > 0.0 ? ((MultiAvg - SingleAvg) / SingleAvg) * 100.0 : 0.0;
1755 Вызывает UE_LOG(LogMassCommandsBench, Log, TEXT("BuildEntity parity: single-type %.3f ms, multi-type %.3f ms, overhead: %+.1f%%"), SingleAvg, MultiAvg, OverheadPct)
1759 Объявляет — TArray<FMassEntityHandle> Entities;
1760 Вызывает Entities.Reserve(5)
1761 Цикл — for (int32 i = 0; i < 5; ++i)
1761   Вызывает Entities.Add(EntityManager->ReserveEntity())
1762 Перебор — for (const FMassEntityHandle& Entity : Entities)
1764   Вызывает EntityManager->Defer().PushCommand<FMassCommandBuildEntity<FTestFragment_Int, FTestFragment_Float, FTestTag_A>>( Entity, FTestFragment_Int(10), FTestFragment_Float(2.5f), FTestTag_A())
1767 Вызывает EntityManager->FlushCommands()
1768 Перебор — for (const FMassEntityHandle& Entity : Entities)
1770   Вызывает AITEST_TRUE(TEXT("Should have Int"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Int::StaticStruct()))
1771   Вызывает AITEST_TRUE(TEXT("Should have Float"), EntityManager->DoesEntityHaveElement(Entity, FTestFragment_Float::StaticStruct()))
1772   Вызывает AITEST_TRUE(TEXT("Should have TagA"), EntityManager->DoesEntityHaveElement(Entity, FTestTag_A::StaticStruct()))
1773   Объявляет — const FMassEntityView View(*EntityManager, Entity);
1774   Вызывает AITEST_EQUAL(TEXT("Int value"), View.GetFragmentData<FTestFragment_Int>().Value, 10)
1775   Вызывает AITEST_EQUAL(TEXT("Float value"), View.GetFragmentData<FTestFragment_Float>().Value, 2.5f)
1778 Возвращает true
```

<a id="sym-955577"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 15 · prototype

```
UE_DISABLE_OPTIMIZATION_SHIP DEFINE_LOG_CATEGORY_STATIC(LogMassComplexTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-955578"></a>

## FMassComplexTest::FComplex_AddingFragmentInstancesToDiscontinouousEntitiesCollection::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 37 · function

```
bool FMassComplexTest::FComplex_AddingFragmentInstancesToDiscontinouousEntitiesCollection::InstantTest()
```

AST · строки 37–87

```
39 Объявляет — constexpr int EntitiesCount = 4;
40 Объявляет — constexpr int MiddleIndex = EntitiesCount / 2;
41 Вызывает CA_ASSUME(EntityManager)
46 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
47 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, EntitiesCount, EntitiesCreated)
49 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
50 Объявляет — FMassEntityQuery Query(EntityManager.ToSharedRef(), { FTestFragment_Int::StaticStruct() });
51 Вызывает Query.ForEachEntityChunk(ExecContext, [](FMassExecutionContext& Context) { TArrayView<FTestFragment_Int> Ints = Context.GetMutableFragmentView<FTestFragment_Int>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { Ints[i].Value = i; } })
60 Цикл — for (int i = EntitiesCount - 1; i >= 0; --i)
63   Если (i != MiddleIndex)
65     Объявляет — const FTestFragment_Int& IntFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(EntitiesCreated[i]);
66     Вызывает EntityManager->Defer().PushCommand<FMassCommandAddFragmentInstances>(EntitiesCreated[i], FTestFragment_Float(static_cast<float>(IntFragment.Value)))
69 Вызывает EntityManager->FlushCommands()
74 Цикл — for (int i = 0; i < EntitiesCount; ++i)
76   Если (i != MiddleIndex)
78     Объявляет — const FTestFragment_Float& FloatFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(EntitiesCreated[i]);
79     Объявляет — const FTestFragment_Int& IntFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(EntitiesCreated[i]);
81     Вызывает AITEST_EQUAL("All int fragments are expected to contain the value indicating the order in which the entity has been created.", IntFragment.Value, i)
82     Вызывает AITEST_EQUAL("The int and float values are expected to remain in sync.", IntFragment.Value, (int)FloatFragment.Value)
86 Возвращает true
```

<a id="sym-955579"></a>

## FMassComplexTest::FComplex_AddingFragmentInstancesToDiscontinouousEntitiesCollection::InstantTest::__anon0fd1a0ab0102

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 52 · function

```
FMassComplexTest::FComplex_AddingFragmentInstancesToDiscontinouousEntitiesCollection::InstantTest::__anon0fd1a0ab0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — []
53 Объявляет — TArrayView<FTestFragment_Int> Ints = Context.GetMutableFragmentView<FTestFragment_Int>();
54 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
56   Записывает в Ints[i].Value значение i
```

<a id="sym-955580"></a>

## FMassComplexTest::FComplex_CreateEntitiesParallel::PopulatePhasesConfig

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 109 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesParallel::PopulatePhasesConfig()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–112

```
111 Возвращает true
```

<a id="sym-955581"></a>

## FMassComplexTest::FComplex_CreateEntitiesParallel::SetUp

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 114 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesParallel::SetUp()
```

AST · строки 114–187

```
116 Если (!Super::SetUp())
118   Возвращает false
121 Записывает в IntsComposition значение IntsArchetype.GetCompositionBitSetChecked()
122 Записывает в CreateIntsProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
123 Вызывает CreateIntsProcessor->SetShouldAllowMultipleInstances(true)
124 Вызывает CreateIntsProcessor->SetProcessingPhase(PhaseToRun)
125 Вызывает CreateIntsProcessor->GetEntityCreationRequirements().AddCreatedArchetype(IntsComposition)
126 Записывает в CreateIntsProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating IntsArchetype"); TArray<FMassEntityHandle> Entities; EntityManager->BatchReserveEntities(NumToSpawn, Entities); for (int32 i = 0; i < NumToSpawn; ++i) { Context.BuildEntity(IntsArchetype, Entities[i]); FMassEntityView EntityView(ExecuteEntityManager, Entities[i]); EntityView.GetFragmentData<FTestFragment_Int>().Value = 1; } UE_LOGF(LogMassComplexTest, Log, "End Creating IntsArchetype"); }
141 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateIntsProcessor)
143 Записывает в FloatsComposition значение FloatsArchetype.GetCompositionBitSetChecked()
144 Записывает в CreateFloatsProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
145 Вызывает CreateFloatsProcessor->SetShouldAllowMultipleInstances(true)
146 Вызывает CreateFloatsProcessor->SetProcessingPhase(PhaseToRun)
147 Вызывает CreateFloatsProcessor->GetEntityCreationRequirements().AddCreatedArchetype(FloatsComposition)
148 Записывает в CreateFloatsProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating FloatsArchetype"); TArray<FMassEntityHandle> Entities; EntityManager->BatchReserveEntities(NumToSpawn, Entities); for (int32 i = 0; i < NumToSpawn; ++i) { Context.BuildEntity(FloatsArchetype, Entities[i]); FMassEntityView EntityView(ExecuteEntityManager, Entities[i]); EntityView.GetFragmentData<FTestFragment_Float>().Value = 1.0f; } UE_LOGF(LogMassComplexTest, Log, "End Creating FloatsArchetype"); }
163 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateFloatsProcessor)
165 Записывает в LargeComposition значение LargeArchetype.GetCompositionBitSetChecked()
166 Записывает в CreateLargeProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
167 Вызывает CreateLargeProcessor->SetShouldAllowMultipleInstances(true)
168 Вызывает CreateLargeProcessor->SetProcessingPhase(PhaseToRun)
169 Вызывает CreateLargeProcessor->GetEntityCreationRequirements().AddCreatedArchetype(LargeComposition)
170 Записывает в CreateLargeProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating LargeArchetype"); TArray<FMassEntityHandle> Entities; EntityManager->BatchReserveEntities(NumToSpawn, Entities); for (int32 i = 0; i < NumToSpawn; ++i) { Context.BuildEntity(LargeArchetype, Entities[i]); } UE_LOGF(LogMassComplexTest, Log, "End Creating LargeArchetype"); }
183 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateLargeProcessor)
186 Возвращает true
```

<a id="sym-955582"></a>

## FMassComplexTest::FComplex_CreateEntitiesParallel::SetUp::__anon0fd1a0ab0202

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 127 · function

```
FMassComplexTest::FComplex_CreateEntitiesParallel::SetUp::__anon0fd1a0ab0202(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 127–140

```
126 Захват лямбды — [this]
128 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Creating IntsArchetype")
130 Объявляет — TArray<FMassEntityHandle> Entities;
131 Вызывает EntityManager->BatchReserveEntities(NumToSpawn, Entities)
132 Цикл — for (int32 i = 0; i < NumToSpawn; ++i)
134   Вызывает Context.BuildEntity(IntsArchetype, Entities[i])
135   Объявляет — FMassEntityView EntityView(ExecuteEntityManager, Entities[i]);
136   Записывает в EntityView.GetFragmentData<FTestFragment_Int>().Value значение 1
139 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Creating IntsArchetype")
```

<a id="sym-955583"></a>

## FMassComplexTest::FComplex_CreateEntitiesParallel::SetUp::__anon0fd1a0ab0302

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 149 · function

```
FMassComplexTest::FComplex_CreateEntitiesParallel::SetUp::__anon0fd1a0ab0302(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 149–162

```
148 Захват лямбды — [this]
150 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Creating FloatsArchetype")
152 Объявляет — TArray<FMassEntityHandle> Entities;
153 Вызывает EntityManager->BatchReserveEntities(NumToSpawn, Entities)
154 Цикл — for (int32 i = 0; i < NumToSpawn; ++i)
156   Вызывает Context.BuildEntity(FloatsArchetype, Entities[i])
157   Объявляет — FMassEntityView EntityView(ExecuteEntityManager, Entities[i]);
158   Записывает в EntityView.GetFragmentData<FTestFragment_Float>().Value значение 1.0f
161 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Creating FloatsArchetype")
```

<a id="sym-955584"></a>

## FMassComplexTest::FComplex_CreateEntitiesParallel::SetUp::__anon0fd1a0ab0402

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 171 · function

```
FMassComplexTest::FComplex_CreateEntitiesParallel::SetUp::__anon0fd1a0ab0402(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 171–182

```
170 Захват лямбды — [this]
172 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Creating LargeArchetype")
174 Объявляет — TArray<FMassEntityHandle> Entities;
175 Вызывает EntityManager->BatchReserveEntities(NumToSpawn, Entities)
176 Цикл — for (int32 i = 0; i < NumToSpawn; ++i)
178   Вызывает Context.BuildEntity(LargeArchetype, Entities[i])
181 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Creating LargeArchetype")
```

<a id="sym-955585"></a>

## FMassComplexTest::FComplex_CreateEntitiesParallel::Update

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 189 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesParallel::Update()
```

AST · строки 189–193

```
191 Вызывает Super::Update()
192 Возвращает true
```

<a id="sym-955586"></a>

## FMassComplexTest::FComplex_CreateEntitiesParallel::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 195 · function

```
void FMassComplexTest::FComplex_CreateEntitiesParallel::VerifyLatentResults()
```

AST · строки 195–222

```
197 Вызывает Super::VerifyLatentResults()
199 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
202   Объявляет — const int32 IntsCount = EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype);
203   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in IntsArchetype"), IntsCount, NumToSpawn)
205   Объявляет — const int32 FloatsCount = EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype);
206   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in FloatsArchetype"), FloatsCount, NumToSpawn)
208   Объявляет — const int32 LargeCount = EntityManager->DebugGetArchetypeEntitiesCount(LargeArchetype);
209   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in LargeArchetype"), LargeCount, NumToSpawn)
213 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateIntsProcessor)
214 Вызывает CreateIntsProcessor->MarkAsGarbage()
215 Записывает в CreateIntsProcessor значение nullptr
216 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateFloatsProcessor)
217 Вызывает CreateFloatsProcessor->MarkAsGarbage()
218 Записывает в CreateFloatsProcessor значение nullptr
219 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateLargeProcessor)
220 Вызывает CreateLargeProcessor->MarkAsGarbage()
221 Записывает в CreateLargeProcessor значение nullptr
```

<a id="sym-955587"></a>

## FMassComplexTest::FComplex_CreateEntitiesParallelWithProcessingQueue::SetUp

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 228 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesParallelWithProcessingQueue::SetUp()
```

AST · строки 228–235

```
230 Если (!FComplex_CreateEntitiesParallel::SetUp())
232   Возвращает false
234 Возвращает true
```

<a id="sym-955588"></a>

## FMassComplexTest::FComplex_CreateEntitiesDuringQuery::PopulatePhasesConfig

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 255 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesDuringQuery::PopulatePhasesConfig()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 255–258

```
257 Возвращает true
```

<a id="sym-955589"></a>

## FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 260 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp()
```

AST · строки 260–319

```
262 Если (!Super::SetUp())
264   Возвращает false
267 Записывает в TestObserver значение NewTestProcessor<UMassTestProcessorBase>(EntityManager)
268 Вызывает TestObserver->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
269 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
270 Вызывает ObserverManager.AddObserverInstance(FTestFragment_Float::StaticStruct(), EMassObservedOperationFlags::CreateEntity, TestObserver)
271 Записывает в TestObserver->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { UE_LOGF(LogMassComplexTest, Log, "Observing Created Entities"); TestObserver->EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { NumEntitiesObserved++; } }); UE_LOGF(LogMassComplexTest, Log, "End Observing Created Entities"); }
286 Объявляет — TArray<FMassEntityHandle> Created;
287 Вызывает Created.Reserve(NumToSpawn)
288 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, NumToSpawn, Created)
290 Записывает в FloatsComposition значение FloatsArchetype.GetCompositionBitSetChecked()
291 Записывает в LargeComposition значение LargeArchetype.GetCompositionBitSetChecked()
293 Записывает в CreateEntitiesProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
294 Вызывает CreateEntitiesProcessor->SetShouldAllowMultipleInstances(true)
295 Вызывает CreateEntitiesProcessor->SetProcessingPhase(PhaseToRun)
296 Вызывает CreateEntitiesProcessor->CallInitialize(GetTransientPackage(), EntityManager->AsShared())
297 Вызывает CreateEntitiesProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
298 Вызывает CreateEntitiesProcessor->EntityQuery.AddCreatedArchetype(FloatsComposition)
299 Вызывает CreateEntitiesProcessor->EntityQuery.AddCreatedArchetype(LargeComposition)
301 Записывает в CreateEntitiesProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating Entities During Query"); CreateEntitiesProcessor->EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { Context.CreateEntity(FloatsArchetype); Context.CreateEntity(LargeArchetype); } }); UE_LOGF(LogMassComplexTest, Log, "End Creating Entities During Query"); }
316 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateEntitiesProcessor)
318 Возвращает true
```

<a id="sym-955590"></a>

## FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0502

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 272 · function

```
FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0502(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 272–284

```
271 Захват лямбды — [this]
273 Вызывает UE_LOGF(LogMassComplexTest, Log, "Observing Created Entities")
275 Вызывает TestObserver->EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { NumEntitiesObserved++; } })
283 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Observing Created Entities")
```

<a id="sym-955591"></a>

## FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0502::__anon0fd1a0ab0602

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 276 · function

```
FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0502::__anon0fd1a0ab0602(FMassExecutionContext& Context)
```

Лямбда AST · строки 276–281

```
275 Захват лямбды — [this]
277 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
279   Операция — NumEntitiesObserved++
```

<a id="sym-955592"></a>

## FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0702

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 302 · function

```
FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0702(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 302–315

```
301 Захват лямбды — [this]
303 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Creating Entities During Query")
305 Вызывает CreateEntitiesProcessor->EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { Context.CreateEntity(FloatsArchetype); Context.CreateEntity(LargeArchetype); } })
314 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Creating Entities During Query")
```

<a id="sym-955593"></a>

## FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0702::__anon0fd1a0ab0802

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 306 · function

```
FMassComplexTest::FComplex_CreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0702::__anon0fd1a0ab0802(FMassExecutionContext& Context)
```

Лямбда AST · строки 306–312

```
305 Захват лямбды — [this]
307 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
309   Вызывает Context.CreateEntity(FloatsArchetype)
310   Вызывает Context.CreateEntity(LargeArchetype)
```

<a id="sym-955594"></a>

## FMassComplexTest::FComplex_CreateEntitiesDuringQuery::Update

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 321 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesDuringQuery::Update()
```

AST · строки 321–325

```
323 Вызывает Super::Update()
324 Возвращает true
```

<a id="sym-955595"></a>

## FMassComplexTest::FComplex_CreateEntitiesDuringQuery::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 327 · function

```
void FMassComplexTest::FComplex_CreateEntitiesDuringQuery::VerifyLatentResults()
```

AST · строки 327–347

```
329 Вызывает Super::VerifyLatentResults()
331 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
333   Объявляет — const int32 IntsCount = EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype);
334   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in IntsArchetype"), IntsCount, NumToSpawn)
336   Объявляет — const int32 FloatsCount = EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype);
337   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in FloatsArchetype"), FloatsCount, NumToSpawn)
338   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of observed entities to match number created"), FloatsCount, NumEntitiesObserved)
340   Объявляет — const int32 LargeCount = EntityManager->DebugGetArchetypeEntitiesCount(LargeArchetype);
341   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in LargeArchetype"), LargeCount, NumToSpawn)
344 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateEntitiesProcessor)
345 Вызывает CreateEntitiesProcessor->MarkAsGarbage()
346 Записывает в CreateEntitiesProcessor значение nullptr
```

<a id="sym-955596"></a>

## FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::PopulatePhasesConfig

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 365 · function

```
bool FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::PopulatePhasesConfig()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 365–368

```
367 Возвращает true
```

<a id="sym-955597"></a>

## FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 370 · function

```
bool FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp()
```

AST · строки 370–415

```
372 Если (!Super::SetUp())
374   Возвращает false
377 Объявляет — TArray<FMassEntityHandle> Created;
378 Вызывает Created.Reserve(NumToSpawn)
379 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, NumToSpawn, Created)
381 Записывает в FloatsComposition значение FloatsArchetype.GetCompositionBitSetChecked()
382 Записывает в LargeComposition значение LargeArchetype.GetCompositionBitSetChecked()
384 Записывает в CreateEntitiesProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
385 Вызывает CreateEntitiesProcessor->SetShouldAllowMultipleInstances(true)
386 Вызывает CreateEntitiesProcessor->SetProcessingPhase(PhaseToRun)
387 Вызывает CreateEntitiesProcessor->CallInitialize(GetTransientPackage(), EntityManager->AsShared())
388 Вызывает CreateEntitiesProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
390 Записывает в CreateEntitiesProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { CreateEntitiesProcessor->EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { DeferredEntityManager.CreateEntity(FloatsArchetype); } ); Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { DeferredEntityManager.CreateEntity(LargeArchetype); } ); } }); }
412 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateEntitiesProcessor)
414 Возвращает true
```

<a id="sym-955598"></a>

## FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0902

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 391 · function

```
FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0902(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 391–411

```
390 Захват лямбды — [this]
392 Вызывает CreateEntitiesProcessor->EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { DeferredEntityManager.CreateEntity(FloatsArchetype); } ); Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { DeferredEntityManager.CreateEntity(LargeArchetype); } ); } })
```

<a id="sym-955599"></a>

## FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0902::__anon0fd1a0ab0a02

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 393 · function

```
FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0902::__anon0fd1a0ab0a02(FMassExecutionContext& Context)
```

Лямбда AST · строки 393–410

```
392 Захват лямбды — [this]
394 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
396   Вызывает Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { DeferredEntityManager.CreateEntity(FloatsArchetype); } )
403   Вызывает Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { DeferredEntityManager.CreateEntity(LargeArchetype); } )
```

<a id="sym-955600"></a>

## FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0902::__anon0fd1a0ab0a02::__anon0fd1a0ab0b02

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 398 · function

```
FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0902::__anon0fd1a0ab0a02::__anon0fd1a0ab0b02(FMassEntityManager& DeferredEntityManager)
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [this]
399 Вызывает DeferredEntityManager.CreateEntity(FloatsArchetype)
```

<a id="sym-955601"></a>

## FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0902::__anon0fd1a0ab0a02::__anon0fd1a0ab0c02

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 405 · function

```
FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::SetUp::__anon0fd1a0ab0902::__anon0fd1a0ab0a02::__anon0fd1a0ab0c02(FMassEntityManager& DeferredEntityManager)
```

Лямбда AST · строки 405–407

```
404 Захват лямбды — [this]
406 Вызывает DeferredEntityManager.CreateEntity(LargeArchetype)
```

<a id="sym-955602"></a>

## FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::Update

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 417 · function

```
bool FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::Update()
```

AST · строки 417–421

```
419 Вызывает Super::Update()
420 Возвращает true
```

<a id="sym-955603"></a>

## FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 423 · function

```
void FMassComplexTest::FComplex_DeferredCreateEntitiesDuringQuery::VerifyLatentResults()
```

AST · строки 423–442

```
425 Вызывает Super::VerifyLatentResults()
427 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
429   Объявляет — const int32 IntsCount = EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype);
430   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in IntsArchetype"), IntsCount, NumToSpawn)
432   Объявляет — const int32 FloatsCount = EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype);
433   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in FloatsArchetype"), FloatsCount, NumToSpawn)
435   Объявляет — const int32 LargeCount = EntityManager->DebugGetArchetypeEntitiesCount(LargeArchetype);
436   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in LargeArchetype"), LargeCount, NumToSpawn)
439 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateEntitiesProcessor)
440 Вызывает CreateEntitiesProcessor->MarkAsGarbage()
441 Записывает в CreateEntitiesProcessor значение nullptr
```

<a id="sym-955604"></a>

## FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::PopulatePhasesConfig

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 465 · function

```
bool FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::PopulatePhasesConfig()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 465–468

```
467 Возвращает true
```

<a id="sym-955605"></a>

## FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::SetUp

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 470 · function

```
bool FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::SetUp()
```

AST · строки 470–542

```
472 Если (!Super::SetUp())
474   Возвращает false
477 Записывает в IntsComposition значение IntsArchetype.GetCompositionBitSetChecked()
478 Записывает в CreateIntsProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
479 Вызывает CreateIntsProcessor->SetShouldAllowMultipleInstances(true)
480 Вызывает CreateIntsProcessor->SetProcessingPhase(PhaseToRun)
481 Вызывает CreateIntsProcessor->GetEntityCreationRequirements().AddCreatedArchetype(IntsComposition)
482 Записывает в CreateIntsProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating IntsArchetype"); TArray<FMassEntityHandle> Created; Created.Reserve(NumToSpawn); EntityManager->BatchReserveEntities(NumToSpawn, Created); for (int32 i = 0; i < NumToSpawn; ++i) { Context.BuildEntity(IntsArchetype, Created[i]); } UE_LOGF(LogMassComplexTest, Log, "End Creating IntsArchetype"); }
496 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateIntsProcessor)
498 Записывает в FloatsComposition значение FloatsArchetype.GetCompositionBitSetChecked()
499 Записывает в CreateFloatsProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
500 Вызывает CreateFloatsProcessor->SetShouldAllowMultipleInstances(true)
501 Вызывает CreateFloatsProcessor->SetProcessingPhase(PhaseToRun)
502 Вызывает CreateFloatsProcessor->GetEntityCreationRequirements().AddCreatedArchetype(FloatsComposition)
503 Записывает в CreateFloatsProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating FloatsArchetype"); TArray<FMassEntityHandle> Created; Created.Reserve(NumToSpawn); EntityManager->BatchReserveEntities(NumToSpawn, Created); for (int32 i = 0; i < NumToSpawn; ++i) { Context.BuildEntity(FloatsArchetype, Created[i]); } UE_LOGF(LogMassComplexTest, Log, "End Creating FloatsArchetype"); }
517 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateFloatsProcessor)
519 Записывает в LargeComposition значение LargeArchetype.GetCompositionBitSetChecked()
520 Записывает в CreateLargeProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
521 Вызывает CreateLargeProcessor->SetShouldAllowMultipleInstances(true)
522 Вызывает CreateLargeProcessor->SetProcessingPhase(PhaseToRun)
523 Вызывает CreateLargeProcessor->GetEntityCreationRequirements().AddCreatedArchetype(LargeComposition)
524 Записывает в CreateLargeProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating LargeArchetype"); TArray<FMassEntityHandle> Created; Created.Reserve(NumToSpawn); EntityManager->BatchReserveEntities(NumToSpawn, Created); for (int32 i = 0; i < NumToSpawn; ++i) { Context.BuildEntity(LargeArchetype, Created[i]); } UE_LOGF(LogMassComplexTest, Log, "End Creating LargeArchetype"); }
538 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateLargeProcessor)
541 Возвращает true
```

<a id="sym-955606"></a>

## FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::SetUp::__anon0fd1a0ab0d02

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 483 · function

```
FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::SetUp::__anon0fd1a0ab0d02(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 483–495

```
482 Захват лямбды — [this]
484 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Creating IntsArchetype")
486 Объявляет — TArray<FMassEntityHandle> Created;
487 Вызывает Created.Reserve(NumToSpawn)
488 Вызывает EntityManager->BatchReserveEntities(NumToSpawn, Created)
489 Цикл — for (int32 i = 0; i < NumToSpawn; ++i)
491   Вызывает Context.BuildEntity(IntsArchetype, Created[i])
494 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Creating IntsArchetype")
```

<a id="sym-955607"></a>

## FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::SetUp::__anon0fd1a0ab0e02

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 504 · function

```
FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::SetUp::__anon0fd1a0ab0e02(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 504–516

```
503 Захват лямбды — [this]
505 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Creating FloatsArchetype")
507 Объявляет — TArray<FMassEntityHandle> Created;
508 Вызывает Created.Reserve(NumToSpawn)
509 Вызывает EntityManager->BatchReserveEntities(NumToSpawn, Created)
510 Цикл — for (int32 i = 0; i < NumToSpawn; ++i)
512   Вызывает Context.BuildEntity(FloatsArchetype, Created[i])
515 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Creating FloatsArchetype")
```

<a id="sym-955608"></a>

## FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::SetUp::__anon0fd1a0ab0f02

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 525 · function

```
FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::SetUp::__anon0fd1a0ab0f02(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 525–537

```
524 Захват лямбды — [this]
526 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Creating LargeArchetype")
528 Объявляет — TArray<FMassEntityHandle> Created;
529 Вызывает Created.Reserve(NumToSpawn)
530 Вызывает EntityManager->BatchReserveEntities(NumToSpawn, Created)
531 Цикл — for (int32 i = 0; i < NumToSpawn; ++i)
533   Вызывает Context.BuildEntity(LargeArchetype, Created[i])
536 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Creating LargeArchetype")
```

<a id="sym-955609"></a>

## FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::Update

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 544 · function

```
bool FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::Update()
```

AST · строки 544–548

```
546 Вызывает Super::Update()
547 Возвращает true
```

<a id="sym-955610"></a>

## FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 550 · function

```
void FMassComplexTest::FComplex_BatchedCreateEntitiesParallel::VerifyLatentResults()
```

AST · строки 550–575

```
552 Вызывает Super::VerifyLatentResults()
554 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
556   Объявляет — const int32 IntsCount = EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype);
557   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in IntsArchetype"), IntsCount, NumToSpawn)
559   Объявляет — const int32 FloatsCount = EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype);
560   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in FloatsArchetype"), FloatsCount, NumToSpawn)
562   Объявляет — const int32 LargeCount = EntityManager->DebugGetArchetypeEntitiesCount(LargeArchetype);
563   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in LargeArchetype"), LargeCount, NumToSpawn)
566 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateIntsProcessor)
567 Вызывает CreateIntsProcessor->MarkAsGarbage()
568 Записывает в CreateIntsProcessor значение nullptr
569 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateFloatsProcessor)
570 Вызывает CreateFloatsProcessor->MarkAsGarbage()
571 Записывает в CreateFloatsProcessor значение nullptr
572 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateLargeProcessor)
573 Вызывает CreateLargeProcessor->MarkAsGarbage()
574 Записывает в CreateLargeProcessor значение nullptr
```

<a id="sym-955611"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::PopulatePhasesConfig

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 602 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesDeferred::PopulatePhasesConfig()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 602–605

```
604 Возвращает true
```

<a id="sym-955612"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 607 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp()
```

AST · строки 607–670

```
609 Если (!Super::SetUp())
611   Возвращает false
614 Записывает в CreateIntsProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
615 Вызывает CreateIntsProcessor->SetShouldAllowMultipleInstances(true)
616 Вызывает CreateIntsProcessor->SetProcessingPhase(PhaseToRun)
617 Записывает в CreateIntsProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating IntsArchetype"); for (int32 i = 0; i < NumToSpawn; ++i) { DeferredEntityManager.CreateEntity(IntsArchetype); } UE_LOGF(LogMassComplexTest, Log, "End Creating IntsArchetype"); } ); }
631 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateIntsProcessor)
633 Записывает в CreateFloatsProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
634 Вызывает CreateFloatsProcessor->SetShouldAllowMultipleInstances(true)
635 Вызывает CreateFloatsProcessor->SetProcessingPhase(PhaseToRun)
636 Записывает в CreateFloatsProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating FloatsArchetype"); for (int32 i = 0; i < NumToSpawn; ++i) { DeferredEntityManager.CreateEntity(FloatsArchetype); } UE_LOGF(LogMassComplexTest, Log, "End Creating FloatsArchetype"); } ); }
650 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateFloatsProcessor)
652 Записывает в CreateLargeProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
653 Вызывает CreateLargeProcessor->SetShouldAllowMultipleInstances(true)
654 Вызывает CreateLargeProcessor->SetProcessingPhase(PhaseToRun)
655 Записывает в CreateLargeProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { for (int32 i = 0; i < NumToSpawn; ++i) { Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { DeferredEntityManager.CreateEntity(LargeArchetype); } ); } }
667 Вызывает PhaseManager->RegisterDynamicProcessor(*CreateLargeProcessor)
669 Возвращает true
```

<a id="sym-955613"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1002

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 618 · function

```
FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1002(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 618–630

```
617 Захват лямбды — [this]
619 Вызывает Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating IntsArchetype"); for (int32 i = 0; i < NumToSpawn; ++i) { DeferredEntityManager.CreateEntity(IntsArchetype); } UE_LOGF(LogMassComplexTest, Log, "End Creating IntsArchetype"); } )
```

<a id="sym-955614"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1002::__anon0fd1a0ab1102

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 621 · function

```
FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1002::__anon0fd1a0ab1102(FMassEntityManager& DeferredEntityManager)
```

Лямбда AST · строки 621–628

```
620 Захват лямбды — [this]
622 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Creating IntsArchetype")
623 Цикл — for (int32 i = 0; i < NumToSpawn; ++i)
625   Вызывает DeferredEntityManager.CreateEntity(IntsArchetype)
627 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Creating IntsArchetype")
```

<a id="sym-955615"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1202

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 637 · function

```
FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1202(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 637–649

```
636 Захват лямбды — [this]
638 Вызывает Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { UE_LOGF(LogMassComplexTest, Log, "Begin Creating FloatsArchetype"); for (int32 i = 0; i < NumToSpawn; ++i) { DeferredEntityManager.CreateEntity(FloatsArchetype); } UE_LOGF(LogMassComplexTest, Log, "End Creating FloatsArchetype"); } )
```

<a id="sym-955616"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1202::__anon0fd1a0ab1302

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 640 · function

```
FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1202::__anon0fd1a0ab1302(FMassEntityManager& DeferredEntityManager)
```

Лямбда AST · строки 640–647

```
639 Захват лямбды — [this]
641 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Creating FloatsArchetype")
642 Цикл — for (int32 i = 0; i < NumToSpawn; ++i)
644   Вызывает DeferredEntityManager.CreateEntity(FloatsArchetype)
646 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Creating FloatsArchetype")
```

<a id="sym-955617"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1402

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 656 · function

```
FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1402(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 656–666

```
655 Захват лямбды — [this]
657 Цикл — for (int32 i = 0; i < NumToSpawn; ++i)
659   Вызывает Context.Defer().PushCommand<FMassDeferredCreateCommand>( [this](FMassEntityManager& DeferredEntityManager) { DeferredEntityManager.CreateEntity(LargeArchetype); } )
```

<a id="sym-955618"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1402::__anon0fd1a0ab1502

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 661 · function

```
FMassComplexTest::FComplex_CreateEntitiesDeferred::SetUp::__anon0fd1a0ab1402::__anon0fd1a0ab1502(FMassEntityManager& DeferredEntityManager)
```

Лямбда AST · строки 661–663

```
660 Захват лямбды — [this]
662 Вызывает DeferredEntityManager.CreateEntity(LargeArchetype)
```

<a id="sym-955619"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::Update

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 672 · function

```
bool FMassComplexTest::FComplex_CreateEntitiesDeferred::Update()
```

AST · строки 672–676

```
674 Вызывает Super::Update()
675 Возвращает true
```

<a id="sym-955620"></a>

## FMassComplexTest::FComplex_CreateEntitiesDeferred::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 678 · function

```
void FMassComplexTest::FComplex_CreateEntitiesDeferred::VerifyLatentResults()
```

AST · строки 678–703

```
680 Вызывает Super::VerifyLatentResults()
682 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
684   Объявляет — const int32 IntsCount = EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype);
685   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in IntsArchetype"), IntsCount, NumToSpawn)
687   Объявляет — const int32 FloatsCount = EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype);
688   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in FloatsArchetype"), FloatsCount, NumToSpawn)
690   Объявляет — const int32 LargeCount = EntityManager->DebugGetArchetypeEntitiesCount(LargeArchetype);
691   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected number of entities created in LargeArchetype"), LargeCount, NumToSpawn)
694 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateIntsProcessor)
695 Вызывает CreateIntsProcessor->MarkAsGarbage()
696 Записывает в CreateIntsProcessor значение nullptr
697 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateFloatsProcessor)
698 Вызывает CreateFloatsProcessor->MarkAsGarbage()
699 Записывает в CreateFloatsProcessor значение nullptr
700 Вызывает PhaseManager->UnregisterDynamicProcessor(*CreateLargeProcessor)
701 Вызывает CreateLargeProcessor->MarkAsGarbage()
702 Записывает в CreateLargeProcessor значение nullptr
```

<a id="sym-955621"></a>

## FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::PopulatePhasesConfig

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 719 · function

```
bool FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::PopulatePhasesConfig()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 719–722

```
721 Возвращает true
```

<a id="sym-955622"></a>

## FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::SetUp

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 724 · function

```
bool FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::SetUp()
```

AST · строки 724–777

```
727 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("mass.FullyParallel")))
729   Записывает в bOldFullyParallel значение CVar->GetBool()
730   Вызывает CVar->Set(false, ECVF_SetByCode)
734 Если (!Super::SetUp())
736   Возвращает false
740 Объявляет — TArray<FMassEntityHandle> Created;
741 Вызывает Created.Reserve(NumToSpawn)
742 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, NumToSpawn, Created)
745 Записывает в DestroyEntitiesProcessor значение NewObject<UMassTestProcessorBase>(GetTransientPackage())
746 Вызывает DestroyEntitiesProcessor->SetShouldAllowMultipleInstances(true)
747 Вызывает DestroyEntitiesProcessor->SetProcessingPhase(PhaseToRun)
748 Вызывает DestroyEntitiesProcessor->CallInitialize(GetTransientPackage(), EntityManager->AsShared())
753 Вызывает DestroyEntitiesProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
755 Записывает в DestroyEntitiesProcessor->ExecutionFunction значение [this](FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context) { UE_LOGF(LogMassComplexTest, Log, "Begin Destroying Entities (CVar Synchronous)"); DestroyEntitiesProcessor->EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassEntityHandle Entity = Context.GetEntity(EntityIt); // Direct access to EntityManager (Main Buffer). // This is safe because mass.FullyParallel=false ensures this runs on the GameThread. Context.Defer().DestroyEntity(Entity); } }); UE_LOGF(LogMassComplexTest, Log, "End Destroying Entities (CVar Synchronous)"); }
774 Вызывает PhaseManager->RegisterDynamicProcessor(*DestroyEntitiesProcessor)
776 Возвращает true
```

<a id="sym-955623"></a>

## FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::SetUp::__anon0fd1a0ab1602

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 756 · function

```
FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::SetUp::__anon0fd1a0ab1602(FMassEntityManager& ExecuteEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 756–772

```
755 Захват лямбды — [this]
757 Вызывает UE_LOGF(LogMassComplexTest, Log, "Begin Destroying Entities (CVar Synchronous)")
759 Вызывает DestroyEntitiesProcessor->EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassEntityHandle Entity = Context.GetEntity(EntityIt); // Direct access to EntityManager (Main Buffer). // This is safe because mass.FullyParallel=false ensures this runs on the GameThread. Context.Defer().DestroyEntity(Entity); } })
771 Вызывает UE_LOGF(LogMassComplexTest, Log, "End Destroying Entities (CVar Synchronous)")
```

<a id="sym-955624"></a>

## FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::SetUp::__anon0fd1a0ab1602::__anon0fd1a0ab1702

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 760 · function

```
FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::SetUp::__anon0fd1a0ab1602::__anon0fd1a0ab1702(FMassExecutionContext& Context)
```

Лямбда AST · строки 760–769

```
759 Захват лямбды — [this]
761 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
763   Объявляет — FMassEntityHandle Entity = Context.GetEntity(EntityIt);
767   Вызывает Context.Defer().DestroyEntity(Entity)
```

<a id="sym-955625"></a>

## FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::Update

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 779 · function

```
bool FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::Update()
```

AST · строки 779–783

```
781 Вызывает Super::Update()
782 Возвращает true
```

<a id="sym-955626"></a>

## FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassComplexTest.cpp, строка 785 · function

```
void FMassComplexTest::FComplex_DestroyEntitiesDuringQuery::VerifyLatentResults()
```

AST · строки 785–803

```
787 Вызывает Super::VerifyLatentResults()
789 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
790   Объявляет — const int32 IntsCount = EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype);
791   Вызывает AITEST_EQUAL_LATENT(TEXT("Expected IntsArchetype count to be 0 after synchronous destruction"), IntsCount, 0)
794 Вызывает PhaseManager->UnregisterDynamicProcessor(*DestroyEntitiesProcessor)
795 Вызывает DestroyEntitiesProcessor->MarkAsGarbage()
796 Записывает в DestroyEntitiesProcessor значение nullptr
799 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("mass.FullyParallel")))
801   Вызывает CVar->Set(bOldFullyParallel, ECVF_SetByCode)
```

<a id="sym-955627"></a>

## FMassCompositeProcessorTest::FCompositeProcessorTest_Empty::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCompositeProcessorTest.cpp, строка 19 · function

```
bool FMassCompositeProcessorTest::FCompositeProcessorTest_Empty::InstantTest()
```

AST · строки 19–29

```
21 Вызывает CA_ASSUME(EntityManager)
23 Объявляет — UMassCompositeProcessor* CompositeProcessor = NewObject<UMassCompositeProcessor>();
24 Вызывает check(CompositeProcessor)
25 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*DeltaSeconds=*/0.f);
27 Вызывает UE::Mass::Executor::Run(*CompositeProcessor, ProcessingContext)
28 Возвращает true
```

<a id="sym-955628"></a>

## FMassCompositeProcessorTest::FCompositeProcessorTest_NoWork::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCompositeProcessorTest.cpp, строка 38 · function

```
bool FMassCompositeProcessorTest::FCompositeProcessorTest_NoWork::InstantTest()
```

AST · строки 38–93

```
40 Вызывает CA_ASSUME(EntityManager)
42 Объявляет — UMassCompositeProcessor* CompositeProcessor = NewObject<UMassCompositeProcessor>();
43 Вызывает check(CompositeProcessor)
45 Объявляет — int TimesExecuted = 0;
46 Объявляет — FMassExecuteFunction QueryExecFunction = [&TimesExecuted](FMassExecutionContext& Context) { ++TimesExecuted; };
52 Объявляет — TArray<UMassProcessor*> Processors;
53 Цикл — for (int i = 0; i < 3; ++i)
55   Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
56   Записывает в Processor->ForEachEntityChunkExecutionFunction значение QueryExecFunction
58   Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
59   Вызывает Processors.Add(Processor)
62 Вызывает CompositeProcessor->SetChildProcessors(Processors)
65 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*DeltaSeconds=*/0.f);
66 Вызывает UE::Mass::Executor::Run(*CompositeProcessor, ProcessingContext)
67 Вызывает AITEST_EQUAL("None of the execution functions should have been executed", TimesExecuted, 0)
71 Объявляет — constexpr int32 NumberOfEntitieToCreate = 17;
72 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
73 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, NumberOfEntitieToCreate, EntitiesCreated)
75 Записывает в TimesExecuted значение 0
77 Объявляет — TArray<TObjectPtr<UMassProcessor>> Processors;
78 Цикл — for (int i = 0; i < 3; ++i)
80   Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
81   Записывает в Processor->ForEachEntityChunkExecutionFunction значение QueryExecFunction
82   Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
83   Вызывает Processors.Add(Processor)
86 Вызывает CompositeProcessor->SetChildProcessors(MoveTemp(Processors))
89 Вызывает UE::Mass::Executor::Run(*CompositeProcessor, ProcessingContext)
90 Вызывает AITEST_EQUAL("None of the execution functions should have been executed", TimesExecuted, 0)
92 Возвращает true
```

<a id="sym-955629"></a>

## FMassCompositeProcessorTest::FCompositeProcessorTest_NoWork::InstantTest::__anon9813c5060102

Source/Developer/MassEntityTestSuite/Private/MassCompositeProcessorTest.cpp, строка 47 · function

```
FMassCompositeProcessorTest::FCompositeProcessorTest_NoWork::InstantTest::__anon9813c5060102(FMassExecutionContext& Context)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [&TimesExecuted]
48 Операция — ++TimesExecuted
```

<a id="sym-955630"></a>

## FMassCompositeProcessorTest::FCompositeProcessorTest_MultipleSubProcessors::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCompositeProcessorTest.cpp, строка 99 · function

```
bool FMassCompositeProcessorTest::FCompositeProcessorTest_MultipleSubProcessors::InstantTest()
```

AST · строки 99–133

```
101 Вызывает CA_ASSUME(EntityManager)
103 Вызывает EntityManager->CreateEntity(IntsArchetype)
105 Объявляет — UMassCompositeProcessor* CompositeProcessor = NewObject<UMassCompositeProcessor>();
106 Вызывает check(CompositeProcessor)
108 Объявляет — int ExpectedResult = 0;
109 Объявляет — int Result = 0;
111 Объявляет — TArray<UMassProcessor*> Processors;
112 Цикл — for (int i = 0; i < 3; ++i)
114   Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
115   Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
116   Объявляет — int Value = (int)FMath::Pow(10.f, float(i));
117   Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&Result, Value](FMassExecutionContext& Context) { Result += Value; }
121   Обновляет ExpectedResult операцией += с Value
123   Вызывает Processors.Add(Processor)
126 Вызывает CompositeProcessor->SetChildProcessors(Processors)
129 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*DeltaSeconds=*/0.f);
130 Вызывает UE::Mass::Executor::Run(*CompositeProcessor, ProcessingContext)
131 Вызывает AITEST_EQUAL("All of the child processors should get run", Result, ExpectedResult)
132 Возвращает true
```

<a id="sym-955631"></a>

## FMassCompositeProcessorTest::FCompositeProcessorTest_MultipleSubProcessors::InstantTest::__anon9813c5060202

Source/Developer/MassEntityTestSuite/Private/MassCompositeProcessorTest.cpp, строка 118 · function

```
FMassCompositeProcessorTest::FCompositeProcessorTest_MultipleSubProcessors::InstantTest::__anon9813c5060202(FMassExecutionContext& Context)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [&Result, Value]
119 Обновляет Result операцией += с Value
```

<a id="sym-955632"></a>

## UE::Mass::Test::CreationContext::FCreationContextTest::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCreationContextTest.cpp, строка 20 · function

```
bool UE::Mass::Test::CreationContext::FCreationContextTest::InstantTest()
```

AST · строки 20–38

```
22 Объявляет — constexpr int32 IntEntitiesToSpawnCount = 6;
23 Объявляет — constexpr int32 FloatEntitiesToSpawnCount = 7;
25 Объявляет — TArray<FMassEntityHandle> Entities;
26 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContextInt = EntityManager->BatchCreateEntities(IntsArchetype, IntEntitiesToSpawnCount, Entities);
27 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContextFloat = EntityManager->BatchCreateEntities(FloatsArchetype, FloatEntitiesToSpawnCount, Entities);
28 Объявляет — const int32 NumDifferentArchetypesUsed = 2;
30 Вызывает AITEST_EQUAL(TEXT("Two back to back entity creation operations should result in the same creation context"), CreationContextInt, CreationContextFloat)
31 Вызывает AITEST_TRUE(TEXT("CreationContext's entity collection should be still valid since we only created two consistent collections of entities") , CreationContextInt->DebugAreEntityCollectionsUpToDate())
34 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections = CreationContextInt->GetEntityCollections(*EntityManager.Get());
35 Вызывает AITEST_EQUAL(TEXT("We expect the number of resulting collections to match expectations"), EntityCollections.Num(), NumDifferentArchetypesUsed)
37 Возвращает true
```

<a id="sym-955633"></a>

## UE::Mass::Test::CreationContext::FManualCreate::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCreationContextTest.cpp, строка 44 · function

```
bool UE::Mass::Test::CreationContext::FManualCreate::InstantTest()
```

AST · строки 44–78

```
46 Объявляет — constexpr int32 IntEntitiesToSpawnCount = 6;
47 Объявляет — constexpr int32 FloatEntitiesToSpawnCount = 7;
48 Объявляет — int NumDifferentArchetypesUsed = 0;
50 Объявляет — TArray<FMassEntityHandle> Entities;
51 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> ObtainedContext = EntityManager->GetOrMakeCreationContext();
53 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> ObtainedContextCopy = EntityManager->GetOrMakeCreationContext();
54 Вызывает AITEST_EQUAL(TEXT("Two back to back creation context fetching should result in the same instance"), ObtainedContext, ObtainedContextCopy)
58 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContextInt = EntityManager->BatchCreateEntities(IntsArchetype, IntEntitiesToSpawnCount, Entities);
59 Вызывает AITEST_EQUAL(TEXT("Creating entities should return the original context"), ObtainedContext, CreationContextInt)
60 Операция — ++NumDifferentArchetypesUsed
63 Вызывает AITEST_TRUE(TEXT("CreationContext's entity collection should be still valid at this moment since we only added one entity collection/array") , ObtainedContext->DebugAreEntityCollectionsUpToDate())
67 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> TempContext = EntityManager->BatchCreateEntities(IntsArchetype, IntEntitiesToSpawnCount, Entities);
68 Вызывает AITEST_EQUAL(TEXT("Creating entities should return the original context"), ObtainedContext, TempContext)
70 Вызывает AITEST_TRUE(TEXT("CreationContext's entity collection should be still valid, because we're only piling up consistent entity collections") , TempContext->DebugAreEntityCollectionsUpToDate())
74 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections = ObtainedContext->GetEntityCollections(*EntityManager.Get());
75 Вызывает AITEST_EQUAL(TEXT("We expect the number of resulting collections to match expectations"), EntityCollections.Num(), NumDifferentArchetypesUsed)
77 Возвращает true
```

<a id="sym-955634"></a>

## UE::Mass::Test::CreationContext::FManualBuild::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassCreationContextTest.cpp, строка 84 · function

```
bool UE::Mass::Test::CreationContext::FManualBuild::InstantTest()
```

AST · строки 84–120

```
86 Объявляет — constexpr int32 FloatEntitiesToSpawnCount = 7;
87 Объявляет — int NumDifferentArchetypesUsed = 0;
89 Объявляет — TArray<FTestFragment_Float> Payload;
90 Цикл — for (int Index = 0; Index < FloatEntitiesToSpawnCount; ++Index)
92   Вызывает Payload.Add(FTestFragment_Float(float(Index)))
95 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> ObtainedContext = EntityManager->GetOrMakeCreationContext();
97 Объявляет — TArray<FMassEntityHandle> Entities;
98 Вызывает EntityManager->BatchReserveEntities(FloatEntitiesToSpawnCount, Entities)
100 Объявляет — FStructArrayView PayloadView(Payload);
101 Объявляет — TArray<FMassArchetypeEntityCollectionWithPayload> EntityCollections;
102 Вызывает FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(*EntityManager, Entities, FMassArchetypeEntityCollection::NoDuplicates , FMassGenericPayloadView(MakeArrayView(&PayloadView, 1)), EntityCollections)
105 Вызывает checkf(EntityCollections.Num() == 1, TEXT("We expect TargetEntities to only contain archetype-less entities, ones that need to be built"))
108 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchBuildEntities(EntityCollections[0], FMassFragmentBitSet(FTestFragment_Float::StaticStruct()));
109 Вызывает AITEST_EQUAL(TEXT("Creating entities should return the original context"), ObtainedContext, CreationContext)
110 Операция — ++NumDifferentArchetypesUsed
113 Вызывает AITEST_TRUE(TEXT("CreationContext's entity collection should be still valid at this moment since we only added one entity collection/array") , ObtainedContext->DebugAreEntityCollectionsUpToDate())
116 Объявляет — TArray<FMassArchetypeEntityCollection> ContextEntityCollections = ObtainedContext->GetEntityCollections(*EntityManager.Get());
117 Вызывает AITEST_EQUAL(TEXT("We expect the number of resulting collections to match expectations"), ContextEntityCollections.Num(), NumDifferentArchetypesUsed)
119 Возвращает true
```

<a id="sym-955635"></a>

## FMassDependencySolverTest::GetProcessorName

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 16 · function

```
FName FMassDependencySolverTest::GetProcessorName()
```

AST · строки 16–19

```
18 Возвращает T::StaticClass()->GetFName()
```

<a id="sym-955636"></a>

## FMassDependencySolverTest::FDependencySolverBase::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 27 · function

```
bool FMassDependencySolverTest::FDependencySolverBase::SetUp()
```

AST · строки 27–37

```
29 Записывает в EntityManager значение MakeShareable(new FMassEntityManager())
30 Вызывает Processors.Reset()
32 Вызывает EntityManager->GetTypeManager().RegisterType<FTestSharedFragment_Int>()
33 Вызывает EntityManager->GetTypeManager().RegisterType<UMassTestWorldSubsystem>()
34 Вызывает EntityManager->GetTypeManager().RegisterType<UMassTestParallelSubsystem>()
36 Возвращает true
```

<a id="sym-955637"></a>

## FMassDependencySolverTest::FDependencySolverBase::Solve

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 39 · function

```
void FMassDependencySolverTest::FDependencySolverBase::Solve()
```

AST · строки 39–44

```
41 Вызывает Result.Reset()
42 Объявляет — FMassProcessorDependencySolver Solver(MakeArrayView((UMassProcessor**)Processors.GetData(), Processors.Num()));
43 Вызывает Solver.ResolveDependencies(Result, EntityManager)
```

<a id="sym-955638"></a>

## FMassDependencySolverTest::FTrivialDependency::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 51 · function

```
bool FMassDependencySolverTest::FTrivialDependency::SetUp()
```

AST · строки 51–56

```
53 Вызывает FDependencySolverBase::SetUp()
54 Записывает в Proc значение Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager))
55 Возвращает true
```

<a id="sym-955639"></a>

## FMassDependencySolverTest::FTrivialDependency::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 58 · function

```
bool FMassDependencySolverTest::FTrivialDependency::InstantTest()
```

AST · строки 58–66

```
60 Вызывает Solve()
62 Вызывает AITEST_EQUAL("The results should contain only a single processor", Result.Num(), 1)
63 Вызывает AITEST_EQUAL("The sole processor should be the one we've added", Result[0].Processor, Proc)
65 Возвращает true
```

<a id="sym-955640"></a>

## FMassDependencySolverTest::FSimpleDependency::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 72 · function

```
bool FMassDependencySolverTest::FSimpleDependency::SetUp()
```

AST · строки 72–88

```
74 Вызывает FDependencySolverBase::SetUp()
76 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
77 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(GetProcessorName<UMassTestProcessor_C>())
81 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
82 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(GetProcessorName<UMassTestProcessor_A>())
85 Вызывает Processors.Add(NewTestProcessor<UMassTestProcessor_C>(EntityManager))
87 Возвращает true
```

<a id="sym-955641"></a>

## FMassDependencySolverTest::FSimpleDependency::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 90 · function

```
bool FMassDependencySolverTest::FSimpleDependency::InstantTest()
```

AST · строки 90–99

```
92 Вызывает Solve()
94 Вызывает AITEST_TRUE("C is expected to be first", Result[0].Name == GetProcessorName<UMassTestProcessor_C>())
95 Вызывает AITEST_TRUE("A is expected to be second", Result[1].Name == GetProcessorName<UMassTestProcessor_A>())
96 Вызывает AITEST_TRUE("B is expected to be third", Result[2].Name == GetProcessorName<UMassTestProcessor_B>())
98 Возвращает true
```

<a id="sym-955642"></a>

## FMassDependencySolverTest::FMissingDependency::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 105 · function

```
bool FMassDependencySolverTest::FMissingDependency::SetUp()
```

AST · строки 105–121

```
107 Вызывает FDependencySolverBase::SetUp()
109 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
110 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(TEXT("NonExistingDependency"))
113 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
114 Вызывает Proc->GetMutableExecutionOrder().ExecuteBefore.Add(TEXT("NonExistingDependency2"))
115 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(GetProcessorName<UMassTestProcessor_C>())
118 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_C>(EntityManager));
120 Возвращает true
```

<a id="sym-955643"></a>

## FMassDependencySolverTest::FMissingDependency::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 123 · function

```
bool FMassDependencySolverTest::FMissingDependency::InstantTest()
```

AST · строки 123–135

```
125 Вызывает Solve()
130 Вызывает AITEST_TRUE("C is expected to be the first one", Result[0].Name == GetProcessorName<UMassTestProcessor_C>())
131 Вызывает AITEST_TRUE("Then B", Result[1].Name == GetProcessorName<UMassTestProcessor_B>())
132 Вызывает AITEST_TRUE("With A being last", Result[2].Name == GetProcessorName<UMassTestProcessor_A>())
134 Возвращает true
```

<a id="sym-955644"></a>

## FMassDependencySolverTest::FDeepGroup::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 141 · function

```
bool FMassDependencySolverTest::FDeepGroup::SetUp()
```

AST · строки 141–156

```
143 Вызывает FDependencySolverBase::SetUp()
145 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
146 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(TEXT("W.X.Y.Z"))
147 Записывает в Proc->GetMutableExecutionOrder().ExecuteInGroup значение TEXT("P.Q.R")
151 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
152 Записывает в Proc->GetMutableExecutionOrder().ExecuteInGroup значение TEXT("W.X.Y.Z")
155 Возвращает true
```

<a id="sym-955645"></a>

## FMassDependencySolverTest::FDeepGroup::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 158 · function

```
bool FMassDependencySolverTest::FDeepGroup::InstantTest()
```

AST · строки 158–175

```
160 Вызывает Solve()
163 Цикл — for (int32 i = 0; i < Result.Num(); ++i)
165   Если (Result[i].NodeType != FMassProcessorOrderInfo::EDependencyNodeType::Processor)
167     Вызывает Result.RemoveAt(i--, EAllowShrinking::No)
171 Вызывает AITEST_TRUE("B is expected to be first", Result[0].Name == GetProcessorName<UMassTestProcessor_B>())
172 Вызывает AITEST_TRUE("A is expected to be second", Result[1].Name == GetProcessorName<UMassTestProcessor_A>())
174 Возвращает true
```

<a id="sym-955646"></a>

## FMassDependencySolverTest::FComplexScenario::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 181 · function

```
bool FMassDependencySolverTest::FComplexScenario::SetUp()
```

AST · строки 181–217

```
183 Вызывает FDependencySolverBase::SetUp()
185 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
186 Записывает в Proc->GetMutableExecutionOrder().ExecuteInGroup значение TEXT("X.Z")
187 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(TEXT("X.Y"))
188 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(UMassTestProcessor_E::StaticClass()->GetFName())
192 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
193 Записывает в Proc->GetMutableExecutionOrder().ExecuteInGroup значение TEXT("X.Y")
197 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_C>(EntityManager));
198 Записывает в Proc->GetMutableExecutionOrder().ExecuteInGroup значение TEXT("X.Y")
202 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_D>(EntityManager));
203 Вызывает Proc->GetMutableExecutionOrder().ExecuteBefore.Add(UMassTestProcessor_A::StaticClass()->GetFName())
204 Вызывает Proc->GetMutableExecutionOrder().ExecuteBefore.Add(TEXT("X.Y"))
208 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_E>(EntityManager));
209 Записывает в Proc->GetMutableExecutionOrder().ExecuteInGroup значение TEXT("X.Z")
213 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_F>(EntityManager));
214 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(UMassTestProcessor_A::StaticClass()->GetFName())
216 Возвращает true
```

<a id="sym-955647"></a>

## FMassDependencySolverTest::FComplexScenario::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 219 · function

```
bool FMassDependencySolverTest::FComplexScenario::InstantTest()
```

AST · строки 219–237

```
221 Вызывает Solve()
223 Вызывает AITEST_TRUE("None of the processors should have been pruned", Result.Num() == Processors.Num())
225 Цикл — for (int32 i = 0; i < Result.Num(); ++i)
227   Вызывает AITEST_EQUAL("We expect only processor nodes in the results", Result[i].NodeType, FMassProcessorOrderInfo::EDependencyNodeType::Processor)
230 Вызывает AITEST_TRUE("D is the only fully dependency-less processor so should be first", Result[0].Name == GetProcessorName<UMassTestProcessor_D>())
231 Вызывает AITEST_TRUE("B and C come next", (Result[1].Name == GetProcessorName<UMassTestProcessor_B>() || Result[2].Name == GetProcessorName<UMassTestProcessor_B>()) && (Result[1].Name == GetProcessorName<UMassTestProcessor_C>() || Result[2].Name == GetProcessorName<UMassTestProcessor_C>()))
232 Вызывает AITEST_TRUE("Following by E", Result[3].Name == GetProcessorName<UMassTestProcessor_E>())
233 Вызывает AITEST_TRUE("Then A", Result[4].Name == GetProcessorName<UMassTestProcessor_A>())
234 Вызывает AITEST_TRUE("F is last", Result[5].Name == GetProcessorName<UMassTestProcessor_F>())
236 Возвращает true
```

<a id="sym-955648"></a>

## FMassDependencySolverTest::FThreadUnsafeWriteLinkedEntityFragment::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 243 · function

```
bool FMassDependencySolverTest::FThreadUnsafeWriteLinkedEntityFragment::SetUp()
```

AST · строки 243–274

```
245 Вызывает FDependencySolverBase::SetUp()
247 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
250 Вызывает Proc->EntityQuery.AddLinkedEntityRequirement<FTestFragment_Int, FMassEntityLinkFragment>(EMassFragmentAccess::ReadWrite)
253 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_E>(EntityManager));
254 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
257 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
258 Вызывает Proc->EntityQuery.AddLinkedEntityRequirement<FTestFragment_Int, FMassEntityLinkFragment>(EMassFragmentAccess::ReadWrite)
261 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_C>(EntityManager));
262 Вызывает Proc->EntityQuery.AddLinkedEntityRequirement<FTestFragment_Int, FMassEntityLinkFragment>(EMassFragmentAccess::ReadWrite)
265 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_D>(EntityManager));
266 Вызывает Proc->EntityQuery.AddLinkedEntityRequirement<FTestFragment_Int, FMassEntityLinkFragment>(EMassFragmentAccess::ReadWrite)
269 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_F>(EntityManager));
270 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
273 Возвращает true
```

<a id="sym-955649"></a>

## FMassDependencySolverTest::FThreadUnsafeWriteLinkedEntityFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 276 · function

```
bool FMassDependencySolverTest::FThreadUnsafeWriteLinkedEntityFragment::InstantTest()
```

AST · строки 276–292

```
278 Вызывает Solve()
280 Объявляет — int32 EmptyCount = 0;
281 Перебор — for (const FMassProcessorOrderInfo& OrderInfo : Result)
283   Если (OrderInfo.Dependencies.IsEmpty())
285     Операция — EmptyCount++
289 Вызывает AITEST_TRUE("Dependent processor chain should have exactly one independent processor", EmptyCount == 1)
291 Возвращает true
```

<a id="sym-955650"></a>

## FMassDependencySolverTest::FThreadUnsafeWriteIndirectFragment::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 298 · function

```
bool FMassDependencySolverTest::FThreadUnsafeWriteIndirectFragment::SetUp()
```

AST · строки 298–324

```
300 Вызывает FDependencySolverBase::SetUp()
302 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_E>(EntityManager));
303 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
306 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
308 Вызывает Proc->EntityQuery.AddIndirectFragmentRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
311 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_EntityHandle>(EMassFragmentAccess::ReadOnly)
314 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
315 Вызывает Proc->EntityQuery.AddIndirectFragmentRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
316 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_EntityHandle>(EMassFragmentAccess::ReadOnly)
319 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_C>(EntityManager));
320 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
323 Возвращает true
```

<a id="sym-955651"></a>

## FMassDependencySolverTest::FThreadUnsafeWriteIndirectFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 326 · function

```
bool FMassDependencySolverTest::FThreadUnsafeWriteIndirectFragment::InstantTest()
```

AST · строки 326–342

```
328 Вызывает Solve()
330 Объявляет — int32 EmptyCount = 0;
331 Перебор — for (const FMassProcessorOrderInfo& OrderInfo : Result)
333   Если (OrderInfo.Dependencies.IsEmpty())
335     Операция — EmptyCount++
339 Вызывает AITEST_TRUE("Dependent processor chain should have exactly one independent processor", EmptyCount == 1)
341 Возвращает true
```

<a id="sym-955652"></a>

## FMassDependencySolverTest::FThreadUnsafeWriteSubsystem::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 348 · function

```
bool FMassDependencySolverTest::FThreadUnsafeWriteSubsystem::SetUp()
```

AST · строки 348–361

```
350 Вызывает FDependencySolverBase::SetUp()
352 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
353 Вызывает Proc->EntityQuery.AddSubsystemRequirement<UMassTestWorldSubsystem>(EMassFragmentAccess::ReadWrite)
356 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
357 Вызывает Proc->EntityQuery.AddSubsystemRequirement<UMassTestWorldSubsystem>(EMassFragmentAccess::ReadWrite)
360 Возвращает true
```

<a id="sym-955653"></a>

## FMassDependencySolverTest::FThreadUnsafeWriteSubsystem::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 363 · function

```
bool FMassDependencySolverTest::FThreadUnsafeWriteSubsystem::InstantTest()
```

AST · строки 363–370

```
365 Вызывает Solve()
367 Вызывает AITEST_TRUE("Dependency between processors is expected", Result[0].Dependencies.IsEmpty() != Result[1].Dependencies.IsEmpty())
369 Возвращает true
```

<a id="sym-955654"></a>

## FMassDependencySolverTest::FThreadSafeWriteSubsystem::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 376 · function

```
bool FMassDependencySolverTest::FThreadSafeWriteSubsystem::SetUp()
```

AST · строки 376–389

```
378 Вызывает FDependencySolverBase::SetUp()
380 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
381 Вызывает Proc->EntityQuery.AddSubsystemRequirement<UMassTestParallelSubsystem>(EMassFragmentAccess::ReadWrite)
384 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
385 Вызывает Proc->EntityQuery.AddSubsystemRequirement<UMassTestParallelSubsystem>(EMassFragmentAccess::ReadWrite)
388 Возвращает true
```

<a id="sym-955655"></a>

## FMassDependencySolverTest::FThreadSafeWriteSubsystem::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 391 · function

```
bool FMassDependencySolverTest::FThreadSafeWriteSubsystem::InstantTest()
```

AST · строки 391–398

```
393 Вызывает Solve()
395 Вызывает AITEST_TRUE("No dependency between processors is expected", Result[0].Dependencies.IsEmpty() && Result[1].Dependencies.IsEmpty())
397 Возвращает true
```

<a id="sym-955656"></a>

## FMassDependencySolverTest::FBadInput_Empty::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 404 · function

```
bool FMassDependencySolverTest::FBadInput_Empty::InstantTest()
```

AST · строки 404–409

```
406 Вызывает Solve()
407 Вызывает AITEST_TRUE("Empty input should be handled gracefully", Result.Num() == 0)
408 Возвращает true
```

<a id="sym-955657"></a>

## FMassDependencySolverTest::FBadInput_Null::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 415 · function

```
bool FMassDependencySolverTest::FBadInput_Null::InstantTest()
```

AST · строки 415–425

```
417 Вызывает Processors.Reset()
418 Вызывает Processors.Add(nullptr)
420 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("nullptr found in Processors"), 1)
421 Вызывает Solve()
423 Вызывает AITEST_TRUE("Single nullptr input should be handled gracefully", Result.Num() == 0)
424 Возвращает true
```

<a id="sym-955658"></a>

## FMassDependencySolverTest::FBadInput_MultipleNulls::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 431 · function

```
bool FMassDependencySolverTest::FBadInput_MultipleNulls::InstantTest()
```

AST · строки 431–443

```
433 Вызывает Processors.Reset()
434 Вызывает Processors.Add(nullptr)
435 Вызывает Processors.Add(nullptr)
436 Вызывает Processors.Add(nullptr)
438 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("nullptr found in Processors"), 3)
439 Вызывает Solve()
441 Вызывает AITEST_TRUE("Multiple nullptr inputs should be handled gracefully", Result.Num() == 0)
442 Возвращает true
```

<a id="sym-955659"></a>

## FMassDependencySolverTest::FBadInput_MixedNulls::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 449 · function

```
bool FMassDependencySolverTest::FBadInput_MixedNulls::InstantTest()
```

AST · строки 449–462

```
451 Вызывает Processors.Reset()
452 Вызывает Processors.Add(nullptr)
453 Вызывает Processors.Add(NewTestProcessor<UMassTestProcessor_A>(EntityManager))
454 Вызывает Processors.Add(nullptr)
455 Вызывает Processors.Add(NewTestProcessor<UMassTestProcessor_B>(EntityManager))
457 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("nullptr found in Processors"), 2)
458 Вызывает Solve()
460 Вызывает AITEST_TRUE("Mixed nullptr and proper inputs should be handled gracefully", Result.Num() == 2)
461 Возвращает true
```

<a id="sym-955660"></a>

## FMassDependencySolverTest::FBadInput_Duplicates::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 468 · function

```
bool FMassDependencySolverTest::FBadInput_Duplicates::InstantTest()
```

AST · строки 468–480

```
470 Вызывает Processors.Reset()
471 Вызывает Processors.Add(NewTestProcessor<UMassTestProcessor_A>(EntityManager))
472 Вызывает Processors.Add(NewTestProcessor<UMassTestProcessor_A>(EntityManager))
473 Вызывает Processors.Add(NewTestProcessor<UMassTestProcessor_A>(EntityManager))
475 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("already registered. Duplicates are not supported"), 2)
476 Вызывает Solve()
478 Вызывает AITEST_TRUE("Duplicates in input should be handled gracefully", Result.Num() == 1)
479 Возвращает true
```

<a id="sym-955661"></a>

## FMassDependencySolverTest::FGroupNamesGeneration::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 486 · function

```
bool FMassDependencySolverTest::FGroupNamesGeneration::InstantTest()
```

AST · строки 486–509

```
488 Объявляет — TArray<FString> SubGroupNames;
489 Объявляет — FName EmptyName;
490 Вызывает FMassProcessorDependencySolver::CreateSubGroupNames(EmptyName, SubGroupNames)
492 Вызывает AITEST_TRUE("Empty group name is supported", SubGroupNames.Num() > 0)
493 Вызывает AITEST_TRUE("Empty group name handled like any other name", SubGroupNames[0] == EmptyName.ToString())
495 Вызывает FMassProcessorDependencySolver::CreateSubGroupNames(TEXT("X"), SubGroupNames)
496 Вызывает AITEST_TRUE("Trivial group name is supported", SubGroupNames.Num() > 0)
497 Вызывает AITEST_TRUE("Trivial group name shouldn\'t get decorated", SubGroupNames[0] == TEXT("X"))
499 Вызывает FMassProcessorDependencySolver::CreateSubGroupNames(TEXT("W.X.Y.Z"), SubGroupNames)
500 Вызывает AITEST_TRUE("Complex group name should be result in a number of group names equal to group name\'s depth", SubGroupNames.Num() == 4)
501 Вызывает AITEST_TRUE("Group name W.X.Y.Z should contain subgroup W", SubGroupNames.Find(TEXT("W")) != INDEX_NONE)
502 Вызывает AITEST_TRUE("Group name W.X.Y.Z should contain subgroup W.X", SubGroupNames.Find(TEXT("W.X")) != INDEX_NONE)
503 Вызывает AITEST_TRUE("Group name W.X.Y.Z should contain subgroup W.X.Y", SubGroupNames.Find(TEXT("W.X.Y")) != INDEX_NONE)
504 Вызывает AITEST_TRUE("Group name W.X.Y.Z should contain subgroup W.X.Y.Z", SubGroupNames.Find(TEXT("W.X.Y.Z")) != INDEX_NONE)
505 Вызывает AITEST_TRUE("Split up of group name W.X.Y.Z should result in a given order" , SubGroupNames[0] == TEXT("W") && SubGroupNames[1] == TEXT("W.X") && SubGroupNames[2] == TEXT("W.X.Y") && SubGroupNames[3] == TEXT("W.X.Y.Z"))
508 Возвращает true
```

<a id="sym-955662"></a>

## FMassDependencySolverTest::FCircularDependency::SetUp

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 515 · function

```
bool FMassDependencySolverTest::FCircularDependency::SetUp()
```

AST · строки 515–546

```
517 Вызывает FDependencySolverBase::SetUp()
518 Объявляет — TSharedRef<FMassEntityManager> EntityManagerRef = EntityManager.ToSharedRef();
521 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
522 Вызывает Proc->EntityQuery.Initialize(EntityManagerRef)
523 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
524 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(GetProcessorName<UMassTestProcessor_D>())
527 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
528 Вызывает Proc->EntityQuery.Initialize(EntityManagerRef)
529 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
530 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(GetProcessorName<UMassTestProcessor_A>())
533 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_C>(EntityManager));
534 Вызывает Proc->EntityQuery.Initialize(EntityManagerRef)
535 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
536 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(GetProcessorName<UMassTestProcessor_B>())
539 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_D>(EntityManager));
540 Вызывает Proc->EntityQuery.Initialize(EntityManagerRef)
541 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
542 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(GetProcessorName<UMassTestProcessor_C>())
545 Возвращает true
```

<a id="sym-955663"></a>

## FMassDependencySolverTest::FCircularDependency::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassDependencyTest.cpp, строка 548 · function

```
bool FMassDependencySolverTest::FCircularDependency::InstantTest()
```

AST · строки 548–567

```
551 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("Detected processing dependency cycle"), 1)
552 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("Encountered processing dependency cycle"), 1)
554 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("group: None"), 4)
555 Вызывает Solve()
558 Вызывает AITEST_TRUE("The first processor has no dependencies", Result[0].Dependencies.IsEmpty())
559 Цикл — for (int i = 1; i < Result.Num(); ++i)
561   Объявляет — const auto& ResultNode = Result[i];
562   Вызывает AITEST_EQUAL("The subsequent processors has only one dependency", ResultNode.Dependencies.Num(), 1)
563   Вызывает AITEST_EQUAL("The subsequent processors depend only on the previous one", ResultNode.Dependencies[0], Result[i - 1].Name)
566 Возвращает true
```

<a id="sym-955664"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsAddTrivial::PopulatePhasesConfig

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 28 · function

```
bool FMassDynamicProcessorsTest::FDynamicProcessorsAddTrivial::PopulatePhasesConfig()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–32

```
31 Возвращает true
```

<a id="sym-955665"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsAddTrivial::Update

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 34 · function

```
bool FMassDynamicProcessorsTest::FDynamicProcessorsAddTrivial::Update()
```

AST · строки 34–59

```
36 Вызывает Super::Update()
38 Если (TickIndex == AddDynamicProcessorOnTickIndex)
41   Записывает в DynamicProcessor значение NewTestProcessor<UMassTestProcessorBase>(EntityManager)
42   Записывает в DynamicProcessor->ExecutionFunction значение [this](FMassEntityManager& InEntityManager, FMassExecutionContext& Context) { ++NumberOfTimesTicked; }
49   Если (CompletionEvent)
51     Вызывает CompletionEvent->Wait()
53   Вызывает PhaseManager->RegisterDynamicProcessor(*DynamicProcessor)
54   Записывает в WeakDynamicProcessor значение DynamicProcessor
58 Возвращает TickIndex >= AllowedTicksCount + AddDynamicProcessorOnTickIndex
```

<a id="sym-955666"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsAddTrivial::Update::__anon2c38254b0102

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 43 · function

```
FMassDynamicProcessorsTest::FDynamicProcessorsAddTrivial::Update::__anon2c38254b0102(FMassEntityManager& InEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [this]
44 Операция — ++NumberOfTimesTicked
```

<a id="sym-955667"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsAddTrivial::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 61 · function

```
void FMassDynamicProcessorsTest::FDynamicProcessorsAddTrivial::VerifyLatentResults()
```

AST · строки 61–65

```
63 Вызывает Super::VerifyLatentResults()
64 Вызывает AITEST_EQUAL_LATENT("Expecting the dynamic processor to be ticked the predicted number of times", NumberOfTimesTicked, AllowedTicksCount)
```

<a id="sym-955668"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsRemoveTrivial::FDynamicProcessorsRemoveTrivial

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 76 · function

```
FMassDynamicProcessorsTest::FDynamicProcessorsRemoveTrivial::FDynamicProcessorsRemoveTrivial()
```

Выполняет присваивание AllowedTicksCount из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в AllowedTicksCount значение 1
```

<a id="sym-955669"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsRemoveTrivial::Update

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 81 · function

```
bool FMassDynamicProcessorsTest::FDynamicProcessorsRemoveTrivial::Update()
```

AST · строки 81–98

```
83 Вызывает Super::Update()
85 Если (TickIndex == AddDynamicProcessorOnTickIndex + AllowedTicksCount)
89   Если (CompletionEvent)
91     Вызывает CompletionEvent->Wait()
93   Вызывает PhaseManager->UnregisterDynamicProcessor(*DynamicProcessor)
97 Возвращает TickIndex >= AllowedTicksCount + AddDynamicProcessorOnTickIndex + ArbitraryNumberOfTicksAfterRemoval
```

<a id="sym-955670"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsAddGCShield::FDynamicProcessorsAddGCShield

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 107 · function

```
FMassDynamicProcessorsTest::FDynamicProcessorsAddGCShield::FDynamicProcessorsAddGCShield()
```

Выполняет присваивание AllowedTicksCount из 5. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в AllowedTicksCount значение 5
```

<a id="sym-955671"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsAddGCShield::Update

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 112 · function

```
bool FMassDynamicProcessorsTest::FDynamicProcessorsAddGCShield::Update()
```

AST · строки 112–117

```
114 Вызывает CA_ASSUME(GEngine)
115 Вызывает GEngine->Exec(World, TEXT("obj gc"))
116 Возвращает Super::Update()
```

<a id="sym-955672"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsAddGCShield::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 119 · function

```
void FMassDynamicProcessorsTest::FDynamicProcessorsAddGCShield::VerifyLatentResults()
```

AST · строки 119–123

```
121 Вызывает Super::VerifyLatentResults()
122 Вызывает AITEST_NOT_NULL_LATENT("Expecting the dynamic processor to be valid regardless of multiple garbage collections", WeakDynamicProcessor.Get())
```

<a id="sym-955673"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsRemoveGCShield::FDynamicProcessorsRemoveGCShield

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 132 · function

```
FMassDynamicProcessorsTest::FDynamicProcessorsRemoveGCShield::FDynamicProcessorsRemoveGCShield()
```

Выполняет присваивание AllowedTicksCount из 5. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в AllowedTicksCount значение 5
```

<a id="sym-955674"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsRemoveGCShield::Update

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 137 · function

```
bool FMassDynamicProcessorsTest::FDynamicProcessorsRemoveGCShield::Update()
```

AST · строки 137–142

```
139 Вызывает CA_ASSUME(GEngine)
140 Вызывает CollectGarbage(RF_NoFlags)
141 Возвращает Super::Update()
```

<a id="sym-955675"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorsRemoveGCShield::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 144 · function

```
void FMassDynamicProcessorsTest::FDynamicProcessorsRemoveGCShield::VerifyLatentResults()
```

AST · строки 144–149

```
146 Вызывает Super::VerifyLatentResults()
147 Вызывает AITEST_NOT_NULL_LATENT("Expecting the dynamic processor to have been set (test implementation verification)", DynamicProcessor)
148 Вызывает AITEST_NULL_LATENT("Expecting the dynamic processor to be removed by GC after we unregister it", WeakDynamicProcessor.Get())
```

<a id="sym-955676"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorMultipleInstances::PopulatePhasesConfig

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 165 · function

```
bool FMassDynamicProcessorsTest::FDynamicProcessorMultipleInstances::PopulatePhasesConfig()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 165–169

```
168 Возвращает true
```

<a id="sym-955677"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorMultipleInstances::Update

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 171 · function

```
bool FMassDynamicProcessorsTest::FDynamicProcessorMultipleInstances::Update()
```

AST · строки 171–200

```
173 Вызывает Super::Update()
175 Если (TickIndex == 1)
179   Если (CompletionEvent)
181     Вызывает CompletionEvent->Wait()
184   Цикл — for (int i = 0; i < NumberOfProcessorsToInstantiate; ++i)
186     Объявляет — UMassTestProcessorBase* DynamicProcessor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
187     Вызывает DynamicProcessor->SetShouldAllowMultipleInstances(true)
188     Записывает в DynamicProcessor->ExecutionFunction значение [this, i](FMassEntityManager& InEntityManager, FMassExecutionContext& Context) { AccumulatedValue += (i + 1); }
192     Обновляет ExpectedAccumulatedValue операцией += с (i + 1)
194     Вызывает PhaseManager->RegisterDynamicProcessor(*DynamicProcessor)
196   Обновляет ExpectedAccumulatedValue операцией *= с AllowedTicksCount
199 Возвращает TickIndex >= AllowedTicksCount + AddDynamicProcessorOnTickIndex
```

<a id="sym-955678"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorMultipleInstances::Update::__anon2c38254b0202

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 189 · function

```
FMassDynamicProcessorsTest::FDynamicProcessorMultipleInstances::Update::__anon2c38254b0202(FMassEntityManager& InEntityManager, FMassExecutionContext& Context)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [this, i]
190 Обновляет AccumulatedValue операцией += с (i + 1)
```

<a id="sym-955679"></a>

## FMassDynamicProcessorsTest::FDynamicProcessorMultipleInstances::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassDynamicProcessorsTest.cpp, строка 202 · function

```
void FMassDynamicProcessorsTest::FDynamicProcessorMultipleInstances::VerifyLatentResults()
```

AST · строки 202–206

```
204 Вызывает Super::VerifyLatentResults()
205 Вызывает AITEST_EQUAL_LATENT("Expecting the accumulated value to match the prediction", AccumulatedValue.load(), ExpectedAccumulatedValue)
```

<a id="sym-955680"></a>

## UE::Mass::Test::EntityBuilder::FSimpleBuild::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 26 · function

```
bool UE::Mass::Test::EntityBuilder::FSimpleBuild::InstantTest()
```

AST с фрагментами · строки 26–113

```
28 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
29   Объявляет — int32 EntitiesCreated = EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype);
31 Объявляет — int32 SomeCounter = 1;
32 Объявляет — int32 EntitiesCreatedThisStep = 0;
35 Объявляет — FEntityBuilder EntityBuilder(*EntityManager.Get());
36 Вызывает EntityBuilder.SetForceDeferredCommit(false) .Add_GetRef<FTestFragment_Int>(SomeCounter++)
38 Вызывает EntityBuilder.Commit()
39 Записывает в EntitiesCreatedThisStep значение 1
41 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
42   Вызывает AITEST_EQUAL("Number of entities created with basic use", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) - EntitiesCreated, EntitiesCreatedThisStep)
43   Записывает в EntitiesCreated значение EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype)
46 Объявляет — FEntityBuilder EntityBuilder(*EntityManager.Get());
47 Вызывает EntityBuilder.SetForceDeferredCommit(false)
49 Операция — ON_SCOPE_EXIT { EntityBuilder.Commit(); }
54 Вызывает EntityBuilder.Add_GetRef<FTestFragment_Int>(SomeCounter++)
56 Записывает в EntitiesCreatedThisStep значение 1
57 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
58   Вызывает AITEST_EQUAL("Number of entities created with ON_SCOPE_EXIT", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) - EntitiesCreated, EntitiesCreatedThisStep)
59   Записывает в EntitiesCreated значение EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype)
62 Объявляет — FScopedEntityBuilder EntityBuilder(*EntityManager.Get());
63 Вызывает EntityBuilder.SetForceDeferredCommit(false) .Add_GetRef<FTestFragment_Int>(SomeCounter++)
66 Записывает в EntitiesCreatedThisStep значение 1
67 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
68   Вызывает AITEST_EQUAL("Number of entities created with scoped builder", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) - EntitiesCreated, EntitiesCreatedThisStep)
69   Записывает в EntitiesCreated значение EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype)
72 Объявляет — FScopedEntityBuilder EntityBuilder(*EntityManager.Get());
73 Вызывает EntityBuilder.SetForceDeferredCommit(false) .Add_GetRef<FTestFragment_Int>(SomeCounter++)
76 Объявляет — FEntityBuilder EntityBuilder2 = EntityBuilder;
77 Вызывает EntityBuilder2.Commit()
79 Записывает в EntitiesCreatedThisStep значение 2
80 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
81   Вызывает AITEST_EQUAL("Number of entities created with with a scoped builder and its regular copy", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) - EntitiesCreated, EntitiesCreatedThisStep)
82   Записывает в EntitiesCreated значение EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype)
85 Объявляет — FEntityBuilder EntityBuilder(*EntityManager.Get());
86 Вызывает EntityBuilder.SetForceDeferredCommit(false) .Add_GetRef<FTestFragment_Int>(SomeCounter++)
88 Вызывает EntityBuilder.Commit()
90 Объявляет — FEntityBuilder EntityBuilder2 = EntityBuilder;
92 Записывает в EntitiesCreatedThisStep значение 1
93 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
94   Вызывает AITEST_EQUAL("Number of entities created with Commit and an abandoned copy of a builder", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) - EntitiesCreated, EntitiesCreatedThisStep)
95   Записывает в EntitiesCreated значение EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype)
98 Объявляет — FEntityBuilder EntityBuilder(*EntityManager.Get());
99 Вызывает EntityBuilder.SetForceDeferredCommit(false) .Add_GetRef<FTestFragment_Int>(SomeCounter++)
102 Объявляет — FEntityBuilder EntityBuilder2 = EntityBuilder;
103 Вызывает EntityBuilder2.Commit()
105 Вызывает EntityBuilder.Reset()
107 Записывает в EntitiesCreatedThisStep значение 1
108 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
109   Вызывает AITEST_EQUAL("Number of entities created with committed copy and abandoned original builder", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) - EntitiesCreated, EntitiesCreatedThisStep)
110   Записывает в EntitiesCreated значение EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype)
112 Возвращает true
```

<a id="sym-955681"></a>

## UE::Mass::Test::EntityBuilder::FAbort::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 119 · function

```
bool UE::Mass::Test::EntityBuilder::FAbort::InstantTest()
```

AST · строки 119–149

```
122 Объявляет — FEntityBuilder Builder(EntityManager.ToSharedRef());
123 Вызывает Builder.Add<FTestFragment_Int>()
124 Объявляет — FMassEntityHandle ReservedEntityHandle = Builder.GetEntityHandle();
126 Объявляет — const bool bValid = EntityManager->IsEntityValid(ReservedEntityHandle);
127 Вызывает AITEST_TRUE("Before committing the entity handle is reserved", bValid)
128 Объявляет — const bool bIsBuilt = EntityManager->IsEntityActive(ReservedEntityHandle);
129 Вызывает AITEST_FALSE("Before committing the entity is already created", bIsBuilt)
131 Вызывает Builder.Reset()
133 Объявляет — const bool bValid = EntityManager->IsEntityValid(ReservedEntityHandle);
134 Вызывает AITEST_FALSE("After resetting the entity handle is still valid", bValid)
137 Объявляет — FMassEntityHandle AbandonedEntityHandle;
139 Объявляет — FEntityBuilder Builder(EntityManager.ToSharedRef());
140 Вызывает Builder.Add<FTestFragment_Int>()
141 Записывает в AbandonedEntityHandle значение Builder.GetEntityHandle()
144 Объявляет — const bool bValid = EntityManager->IsEntityValid(AbandonedEntityHandle);
145 Вызывает AITEST_FALSE("After builder's destruction without committing the entity handle is still valid", bValid)
148 Возвращает true
```

<a id="sym-955682"></a>

## UE::Mass::Test::EntityBuilder::FOneliner::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 155 · function

```
bool UE::Mass::Test::EntityBuilder::FOneliner::InstantTest()
```

AST · строки 155–192

```
157 Объявляет — int32 TotalCountCreated = 0;
159 Объявляет — FMassEntityHandle CreatedEntity = EntityManager->MakeEntityBuilder() .SetForceDeferredCommit(false) .Add<FTestFragment_Int>().Commit();
162 Операция — ++TotalCountCreated
164 Объявляет — const bool bIsBuilt = EntityManager->IsEntityActive(CreatedEntity);
165 Вызывает AITEST_TRUE("The entity has been created", bIsBuilt)
166 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
167   Вызывает AITEST_TRUE("Only a single entity has been created", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) == TotalCountCreated)
171 Объявляет — FEntityBuilder EntityBuilder = EntityManager->MakeEntityBuilder() .SetForceDeferredCommit(false) .Add<FTestFragment_Int>();
174 Вызывает EntityBuilder.Commit()
175 Операция — ++TotalCountCreated
177 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
178   Вызывает AITEST_TRUE("The number of entities created matches expectations", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) == TotalCountCreated)
182 Вызывает EntityManager->MakeEntityBuilder().Add<FTestFragment_Int>()
185 Объявляет — FMassEntityHandle ReservedEntity = EntityManager->MakeEntityBuilder().Add<FTestFragment_Int>().GetEntityHandle();
187 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
188   Вызывает AITEST_EQUAL("The number of entities created after not committing builders", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype), TotalCountCreated)
191 Возвращает true
```

<a id="sym-955683"></a>

## UE::Mass::Test::EntityBuilder::FCopyBuilder::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 198 · function

```
bool UE::Mass::Test::EntityBuilder::FCopyBuilder::InstantTest()
```

AST · строки 198–231

```
200 Объявляет — const int32 ValueA = 1;
201 Объявляет — FEntityBuilder BuilderA(*EntityManager.Get());
202 Вызывает BuilderA.SetForceDeferredCommit(false)
203 Вызывает BuilderA.Add<FTestFragment_Int>(ValueA)
205 Объявляет — const int32 ValueB = ValueA + 1;
206 Объявляет — FEntityBuilder BuilderB = EntityManager->MakeEntityBuilder();
207 Вызывает BuilderB.SetForceDeferredCommit(false)
208 Вызывает BuilderB.Add<FTestFragment_Int>(ValueB)
211 Объявляет — FEntityBuilder BuilderC = BuilderA;
212 Записывает в BuilderC.GetOrCreate<FTestFragment_Int>().Value значение ValueB
214 Вызывает BuilderA.Commit()
215 Вызывает BuilderB.Commit()
216 Вызывает BuilderC.Commit()
218 Объявляет — FTestFragment_Int* FragmentA = EntityManager->GetFragmentDataPtr<FTestFragment_Int>(BuilderA.GetEntityHandle());
219 Вызывает AITEST_NOT_NULL("The original entity has the expected fragment", FragmentA)
220 Вызывает AITEST_EQUAL("The value of the original entity's fragment matches expectations", FragmentA->Value, ValueA)
222 Объявляет — FTestFragment_Int* FragmentB = EntityManager->GetFragmentDataPtr<FTestFragment_Int>(BuilderB.GetEntityHandle());
223 Вызывает AITEST_NOT_NULL("The copied entity has the expected fragment", FragmentB)
224 Вызывает AITEST_EQUAL("The value of the copied entity's fragment matches expectations", FragmentB->Value, ValueB)
226 Объявляет — FTestFragment_Int* FragmentC = EntityManager->GetFragmentDataPtr<FTestFragment_Int>(BuilderC.GetEntityHandle());
227 Вызывает AITEST_NOT_NULL("The other copied entity has the expected fragment", FragmentC)
228 Вызывает AITEST_EQUAL("The value of the other copied entity's fragment matches expectations", FragmentC->Value, FragmentB->Value)
230 Возвращает true
```

<a id="sym-955684"></a>

## UE::Mass::Test::EntityBuilder::FOverride::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 237 · function

```
bool UE::Mass::Test::EntityBuilder::FOverride::InstantTest()
```

AST · строки 237–267

```
239 Объявляет — FEntityBuilder BuilderA(*EntityManager.Get());
240 Вызывает BuilderA.Add<FTestFragment_Int>()
242 Объявляет — FEntityBuilder BuilderB(*EntityManager.Get());
243 Вызывает BuilderB.Add<FTestFragment_Float>()
245 Объявляет — FEntityBuilder BuilderC = BuilderB;
247 Объявляет — FMassEntityHandle EntityA = BuilderA.GetEntityHandle();
248 Объявляет — FMassEntityHandle EntityB = BuilderB.GetEntityHandle();
249 Объявляет — FMassEntityHandle EntityC = BuilderC.GetEntityHandle();
251 Вызывает AITEST_NOT_EQUAL("Entities reserved by different builders, A|B", EntityA, EntityB)
252 Вызывает AITEST_NOT_EQUAL("Entities reserved by different builders, A|C", EntityA, EntityC)
253 Вызывает AITEST_NOT_EQUAL("Entities reserved by different builders, B|C", EntityB, EntityC)
256 Записывает в BuilderB значение BuilderA
257 Объявляет — FMassEntityHandle EntityB2 = BuilderB.GetEntityHandle();
258 Вызывает AITEST_TRUE("The uncommitted (i.e. reserved) entity handle does not change with builder's config override", EntityB == EntityB2)
261 Вызывает BuilderC.Commit()
262 Записывает в BuilderC значение BuilderA
263 Объявляет — FMassEntityHandle EntityC2 = BuilderC.GetEntityHandle();
264 Вызывает AITEST_TRUE("The committed entity handle differs from the new one", EntityC != EntityC2)
266 Возвращает true
```

<a id="sym-955685"></a>

## UE::Mass::Test::EntityBuilder::FPassOver::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 273 · function

```
bool UE::Mass::Test::EntityBuilder::FPassOver::InstantTest()
```

AST · строки 273–368

```
276 Объявляет — FEntityBuilder BuilderA(*EntityManager.Get());
277 Вызывает BuilderA.Add<FTestFragment_Int>()
279 Объявляет — FMassEntityHandle EntityA = BuilderA.GetEntityHandle();
281 Объявляет — FMassEntityHandle EntityB;
283 Объявляет — FEntityBuilder BuilderB(*EntityManager.Get());
284 Вызывает BuilderB.Add<FTestFragment_Float>()
285 Записывает в EntityB значение BuilderB.GetEntityHandle()
286 Записывает в BuilderA значение MoveTemp(BuilderB)
290 Вызывает AITEST_TRUE("The original entity is invalid", EntityManager->IsEntityValid(EntityA) == false)
291 Вызывает AITEST_TRUE("The passed-over entity entity is valid", EntityManager->IsEntityValid(EntityB))
295 Объявляет — FEntityBuilder BuilderA(*EntityManager.Get());
296 Вызывает BuilderA.SetForceDeferredCommit(false)
297 Вызывает BuilderA.Add<FTestFragment_Int>()
299 Объявляет — FMassEntityHandle EntityA = BuilderA.Commit();
301 Объявляет — FMassEntityHandle EntityB;
303 Объявляет — FEntityBuilder BuilderB(*EntityManager.Get());
304 Вызывает BuilderB.Add<FTestFragment_Float>()
305 Записывает в EntityB значение BuilderB.GetEntityHandle()
306 Записывает в BuilderA значение MoveTemp(BuilderB)
310 Вызывает AITEST_TRUE("The original entity is valid, since it was committed", EntityManager->IsEntityValid(EntityA))
311 Вызывает AITEST_TRUE("The original entity is active", EntityManager->IsEntityActive(EntityA))
312 Вызывает AITEST_TRUE("The passed-over entity entity is valid", EntityManager->IsEntityValid(EntityB))
316 Объявляет — FEntityBuilder BuilderA(*EntityManager.Get());
317 Вызывает BuilderA.Add<FTestFragment_Int>()
319 Объявляет — FMassEntityHandle EntityA = BuilderA.GetEntityHandle();
321 Объявляет — FMassEntityHandle EntityB;
323 Объявляет — FEntityBuilder BuilderB(*EntityManager.Get());
324 Вызывает BuilderB.SetForceDeferredCommit(false)
325 Вызывает BuilderB.Add<FTestFragment_Float>()
326 Записывает в EntityB значение BuilderB.Commit()
327 Записывает в BuilderA значение MoveTemp(BuilderB)
331 Вызывает AITEST_TRUE("The original entity is valid", EntityManager->IsEntityValid(EntityA))
332 Вызывает AITEST_TRUE("The original entity is NOT active", EntityManager->IsEntityActive(EntityA) == false)
333 Вызывает AITEST_TRUE("The secondary entity entity is valid", EntityManager->IsEntityValid(EntityB))
334 Вызывает AITEST_TRUE("The secondary entity is active", EntityManager->IsEntityActive(EntityB))
338 Объявляет — FEntityBuilder BuilderA(*EntityManager.Get());
339 Вызывает BuilderA.SetForceDeferredCommit(false) .Add<FTestFragment_Int>()
342 Объявляет — FMassEntityHandle EntityA = BuilderA.Commit();
344 Объявляет — FMassEntityHandle EntityB;
346 Объявляет — FEntityBuilder BuilderB(*EntityManager.Get());
347 Вызывает BuilderB.SetForceDeferredCommit(false) .Add<FTestFragment_Float>()
349 Записывает в EntityB значение BuilderB.Commit()
350 Записывает в BuilderA значение MoveTemp(BuilderB)
354 Вызывает AITEST_TRUE("The original entity is valid", EntityManager->IsEntityValid(EntityA))
355 Вызывает AITEST_TRUE("The original entity is active", EntityManager->IsEntityActive(EntityA))
356 Вызывает AITEST_TRUE("The secondary entity entity is valid", EntityManager->IsEntityValid(EntityB))
357 Вызывает AITEST_TRUE("The secondary entity is active", EntityManager->IsEntityActive(EntityB))
360 Вызывает MASS_SCOPED_ENSURE_TEST("Trying to commit an already committed", 1)
361 Вызывает BuilderA.Commit()
363 Объявляет — FMassEntityHandle EntityA2 = BuilderA.GetEntityHandle();
364 Вызывает AITEST_TRUE("The entity handle is the same as the builder's that has been moved", EntityA2 == EntityB)
367 Возвращает true
```

<a id="sym-955686"></a>

## UE::Mass::Test::EntityBuilder::FBuilderReuse::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 374 · function

```
bool UE::Mass::Test::EntityBuilder::FBuilderReuse::InstantTest()
```

AST с фрагментами · строки 374–402

```
376 Объявляет — FEntityBuilder Builder = EntityManager->MakeEntityBuilder();
377 Вызывает Builder.SetForceDeferredCommit(false) .Add<FTestFragment_Int>()
380 Объявляет — auto TestBuilder = [this, &Builder](const FMassArchetypeHandle& ExpectedArchetype)-> bool { TArray<const FMassEntityHandle> Entities = { Builder.CommitAndReprepare() , Builder.CommitAndReprepare() }; const FMassArchetypeHandle LocalArchetype = Builder.GetArchetypeHandle(); AITEST_NOT_EQUAL("Two entities created sequentially", Entities[0], Entities[1]); AITEST_EQUAL("Entities' archetype", EntityManager->GetArchetypeForEntity(Entities[0]), EntityManager->GetArchetypeForEntity(Entities[1])); AITEST_EQUAL("Builders archetype and entities' archetype", Builder.GetArchetypeHandle(), EntityManager->GetArchetypeForEntity(Entities[0])) AITEST_TRUE("Archetype matches expectations", EntityManager->GetArchetypeForEntity(Entities[0]) == ExpectedArchetype); return true; };
395 Если (TestBuilder(IntsArchetype))
397   Вызывает Builder.Add<FTestFragment_Float>()
398   Возвращает TestBuilder(FloatsIntsArchetype)
401 Возвращает false
```

<a id="sym-955687"></a>

## UE::Mass::Test::EntityBuilder::FBuilderReuse::InstantTest::__anond16199d70102

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 381 · function

```
bool UE::Mass::Test::EntityBuilder::FBuilderReuse::InstantTest::__anond16199d70102(const FMassArchetypeHandle& ExpectedArchetype)
```

Лямбда AST с фрагментами · строки 381–393

```
380 Захват лямбды — [this, &Builder]
382 Объявляет — TArray<const FMassEntityHandle> Entities = { Builder.CommitAndReprepare() , Builder.CommitAndReprepare() };
387 Объявляет — const FMassArchetypeHandle LocalArchetype = Builder.GetArchetypeHandle();
388 Вызывает AITEST_NOT_EQUAL("Two entities created sequentially", Entities[0], Entities[1])
389 Вызывает AITEST_EQUAL("Entities' archetype", EntityManager->GetArchetypeForEntity(Entities[0]), EntityManager->GetArchetypeForEntity(Entities[1]))
390 Вызывает AITEST_EQUAL("Builders archetype and entities' archetype", Builder.GetArchetypeHandle(), EntityManager->GetArchetypeForEntity(Entities[0]))
391 Вызывает AITEST_TRUE("Archetype matches expectations", EntityManager->GetArchetypeForEntity(Entities[0]) == ExpectedArchetype)
392 Возвращает true
```

<a id="sym-955688"></a>

## UE::Mass::Test::EntityBuilder::FDuringProcessing::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 408 · function

```
bool UE::Mass::Test::EntityBuilder::FDuringProcessing::InstantTest()
```

AST · строки 408–454

```
410 Объявляет — constexpr int32 NumIterations = 5;
413 Вызывает EntityManager->CreateEntity(IntsArchetype)
415 Объявляет — TArray<FMassEntityHandle> EntityHandles;
417 Объявляет — constexpr int32 InitialValueToSet = 100;
418 Объявляет — int32 ValueToSet = InitialValueToSet;
419 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
420 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&ValueToSet, &EntityHandles](FMassExecutionContext& Context) { FEntityBuilder AsyncBuilder = Context.GetEntityManagerChecked().MakeEntityBuilder(); AsyncBuilder.Add<FTestFragment_Int>(ValueToSet++); EntityHandles.Add(AsyncBuilder.Commit()); }
426 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
428 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*DeltaSeconds=*/0.f, /*bFlushCommandBuffer=*/false);
430 Цикл — for (int32 Iteration = 0; Iteration < NumIterations; ++Iteration)
432   Вызывает Executor::RunProcessorsView(MakeArrayView(reinterpret_cast<UMassProcessor**>(&Processor), 1), ProcessingContext)
433   Вызывает AITEST_EQUAL(FString::Printf(TEXT("Number of entities after iteration %d"), Iteration), EntityHandles.Num(), Iteration + 1)
436 Цикл — for (int32 Iteration = 0; Iteration < NumIterations; ++Iteration)
438   Вызывает AITEST_FALSE(FString::Printf(TEXT("(NOT) Entity %d is `created`"), Iteration), EntityManager->IsEntityBuilt(EntityHandles[Iteration]))
441 Вызывает EntityManager->FlushCommands()
443 Цикл — for (int32 Iteration = 0; Iteration < NumIterations; ++Iteration)
445   Вызывает AITEST_TRUE(FString::Printf(TEXT("Entity %d is `created`"), Iteration), EntityManager->IsEntityBuilt(EntityHandles[Iteration]))
446   Вызывает AITEST_TRUE(FString::Printf(TEXT("Entity %d has the right archetype"), Iteration), EntityManager->GetArchetypeForEntity(EntityHandles[Iteration]) == IntsArchetype)
447   Если (Iteration + 1 < NumIterations)
449     Вызывает AITEST_FALSE(FString::Printf(TEXT("(NOT) Entity handles are the same %d"), Iteration), EntityHandles[Iteration] == EntityHandles[Iteration + 1])
453 Возвращает true
```

<a id="sym-955689"></a>

## UE::Mass::Test::EntityBuilder::FDuringProcessing::InstantTest::__anond16199d70202

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 421 · function

```
UE::Mass::Test::EntityBuilder::FDuringProcessing::InstantTest::__anond16199d70202(FMassExecutionContext& Context)
```

Лямбда AST · строки 421–425

```
420 Захват лямбды — [&ValueToSet, &EntityHandles]
422 Объявляет — FEntityBuilder AsyncBuilder = Context.GetEntityManagerChecked().MakeEntityBuilder();
423 Вызывает AsyncBuilder.Add<FTestFragment_Int>(ValueToSet++)
424 Вызывает EntityHandles.Add(AsyncBuilder.Commit())
```

<a id="sym-955690"></a>

## UE::Mass::Test::EntityBuilder::FSyncBuildingAsyncSubmission::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 460 · function

```
bool UE::Mass::Test::EntityBuilder::FSyncBuildingAsyncSubmission::InstantTest()
```

AST · строки 460–508

```
464 Вызывает EntityManager->CreateEntity(IntsArchetype)
466 Объявляет — FEntityBuilder SyncBuilder = EntityManager->MakeEntityBuilder();
467 Вызывает SyncBuilder.SetForceDeferredCommit(false) .Add<FTestFragment_Int>()
470 Объявляет — const FMassEntityHandle ReservedHandle = SyncBuilder.GetEntityHandle();
472 Объявляет — int32 ProcessedEntitiesCount = 0;
473 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
474 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&SyncBuilder, &ProcessedEntitiesCount](FMassExecutionContext& Context) { SyncBuilder.Commit(); ProcessedEntitiesCount += Context.GetNumEntities(); }
479 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
481 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*DeltaSeconds=*/0.f, /*bFlushCommandBuffer=*/false);
482 Вызывает Executor::RunProcessorsView(MakeArrayView(reinterpret_cast<UMassProcessor**>(&Processor), 1), ProcessingContext)
484 Вызывает AITEST_EQUAL("Number of fully-formed entities expected", ProcessedEntitiesCount, 1)
485 Вызывает AITEST_EQUAL("The entity handle before and after async commit", ReservedHandle, SyncBuilder.GetEntityHandle())
486 Вызывает AITEST_TRUE("The Builder is in `Committed` state", SyncBuilder.IsCommitted())
488 Вызывает AITEST_FALSE("(NOT) the entity has been created", EntityManager->IsEntityBuilt(ReservedHandle))
491 Вызывает MASS_SCOPED_ENSURE_TEST("Trying to commit an already committed", 1)
492 Вызывает AITEST_INFO("Second execution of the processor shouldn't change a thing.")
493 Вызывает Executor::RunProcessorsView(MakeArrayView(reinterpret_cast<UMassProcessor**>(&Processor), 1), ProcessingContext)
496 Вызывает AITEST_EQUAL("Run 2: The entity handle before and after async commit", ReservedHandle, SyncBuilder.GetEntityHandle())
497 Вызывает AITEST_TRUE("Run 2: The Builder is in `Committed` state", SyncBuilder.IsCommitted())
499 Вызывает AITEST_FALSE("(NOT) Run 2: the entity has been created", EntityManager->IsEntityBuilt(ReservedHandle))
501 Вызывает EntityManager->FlushCommands()
502 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
503   Вызывает AITEST_EQUAL("Number of entities in the target archetype, after flushing", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype), 2)
505 Вызывает AITEST_TRUE("the entity has been created", EntityManager->IsEntityBuilt(ReservedHandle))
507 Возвращает true
```

<a id="sym-955691"></a>

## UE::Mass::Test::EntityBuilder::FSyncBuildingAsyncSubmission::InstantTest::__anond16199d70302

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 475 · function

```
UE::Mass::Test::EntityBuilder::FSyncBuildingAsyncSubmission::InstantTest::__anond16199d70302(FMassExecutionContext& Context)
```

Лямбда AST · строки 475–478

```
474 Захват лямбды — [&SyncBuilder, &ProcessedEntitiesCount]
476 Вызывает SyncBuilder.Commit()
477 Обновляет ProcessedEntitiesCount операцией += с Context.GetNumEntities()
```

<a id="sym-955692"></a>

## UE::Mass::Test::EntityBuilder::FAllElementsUsed::SetUp

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 520 · function

```
bool UE::Mass::Test::EntityBuilder::FAllElementsUsed::SetUp()
```

AST · строки 520–538

```
522 Если (FEntityTestBase::SetUp())
525   Объявляет — FEntityBuilder Builder(EntityManager.ToSharedRef());
526   Вызывает Builder.SetForceDeferredCommit(false)
527   Вызывает Builder.Add<FTestFragment_Int>(TestIntValue)
528   Вызывает Builder.Add<FTestFragment_Float>(TestFloatValue)
529   Вызывает Builder.Add<FTestTag_B>()
530   Вызывает Builder.Add<FTestSharedFragment_Float>(TestSharedFloatValue)
531   Вызывает Builder.Add<FTestConstSharedFragment_Int>(TestSharedIntValue)
533   Записывает в OriginalEntity значение Builder.Commit()
535   Возвращает true
537 Возвращает false
```

<a id="sym-955693"></a>

## UE::Mass::Test::EntityBuilder::FAllElementsUsed::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 540 · function

```
bool UE::Mass::Test::EntityBuilder::FAllElementsUsed::InstantTest()
```

AST · строки 540–555

```
542 Объявляет — FMassArchetypeCompositionDescriptor PredictedComposition;
543 Вызывает PredictedComposition.Add<FTestFragment_Int>()
544 Вызывает PredictedComposition.Add<FTestFragment_Float>()
545 Вызывает PredictedComposition.Add<FTestTag_B>()
546 Вызывает PredictedComposition.Add<FTestSharedFragment_Float>()
547 Вызывает PredictedComposition.Add<FTestConstSharedFragment_Int>()
550 Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager->GetArchetypeForEntity(OriginalEntity);
551 Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = EntityManager->GetArchetypeComposition(ArchetypeHandle);
552 Вызывает AITEST_TRUE("Resulting archetype composition matches prediction", ArchetypeComposition.IsEquivalent(PredictedComposition))
554 Возвращает TestEntity(OriginalEntity)
```

<a id="sym-955694"></a>

## UE::Mass::Test::EntityBuilder::FAllElementsUsed::TestEntity

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 557 · function

```
bool UE::Mass::Test::EntityBuilder::FAllElementsUsed::TestEntity(const FMassEntityHandle TestedEntity) const
```

AST · строки 557–580

```
560 Объявляет — FTestFragment_Int* IntFragmentInstance = EntityManager->GetFragmentDataPtr<FTestFragment_Int>(TestedEntity);
561 Вызывает AITEST_NOT_NULL("Created entity has the int fragment", IntFragmentInstance)
562 Вызывает AITEST_EQUAL("Resulting Int fragment value", IntFragmentInstance->Value, TestIntValue)
565 Объявляет — FTestFragment_Float* FloatFragmentInstance = EntityManager->GetFragmentDataPtr<FTestFragment_Float>(TestedEntity);
566 Вызывает AITEST_NOT_NULL("Created entity has the int fragment", FloatFragmentInstance)
567 Вызывает AITEST_EQUAL("Resulting Int fragment value", FloatFragmentInstance->Value, TestFloatValue)
570 Объявляет — FTestSharedFragment_Float* SharedFragmentInstance = EntityManager->GetSharedFragmentDataPtr<FTestSharedFragment_Float>(TestedEntity);
571 Вызывает AITEST_NOT_NULL("Created entity has the int fragment", SharedFragmentInstance)
572 Вызывает AITEST_EQUAL("Resulting Int fragment value", SharedFragmentInstance->Value, TestSharedFloatValue)
575 Объявляет — FTestConstSharedFragment_Int* ConstSharedFragmentInstance = EntityManager->GetConstSharedFragmentDataPtr<FTestConstSharedFragment_Int>(TestedEntity);
576 Вызывает AITEST_NOT_NULL("Created entity has the int fragment", ConstSharedFragmentInstance)
577 Вызывает AITEST_EQUAL("Resulting Int fragment value", ConstSharedFragmentInstance->Value, TestSharedIntValue)
579 Возвращает true
```

<a id="sym-955695"></a>

## UE::Mass::Test::EntityBuilder::FCopyEntity::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 586 · function

```
bool UE::Mass::Test::EntityBuilder::FCopyEntity::InstantTest()
```

AST · строки 586–598

```
588 Объявляет — FEntityBuilder Builder(EntityManager.ToSharedRef());
589 Вызывает Builder.SetForceDeferredCommit(false)
590 Вызывает Builder.CopyDataFromEntity(OriginalEntity)
592 Объявляет — const FMassEntityHandle NewEntityHandle = Builder.Commit();
594 Вызывает AITEST_TRUE("Source and target entities are in the same archetype" , EntityManager->GetArchetypeForEntity(OriginalEntity) == EntityManager->GetArchetypeForEntity(NewEntityHandle))
597 Возвращает TestEntity(NewEntityHandle)
```

<a id="sym-955696"></a>

## UE::Mass::Test::EntityBuilder::FAppendFromEntity::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 604 · function

```
bool UE::Mass::Test::EntityBuilder::FAppendFromEntity::InstantTest()
```

AST · строки 604–619

```
606 Объявляет — FEntityBuilder Builder(EntityManager.ToSharedRef());
608 Вызывает Builder.Add<FTestTag_A>()
609 Вызывает Builder.AppendDataFromEntity(OriginalEntity)
611 Объявляет — const FMassEntityHandle NewEntityHandle = Builder.SetForceDeferredCommit(false).Commit();
613 Вызывает EntityManager->RemoveTagFromEntity(NewEntityHandle, FTestTag_A::StaticStruct())
615 Вызывает AITEST_TRUE("Source and target entities are in the same archetype" , EntityManager->GetArchetypeForEntity(OriginalEntity) == EntityManager->GetArchetypeForEntity(NewEntityHandle))
618 Возвращает TestEntity(NewEntityHandle)
```

<a id="sym-955697"></a>

## UE::Mass::Test::EntityBuilder::FUsingInstancedStructs::SetUp

Source/Developer/MassEntityTestSuite/Private/MassEntityBuilderTest.cpp, строка 625 · function

```
bool UE::Mass::Test::EntityBuilder::FUsingInstancedStructs::SetUp()
```

AST · строки 625–665

```
628 Если (FEntityTestBase::SetUp())
631   Объявляет — FEntityBuilder Builder(EntityManager.ToSharedRef());
632   Вызывает Builder.SetForceDeferredCommit(false)
634   Объявляет — FInstancedStruct ElementInstance;
637   Вызывает ElementInstance.InitializeAs<FTestFragment_Int>()
638   Вызывает Builder.Add(ElementInstance)
639   Вызывает ElementInstance.InitializeAs<FTestFragment_Int>(TestIntValue)
640   Вызывает Builder.Add(ElementInstance)
642   Вызывает ElementInstance.InitializeAs<FTestFragment_Float>()
643   Вызывает Builder.Add(MoveTemp(ElementInstance))
644   Вызывает ElementInstance.InitializeAs<FTestFragment_Float>(TestFloatValue)
645   Вызывает Builder.Add(MoveTemp(ElementInstance))
647   Вызывает ElementInstance.InitializeAs<FTestSharedFragment_Float>()
648   Вызывает Builder.Add(MoveTemp(ElementInstance))
649   Вызывает ElementInstance.InitializeAs<FTestSharedFragment_Float>(TestSharedFloatValue)
650   Вызывает Builder.Add(MoveTemp(ElementInstance))
652   Вызывает ElementInstance.InitializeAs<FTestConstSharedFragment_Int>()
653   Вызывает Builder.Add(ElementInstance)
654   Вызывает ElementInstance.InitializeAs<FTestConstSharedFragment_Int>(TestSharedIntValue)
655   Вызывает Builder.Add(ElementInstance)
658   Вызывает Builder.Add<FTestTag_B>()
660   Записывает в OriginalEntity значение Builder.Commit()
662   Возвращает true
664 Возвращает false
```

<a id="sym-955698"></a>

## UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::GetEntityArray

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 29 · function

```
TConstArrayView<FMassEntityHandle> UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::GetEntityArray(const int32 ArrayIndex)
```

AST · строки 29–36

```
31 Возвращает ArrayIndex == 2 ? FloatIntEntities : (ArrayIndex == 1 ? IntEntities : FloatEntities)
```

<a id="sym-955699"></a>

## UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::CreateEntitySubset

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 38 · function

```
TArray<FMassEntityHandle> UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::CreateEntitySubset(const int32 NumEntities=NumTestedEntities)
```

AST · строки 38–50

```
40 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet;
42 Объявляет — int32 ArrayIndex = 0;
43 Цикл с условием — while (EntitiesSubSet.Num() < NumEntities)
45   Вызывает EntitiesSubSet.AddUnique(GetEntityArray(ArrayIndex)[RandomStream.RandRange(0, EntitiesToCreatePerArchetype - 1)])
46   Записывает в ArrayIndex значение (ArrayIndex + 1) % NumArchetypesUsed
49 Возвращает EntitiesSubSet
```

<a id="sym-955700"></a>

## UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::GetArraySubset

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 52 · function

```
TArray<FMassEntityHandle> UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::GetArraySubset(TConstArrayView<FMassEntityHandle> InArray,int32 NumEntities) const
```

AST · строки 52–68

```
54 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet;
55 Если (NumEntities >= InArray.Num())
57   Записывает в EntitiesSubSet значение InArray
59 Иначе
61   Цикл с условием — while (EntitiesSubSet.Num() < NumEntities)
63     Вызывает EntitiesSubSet.AddUnique(InArray[RandomStream.RandRange(0, InArray.Num() - 1)])
67 Возвращает EntitiesSubSet
```

<a id="sym-955701"></a>

## UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::CompareCollectionArrays

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 70 · function

```
bool UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::CompareCollectionArrays(TConstArrayView<FMassArchetypeEntityCollection> CollectionsA,TConstArrayView<FMassArchetypeEntityCollection> CollectionsB) const
```

AST · строки 70–85

```
74 Перебор — for (const FMassArchetypeEntityCollection& ArchetypeCollectionA : CollectionsA)
76   Объявляет — const FMassArchetypeEntityCollection* ArchetypeCollectionB = CollectionsB.FindByPredicate([&ArchetypeCollectionA](const FMassArchetypeEntityCollection& Element) { return Element.IsSameArchetype(ArchetypeCollectionA); });
80   Вызывает AITEST_NOT_NULL("Matching collection found in the other archetype collection set", ArchetypeCollectionB)
81   Вызывает AITEST_TRUE("Individual archetype collections match", ArchetypeCollectionA.IsSame(*ArchetypeCollectionB))
84 Возвращает true
```

<a id="sym-955702"></a>

## UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::CompareCollectionArrays::__anon4fb73c9c0102

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 77 · function

```
UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::CompareCollectionArrays::__anon4fb73c9c0102(const FMassArchetypeEntityCollection& Element)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&ArchetypeCollectionA]
78 Возвращает Element.IsSameArchetype(ArchetypeCollectionA)
```

<a id="sym-955703"></a>

## UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::SetUp

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 87 · function

```
bool UE::Mass::Test::EntityCollection::FEntityCollectionTestBase::SetUp()
```

AST · строки 87–98

```
89 Если (FEntityTestBase::SetUp())
91   Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, EntitiesToCreatePerArchetype, FloatEntities)
92   Вызывает EntityManager->BatchCreateEntities(IntsArchetype, EntitiesToCreatePerArchetype, IntEntities)
93   Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, EntitiesToCreatePerArchetype, FloatIntEntities)
95   Возвращает true
97 Возвращает false
```

<a id="sym-955704"></a>

## UE::Mass::Test::EntityCollection::FNewlyCreated::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 103 · function

```
bool UE::Mass::Test::EntityCollection::FNewlyCreated::InstantTest()
```

AST · строки 103–114

```
105 Объявляет — FEntityCollection EntityCollection;
107 Вызывает AITEST_TRUE("Newly created collection is empty", EntityCollection.IsEmpty())
108 Вызывает AITEST_TRUE("Newly created collection is up-to-date", EntityCollection.IsUpToDate())
109 Вызывает AITEST_TRUE("Newly created collection contains no entity handles", EntityCollection.GetEntityHandlesView().IsEmpty())
110 Вызывает AITEST_TRUE("Newly created collection contains no archetype collections", EntityCollection.GetCachedPerArchetypeCollections().IsEmpty())
111 Вызывает AITEST_TRUE("Newly created collection contains no archetype collections after rebuilding them", EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get()).IsEmpty())
113 Возвращает true
```

<a id="sym-955705"></a>

## UE::Mass::Test::EntityCollection::FCreateWithHandle::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 120 · function

```
bool UE::Mass::Test::EntityCollection::FCreateWithHandle::InstantTest()
```

AST · строки 120–158

```
122 Объявляет — FEntityCollection EntityCollection;
123 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet = CreateEntitySubset();
125 Вызывает EntityCollection.AddHandle(EntitiesSubSet[0])
126 Вызывает AITEST_FALSE("(NOT) Single-handle collection is empty", EntityCollection.IsEmpty())
127 Вызывает AITEST_FALSE("(NOT) Single-handle collection is up-to-date", EntityCollection.IsUpToDate())
128 Вызывает AITEST_EQUAL("Single-handle collection's number of entity handles", EntityCollection.GetEntityHandlesView().Num(), 1)
129 Вызывает AITEST_EQUAL("Single-handle collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 0)
130 Вызывает AITEST_EQUAL("Single-handle collection's number of updated archetype collections", EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get()).Num(), 1)
131 Вызывает AITEST_TRUE("Single-handle collection is up-to-date after updating archetype collections", EntityCollection.IsUpToDate())
133 Вызывает EntityCollection.AddHandle(EntitiesSubSet[1])
134 Вызывает AITEST_FALSE("(NOT) Two-handles collection is up-to-date", EntityCollection.IsUpToDate())
135 Вызывает AITEST_EQUAL("Two-handles collection's number of entity handles", EntityCollection.GetEntityHandlesView().Num(), 2)
136 Вызывает AITEST_EQUAL("Two-handles collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 0)
138 Цикл — for (int32 HandleIndex = 2; HandleIndex < EntitiesSubSet.Num(); ++HandleIndex)
140   Вызывает EntityCollection.AddHandle(EntitiesSubSet[HandleIndex])
141   Вызывает AITEST_EQUAL("Collection's number of entity handles", EntityCollection.GetEntityHandlesView().Num(), HandleIndex + 1)
143 Вызывает AITEST_EQUAL("Collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 0)
144 Вызывает AITEST_EQUAL("Collection's number of updated archetype collections", EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get()).Num(), NumArchetypesUsed)
145 Вызывает AITEST_TRUE("Collection is up-to-date after updating archetype collections", EntityCollection.IsUpToDate())
148 Объявляет — FEntityCollection SecondEntityCollection;
149 Цикл — for (int32 HandleIndex = EntitiesSubSet.Num() - 1; HandleIndex >= 0; --HandleIndex)
151   Вызывает SecondEntityCollection.AddHandle(EntitiesSubSet[HandleIndex])
154 Объявляет — TConstArrayView<FMassArchetypeEntityCollection> ArchetypeCollections = EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get());
155 Объявляет — TConstArrayView<FMassArchetypeEntityCollection> SecondArchetypeCollections = SecondEntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get());
157 Возвращает CompareCollectionArrays(ArchetypeCollections, SecondArchetypeCollections)
```

<a id="sym-955706"></a>

## UE::Mass::Test::EntityCollection::FCreateWithHandleArrays::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 164 · function

```
bool UE::Mass::Test::EntityCollection::FCreateWithHandleArrays::InstantTest()
```

AST · строки 164–196

```
166 Объявляет — FEntityCollection EntityCollection;
167 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet = CreateEntitySubset();
168 Вызывает check(EntitiesSubSet.Num() >= 5)
169 Объявляет — TArray<TConstArrayView<FMassEntityHandle>> SubViews = { MakeArrayView(&EntitiesSubSet[0], EntitiesSubSet.Num() / 2) , MakeArrayView(&EntitiesSubSet[EntitiesSubSet.Num() / 2], 2) , MakeArrayView(&EntitiesSubSet[EntitiesSubSet.Num() / 2 + 2], EntitiesSubSet.Num() / 2 - 2) };
175 Вызывает EntityCollection.AppendHandles(SubViews[0])
176 Вызывает AITEST_FALSE("(NOT) Collection is empty", EntityCollection.IsEmpty())
177 Вызывает AITEST_FALSE("(NOT) Collection is up-to-date", EntityCollection.IsUpToDate())
178 Вызывает AITEST_EQUAL("Collection's number of entity handles from first slice", EntityCollection.GetEntityHandlesView().Num(), SubViews[0].Num())
179 Вызывает AITEST_EQUAL("Collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 0)
180 Объявляет — const int32 NumArchetypesInFirstSlice = EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get()).Num();
181 Вызывает AITEST_TRUE("Collection's number of updated archetype collections from first slice", NumArchetypesInFirstSlice > 0 && NumArchetypesInFirstSlice <= NumArchetypesUsed)
182 Вызывает AITEST_TRUE("Collection is up-to-date after updating archetype collections", EntityCollection.IsUpToDate())
184 Вызывает EntityCollection.AppendHandles(SubViews[1])
185 Вызывает AITEST_FALSE("(NOT) Two-slice collection is up-to-date", EntityCollection.IsUpToDate())
186 Вызывает AITEST_EQUAL("Two-slice collection's number of entities", EntityCollection.GetEntityHandlesView().Num(), SubViews[0].Num() + SubViews[1].Num())
187 Объявляет — const int32 NumArchetypesInTwoSlices = EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get()).Num();
188 Вызывает AITEST_TRUE("Collection's number of updated archetype collections from two slices", NumArchetypesInTwoSlices >= NumArchetypesInFirstSlice)
190 Вызывает EntityCollection.AppendHandles(SubViews[2])
191 Вызывает AITEST_EQUAL("Two-slice collection's number of entities", EntityCollection.GetEntityHandlesView().Num(), EntitiesSubSet.Num())
192 Объявляет — const int32 TotalNumArchetypes = EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get()).Num();
193 Вызывает AITEST_EQUAL("Collection's number of updated archetype collections from all entities", TotalNumArchetypes, NumArchetypesUsed)
195 Возвращает true
```

<a id="sym-955707"></a>

## UE::Mass::Test::EntityCollection::FCreateWithCollections::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 202 · function

```
bool UE::Mass::Test::EntityCollection::FCreateWithCollections::InstantTest()
```

AST · строки 202–233

```
204 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet = CreateEntitySubset();
205 Объявляет — TArray<FMassArchetypeEntityCollection> ArchetypeCollections;
206 Вызывает Utils::CreateEntityCollections(*EntityManager.Get(), EntitiesSubSet, FMassArchetypeEntityCollection::NoDuplicates, ArchetypeCollections)
207 Вызывает check(ArchetypeCollections.Num() == NumArchetypesUsed)
208 Операция — static_assert(NumArchetypesUsed >= 3);
210 Объявляет — FEntityCollection EntityCollection;
211 Вызывает EntityCollection.AppendCollection(ArchetypeCollections[0])
212 Вызывает AITEST_FALSE("(NOT) Collection is empty", EntityCollection.IsEmpty())
213 Вызывает AITEST_TRUE("Collection is up-to-date", EntityCollection.IsUpToDate())
214 Вызывает AITEST_EQUAL("Collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 1)
216 Вызывает EntityCollection.AppendCollection(MoveTemp(ArchetypeCollections[1]))
217 Вызывает AITEST_TRUE("Collection is up-to-date", EntityCollection.IsUpToDate())
218 Вызывает AITEST_EQUAL("Collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 2)
220 Вызывает EntityCollection.AppendCollection(ArchetypeCollections[2])
221 Вызывает AITEST_TRUE("Collection is up-to-date", EntityCollection.IsUpToDate())
222 Вызывает AITEST_EQUAL("Collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 3)
224 Вызывает AITEST_EQUAL("Collection's number of entities", EntityCollection.GetEntityHandlesView().Num(), EntitiesSubSet.Num())
226 Объявляет — TArray<FMassEntityHandle> ExportedHandles;
227 Вызывает ExportedHandles.Append(EntityCollection.GetEntityHandlesView())
228 Вызывает ExportedHandles.Sort()
229 Вызывает EntitiesSubSet.Sort()
230 Вызывает AITEST_TRUE("Collection's entity handles match expectation", Algo::Compare(ExportedHandles, EntitiesSubSet))
232 Возвращает true
```

<a id="sym-955708"></a>

## UE::Mass::Test::EntityCollection::FCreateWithOutdatedCollections::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 239 · function

```
bool UE::Mass::Test::EntityCollection::FCreateWithOutdatedCollections::InstantTest()
```

AST · строки 239–256

```
241 Объявляет — constexpr int32 NumEntities = 10;
242 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet = GetArraySubset(FloatEntities, NumEntities);
243 Объявляет — FMassArchetypeEntityCollection InitialCollection = FMassArchetypeEntityCollection(FloatsArchetype, EntitiesSubSet, FMassArchetypeEntityCollection::NoDuplicates);
244 Вызывает AITEST_TRUE("Initially the created archetype collection is up to date", InitialCollection.IsUpToDate())
247 Вызывает EntityManager->BatchChangeFragmentCompositionForEntities(MakeArrayView(&InitialCollection, 1), FMassFragmentBitSet(FTestFragment_Int::StaticStruct()), {})
249 Вызывает AITEST_FALSE("(NOT) After entities are moved to another archetype the InitialCollection is up to date", InitialCollection.IsUpToDate())
251 Вызывает MASS_SCOPED_ENSURE_TEST("The entity collection is out of date", 1)
252 Объявляет — FEntityCollection EntityCollection(InitialCollection);
253 Вызывает AITEST_TRUE("The EntityCollection is still empty", EntityCollection.IsEmpty())
255 Возвращает true
```

<a id="sym-955709"></a>

## UE::Mass::Test::EntityCollection::FCreateWithCollectionsHandlesPairs::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 262 · function

```
bool UE::Mass::Test::EntityCollection::FCreateWithCollectionsHandlesPairs::InstantTest()
```

AST · строки 262–302

```
264 Объявляет — const int32 SubEntitiesPerArchetype = EntitiesToCreatePerArchetype / 3;
265 Объявляет — TArray<TArray<FMassEntityHandle>> PerArchetypeEntitiesSubSet = { GetArraySubset(FloatEntities, SubEntitiesPerArchetype ) , GetArraySubset(IntEntities, SubEntitiesPerArchetype ) , GetArraySubset(FloatIntEntities, SubEntitiesPerArchetype ) };
271 Объявляет — TArray<FMassArchetypeEntityCollection> ArchetypeCollections = { FMassArchetypeEntityCollection(FloatsArchetype, PerArchetypeEntitiesSubSet[0], FMassArchetypeEntityCollection::NoDuplicates) , FMassArchetypeEntityCollection(IntsArchetype, PerArchetypeEntitiesSubSet[1], FMassArchetypeEntityCollection::NoDuplicates) , FMassArchetypeEntityCollection(FloatsIntsArchetype, PerArchetypeEntitiesSubSet[2], FMassArchetypeEntityCollection::NoDuplicates) };
277 Объявляет — FEntityCollection EntityCollection;
278 Вызывает EntityCollection.AppendHandles(PerArchetypeEntitiesSubSet[0], MoveTemp(ArchetypeCollections[0]))
279 Вызывает AITEST_FALSE("(NOT) Collection is empty", EntityCollection.IsEmpty())
280 Вызывает AITEST_TRUE("Collection is up-to-date", EntityCollection.IsUpToDate())
281 Вызывает AITEST_EQUAL("Collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 1)
282 Вызывает AITEST_EQUAL("Collection's number of stored handles", EntityCollection.GetEntityHandlesView().Num(), SubEntitiesPerArchetype)
284 Вызывает EntityCollection.AppendHandles(PerArchetypeEntitiesSubSet[1], MoveTemp(ArchetypeCollections[1]))
285 Вызывает AITEST_TRUE("Collection is up-to-date", EntityCollection.IsUpToDate())
286 Вызывает AITEST_EQUAL("Collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 2)
287 Вызывает AITEST_EQUAL("Collection's number of stored entities after second operation", EntityCollection.GetEntityHandlesView().Num(), SubEntitiesPerArchetype * 2)
289 Вызывает EntityCollection.AppendHandles(PerArchetypeEntitiesSubSet[2], MoveTemp(ArchetypeCollections[2]))
290 Вызывает AITEST_TRUE("Collection is up-to-date", EntityCollection.IsUpToDate())
291 Вызывает AITEST_EQUAL("Collection's number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 3)
292 Вызывает AITEST_EQUAL("Collection's number of stored entities after last operation", EntityCollection.GetEntityHandlesView().Num(), SubEntitiesPerArchetype * 3)
294 Объявляет — TArray<FMassArchetypeEntityCollection> CachedCollections;
295 Вызывает CachedCollections.Append(EntityCollection.GetCachedPerArchetypeCollections())
296 Вызывает AITEST_TRUE("Cached collections are the same as updated" , CompareCollectionArrays( CachedCollections , EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get())))
301 Возвращает true
```

<a id="sym-955710"></a>

## UE::Mass::Test::EntityCollection::FCreateWithDuplicates::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 308 · function

```
bool UE::Mass::Test::EntityCollection::FCreateWithDuplicates::InstantTest()
```

AST · строки 308–333

```
310 Объявляет — constexpr int32 DuplicatesCount = 5;
311 Объявляет — FEntityCollection EntityCollection;
312 Объявляет — FMassEntityHandle EntityHandle = FloatEntities[RandomStream.RandRange(0, FloatEntities.Num() - 1)];
314 Цикл — for (int32 Counter = 0; Counter < DuplicatesCount; ++Counter)
316   Вызывает EntityCollection.AddHandle(EntityHandle)
319 Вызывает AITEST_EQUAL("Collection's number of stored entity handles", EntityCollection.GetEntityHandlesView().Num(), DuplicatesCount)
320 Вызывает AITEST_FALSE("(NOT) Collection is up-to-date", EntityCollection.IsUpToDate())
321 Объявляет — TConstArrayView<FMassArchetypeEntityCollection> Collections = EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager);
322 Вызывает AITEST_EQUAL("Number of up-to-date archetype collections", Collections.Num(), 1)
323 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
324   Вызывает AITEST_EQUAL("Number of entities in archetype collections", Collections[0].DebugCountEntities(), 1)
327 Вызывает AITEST_EQUAL("Collection's number of stored entity handles after getting updated collections", EntityCollection.GetEntityHandlesView().Num(), DuplicatesCount)
328 Вызывает AITEST_TRUE("Duplicates identified and removed", EntityCollection.UpdateAndRemoveDuplicates(*EntityManager))
329 Вызывает AITEST_EQUAL("Number of entities after removing duplicates", EntityCollection.GetEntityHandlesView().Num(), 1)
330 Вызывает AITEST_EQUAL("Number of cached archetype collections", EntityCollection.GetCachedPerArchetypeCollections().Num(), 1)
332 Возвращает true
```

<a id="sym-955711"></a>

## UE::Mass::Test::EntityCollection::FCreationMethodEquivalency::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityCollectionTest.cpp, строка 339 · function

```
bool UE::Mass::Test::EntityCollection::FCreationMethodEquivalency::InstantTest()
```

AST · строки 339–406

```
341 Объявляет — const int32 SubEntitiesPerArchetype = EntitiesToCreatePerArchetype / 3;
342 Объявляет — TArray<TArray<FMassEntityHandle>> PerArchetypeEntitiesSubSet = { GetArraySubset(FloatEntities, SubEntitiesPerArchetype ) , GetArraySubset(IntEntities, SubEntitiesPerArchetype ) , GetArraySubset(FloatIntEntities, SubEntitiesPerArchetype ) };
348 Объявляет — TArray<FMassEntityHandle> EntitiesSubSet = PerArchetypeEntitiesSubSet[0];
349 Вызывает EntitiesSubSet.Append(PerArchetypeEntitiesSubSet[1])
350 Вызывает EntitiesSubSet.Append(PerArchetypeEntitiesSubSet[2])
352 Объявляет — FEntityCollection EntityCollectionFromArray(EntitiesSubSet);
353 Объявляет — FEntityCollection EntityCollectionFromHandles;
354 Перебор — for (const FMassEntityHandle& EntityHandle : EntitiesSubSet)
356   Вызывает EntityCollectionFromHandles.AddHandle(EntityHandle)
358 Вызывает AITEST_TRUE("Collections created from an array of handles vs individual handles" , CompareCollectionArrays( EntityCollectionFromArray.GetUpToDatePerArchetypeCollections(*EntityManager.Get()) , EntityCollectionFromHandles.GetUpToDatePerArchetypeCollections(*EntityManager.Get())))
364 Объявляет — FEntityCollection EntityCollectionFromHandlesAndArrays;
366 Вызывает EntityCollectionFromHandlesAndArrays.AddHandle(EntitiesSubSet[0])
367 Вызывает EntityCollectionFromHandlesAndArrays.AppendHandles(MakeArrayView(&EntitiesSubSet[1], (EntitiesSubSet.Num()) / 2))
368 Вызывает EntityCollectionFromHandlesAndArrays.AddHandle(EntitiesSubSet[EntityCollectionFromHandlesAndArrays.GetEntityHandlesView().Num()])
369 Объявляет — const int32 NumHandlesStoredAlready = EntityCollectionFromHandlesAndArrays.GetEntityHandlesView().Num();
370 Вызывает EntityCollectionFromHandlesAndArrays.AppendHandles(MakeArrayView(&EntitiesSubSet[NumHandlesStoredAlready], EntitiesSubSet.Num() - NumHandlesStoredAlready))
372 Объявляет — FEntityCollection EntityCollectionFromArraysAndHandles;
374 Вызывает EntityCollectionFromArraysAndHandles.AppendHandles(MakeArrayView(&EntitiesSubSet[0], (EntitiesSubSet.Num()) / 2))
375 Вызывает EntityCollectionFromArraysAndHandles.AddHandle(EntitiesSubSet[EntityCollectionFromArraysAndHandles.GetEntityHandlesView().Num()])
376 Объявляет — const int32 NumHandlesStoredAlready = EntityCollectionFromArraysAndHandles.GetEntityHandlesView().Num();
377 Вызывает EntityCollectionFromArraysAndHandles.AppendHandles(MakeArrayView(&EntitiesSubSet[NumHandlesStoredAlready], EntitiesSubSet.Num() - NumHandlesStoredAlready))
380 Вызывает AITEST_TRUE("Collections created with a mix of handles and arrays" , CompareCollectionArrays( EntityCollectionFromHandlesAndArrays.GetUpToDatePerArchetypeCollections(*EntityManager.Get()) , EntityCollectionFromArraysAndHandles.GetUpToDatePerArchetypeCollections(*EntityManager.Get())))
385 Вызывает AITEST_TRUE("Collections created with a mix of handles and arrays vs heterogeneous approaches" , CompareCollectionArrays( EntityCollectionFromHandlesAndArrays.GetUpToDatePerArchetypeCollections(*EntityManager.Get()) , EntityCollectionFromHandles.GetUpToDatePerArchetypeCollections(*EntityManager.Get())))
390 Объявляет — TArray<FMassArchetypeEntityCollection> ArchetypeCollections = { FMassArchetypeEntityCollection(FloatsArchetype, PerArchetypeEntitiesSubSet[0], FMassArchetypeEntityCollection::NoDuplicates) , FMassArchetypeEntityCollection(IntsArchetype, PerArchetypeEntitiesSubSet[1], FMassArchetypeEntityCollection::NoDuplicates) , FMassArchetypeEntityCollection(FloatsIntsArchetype, PerArchetypeEntitiesSubSet[2], FMassArchetypeEntityCollection::NoDuplicates) };
396 Объявляет — FEntityCollection EntityCollection(PerArchetypeEntitiesSubSet[0], MoveTemp(ArchetypeCollections[0]));
397 Вызывает EntityCollection.AppendHandles(PerArchetypeEntitiesSubSet[1], MoveTemp(ArchetypeCollections[1]))
398 Вызывает EntityCollection.AppendHandles(PerArchetypeEntitiesSubSet[2], MoveTemp(ArchetypeCollections[2]))
400 Вызывает AITEST_TRUE("Collection created with handles-and-archetype-collections vs handles-only" , CompareCollectionArrays( EntityCollection.GetUpToDatePerArchetypeCollections(*EntityManager.Get()) , EntityCollectionFromHandles.GetUpToDatePerArchetypeCollections(*EntityManager.Get())))
405 Возвращает true
```

<a id="sym-955712"></a>

## UE::Mass::Test::EntityIterator::FIterator_IndexParity::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityIteratorTest.cpp, строка 20 · function

```
bool UE::Mass::Test::EntityIterator::FIterator_IndexParity::InstantTest()
```

AST · строки 20–58

```
22 Объявляет — float NumChunksToPopulate = 2.3f;
24 Объявляет — const int32 NumEntities = static_cast<int32>(NumChunksToPopulate * static_cast<float>(EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsArchetype)));
25 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
26 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, NumEntities, EntitiesCreated)
28 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
29 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite)
31 Объявляет — TArray<FMassEntityHandle> EntitiesIndexed;
32 Объявляет — TArray<FMassEntityHandle> EntitiesIterated;
34 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&EntitiesIndexed](const FMassExecutionContext& Context) { for (int32 EntityIndex = 0; EntityIndex < Context.GetNumEntities(); ++EntityIndex) { EntitiesIndexed.Add(Context.GetEntity(EntityIndex)); } }
41 Вызывает Processor->TestExecute(EntityManager)
43 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&EntitiesIterated](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIterator = Context.CreateEntityIterator(); EntityIterator; ++EntityIterator) { EntitiesIterated.Add(Context.GetEntity(EntityIterator)); } }
50 Вызывает Processor->TestExecute(EntityManager)
52 Вызывает AITEST_TRUE("Index-based loop processes all entities", EntitiesCreated.Num() == EntitiesIndexed.Num())
53 Вызывает AITEST_TRUE("Iterator-based loop processes all entities", EntitiesCreated.Num() == EntitiesIterated.Num())
54 Вызывает AITEST_TRUE("Index-based and iterator-based processing produce same results " , FMemory::Memcmp(EntitiesIterated.GetData(), EntitiesIndexed.GetData(), EntitiesIndexed.Num()) == 0)
57 Возвращает true
```

<a id="sym-955713"></a>

## UE::Mass::Test::EntityIterator::FIterator_IndexParity::InstantTest::__anon9376a23a0102

Source/Developer/MassEntityTestSuite/Private/MassEntityIteratorTest.cpp, строка 35 · function

```
UE::Mass::Test::EntityIterator::FIterator_IndexParity::InstantTest::__anon9376a23a0102(const FMassExecutionContext& Context)
```

Лямбда AST · строки 35–40

```
34 Захват лямбды — [&EntitiesIndexed]
36 Цикл — for (int32 EntityIndex = 0; EntityIndex < Context.GetNumEntities(); ++EntityIndex)
38   Вызывает EntitiesIndexed.Add(Context.GetEntity(EntityIndex))
```

<a id="sym-955714"></a>

## UE::Mass::Test::EntityIterator::FIterator_IndexParity::InstantTest::__anon9376a23a0202

Source/Developer/MassEntityTestSuite/Private/MassEntityIteratorTest.cpp, строка 44 · function

```
UE::Mass::Test::EntityIterator::FIterator_IndexParity::InstantTest::__anon9376a23a0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 44–49

```
43 Захват лямбды — [&EntitiesIterated]
45 Цикл — for (FMassExecutionContext::FEntityIterator EntityIterator = Context.CreateEntityIterator(); EntityIterator; ++EntityIterator)
47   Вызывает EntitiesIterated.Add(Context.GetEntity(EntityIterator))
```

<a id="sym-955715"></a>

## UE::Mass::Test::EntityIterator::FIterator_ParallelFor::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityIteratorTest.cpp, строка 64 · function

```
bool UE::Mass::Test::EntityIterator::FIterator_ParallelFor::InstantTest()
```

AST · строки 64–112

```
66 Объявляет — float NumChunksToPopulate = 21.3f;
68 Объявляет — const int32 NumEntities = static_cast<int32>(NumChunksToPopulate * static_cast<float>(EntityManager->DebugGetArchetypeEntitiesCountPerChunk(FloatsArchetype)));
69 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
70 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, NumEntities, EntitiesCreated)
72 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
73 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite)
75 Объявляет — TArray<FMassEntityHandle> EntitiesSync;
76 Объявляет — TArray<FMassEntityHandle> EntitiesAsync;
78 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&EntitiesSync](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIterator = Context.CreateEntityIterator(); EntityIterator; ++EntityIterator) { EntitiesSync.Add(Context.GetEntity(EntityIterator)); } }
85 Вызывает Processor->TestExecute(EntityManager)
87 Объявляет — FSpinLock Lock;
88 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&EntitiesAsync, &Lock](FMassExecutionContext& Context) { TArray<FMassEntityHandle> EntitiesAsyncLocal; for (FMassExecutionContext::FEntityIterator EntityIterator = Context.CreateEntityIterator(); EntityIterator; ++EntityIterator) { EntitiesAsyncLocal.Add(Context.GetEntity(EntityIterator)); } Lock.Lock(); EntitiesAsync.Append(EntitiesAsyncLocal); Lock.Unlock(); }
100 Вызывает Processor->SetUseParallelForEachEntityChunk(true)
101 Вызывает Processor->TestExecute(EntityManager)
103 Вызывает EntitiesSync.Sort()
104 Вызывает EntitiesAsync.Sort()
106 Вызывает AITEST_TRUE("Index-based loop processes all entities", EntitiesCreated.Num() == EntitiesSync.Num())
107 Вызывает AITEST_TRUE("Iterator-based loop processes all entities", EntitiesCreated.Num() == EntitiesAsync.Num())
108 Вызывает AITEST_TRUE("Index-based and iterator-based processing produce same results " , FMemory::Memcmp(EntitiesAsync.GetData(), EntitiesSync.GetData(), EntitiesSync.Num()) == 0)
111 Возвращает true
```

<a id="sym-955716"></a>

## UE::Mass::Test::EntityIterator::FIterator_ParallelFor::InstantTest::__anon9376a23a0302

Source/Developer/MassEntityTestSuite/Private/MassEntityIteratorTest.cpp, строка 79 · function

```
UE::Mass::Test::EntityIterator::FIterator_ParallelFor::InstantTest::__anon9376a23a0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [&EntitiesSync]
80 Цикл — for (FMassExecutionContext::FEntityIterator EntityIterator = Context.CreateEntityIterator(); EntityIterator; ++EntityIterator)
82   Вызывает EntitiesSync.Add(Context.GetEntity(EntityIterator))
```

<a id="sym-955717"></a>

## UE::Mass::Test::EntityIterator::FIterator_ParallelFor::InstantTest::__anon9376a23a0402

Source/Developer/MassEntityTestSuite/Private/MassEntityIteratorTest.cpp, строка 89 · function

```
UE::Mass::Test::EntityIterator::FIterator_ParallelFor::InstantTest::__anon9376a23a0402(FMassExecutionContext& Context)
```

Лямбда AST · строки 89–99

```
88 Захват лямбды — [&EntitiesAsync, &Lock]
90 Объявляет — TArray<FMassEntityHandle> EntitiesAsyncLocal;
91 Цикл — for (FMassExecutionContext::FEntityIterator EntityIterator = Context.CreateEntityIterator(); EntityIterator; ++EntityIterator)
93   Вызывает EntitiesAsyncLocal.Add(Context.GetEntity(EntityIterator))
96 Вызывает Lock.Lock()
97 Вызывает EntitiesAsync.Append(EntitiesAsyncLocal)
98 Вызывает Lock.Unlock()
```

<a id="sym-955718"></a>

## UE::Mass::Test::EntityIterator::FIterator_QuerylessIterator::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityIteratorTest.cpp, строка 118 · function

```
bool UE::Mass::Test::EntityIterator::FIterator_QuerylessIterator::InstantTest()
```

AST · строки 118–136

```
120 Объявляет — FMassExecutionContext LocalContext(*EntityManager.Get());
122 Вызывает MASS_SCOPED_ENSURE_TEST("no entity query is being executed", 1)
123 Объявляет — FMassExecutionContext::FEntityIterator FailedIterator = LocalContext.CreateEntityIterator();
125 Вызывает AITEST_FALSE("(Not) Created iterator is valid", bool(FailedIterator))
127 Объявляет — int32 NumIterations = 0;
128 Цикл — for (; FailedIterator; ++FailedIterator)
130   Операция — ++NumIterations
132 Вызывает AITEST_EQUAL("Number of iterations with an invalid iterator", NumIterations, 0)
135 Возвращает true
```

<a id="sym-955719"></a>

## UE::Mass::Test::EntityIterator::FIterator_ProcessorlessIterator::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityIteratorTest.cpp, строка 142 · function

```
bool UE::Mass::Test::EntityIterator::FIterator_ProcessorlessIterator::InstantTest()
```

AST · строки 142–160

```
144 Объявляет — FMassExecutionContext LocalContext(*EntityManager.Get());
146 Вызывает MASS_SCOPED_ENSURE_TEST("no entity query is being executed", 1)
147 Объявляет — FMassExecutionContext::FEntityIterator FailedIterator = LocalContext.CreateEntityIterator();
149 Вызывает AITEST_FALSE("(Not) Created iterator is valid", bool(FailedIterator))
151 Объявляет — int32 NumIterations = 0;
152 Цикл — for (; FailedIterator; ++FailedIterator)
154   Операция — ++NumIterations
156 Вызывает AITEST_EQUAL("Number of iterations with an invalid iterator", NumIterations, 0)
159 Возвращает true
```

<a id="sym-955720"></a>

## FMassEntityStorageTest::FEntityStorageTestBase::FEntityStorageTestBase

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 43 · function

```
FMassEntityStorageTest::FEntityStorageTestBase::FEntityStorageTestBase()
```

AST · строки 43–54

```
45 Инициализирует — : ManagersToCreate({ EEntityManagerMode::Sequential, EEntityManagerMode::Concurrent }) , MaxConcurrentEntitiesPerPage(FMassEntityManager_InitParams_Concurrent().MaxEntitiesPerPage) // note that MaxConcurrentEntitiesPerPage doesn't really have any meaning for Sequential storage, but it's // as good of a value to use for this test as any other , TotalNumToReserve(MaxConcurrentEntitiesPerPage * 3 / 2) , RandomStream(1)
52 Записывает в NumToReserveInOneIteration значение TotalNumToReserve / 10
53 Записывает в NumToReleaseInOneIteration значение TotalNumToReserve / 12
```

<a id="sym-955721"></a>

## FMassEntityStorageTest::FEntityStorageTestBase::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 56 · function

```
void FMassEntityStorageTest::FEntityStorageTestBase::PerformOperation(const EEntityOperation CurrentOperation,TSharedPtr<FMassEntityManager> & EntityManager,TArray<FMassEntityHandle> & EntitiesReserved)
```

AST · строки 56–98

```
58 Выбор ветви — switch (CurrentOperation)
60   Ветка Operation_IndividualReserve
61     Цикл — for (int32 Counter = 0; Counter < NumToReserveInOneIteration; ++Counter)
63       Вызывает EntitiesReserved.Add(EntityManager->ReserveEntity())
65     Выходит из ближайшего цикла или switch — break;
67   Ветка Operation_BatchReserve
68     Вызывает EntityManager->BatchReserveEntities(NumToReserveInOneIteration, EntitiesReserved)
69     Выходит из ближайшего цикла или switch — break;
71   Ветка Operation_IndividualDestroy
73     Объявляет — const int32 NumToRelease = FMath::Min(NumToReleaseInOneIteration, EntitiesReserved.Num());
74     Цикл — for (int32 Counter = 0; Counter < NumToRelease; ++Counter)
76       Объявляет — const int32 Index = RandomStream.RandRange(0, EntitiesReserved.Num() - 1);
77       Вызывает EntityManager->ReleaseReservedEntity(EntitiesReserved[Index])
78       Вызывает EntitiesReserved.RemoveAtSwap(Index, EAllowShrinking::No)
81     Выходит из ближайшего цикла или switch — break;
83   Ветка Operation_BatchDestroy
85     Объявляет — const int32 NumToRelease = FMath::Min(NumToReleaseInOneIteration, EntitiesReserved.Num());
86     Объявляет — TArray<FMassEntityHandle> EntitiesToDestroy;
87     Вызывает EntitiesToDestroy.Reserve(NumToRelease)
88     Цикл — for (int32 Counter = 0; Counter < NumToRelease; ++Counter)
90       Объявляет — const int32 Index = RandomStream.RandRange(0, EntitiesReserved.Num() - 1);
91       Вызывает EntitiesToDestroy.Add(EntitiesReserved[Index])
92       Вызывает EntitiesReserved.RemoveAtSwap(Index, EAllowShrinking::No)
94     Вызывает EntityManager->BatchDestroyEntities(EntitiesToDestroy)
96     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-955722"></a>

## FMassEntityStorageTest::FEntityStorageTestBase::SetUp

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 100 · function

```
bool FMassEntityStorageTest::FEntityStorageTestBase::SetUp()
```

AST с фрагментами · строки 100–127

```
102 Объявляет — int32 Index = 0;
103 Перебор — for (const EEntityManagerMode Mode : ManagersToCreate)
105   Объявляет — TSharedPtr<FMassEntityManager> LocalEntityManager = MakeShareable(new FMassEntityManager());
106   Вызывает LocalEntityManager->SetDebugName(FString::Printf(TEXT("TestEntityManager_%d"), Index))
107   Операция — ++Index
109   Объявляет — FMassEntityManagerStorageInitParams InitializationParams;
110   Если (Mode == EEntityManagerMode::Sequential)
112     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InitializationParams.Emplace<FMassEntityManager_InitParams_SingleThreaded>();
114     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
116   Иначе
118     Вызывает InitializationParams.Emplace<FMassEntityManager_InitParams_Concurrent>()
119     Записывает в InitializationParams.Get<FMassEntityManager_InitParams_Concurrent>().MaxEntitiesPerPage значение MaxConcurrentEntitiesPerPage
121   Вызывает LocalEntityManager->Initialize(InitializationParams)
123   Вызывает EntityManagers.Add(LocalEntityManager)
126 Возвращает true
```

<a id="sym-955723"></a>

## FMassEntityStorageTest::FEntityStorageTestBase::ValidateUniqueAndValidEntities

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 133 · function

```
bool FMassEntityStorageTest::FEntityStorageTestBase::ValidateUniqueAndValidEntities(TSharedPtr<FMassEntityManager> & EntityManager,TConstArrayView<FMassEntityHandle> ContainerToTest) const
```

AST · строки 133–147

```
135 Вызывает ContainerToTest.Sort()
136 Цикл — for (int32 Index = ContainerToTest.Num() - 1; Index >= 0; --Index)
138   Если (Index > 0)
140     Вызывает AITEST_FALSE("Checking for duplicates", ContainerToTest[Index].Index == ContainerToTest[Index - 1].Index)
142   Вызывает AITEST_TRUE("We expect every handle to be valid", EntityManager->IsEntityValid(ContainerToTest[Index]))
143   Вызывает AITEST_FALSE("None of the gathered entities is expected to have been built", EntityManager->IsEntityBuilt(ContainerToTest[Index]))
146 Возвращает true
```

<a id="sym-955724"></a>

## FMassEntityStorageTest::FEntityStorageTest_SingleEntityParity::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 152 · function

```
bool FMassEntityStorageTest::FEntityStorageTest_SingleEntityParity::InstantTest()
```

AST · строки 152–160

```
155 Объявляет — FMassEntityHandle ReservedEntitySequential = EntityManagers[int(EEntityManagerMode::Sequential)]->ReserveEntity();
156 Объявляет — FMassEntityHandle ReservedEntityConcurrent = EntityManagers[int(EEntityManagerMode::Concurrent)]->ReserveEntity();
157 Вызывает AITEST_EQUAL("The reserved entities are expected to be the same, regardless of the storage type", ReservedEntitySequential, ReservedEntityConcurrent)
159 Возвращает true
```

<a id="sym-955725"></a>

## FMassEntityStorageTest::FEntityStorageTest_ParityBase::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 167 · function

```
bool FMassEntityStorageTest::FEntityStorageTest_ParityBase::InstantTest()
```

AST · строки 167–188

```
169 Объявляет — const int32 NumToReserve = MaxConcurrentEntitiesPerPage * 3 / 2;
171 Объявляет — TArray<FMassEntityHandle> EntitiesIndividual;
172 Цикл — for (int32 Index = 0; Index < NumToReserve; ++Index)
174   Вызывает EntitiesIndividual.Add(EntityManagers[0]->ReserveEntity())
176 Вызывает AITEST_EQUAL("The number of individually reserved entities should match the requested count", EntitiesIndividual.Num(), NumToReserve)
178 Объявляет — TArray<FMassEntityHandle> EntitiesBatch;
179 Вызывает EntityManagers[1]->BatchReserveEntities(NumToReserve, EntitiesBatch)
180 Вызывает AITEST_EQUAL("The number of batch-reserved entities should match the requested count", EntitiesBatch.Num(), NumToReserve)
182 Цикл — for (int Index = 0; Index < NumToReserve; ++Index)
184   Вызывает AITEST_EQUAL("The reserved entities are expected to be the same, regardless of the storage type", EntitiesIndividual[Index].Index, EntitiesBatch[Index].Index)
187 Возвращает true
```

<a id="sym-955726"></a>

## FMassEntityStorageTest::FEntityStorageTest_ParitySequential::FEntityStorageTest_ParitySequential

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 193 · function

```
FMassEntityStorageTest::FEntityStorageTest_ParitySequential::FEntityStorageTest_ParitySequential()
```

AST · строки 193–196

```
195 Записывает в ManagersToCreate значение TArray<EEntityManagerMode>({ EEntityManagerMode::Sequential, EEntityManagerMode::Sequential })
```

<a id="sym-955727"></a>

## FMassEntityStorageTest::FEntityStorageTest_ParityConcurrent::FEntityStorageTest_ParityConcurrent

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 202 · function

```
FMassEntityStorageTest::FEntityStorageTest_ParityConcurrent::FEntityStorageTest_ParityConcurrent()
```

AST · строки 202–205

```
204 Записывает в ManagersToCreate значение TArray<EEntityManagerMode>({ EEntityManagerMode::Concurrent, EEntityManagerMode::Concurrent })
```

<a id="sym-955728"></a>

## FMassEntityStorageTest::FEntityStorageTest_FreeListBase::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 211 · function

```
bool FMassEntityStorageTest::FEntityStorageTest_FreeListBase::InstantTest()
```

AST · строки 211–273

```
215 Объявляет — const int32 NumToReserve = MaxConcurrentEntitiesPerPage * 3 / 2;
217 Объявляет — TArray<FMassEntityHandle> EntitiesBaseline;
218 Вызывает EntityManagers[0]->BatchReserveEntities(NumToReserve, EntitiesBaseline)
220 Объявляет — TArray<FMassEntityHandle> EntitiesTestedBatch;
223 Вызывает EntityManagers[1]->BatchReserveEntities(NumToReserve, EntitiesTestedBatch)
225 Объявляет — TArray<FMassEntityHandle> EntitiesToModify;
226 Вызывает EntitiesToModify.Reserve(EntitiesTestedBatch.Num() / 2)
227 Цикл — for (int32 Index = EntitiesTestedBatch.Num() - 1; Index >= 0; --Index)
229   Если (EntitiesTestedBatch[Index].Index % 2)
231     Вызывает EntitiesToModify.Add(EntitiesTestedBatch[Index])
232     Вызывает EntitiesTestedBatch.RemoveAtSwap(Index, EAllowShrinking::No)
235 Объявляет — const int32 EntitiesRemovedCount = EntitiesToModify.Num();
236 Вызывает EntityManagers[1]->BatchDestroyEntities(EntitiesToModify)
237 Вызывает EntitiesToModify.Reset()
238 Вызывает EntityManagers[1]->BatchReserveEntities(EntitiesRemovedCount, EntitiesToModify)
239 Вызывает AITEST_EQUAL("Reserving after removing should produce the expected number of entity handles", EntitiesToModify.Num(), EntitiesRemovedCount)
241 Вызывает EntitiesTestedBatch.Append(EntitiesToModify)
242 Вызывает AITEST_EQUAL("Entity handle arrays are expected to be of the same size", EntitiesTestedBatch.Num(), EntitiesBaseline.Num())
246 Объявляет — TArray<FMassEntityHandle> EntitiesTestedIndividual;
248 Вызывает EntityManagers[2]->BatchReserveEntities(NumToReserve, EntitiesTestedIndividual)
250 Цикл — for (int32 Index = EntitiesTestedIndividual.Num() - 1; Index >= 0; --Index)
252   Если (RandomStream.FRand() >= 0.5)
254     Вызывает EntityManagers[2]->ReleaseReservedEntity(EntitiesTestedIndividual[Index])
255     Вызывает EntitiesTestedIndividual.RemoveAtSwap(Index, EAllowShrinking::No)
259 Вызывает EntityManagers[2]->BatchReserveEntities(NumToReserve - EntitiesTestedIndividual.Num(), EntitiesTestedIndividual)
260 Вызывает AITEST_EQUAL("Total number of entities reserved should be back to initial number", EntitiesTestedIndividual.Num(), NumToReserve)
263 Вызывает EntitiesTestedIndividual.Sort()
264 Вызывает EntitiesTestedBatch.Sort()
265 Вызывает EntitiesBaseline.Sort()
266 Цикл — for (int32 Index = 0; Index < EntitiesTestedBatch.Num(); ++Index)
268   Вызывает AITEST_EQUAL("All entries are expected to be equivalent A", EntitiesTestedBatch[Index].Index, EntitiesBaseline[Index].Index)
269   Вызывает AITEST_EQUAL("All entries are expected to be equivalent B", EntitiesTestedIndividual[Index].Index, EntitiesBaseline[Index].Index)
272 Возвращает true
```

<a id="sym-955729"></a>

## FMassEntityStorageTest::FEntityStorageTest_FreeListSequential::FEntityStorageTest_FreeListSequential

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 278 · function

```
FMassEntityStorageTest::FEntityStorageTest_FreeListSequential::FEntityStorageTest_FreeListSequential()
```

AST · строки 278–281

```
280 Записывает в ManagersToCreate значение TArray<EEntityManagerMode>({ EEntityManagerMode::Sequential, EEntityManagerMode::Sequential, EEntityManagerMode::Sequential })
```

<a id="sym-955730"></a>

## FMassEntityStorageTest::FEntityStorageTest_FreeListConcurrent::FEntityStorageTest_FreeListConcurrent

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 287 · function

```
FMassEntityStorageTest::FEntityStorageTest_FreeListConcurrent::FEntityStorageTest_FreeListConcurrent()
```

AST · строки 287–290

```
289 Записывает в ManagersToCreate значение TArray<EEntityManagerMode>({ EEntityManagerMode::Concurrent, EEntityManagerMode::Concurrent, EEntityManagerMode::Concurrent })
```

<a id="sym-955731"></a>

## FMassEntityStorageTest::FEntityStorageTest_MultiReAddingBase::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 301 · function

```
bool FMassEntityStorageTest::FEntityStorageTest_MultiReAddingBase::InstantTest()
```

AST с фрагментами · строки 301–315

```
303 Объявляет — TSharedPtr<FMassEntityManager> EntityManager = EntityManagers[0];
304 Объявляет — TArray<FMassEntityHandle> EntitiesReserved;
306 Вызывает PerformOperation(Operation_BatchReserve, EntityManager, EntitiesReserved)
307 Вызывает PerformOperation(Operation_BatchDestroy, EntityManager, EntitiesReserved)
308 Вызывает PerformOperation(Operation_BatchReserve, EntityManager, EntitiesReserved)
309 Вызывает AITEST_TRUE("Testing for duplicates after first readding", ValidateUniqueAndValidEntities(EntityManager, EntitiesReserved))
311 Вызывает PerformOperation(Operation_BatchReserve, EntityManager, EntitiesReserved)
312 Вызывает AITEST_TRUE("Testing for duplicates after n+1 readding", ValidateUniqueAndValidEntities(EntityManager, EntitiesReserved))
314 Возвращает true
```

<a id="sym-955732"></a>

## FMassEntityStorageTest::FEntityStorageTest_MultiReAddingSequential::FEntityStorageTest_MultiReAddingSequential

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 320 · function

```
FMassEntityStorageTest::FEntityStorageTest_MultiReAddingSequential::FEntityStorageTest_MultiReAddingSequential()
```

AST · строки 320–323

```
322 Записывает в ManagersToCreate значение TArray<EEntityManagerMode>({ EEntityManagerMode::Sequential })
```

<a id="sym-955733"></a>

## FMassEntityStorageTest::FEntityStorageTest_MultiReAddingConcurrent::FEntityStorageTest_MultiReAddingConcurrent

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 329 · function

```
FMassEntityStorageTest::FEntityStorageTest_MultiReAddingConcurrent::FEntityStorageTest_MultiReAddingConcurrent()
```

AST · строки 329–332

```
331 Записывает в ManagersToCreate значение TArray<EEntityManagerMode>({ EEntityManagerMode::Concurrent })
```

<a id="sym-955734"></a>

## FMassEntityStorageTest::FEntityStorageTest_MixedOperationsBase::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 341 · function

```
bool FMassEntityStorageTest::FEntityStorageTest_MixedOperationsBase::InstantTest()
```

AST · строки 341–360

```
343 Объявляет — TSharedPtr<FMassEntityManager> EntityManager = EntityManagers[0];
345 Объявляет — TArray<int32> OperationsPerformed;
346 Объявляет — TArray<FMassEntityHandle> EntitiesReserved;
348 Объявляет — EEntityOperation CurrentOperation = Operation_BatchReserve;
349 Цикл с условием — while (EntitiesReserved.Num() < TotalNumToReserve && OperationsPerformed.Num() < OperationsNumLimit)
351   Вызывает PerformOperation(CurrentOperation, EntityManager, EntitiesReserved)
352   Объявляет — const bool bValidColleciton = ValidateUniqueAndValidEntities(EntityManager, EntitiesReserved);
353   Вызывает AITEST_TRUE("Testing for duplicates", bValidColleciton)
355   Вызывает OperationsPerformed.Add(CurrentOperation)
356   Записывает в CurrentOperation значение EEntityOperation(RandomStream.RandRange(0, 3))
359 Возвращает true
```

<a id="sym-955735"></a>

## FMassEntityStorageTest::FEntityStorageTest_MixedOperationsSequential::FEntityStorageTest_MixedOperationsSequential

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 365 · function

```
FMassEntityStorageTest::FEntityStorageTest_MixedOperationsSequential::FEntityStorageTest_MixedOperationsSequential()
```

AST · строки 365–368

```
367 Записывает в ManagersToCreate значение TArray<EEntityManagerMode>({ EEntityManagerMode::Sequential })
```

<a id="sym-955736"></a>

## FMassEntityStorageTest::FEntityStorageTest_MixedOperationsConcurrent::FEntityStorageTest_MixedOperationsConcurrent

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 374 · function

```
FMassEntityStorageTest::FEntityStorageTest_MixedOperationsConcurrent::FEntityStorageTest_MixedOperationsConcurrent()
```

AST · строки 374–377

```
376 Записывает в ManagersToCreate значение TArray<EEntityManagerMode>({ EEntityManagerMode::Concurrent })
```

<a id="sym-955737"></a>

## FMassEntityStorageTest::FEntityStorageTest_ConcurrentDataLayoutAssumptions::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityStorageTest.cpp, строка 384 · function

```
bool FMassEntityStorageTest::FEntityStorageTest_ConcurrentDataLayoutAssumptions::InstantTest()
```

AST · строки 384–389

```
386 Объявляет — const bool bAssumptionsValid = UE::Mass::FConcurrentEntityStorage::DebugAssumptionsSelfTest();
387 Вызывает AITEST_TRUE("Testing assumptions", bAssumptionsValid)
388 Возвращает true
```

<a id="sym-955738"></a>

## FMassEntityTest::FEntityTest_ArchetypeCreation::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 19 · function

```
bool FMassEntityTest::FEntityTest_ArchetypeCreation::InstantTest()
```

AST · строки 19–41

```
21 Вызывает AITEST_TRUE("Floats archetype should have been created", FloatsArchetype.IsValid())
22 Вызывает AITEST_TRUE("Floats archetype should have been created", FloatsArchetype.IsValid())
23 Вызывает AITEST_TRUE("Ints archetype should have been created", IntsArchetype.IsValid())
25 Объявляет — TArray<const UScriptStruct*> FragmentsList;
26 Вызывает EntityManager->DebugGetArchetypeFragmentTypes(FloatsArchetype, FragmentsList)
27 Вызывает AITEST_EQUAL("Floats archetype should contain just a single fragment", FragmentsList.Num(), 1)
28 Вызывает AITEST_EQUAL("Floats archetype\'s lone fragment should be of Float fragment type", FragmentsList[0], FTestFragment_Float::StaticStruct())
30 Вызывает FragmentsList.Reset()
31 Вызывает EntityManager->DebugGetArchetypeFragmentTypes(IntsArchetype, FragmentsList)
32 Вызывает AITEST_EQUAL("Ints archetype should contain just a single fragment", FragmentsList.Num(), 1)
33 Вызывает AITEST_EQUAL("Ints archetype\'s lone fragment should be of Ints fragment type", FragmentsList[0], FTestFragment_Int::StaticStruct())
35 Вызывает FragmentsList.Reset()
36 Вызывает EntityManager->DebugGetArchetypeFragmentTypes(FloatsIntsArchetype, FragmentsList)
37 Вызывает AITEST_EQUAL("FloatsInts archetype should contain exactly two fragments", FragmentsList.Num(), 2)
38 Вызывает AITEST_TRUE("FloatsInts archetype\'s should contain both expected fragment types", FragmentsList.Find(FTestFragment_Int::StaticStruct()) != INDEX_NONE && FragmentsList.Find(FTestFragment_Float::StaticStruct()) != INDEX_NONE)
40 Возвращает true
```

<a id="sym-955739"></a>

## FMassEntityTest::FEntityTest_ArchetypeEquivalence::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 48 · function

```
bool FMassEntityTest::FEntityTest_ArchetypeEquivalence::InstantTest()
```

AST · строки 48–58

```
50 Объявляет — TArray<const UScriptStruct*> FragmentsA = { FTestFragment_Float::StaticStruct(), FTestFragment_Int::StaticStruct() };
51 Объявляет — TArray<const UScriptStruct*> FragmentsB = { FTestFragment_Int::StaticStruct(), FTestFragment_Float::StaticStruct() };
52 Объявляет — const FMassArchetypeHandle ArchetypeA = EntityManager->CreateArchetype(FragmentsA);
53 Объявляет — const FMassArchetypeHandle ArchetypeB = EntityManager->CreateArchetype(FragmentsB);
55 Вызывает AITEST_EQUAL("Archetype creation is expected to be independent of fragments ordering", ArchetypeA, ArchetypeB)
57 Возвращает true
```

<a id="sym-955740"></a>

## FMassEntityTest::FEntityTest_MultipleEntitiesCreation::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 65 · function

```
bool FMassEntityTest::FEntityTest_MultipleEntitiesCreation::InstantTest()
```

AST · строки 65–86

```
67 Вызывает CA_ASSUME(EntityManager)
68 Объявляет — int32 Counts[] = { 10, 100, 1000 };
69 Объявляет — int32 TotalCreatedCount = 0;
70 Объявляет — FMassArchetypeHandle Archetypes[] = { FloatsArchetype, IntsArchetype, FloatsIntsArchetype };
72 Цикл — for (int ArchetypeIndex = 0; ArchetypeIndex < (sizeof(Archetypes) / sizeof(FMassArchetypeHandle)); ++ArchetypeIndex)
74   Цикл — for (int i = 0; i < Counts[ArchetypeIndex]; ++i)
76     Вызывает EntityManager->CreateEntity(Archetypes[ArchetypeIndex])
78   Обновляет TotalCreatedCount операцией += с Counts[ArchetypeIndex]
80 Вызывает AITEST_EQUAL("The total number of entities must match the number created", EntityManager->DebugGetEntityCount(), TotalCreatedCount)
81 Вызывает AITEST_EQUAL("10 entities of FloatsArchetype should have been created", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 10)
82 Вызывает AITEST_EQUAL("100 entities of IntsArchetype should have been created", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype), 100)
83 Вызывает AITEST_EQUAL("1000 entities of FloatsIntsArchetype should have been created", EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), 1000)
85 Возвращает true
```

<a id="sym-955741"></a>

## FMassEntityTest::FEntityTest_EntityBatchCreation::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 93 · function

```
bool FMassEntityTest::FEntityTest_EntityBatchCreation::InstantTest()
```

AST · строки 93–103

```
95 Вызывает CA_ASSUME(EntityManager)
96 Объявляет — const int32 Count = 123;
97 Объявляет — TArray<FMassEntityHandle> Entities;
98 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, Count, Entities)
99 Вызывает AITEST_EQUAL("Batch creation should create the expected number of entities", Entities.Num(), Count)
100 Вызывает AITEST_EQUAL("The total number of entities present must match the number requested", EntityManager->DebugGetEntityCount(), Count)
102 Возвращает true
```

<a id="sym-955742"></a>

## FMassEntityTest::FEntityTest_BatchCreatingSingleEntity::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 109 · function

```
bool FMassEntityTest::FEntityTest_BatchCreatingSingleEntity::InstantTest()
```

AST · строки 109–118

```
111 Вызывает CA_ASSUME(EntityManager)
112 Объявляет — TArray<FMassEntityHandle> Entities;
113 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, /*Count=*/1, Entities)
114 Вызывает AITEST_EQUAL("Batch creation should have created a single entity", Entities.Num(), 1)
115 Вызывает AITEST_EQUAL("The total number of entities present must match the number created by batch creation", EntityManager->DebugGetEntityCount(), 1)
117 Возвращает true
```

<a id="sym-955743"></a>

## FMassEntityTest::FEntityTest_EntityCreation::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 125 · function

```
bool FMassEntityTest::FEntityTest_EntityCreation::InstantTest()
```

AST · строки 125–135

```
127 Вызывает CA_ASSUME(EntityManager)
128 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
129 Вызывает AITEST_EQUAL("There should be one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
130 Вызывает AITEST_EQUAL("Entity\'s archetype should be the Float one", EntityManager->GetArchetypeForEntity(Entity), FloatsArchetype)
131 Вызывает AITEST_EQUAL("The created entity should have been added to the Floats archetype", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 1)
132 Вызывает AITEST_EQUAL("Other archetypes should not get affected", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) + EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), 0)
134 Возвращает true
```

<a id="sym-955744"></a>

## FMassEntityTest::FEntityTest_EntityCreationFromInstances::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 142 · function

```
bool FMassEntityTest::FEntityTest_EntityCreationFromInstances::InstantTest()
```

AST · строки 142–152

```
144 Вызывает CA_ASSUME(EntityManager)
145 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(MakeArrayView(&InstanceInt, 1));
146 Вызывает AITEST_EQUAL("There should be one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
147 Вызывает AITEST_EQUAL("Entity\'s archetype should be the Ints one", EntityManager->GetArchetypeForEntity(Entity), IntsArchetype)
148 Вызывает AITEST_EQUAL("The created entity should have been added to the Ints archetype", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype), 1)
149 Вызывает AITEST_EQUAL("The entity should have the new component with the correct value set", EntityManager->GetFragmentDataChecked<FTestFragment_Int>(Entity).Value, FTestFragment_Int::TestIntValue)
151 Возвращает true
```

<a id="sym-955745"></a>

## FMassEntityTest::FEntityTest_AddingFragmentType::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 175 · function

```
bool FMassEntityTest::FEntityTest_AddingFragmentType::InstantTest()
```

AST · строки 175–188

```
177 Вызывает CA_ASSUME(EntityManager)
178 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
179 Вызывает EntityManager->AddFragmentToEntity(Entity, FTestFragment_Int::StaticStruct())
180 Вызывает AITEST_EQUAL("There should be one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
181 Вызывает AITEST_EQUAL("The original archetype should now have no entities", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 0)
182 Вызывает AITEST_EQUAL("The destination archetype should now store a single entity", EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), 1)
183 Вызывает AITEST_EQUAL("The remaining archetype should not be affected", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype), 0)
185 Вызывает AITEST_EQUAL("The entity should get associated with the new archetype", EntityManager->GetArchetypeForEntity(Entity), FloatsIntsArchetype)
187 Возвращает true
```

<a id="sym-955746"></a>

## FMassEntityTest::FEntityTest_AddingFragmentInstance::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 194 · function

```
bool FMassEntityTest::FEntityTest_AddingFragmentInstance::InstantTest()
```

AST · строки 194–208

```
196 Вызывает CA_ASSUME(EntityManager)
197 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
198 Вызывает EntityManager->AddFragmentInstanceListToEntity(Entity, MakeArrayView(&InstanceInt, 1))
199 Вызывает AITEST_EQUAL("There should be one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
200 Вызывает AITEST_EQUAL("The original archetype should now have no entities", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 0)
201 Вызывает AITEST_EQUAL("The destination archetype should now store a single entity", EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), 1)
202 Вызывает AITEST_EQUAL("The archetype containing just the new fragment should not be affected", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype), 0)
204 Вызывает AITEST_EQUAL("The entity should get associated with the new archetype", EntityManager->GetArchetypeForEntity(Entity), FloatsIntsArchetype)
205 Вызывает AITEST_EQUAL("The entity should have the new component with the correct value set", EntityManager->GetFragmentDataChecked<FTestFragment_Int>(Entity).Value, FTestFragment_Int::TestIntValue)
207 Возвращает true
```

<a id="sym-955747"></a>

## FMassEntityTest::FEntityTest_RemovingFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 215 · function

```
bool FMassEntityTest::FEntityTest_RemovingFragment::InstantTest()
```

AST · строки 215–228

```
217 Вызывает CA_ASSUME(EntityManager)
218 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsIntsArchetype);
219 Вызывает EntityManager->RemoveFragmentFromEntity(Entity, FTestFragment_Float::StaticStruct())
220 Вызывает AITEST_EQUAL("There should be just one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
221 Вызывает AITEST_EQUAL("The original archetype should now have no entities", EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), 0)
222 Вызывает AITEST_EQUAL("The destination archetype should now store a single entity", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype), 1)
223 Вызывает AITEST_EQUAL("The remaining archetype should not be affected", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 0)
225 Вызывает AITEST_EQUAL("The entity should get associated with the new archetype", EntityManager->GetArchetypeForEntity(Entity), IntsArchetype)
227 Возвращает true
```

<a id="sym-955748"></a>

## FMassEntityTest::FEntityTest_RemovingLastFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 234 · function

```
bool FMassEntityTest::FEntityTest_RemovingLastFragment::InstantTest()
```

AST · строки 234–245

```
236 Вызывает CA_ASSUME(EntityManager)
237 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
238 Вызывает EntityManager->RemoveFragmentFromEntity(Entity, FTestFragment_Float::StaticStruct())
239 Вызывает AITEST_EQUAL("There should be one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
240 Вызывает AITEST_EQUAL("The original archetype should now have no entities", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 0)
242 Вызывает AITEST_EQUAL("The entity should not get associated to any archetype", EntityManager->GetArchetypeForEntity(Entity), EmptyArchetype)
244 Возвращает true
```

<a id="sym-955749"></a>

## FMassEntityTest::FEntityTest_DestroyEntity::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 251 · function

```
bool FMassEntityTest::FEntityTest_DestroyEntity::InstantTest()
```

AST · строки 251–260

```
253 Вызывает CA_ASSUME(EntityManager)
254 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
255 Вызывает AITEST_EQUAL("The entity should get associated to the right archetype", EntityManager->GetArchetypeForEntity(Entity), FloatsArchetype)
256 Вызывает EntityManager->DestroyEntity(Entity)
257 Вызывает AITEST_EQUAL("There should not be any entity across the whole system", EntityManager->DebugGetEntityCount(), 0)
258 Вызывает AITEST_EQUAL("The original archetype should now have no entities", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 0)
259 Возвращает true
```

<a id="sym-955750"></a>

## FMassEntityTest::FEntityTest_EntityReservationAndBuilding::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 266 · function

```
bool FMassEntityTest::FEntityTest_EntityReservationAndBuilding::InstantTest()
```

AST · строки 266–283

```
268 Вызывает CA_ASSUME(EntityManager)
269 Объявляет — const FMassEntityHandle ReservedEntity = EntityManager->ReserveEntity();
270 Вызывает AITEST_TRUE("The reserved entity should be a valid entity", EntityManager->IsEntityValid(ReservedEntity))
271 Вызывает AITEST_FALSE("The reserved entity should not be a valid entity", EntityManager->IsEntityBuilt(ReservedEntity))
272 Вызывает EntityManager->BuildEntity(ReservedEntity, FloatsArchetype)
273 Вызывает AITEST_TRUE("The reserved entity should be a valid entity", EntityManager->IsEntityBuilt(ReservedEntity))
274 Вызывает AITEST_EQUAL("There should be one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
275 Вызывает AITEST_EQUAL("Entity\'s archetype should be the Float one", EntityManager->GetArchetypeForEntity(ReservedEntity), FloatsArchetype)
276 Вызывает AITEST_EQUAL("The created entity should have been added to the Floats archetype", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 1)
277 Вызывает AITEST_EQUAL("Other archetypes should not get affected", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype) + EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), 0)
278 Вызывает EntityManager->DestroyEntity(ReservedEntity)
279 Вызывает AITEST_EQUAL("There should not be any entity across the whole system", EntityManager->DebugGetEntityCount(), 0)
280 Вызывает AITEST_EQUAL("The original archetype should now have no entities", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 0)
282 Возвращает true
```

<a id="sym-955751"></a>

## FMassEntityTest::FEntityTest_EntityReservationAndBuildingFromInstances::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 289 · function

```
bool FMassEntityTest::FEntityTest_EntityReservationAndBuildingFromInstances::InstantTest()
```

AST · строки 289–306

```
291 Вызывает CA_ASSUME(EntityManager)
292 Объявляет — const FMassEntityHandle ReservedEntity = EntityManager->ReserveEntity();
293 Вызывает AITEST_TRUE("The reserved entity should be a valid entity", EntityManager->IsEntityValid(ReservedEntity))
294 Вызывает AITEST_FALSE("The reserved entity should not be a valid entity", EntityManager->IsEntityBuilt(ReservedEntity))
295 Вызывает EntityManager->BuildEntity(ReservedEntity, MakeArrayView(&InstanceInt, 1))
296 Вызывает AITEST_TRUE("The reserved entity should not be a valid entity", EntityManager->IsEntityBuilt(ReservedEntity))
297 Вызывает AITEST_EQUAL("There should be one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
298 Вызывает AITEST_EQUAL("Entity\'s archetype should be the Ints one", EntityManager->GetArchetypeForEntity(ReservedEntity), IntsArchetype)
299 Вызывает AITEST_EQUAL("The created entity should have been added to the Ints archetype", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype), 1)
300 Вызывает AITEST_EQUAL("The entity should have the new component with the correct value set", EntityManager->GetFragmentDataChecked<FTestFragment_Int>(ReservedEntity).Value, FTestFragment_Int::TestIntValue)
301 Вызывает EntityManager->DestroyEntity(ReservedEntity)
302 Вызывает AITEST_EQUAL("There should not be any entity across the whole system", EntityManager->DebugGetEntityCount(), 0)
303 Вызывает AITEST_EQUAL("The original archetype should now have no entities", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 0)
305 Возвращает true
```

<a id="sym-955752"></a>

## FMassEntityTest::FEntityTest_ReleaseEntity::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 312 · function

```
bool FMassEntityTest::FEntityTest_ReleaseEntity::InstantTest()
```

AST · строки 312–323

```
314 Вызывает CA_ASSUME(EntityManager)
315 Объявляет — const FMassEntityHandle ReservedEntity = EntityManager->ReserveEntity();
316 Вызывает AITEST_TRUE("The reserved entity should be a valid entity", EntityManager->IsEntityValid(ReservedEntity))
317 Вызывает AITEST_FALSE("The reserved entity should not be a valid entity", EntityManager->IsEntityBuilt(ReservedEntity))
318 Вызывает AITEST_EQUAL("There should only be one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
319 Вызывает AITEST_EQUAL("The entity should not get associated to any archetype", EntityManager->GetArchetypeForEntity(ReservedEntity), FMassArchetypeHandle())
320 Вызывает EntityManager->ReleaseReservedEntity(ReservedEntity)
321 Вызывает AITEST_EQUAL("There should not be any entity across the whole system", EntityManager->DebugGetEntityCount(), 0)
322 Возвращает true
```

<a id="sym-955753"></a>

## FMassEntityTest::FEntityTest_ReserveAPreviouslyBuiltEntity::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 329 · function

```
bool FMassEntityTest::FEntityTest_ReserveAPreviouslyBuiltEntity::InstantTest()
```

AST · строки 329–352

```
331 Вызывает CA_ASSUME(EntityManager)
333 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(IntsArchetype);
334 Вызывает AITEST_EQUAL("The entity should get associated to the right archetype", EntityManager->GetArchetypeForEntity(Entity), IntsArchetype)
335 Вызывает EntityManager->DestroyEntity(Entity)
336 Вызывает AITEST_EQUAL("There should not be any entity across the whole system", EntityManager->DebugGetEntityCount(), 0)
337 Вызывает AITEST_EQUAL("The original archetype should now have no entities", EntityManager->DebugGetArchetypeEntitiesCount(IntsArchetype), 0)
340 Объявляет — const FMassEntityHandle ReservedEntity = EntityManager->ReserveEntity();
341 Вызывает AITEST_TRUE("The reserved entity should be a valid entity", EntityManager->IsEntityValid(ReservedEntity))
342 Вызывает AITEST_FALSE("The reserved entity should not be a valid entity", EntityManager->IsEntityBuilt(ReservedEntity))
343 Вызывает AITEST_EQUAL("There should only be one entity across the whole system", EntityManager->DebugGetEntityCount(), 1)
344 Вызывает AITEST_EQUAL("The entity should not get associated to any archetype", EntityManager->GetArchetypeForEntity(ReservedEntity), FMassArchetypeHandle())
345 Вызывает EntityManager->BuildEntity(ReservedEntity, FloatsArchetype)
346 Вызывает AITEST_TRUE("The reserved entity should not be a valid entity", EntityManager->IsEntityBuilt(ReservedEntity))
347 Вызывает AITEST_EQUAL("The entity should get associated to the right archetype", EntityManager->GetArchetypeForEntity(ReservedEntity), FloatsArchetype)
348 Вызывает EntityManager->DestroyEntity(ReservedEntity)
349 Вызывает AITEST_EQUAL("There should not be any entity across the whole system", EntityManager->DebugGetEntityCount(), 0)
350 Вызывает AITEST_EQUAL("The original archetype should now have no entities", EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype), 0)
351 Возвращает true
```

<a id="sym-955754"></a>

## FMassEntityTest::FEntityTest_SharedPtrFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 361 · function

```
bool FMassEntityTest::FEntityTest_SharedPtrFragment::InstantTest()
```

AST · строки 361–407

```
363 Объявляет — TArray<FMassEntityHandle> Entities;
364 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 3, Entities)
366 Объявляет — TArray<TWeakPtr<int32>> SharedPtrs;
367 Цикл — for (int32 Index = 0; Index < Entities.Num(); ++Index)
369   Объявляет — TSharedPtr<int32> TestData = MakeShared<int32>(Index);
370   Вызывает SharedPtrs.Add(TestData.ToWeakPtr())
372   Объявляет — TArray<FInstancedStruct> Array;
373   Вызывает Array.AddZeroed()
374   Вызывает Array[0].InitializeAs<FFragmentWithSharedPtr>(TestData)
376   Объявляет — const FMassEntityHandle& EntityHandle = Entities[Index];
377   Вызывает EntityManager->AddFragmentInstanceListToEntity(EntityHandle, Array)
380 Цикл — for (int32 Index = 0; Index < Entities.Num(); ++Index)
382   Объявляет — TSharedPtr<int32> TestData = SharedPtrs[Index].Pin();
383   Объявляет — const FMassEntityHandle& EntityHandle = Entities[Index];
384   Объявляет — const FFragmentWithSharedPtr& Fragment = EntityManager->GetFragmentDataChecked<FFragmentWithSharedPtr>(EntityHandle);
385   Вызывает AITEST_EQUAL("Data stored in fragments is the same as the data provided initially", *Fragment.Data, *TestData)
388 Вызывает EntityManager->AddTagToEntity(Entities[0], FTestTag_A::StaticStruct())
389 Вызывает EntityManager->AddFragmentToEntity(Entities[1], FTestFragment_Float::StaticStruct())
391 Цикл — for (int32 Index = 0; Index < Entities.Num(); ++Index)
393   Объявляет — TSharedPtr<int32> TestData = SharedPtrs[Index].Pin();
394   Объявляет — const FMassEntityHandle& EntityHandle = Entities[Index];
395   Объявляет — const FFragmentWithSharedPtr& Fragment = EntityManager->GetFragmentDataChecked<FFragmentWithSharedPtr>(EntityHandle);
396   Вызывает AITEST_EQUAL("After move operations: Data stored in fragments is the same as the data provided initially", *Fragment.Data, *TestData)
399 Вызывает EntityManager->BatchDestroyEntities(Entities)
400 Цикл — for (int32 Index = 0; Index < Entities.Num(); ++Index)
402   Объявляет — TSharedPtr<int32> TestData = SharedPtrs[Index].Pin();
403   Вызывает AITEST_FALSE("After deletion we expect shared data to be released", TestData.IsValid())
406 Возвращает true
```

<a id="sym-955755"></a>

## FMassEntityTest::FEntityTest_CreationPatterns::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityTest.cpp, строка 413 · function

```
bool FMassEntityTest::FEntityTest_CreationPatterns::InstantTest()
```

AST · строки 413–471

```
415 Объявляет — TArray<FMassEntityHandle> Entities;
418 Объявляет — TArray<FInstancedStruct> FragmentInstances = { FInstancedStruct::Make<FTestFragment_Int>() , FInstancedStruct::Make<FTestFragment_Float>() };
422 Вызывает Entities.Add(EntityManager->CreateEntity(FragmentInstances))
425 Объявляет — TArray<const UScriptStruct*> FragmentTypes = { FTestFragment_Int::StaticStruct() , FTestFragment_Float::StaticStruct() };
429 Объявляет — FMassArchetypeHandle ArchetypeHandle = EntityManager->CreateArchetype(FragmentTypes);
430 Вызывает Entities.Add(EntityManager->CreateEntity(ArchetypeHandle))
434 Вызывает Entities.Add(EntityManager->ReserveEntity())
441 Вызывает EntityManager->BuildEntity(Entities.Last(), ArchetypeHandle)
446 Вызывает Entities.Add(EntityManager->MakeEntityBuilder().SetForceDeferredCommit(false) .Add<FTestFragment_Int>(1024) .Add<FTestFragment_Float>(3.14f) .Commit())
451 Перебор — for (FMassEntityHandle EntityHandle : Entities)
453   Объявляет — const FMassArchetypeHandle ResultArchetypeHandle = EntityManager->GetArchetypeForEntity(EntityHandle);
454   Вызывает AITEST_TRUE("Each method creates an entity in the same archetype", ResultArchetypeHandle == FloatsIntsArchetype)
456 Ветка препроцессора — #if 0
458   Объявляет — UMassSpawnerSubsystem* MassSpawnerSubsystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(GetWorld());
459   Объявляет — FMassEntityTemplateRegistry& TemplateRegistry = MassSpawnerSubsystem->GetMutableTemplateRegistryInstance();
461   Объявляет — FMassEntityTemplateData TemplateData;
462   Вызывает TemplateData.AddFragment<FTestFragment_Int>()
463   Вызывает TemplateData.AddFragment<FTestFragment_Float>()
464   Объявляет — const TSharedRef<FMassEntityTemplate>& FinalizedTemplate = TemplateRegistry.FindOrAddTemplate(FMassEntityTemplateIDFactory::Make(FGuid::NewGuid()), MoveTemp(TemplateData));
466   Объявляет — TArray<FMassEntityHandle> SpawnedEntities;
467   Вызывает MassSpawnerSubsystem->SpawnEntities(FinalizedTemplate, /*NumberToSpawn=*/1, SpawnedEntities)
470 Возвращает true
```

<a id="sym-955756"></a>

## UFarmProcessorBase::UFarmProcessorBase

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 18 · function

```
UFarmProcessorBase::UFarmProcessorBase()
```

AST · строки 18–23

```
19 Инициализирует — : EntityQuery(*this)
22 Записывает в bAutoRegisterWithProcessingPhases значение false
```

<a id="sym-955757"></a>

## UFarmWaterProcessor::ConfigureQueries

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 28 · function

```
void UFarmWaterProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 28–31

```
30 Вызывает EntityQuery.AddRequirement<FFarmWaterFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-955758"></a>

## UFarmWaterProcessor::Execute

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 33 · function

```
void UFarmWaterProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 33–46

```
35 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UFarmWaterProcessor_Run)
36 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const float DeltaTimeSeconds = Context.GetDeltaTimeSeconds(); TArrayView<FFarmWaterFragment> WaterList = Context.GetMutableFragmentView<FFarmWaterFragment>(); for (FFarmWaterFragment& WaterFragment : WaterList) { WaterFragment.CurrentWater = FMath::Clamp(WaterFragment.CurrentWater + WaterFragment.DeltaWaterPerSecond * DeltaTimeSeconds, 0.0f, 1.0f); } })
```

<a id="sym-955759"></a>

## UFarmWaterProcessor::Execute::__anon7b71f2f50102

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 36 · function

```
UFarmWaterProcessor::Execute::__anon7b71f2f50102(FMassExecutionContext& Context)
```

Лямбда AST · строки 36–45

```
36 Захват лямбды — [this]
38 Объявляет — const float DeltaTimeSeconds = Context.GetDeltaTimeSeconds();
39 Объявляет — TArrayView<FFarmWaterFragment> WaterList = Context.GetMutableFragmentView<FFarmWaterFragment>();
41 Перебор — for (FFarmWaterFragment& WaterFragment : WaterList)
43   Записывает в WaterFragment.CurrentWater значение FMath::Clamp(WaterFragment.CurrentWater + WaterFragment.DeltaWaterPerSecond * DeltaTimeSeconds, 0.0f, 1.0f)
```

<a id="sym-955760"></a>

## UFarmHarvestTimerSystem_Flowers::ConfigureQueries

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 51 · function

```
void UFarmHarvestTimerSystem_Flowers::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 51–56

```
53 Вызывает EntityQuery.AddRequirement<FHarvestTimerFragment>(EMassFragmentAccess::ReadWrite)
54 Вызывает EntityQuery.AddRequirement<FFarmWaterFragment>(EMassFragmentAccess::ReadOnly)
55 Вызывает EntityQuery.AddRequirement<FFarmFlowerFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-955761"></a>

## UFarmHarvestTimerSystem_Flowers::Execute

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 58 · function

```
void UFarmHarvestTimerSystem_Flowers::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 58–82

```
60 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UFarmHarvestTimerSystem_Flowers_Run)
62 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const float WellWateredThreshold = 0.25f; TArrayView<FHarvestTimerFragment> TimerList = Context.GetMutableFragmentView<FHarvestTimerFragment>(); TConstArrayView<FFarmWaterFragment> WaterList = Context.GetFragmentView<FFarmWaterFragment>(); TArrayView<FFarmFlowerFragment> FlowerList = Context.GetMutableFragmentView<FFarmFlowerFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (TimerList[EntityIt].NumSecondsLeft > 0) { --TimerList[EntityIt].NumSecondsLeft; if (WaterList[EntityIt].CurrentWater > WellWateredThreshold) { ++FlowerList[EntityIt].NumBonusTicks; } } } })
```

<a id="sym-955762"></a>

## UFarmHarvestTimerSystem_Flowers::Execute::__anon7b71f2f50202

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 63 · function

```
UFarmHarvestTimerSystem_Flowers::Execute::__anon7b71f2f50202(FMassExecutionContext& Context)
```

Лямбда AST · строки 63–81

```
62 Захват лямбды — [this]
64 Объявляет — const float WellWateredThreshold = 0.25f;
65 Объявляет — TArrayView<FHarvestTimerFragment> TimerList = Context.GetMutableFragmentView<FHarvestTimerFragment>();
66 Объявляет — TConstArrayView<FFarmWaterFragment> WaterList = Context.GetFragmentView<FFarmWaterFragment>();
67 Объявляет — TArrayView<FFarmFlowerFragment> FlowerList = Context.GetMutableFragmentView<FFarmFlowerFragment>();
69 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
71   Если (TimerList[EntityIt].NumSecondsLeft > 0)
73     Операция — --TimerList[EntityIt].NumSecondsLeft
75     Если (WaterList[EntityIt].CurrentWater > WellWateredThreshold)
77       Операция — ++FlowerList[EntityIt].NumBonusTicks
```

<a id="sym-955763"></a>

## UFarmHarvestTimerSystem_Crops::ConfigureQueries

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 87 · function

```
void UFarmHarvestTimerSystem_Crops::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 87–92

```
89 Вызывает EntityQuery.AddRequirement<FHarvestTimerFragment>(EMassFragmentAccess::ReadWrite)
90 Вызывает EntityQuery.AddRequirement<FFarmWaterFragment>(EMassFragmentAccess::ReadOnly)
91 Вызывает EntityQuery.AddRequirement<FFarmCropFragment>(EMassFragmentAccess::None, EMassFragmentPresence::All)
```

<a id="sym-955764"></a>

## UFarmHarvestTimerSystem_Crops::Execute

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 94 · function

```
void UFarmHarvestTimerSystem_Crops::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 94–110

```
96 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UFarmHarvestTimerSystem_Crops_Run)
98 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const float WellWateredThreshold = 0.25f; TArrayView<FHarvestTimerFragment> TimerList = Context.GetMutableFragmentView<FHarvestTimerFragment>(); TConstArrayView<FFarmWaterFragment> WaterList = Context.GetFragmentView<FFarmWaterFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const uint32 TimeToSubtract = (WaterList[EntityIt].CurrentWater > WellWateredThreshold) ? 2 : 1; TimerList[EntityIt].NumSecondsLeft = (TimerList[EntityIt].NumSecondsLeft >= TimeToSubtract) ? (TimerList[EntityIt].NumSecondsLeft - TimeToSubtract) : 0; } })
```

<a id="sym-955765"></a>

## UFarmHarvestTimerSystem_Crops::Execute::__anon7b71f2f50302

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 99 · function

```
UFarmHarvestTimerSystem_Crops::Execute::__anon7b71f2f50302(FMassExecutionContext& Context)
```

Лямбда AST · строки 99–109

```
98 Захват лямбды — [this]
100 Объявляет — const float WellWateredThreshold = 0.25f;
101 Объявляет — TArrayView<FHarvestTimerFragment> TimerList = Context.GetMutableFragmentView<FHarvestTimerFragment>();
102 Объявляет — TConstArrayView<FFarmWaterFragment> WaterList = Context.GetFragmentView<FFarmWaterFragment>();
104 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
106   Объявляет — const uint32 TimeToSubtract = (WaterList[EntityIt].CurrentWater > WellWateredThreshold) ? 2 : 1;
107   Записывает в TimerList[EntityIt].NumSecondsLeft значение (TimerList[EntityIt].NumSecondsLeft >= TimeToSubtract) ? (TimerList[EntityIt].NumSecondsLeft - TimeToSubtract) : 0
```

<a id="sym-955766"></a>

## UFarmHarvestTimerExpired::ConfigureQueries

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 115 · function

```
void UFarmHarvestTimerExpired::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 115–120

```
117 Вызывает EntityQuery.AddRequirement<FHarvestTimerFragment>(EMassFragmentAccess::ReadOnly)
118 Вызывает EntityQuery.AddTagRequirement<FFarmJustBecameReadyToHarvestTag>(EMassFragmentPresence::None)
119 Вызывает EntityQuery.AddTagRequirement<FFarmReadyToHarvestTag>(EMassFragmentPresence::None)
```

<a id="sym-955767"></a>

## UFarmHarvestTimerExpired::Execute

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 122 · function

```
void UFarmHarvestTimerExpired::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 122–138

```
124 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UFarmHarvestTimerExpired_Run)
126 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { TConstArrayView<FHarvestTimerFragment> TimerList = Context.GetFragmentView<FHarvestTimerFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (TimerList[EntityIt].NumSecondsLeft == 0) { Context.Defer().AddTag<FFarmJustBecameReadyToHarvestTag>(Context.GetEntity(EntityIt)); } } })
```

<a id="sym-955768"></a>

## UFarmHarvestTimerExpired::Execute::__anon7b71f2f50402

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 127 · function

```
UFarmHarvestTimerExpired::Execute::__anon7b71f2f50402(FMassExecutionContext& Context)
```

Лямбда AST · строки 127–137

```
126 Захват лямбды — [this]
128 Объявляет — TConstArrayView<FHarvestTimerFragment> TimerList = Context.GetFragmentView<FHarvestTimerFragment>();
130 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
132   Если (TimerList[EntityIt].NumSecondsLeft == 0)
134     Вызывает Context.Defer().AddTag<FFarmJustBecameReadyToHarvestTag>(Context.GetEntity(EntityIt))
```

<a id="sym-955769"></a>

## UFarmHarvestTimerSetIcon::ConfigureQueries

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 143 · function

```
void UFarmHarvestTimerSetIcon::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 143–148

```
145 Вызывает EntityQuery.AddRequirement<FFarmGridCellData>(EMassFragmentAccess::ReadOnly)
146 Вызывает EntityQuery.AddRequirement<FFarmVisualFragment>(EMassFragmentAccess::ReadWrite)
147 Вызывает EntityQuery.AddTagRequirement<FFarmJustBecameReadyToHarvestTag>(EMassFragmentPresence::All)
```

<a id="sym-955770"></a>

## UFarmHarvestTimerSetIcon::Execute

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 150 · function

```
void UFarmHarvestTimerSetIcon::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 150–178

```
152 Если (HarvestIconISMC == nullptr)
154   Завершает вызов без значения
157 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SET_ICON_SET_ICON_SET_ICON)
159 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { TConstArrayView<FFarmGridCellData> GridCoordList = Context.GetFragmentView<FFarmGridCellData>(); TArrayView<FFarmVisualFragment> VisualList = Context.GetMutableFragmentView<FFarmVisualFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FFarmGridCellData& GridCells = GridCoordList[EntityIt]; const FVector IconPosition(GridCells.CellX*GridCellWidth, GridCells.CellY*GridCellHeight, HarvestIconHeight); const FTransform IconTransform(FQuat::Identity, IconPosition, FVector(HarvestIconScale, HarvestIconScale, HarvestIconScale)); VisualList[EntityIt].HarvestIconIndex = HarvestIconISMC->AddInstance(IconTransform); FMassEntityHandle ThisEntity = Context.GetEntity(EntityIt); Context.Defer().RemoveTag<FFarmJustBecameReadyToHarvestTag>(ThisEntity); Context.Defer().AddTag<FFarmReadyToHarvestTag>(ThisEntity); } })
```

<a id="sym-955771"></a>

## UFarmHarvestTimerSetIcon::Execute::__anon7b71f2f50502

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 160 · function

```
UFarmHarvestTimerSetIcon::Execute::__anon7b71f2f50502(FMassExecutionContext& Context)
```

Лямбда AST · строки 160–177

```
159 Захват лямбды — [this]
161 Объявляет — TConstArrayView<FFarmGridCellData> GridCoordList = Context.GetFragmentView<FFarmGridCellData>();
162 Объявляет — TArrayView<FFarmVisualFragment> VisualList = Context.GetMutableFragmentView<FFarmVisualFragment>();
164 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
166   Объявляет — const FFarmGridCellData& GridCells = GridCoordList[EntityIt];
168   Объявляет — const FVector IconPosition(GridCells.CellX*GridCellWidth, GridCells.CellY*GridCellHeight, HarvestIconHeight);
169   Объявляет — const FTransform IconTransform(FQuat::Identity, IconPosition, FVector(HarvestIconScale, HarvestIconScale, HarvestIconScale));
171   Записывает в VisualList[EntityIt].HarvestIconIndex значение HarvestIconISMC->AddInstance(IconTransform)
173   Объявляет — FMassEntityHandle ThisEntity = Context.GetEntity(EntityIt);
174   Вызывает Context.Defer().RemoveTag<FFarmJustBecameReadyToHarvestTag>(ThisEntity)
175   Вызывает Context.Defer().AddTag<FFarmReadyToHarvestTag>(ThisEntity)
```

<a id="sym-955772"></a>

## AMassEntityTestFarmPlot::AMassEntityTestFarmPlot

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 183 · function

```
AMassEntityTestFarmPlot::AMassEntityTestFarmPlot()
```

AST · строки 183–196

```
184 Инициализирует — : SharedEntityManager(MakeShareable(new FMassEntityManager(this)))
186 Записывает в PrimaryActorTick.bCanEverTick значение true
187 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
189 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
191 Записывает в RootComponent значение SceneComponent
193 Записывает в HarvestIconISMC значение CreateDefaultSubobject<UHierarchicalInstancedStaticMeshComponent>(TEXT("HarvestIconISMC"))
194 Вызывает HarvestIconISMC->SetupAttachment(SceneComponent)
195 Вызывает HarvestIconISMC->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-955773"></a>

## AMassEntityTestFarmPlot::AddItemToGrid

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 198 · function

```
void AMassEntityTestFarmPlot::AddItemToGrid(FMassEntityManager & InEntityManager,uint16 X,uint16 Y,FMassArchetypeHandle Archetype,uint16 VisualIndex)
```

AST · строки 198–219

```
200 Объявляет — FMassEntityHandle NewItem = InEntityManager.CreateEntity(Archetype);
201 Записывает в PlantedSquares[X + Y * GridWidth] значение NewItem
203 Записывает в InEntityManager.GetFragmentDataChecked<FFarmWaterFragment>(NewItem).DeltaWaterPerSecond значение FMath::FRandRange(-0.01f, -0.001f)
204 Записывает в InEntityManager.GetFragmentDataChecked<FHarvestTimerFragment>(NewItem).NumSecondsLeft значение 5 + (FMath::Rand() % 100)
206 Объявляет — FFarmGridCellData GridCoords;
207 Записывает в GridCoords.CellX значение X
208 Записывает в GridCoords.CellY значение Y
209 Записывает в InEntityManager.GetFragmentDataChecked<FFarmGridCellData>(NewItem) значение GridCoords
211 Объявляет — const FVector MeshPosition(X*GridCellWidth, Y*GridCellHeight, 0.0f);
212 Объявляет — const FRotator MeshRotation(0.0f, FMath::FRand()*360.0f, 0.0f);
213 Объявляет — const FVector MeshScale(1.0f, 1.0f, 1.0f);
214 Объявляет — const FTransform MeshTransform(MeshRotation, MeshPosition, MeshScale);
216 Объявляет — FFarmVisualFragment& VisualComp = InEntityManager.GetFragmentDataChecked<FFarmVisualFragment>(NewItem);
217 Записывает в VisualComp.VisualType значение VisualIndex
218 Записывает в VisualComp.InstanceIndex значение VisualDataISMCs[VisualComp.VisualType]->AddInstance(MeshTransform)
```

<a id="sym-955774"></a>

## AMassEntityTestFarmPlot::BeginPlay

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 221 · function

```
void AMassEntityTestFarmPlot::BeginPlay()
```

AST с фрагментами · строки 221–299

```
223 Вызывает Super::BeginPlay()
225 Если (TestDataCropIndicies.Num() == 0 || TestDataFlowerIndicies.Num() == 0 || VisualDataTable.Num() == 0)
229   Вызывает UE_LOGF(LogMass, Error, "%ls is misconfigured. Make sure TestDataCropIndicies, TestDataFlowerIndicies and VisualDataTable are not empty", *GetName())
230   Завершает вызов без значения
233 Объявляет — FMassEntityManager& EntityManager = SharedEntityManager.Get();
234 Ветка препроцессора — #if WITH_MASS_CONCURRENT_RESERVE
235   Объявляет — FMassEntityManagerStorageInitParams InitParams;
236   Вызывает InitParams.Emplace<FMassEntityManager_InitParams_Concurrent>()
237   Вызывает EntityManager.Initialize(FMassEntityManagerStorageInitParams(InitParams))
238   Ветка препроцессора — #else
239     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EntityManager.Initialize();
241     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
244 Объявляет — FMassArchetypeHandle CropArchetype = EntityManager.CreateArchetype(TArray<const UScriptStruct*>{ FFarmWaterFragment::StaticStruct(), FFarmCropFragment::StaticStruct(), FHarvestTimerFragment::StaticStruct(), FFarmVisualFragment::StaticStruct(), FFarmGridCellData::StaticStruct() });
245 Объявляет — FMassArchetypeHandle FlowerArchetype = EntityManager.CreateArchetype(TArray<const UScriptStruct*>{ FFarmWaterFragment::StaticStruct(), FFarmFlowerFragment::StaticStruct(), FHarvestTimerFragment::StaticStruct(), FFarmVisualFragment::StaticStruct(), FFarmGridCellData::StaticStruct() });
247 Вызывает PerFrameSystems.Add(NewObject<UFarmWaterProcessor>(this))
248 Вызывает PerFrameSystems.Last()->CallInitialize(this, EntityManager.AsShared())
250 Вызывает PerSecondSystems.Add(NewObject<UFarmHarvestTimerSystem_Flowers>(this))
251 Вызывает PerSecondSystems.Add(NewObject<UFarmHarvestTimerSystem_Crops>(this))
252 Вызывает PerSecondSystems.Add(NewObject<UFarmHarvestTimerExpired>(this))
254 Объявляет — UFarmHarvestTimerSetIcon* IconSetter = NewObject<UFarmHarvestTimerSetIcon>(this);
255 Записывает в IconSetter->HarvestIconISMC значение HarvestIconISMC
256 Записывает в IconSetter->GridCellWidth значение GridCellWidth
257 Записывает в IconSetter->GridCellHeight значение GridCellHeight
258 Записывает в IconSetter->HarvestIconHeight значение 200.0f
259 Записывает в IconSetter->HarvestIconScale значение HarvestIconScale
260 Вызывает PerSecondSystems.Add(IconSetter)
262 Перебор — for (UMassProcessor* Processor : PerSecondSystems)
264   Вызывает Processor->CallInitialize(this, EntityManager.AsShared())
267 Вызывает HarvestIconISMC->SetCullDistances(IconNearCullDistance, IconFarCullDistance)
270 Перебор — for (const FFarmVisualDataRow& VisualData : VisualDataTable)
272   Объявляет — UHierarchicalInstancedStaticMeshComponent* HISMC = NewObject<UHierarchicalInstancedStaticMeshComponent>(this);
273   Вызывает HISMC->SetStaticMesh(VisualData.Mesh)
274   Если (VisualData.MaterialOverride != nullptr)
276     Вызывает HISMC->SetMaterial(0, VisualData.MaterialOverride)
278   Вызывает HISMC->SetCullDistances(VisualNearCullDistance, VisualFarCullDistance)
279   Вызывает HISMC->SetupAttachment(RootComponent)
280   Вызывает HISMC->RegisterComponent()
282   Вызывает VisualDataISMCs.Add(HISMC)
286 Объявляет — const int32 NumGridCells = GridWidth * GridHeight;
287 Вызывает PlantedSquares.AddDefaulted(NumGridCells)
289 Цикл — for (uint16 Y = 0; Y < GridHeight; ++Y)
291   Цикл — for (uint16 X = 0; X < GridWidth; ++X)
293     Объявляет — const bool bSpawnCrop = FMath::FRand() < 0.5f;
294     Объявляет — const uint16 VisualIndex = bSpawnCrop ? TestDataCropIndicies[FMath::RandRange(0, TestDataCropIndicies.Num() - 1)] : TestDataFlowerIndicies[FMath::RandRange(0, TestDataFlowerIndicies.Num() - 1)];
296     Вызывает AddItemToGrid(EntityManager, X, Y, bSpawnCrop ? CropArchetype : FlowerArchetype, VisualIndex)
```

<a id="sym-955775"></a>

## AMassEntityTestFarmPlot::TickActor

Source/Developer/MassEntityTestSuite/Private/MassEntityTestFarmPlot.cpp, строка 301 · function

```
void AMassEntityTestFarmPlot::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

AST · строки 301–327

```
303 Вызывает Super::TickActor(DeltaTime, TickType, ThisTickFunction)
305 Если (PlantedSquares.Num() == 0)
308   Завершает вызов без значения
311 Объявляет — FMassEntityManager& EntityManager = SharedEntityManager.Get();
315 Объявляет — FMassProcessingContext Context(EntityManager, DeltaTime);
316 Вызывает UE::Mass::Executor::RunProcessorsView(PerFrameSystems, Context)
320 Обновляет NextSecondTimer операцией -= с DeltaTime
321 Цикл с условием — while (NextSecondTimer < 0.0f)
323   Объявляет — FMassProcessingContext Context(EntityManager, 1.f);
324   Вызывает UE::Mass::Executor::RunProcessorsView(PerSecondSystems, Context)
325   Обновляет NextSecondTimer операцией += с 1.0f
```

<a id="sym-955776"></a>

## UE::Mass::Test::FEntityView_Invalidated::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassEntityViewTest.cpp, строка 17 · function

```
bool UE::Mass::Test::FEntityView_Invalidated::InstantTest()
```

AST · строки 17–29

```
19 Объявляет — const FMassEntityHandle EntityHandle = EntityManager->CreateEntity(IntsArchetype);
20 Объявляет — FMassEntityView EntityView(*EntityManager.Get(), EntityHandle);
22 Вызывает AITEST_TRUE("The entity view is valid", EntityView.IsValid())
24 Вызывает EntityManager->AddTagToEntity(EntityHandle, FTestTag_A::StaticStruct())
26 Вызывает AITEST_FALSE("(NOT) The entity view is valid", EntityView.IsValid())
28 Возвращает true
```

<a id="sym-955777"></a>

## FMassExecutionTest::FExecution_Setup::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassExecutionTest.cpp, строка 21 · function

```
bool FMassExecutionTest::FExecution_Setup::InstantTest()
```

AST · строки 21–25

```
23 Вызывает AITEST_NOT_NULL("EntitySubsystem needs to be created for the test to be performed", EntityManager.Get())
24 Возвращает true
```

<a id="sym-955778"></a>

## FMassExecutionTest::FExecution_EmptyArray::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassExecutionTest.cpp, строка 32 · function

```
bool FMassExecutionTest::FExecution_EmptyArray::InstantTest()
```

AST · строки 32–40

```
34 Вызывает CA_ASSUME(EntityManager)
35 Объявляет — const float DeltaSeconds = 0.f;
36 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, DeltaSeconds);
38 Вызывает UE::Mass::Executor::RunProcessorsView(TArrayView<UMassProcessor*>(), ProcessingContext)
39 Возвращает true
```

<a id="sym-955779"></a>

## FMassExecutionTest::FExecution_EmptyPipeline::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassExecutionTest.cpp, строка 47 · function

```
bool FMassExecutionTest::FExecution_EmptyPipeline::InstantTest()
```

AST · строки 47–56

```
49 Вызывает CA_ASSUME(EntityManager)
50 Объявляет — const float DeltaSeconds = 0.f;
51 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, DeltaSeconds);
52 Объявляет — FMassRuntimePipeline Pipeline;
54 Вызывает UE::Mass::Executor::Run(Pipeline, ProcessingContext)
55 Возвращает true
```

<a id="sym-955780"></a>

## FMassExecutionTest::FExecution_SingleNullProcessor::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassExecutionTest.cpp, строка 64 · function

```
bool FMassExecutionTest::FExecution_SingleNullProcessor::InstantTest()
```

AST · строки 64–77

```
66 Вызывает CA_ASSUME(EntityManager)
67 Объявляет — const float DeltaSeconds = 0.f;
68 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, DeltaSeconds);
69 Объявляет — TArray<UMassProcessor*> Processors;
70 Вызывает Processors.Add(nullptr)
72 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("Processors contains nullptr"), 1)
75 Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext)
76 Возвращает true
```

<a id="sym-955781"></a>

## FMassExecutionTest::FExecution_SingleValidProcessor::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassExecutionTest.cpp, строка 84 · function

```
bool FMassExecutionTest::FExecution_SingleValidProcessor::InstantTest()
```

AST · строки 84–97

```
86 Вызывает CA_ASSUME(EntityManager)
87 Объявляет — const float DeltaSeconds = 0.f;
88 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, DeltaSeconds);
89 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
90 Вызывает check(Processor)
92 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
95 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
96 Возвращает true
```

<a id="sym-955782"></a>

## FMassExecutionTest::FExecution_MultipleNullProcessors::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassExecutionTest.cpp, строка 104 · function

```
bool FMassExecutionTest::FExecution_MultipleNullProcessors::InstantTest()
```

AST · строки 104–119

```
106 Вызывает CA_ASSUME(EntityManager)
107 Объявляет — const float DeltaSeconds = 0.f;
108 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, DeltaSeconds);
109 Объявляет — TArray<UMassProcessor*> Processors;
110 Вызывает Processors.Add(nullptr)
111 Вызывает Processors.Add(nullptr)
112 Вызывает Processors.Add(nullptr)
114 Вызывает MASS_SCOPED_ENSURE_TEST(TEXT("Processors contains nullptr"), 1)
117 Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext)
118 Возвращает true
```

<a id="sym-955783"></a>

## FMassExecutionTest::FExecution_Sparse::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassExecutionTest.cpp, строка 127 · function

```
bool FMassExecutionTest::FExecution_Sparse::InstantTest()
```

AST · строки 127–150

```
129 Вызывает CA_ASSUME(EntityManager)
130 Объявляет — const float DeltaSeconds = 0.f;
131 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, DeltaSeconds);
132 Объявляет — UMassTestProcessorBase* Processor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
133 Вызывает check(Processor)
135 Вызывает Processor->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
137 Объявляет — FMassRuntimePipeline Pipeline;
139 Объявляет — TArray<UMassProcessor*> Processors;
140 Вызывает Processors.Add(Processor)
141 Вызывает Pipeline.SetProcessors(Processors)
144 Объявляет — FMassArchetypeEntityCollection EntityCollection(FloatsArchetype);
147 Вызывает UE::Mass::Executor::RunWithCollection(Pipeline, ProcessingContext, EntityCollection)
149 Возвращает true
```

<a id="sym-955784"></a>

## FMassMultiThreadingTest::GetProcessorName

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 23 · function

```
FName FMassMultiThreadingTest::GetProcessorName()
```

AST · строки 23–26

```
25 Возвращает T::StaticClass()->GetFName()
```

<a id="sym-955785"></a>

## FMassMultiThreadingTest::FMTTestBase::Update

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 37 · function

```
bool FMassMultiThreadingTest::FMTTestBase::Update()
```

AST · строки 37–56

```
40 Если (CompositeProcessor == nullptr)
42   Записывает в CompositeProcessor значение NewObject<UMassCompositeProcessor>()
43   Вызывает CompositeProcessor->SetGroupName(TEXT("Test"))
44   Вызывает CompositeProcessor->SetProcessors(MakeArrayView<UMassProcessor*>((UMassProcessor**)Processors.GetData(), Processors.Num()))
46   Объявляет — FMassProcessingContext Context(*EntityManager);
47   Записывает в FinishEvent значение UE::Mass::Executor::TriggerParallelTasks(*CompositeProcessor, MoveTemp(Context), []() {})
50 Если (FinishEvent->IsComplete())
53   Возвращает true
55 Возвращает false
```

<a id="sym-955786"></a>

## FMassMultiThreadingTest::FMTTestBase::Update::__anon16d153360102

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 47 · function

```
FMassMultiThreadingTest::FMTTestBase::Update::__anon16d153360102()
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Пустое тело функции.
```

<a id="sym-955787"></a>

## FMassMultiThreadingTest::FMTTrivial::SetUp

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 65 · function

```
bool FMassMultiThreadingTest::FMTTrivial::SetUp()
```

AST · строки 65–86

```
67 Если (!Super::SetUp())
69   Возвращает false
72 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, NumToCreate, Entities)
74 Вызывает Processors.Reset()
76 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
78 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
79 Записывает в Proc->ForEachEntityChunkExecutionFunction значение [this](FMassExecutionContext& Context) { NumProcessed += Context.GetNumEntities(); }
85 Возвращает true
```

<a id="sym-955788"></a>

## FMassMultiThreadingTest::FMTTrivial::SetUp::__anon16d153360202

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 80 · function

```
FMassMultiThreadingTest::FMTTrivial::SetUp::__anon16d153360202(FMassExecutionContext& Context)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Обновляет NumProcessed операцией += с Context.GetNumEntities()
```

<a id="sym-955789"></a>

## FMassMultiThreadingTest::FMTTrivial::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 88 · function

```
void FMassMultiThreadingTest::FMTTrivial::VerifyLatentResults()
```

Передаёт управление AITEST_EQUAL_LATENT с аргументами "Expected to process all the created entities.", NumToCreate, NumProcessed. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает AITEST_EQUAL_LATENT("Expected to process all the created entities.", NumToCreate, NumProcessed)
```

<a id="sym-955790"></a>

## FMassMultiThreadingTest::FMTBasic::SetUp

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 102 · function

```
bool FMassMultiThreadingTest::FMTBasic::SetUp()
```

AST · строки 102–157

```
104 Если (!Super::SetUp())
106   Возвращает false
109 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, NumToCreate, Entities)
111 Вызывает Processors.Reset()
113 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_C>(EntityManager));
114 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(GetProcessorName<UMassTestProcessor_B>())
115 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
116 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
117 Записывает в Proc->ForEachEntityChunkExecutionFunction значение [this](FMassExecutionContext& Context) { const TArrayView<FTestFragment_Int> IntsList = Context.GetMutableFragmentView<FTestFragment_Int>(); const TConstArrayView<FTestFragment_Float> FloatsList = Context.GetFragmentView<FTestFragment_Float>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { IntsList[i].Value = int(FloatsList[i].Value) + IntsList[i].Value; } }
128 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_B>(EntityManager));
129 Вызывает Proc->GetMutableExecutionOrder().ExecuteAfter.Add(GetProcessorName<UMassTestProcessor_A>())
130 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
131 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite)
132 Записывает в Proc->ForEachEntityChunkExecutionFunction значение [this](FMassExecutionContext& Context) { const TConstArrayView<FTestFragment_Int> IntsList = Context.GetFragmentView<FTestFragment_Int>(); const TArrayView<FTestFragment_Float> FloatsList = Context.GetMutableFragmentView<FTestFragment_Float>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { FloatsList[i].Value = float(IntsList[i].Value * IntsList[i].Value); } }
143 Объявляет — UMassTestProcessorBase* Proc = Processors.Add_GetRef(NewTestProcessor<UMassTestProcessor_A>(EntityManager));
144 Вызывает Proc->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
145 Записывает в Proc->ForEachEntityChunkExecutionFunction значение [this](FMassExecutionContext& Context) { int Index = 0; const TArrayView<FTestFragment_Int> IntsList = Context.GetMutableFragmentView<FTestFragment_Int>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { IntsList[i].Value = Index++; } }
156 Возвращает true
```

<a id="sym-955791"></a>

## FMassMultiThreadingTest::FMTBasic::SetUp::__anon16d153360302

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 118 · function

```
FMassMultiThreadingTest::FMTBasic::SetUp::__anon16d153360302(FMassExecutionContext& Context)
```

Лямбда AST · строки 118–125

```
117 Захват лямбды — [this]
119 Объявляет — const TArrayView<FTestFragment_Int> IntsList = Context.GetMutableFragmentView<FTestFragment_Int>();
120 Объявляет — const TConstArrayView<FTestFragment_Float> FloatsList = Context.GetFragmentView<FTestFragment_Float>();
121 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
123   Записывает в IntsList[i].Value значение int(FloatsList[i].Value) + IntsList[i].Value
```

<a id="sym-955792"></a>

## FMassMultiThreadingTest::FMTBasic::SetUp::__anon16d153360402

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 133 · function

```
FMassMultiThreadingTest::FMTBasic::SetUp::__anon16d153360402(FMassExecutionContext& Context)
```

Лямбда AST · строки 133–140

```
132 Захват лямбды — [this]
134 Объявляет — const TConstArrayView<FTestFragment_Int> IntsList = Context.GetFragmentView<FTestFragment_Int>();
135 Объявляет — const TArrayView<FTestFragment_Float> FloatsList = Context.GetMutableFragmentView<FTestFragment_Float>();
136 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
138   Записывает в FloatsList[i].Value значение float(IntsList[i].Value * IntsList[i].Value)
```

<a id="sym-955793"></a>

## FMassMultiThreadingTest::FMTBasic::SetUp::__anon16d153360502

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 146 · function

```
FMassMultiThreadingTest::FMTBasic::SetUp::__anon16d153360502(FMassExecutionContext& Context)
```

Лямбда AST · строки 146–153

```
145 Захват лямбды — [this]
147 Объявляет — int Index = 0;
148 Объявляет — const TArrayView<FTestFragment_Int> IntsList = Context.GetMutableFragmentView<FTestFragment_Int>();
149 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
151   Записывает в IntsList[i].Value значение Index++
```

<a id="sym-955794"></a>

## FMassMultiThreadingTest::FMTBasic::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassMultiThreadTest.cpp, строка 159 · function

```
void FMassMultiThreadingTest::FMTBasic::VerifyLatentResults()
```

AST · строки 159–166

```
161 Цикл — for (int i = 0; i < Entities.Num(); ++i)
163   Объявляет — FMassEntityView View(FloatsIntsArchetype, Entities[i]);
164   Вызывает AITEST_EQUAL_LATENT(TEXT("Should have predicted values"), View.GetFragmentData<FTestFragment_Int>().Value, i*i + i)
```

<a id="sym-955795"></a>

## UE::Mass::Test::Observers::__anonc3695b7b0102

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 23 · function

```
UE::Mass::Test::Observers::__anonc3695b7b0102(const FMassEntityHandle& A, const FMassEntityHandle& B)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — []
24 Возвращает A.Index < B.Index
```

<a id="sym-955796"></a>

## UE::Mass::Test::Observers::FTagBaseOperation::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 40 · function

```
bool UE::Mass::Test::Observers::FTagBaseOperation::PerformOperation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-955797"></a>

## UE::Mass::Test::Observers::FTagBaseOperation::SetUp

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 42 · function

```
bool UE::Mass::Test::Observers::FTagBaseOperation::SetUp()
```

AST · строки 42–62

```
44 Если (FEntityTestBase::SetUp())
46   Записывает в ObserverProcessor значение NewTestProcessor<UMassTestProcessorBase>(EntityManager)
47   Вызывает ObserverProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
48   Вызывает ObserverProcessor->EntityQuery.AddTagRequirement<FTagStruct>(EMassFragmentPresence::All)
49   Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [bCommandsFlushedPtr = &bCommandsFlushed, AffectedEntitiesPtr = &AffectedEntities](FMassExecutionContext& Context) { AffectedEntitiesPtr->Append(Context.GetEntities().GetData(), Context.GetEntities().Num()); Context.Defer().PushCommand<FMassDeferredSetCommand>([&bCommandsFlushedPtr](FMassEntityManager&) { // dummy command, here just to catch if commands issue by observers got executed at all *bCommandsFlushedPtr = true; }); }
59   Возвращает true
61 Возвращает false
```

<a id="sym-955798"></a>

## UE::Mass::Test::Observers::FTagBaseOperation::SetUp::__anonc3695b7b0202

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 50 · function

```
UE::Mass::Test::Observers::FTagBaseOperation::SetUp::__anonc3695b7b0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 50–57

```
49 Захват лямбды — [bCommandsFlushedPtr = &bCommandsFlushed, AffectedEntitiesPtr = &AffectedEntities]
51 Вызывает AffectedEntitiesPtr->Append(Context.GetEntities().GetData(), Context.GetEntities().Num())
52 Вызывает Context.Defer().PushCommand<FMassDeferredSetCommand>([&bCommandsFlushedPtr](FMassEntityManager&) { // dummy command, here just to catch if commands issue by observers got executed at all *bCommandsFlushedPtr = true; })
```

<a id="sym-955799"></a>

## UE::Mass::Test::Observers::FTagBaseOperation::SetUp::__anonc3695b7b0202::__anonc3695b7b0302

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 53 · function

```
UE::Mass::Test::Observers::FTagBaseOperation::SetUp::__anonc3695b7b0202::__anonc3695b7b0302(FMassEntityManager&)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [&bCommandsFlushedPtr]
55 Записывает в *bCommandsFlushedPtr значение true
```

<a id="sym-955800"></a>

## UE::Mass::Test::Observers::FTagBaseOperation::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 64 · function

```
bool UE::Mass::Test::Observers::FTagBaseOperation::InstantTest()
```

AST · строки 64–88

```
66 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
67 Вызывает ObserverManager.AddObserverInstance(FTagStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
69 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 3, EntitiesInt)
70 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, 3, EntitiesIntsFloat)
72 Если (PerformOperation())
74   Вызывает EntityManager->FlushCommands()
75   Вызывает AITEST_EQUAL(TEXT("The observer is expected to be run for predicted number of entities"), AffectedEntities.Num(), ExpectedEntities.Num())
76   Вызывает AITEST_TRUE(TEXT("The commands issued by the observer are flushed"), bCommandsFlushed)
78   Вызывает ExpectedEntities.Sort(EntityIndexSorted)
79   Вызывает AffectedEntities.Sort(EntityIndexSorted)
81   Цикл — for (int i = 0; i < ExpectedEntities.Num(); ++i)
83     Вызывает AITEST_EQUAL(TEXT("Expected and affected sets should be the same"), AffectedEntities[i], ExpectedEntities[i])
87 Возвращает true
```

<a id="sym-955801"></a>

## UE::Mass::Test::Observers::FSingleEntitySingleArchetypeAdd::FSingleEntitySingleArchetypeAdd

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 93 · function

```
UE::Mass::Test::Observers::FSingleEntitySingleArchetypeAdd::FSingleEntitySingleArchetypeAdd()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955802"></a>

## UE::Mass::Test::Observers::FSingleEntitySingleArchetypeAdd::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 94 · function

```
bool UE::Mass::Test::Observers::FSingleEntitySingleArchetypeAdd::PerformOperation()
```

AST · строки 94–99

```
96 Записывает в ExpectedEntities значение { EntitiesInt[1] }
97 Вызывает EntityManager->Defer().AddTag<FTagStruct>(EntitiesInt[1])
98 Возвращает true
```

<a id="sym-955803"></a>

## UE::Mass::Test::Observers::FSingleEntitySingleArchetypeRemove::FSingleEntitySingleArchetypeRemove

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 105 · function

```
UE::Mass::Test::Observers::FSingleEntitySingleArchetypeRemove::FSingleEntitySingleArchetypeRemove()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955804"></a>

## UE::Mass::Test::Observers::FSingleEntitySingleArchetypeRemove::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 106 · function

```
bool UE::Mass::Test::Observers::FSingleEntitySingleArchetypeRemove::PerformOperation()
```

AST · строки 106–116

```
108 Записывает в ExpectedEntities значение { EntitiesInt[1] }
110 Вызывает EntityManager->Defer().AddTag<FTagStruct>(EntitiesInt[1])
111 Вызывает EntityManager->FlushCommands()
113 Вызывает AITEST_EQUAL(TEXT("Tag addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
114 Вызывает EntityManager->Defer().RemoveTag<FTagStruct>(EntitiesInt[1])
115 Возвращает true
```

<a id="sym-955805"></a>

## UE::Mass::Test::Observers::FSingleEntitySingleArchetypeDestroy::FSingleEntitySingleArchetypeDestroy

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 122 · function

```
UE::Mass::Test::Observers::FSingleEntitySingleArchetypeDestroy::FSingleEntitySingleArchetypeDestroy()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955806"></a>

## UE::Mass::Test::Observers::FSingleEntitySingleArchetypeDestroy::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 123 · function

```
bool UE::Mass::Test::Observers::FSingleEntitySingleArchetypeDestroy::PerformOperation()
```

AST · строки 123–133

```
125 Записывает в ExpectedEntities значение { EntitiesInt[1] }
126 Вызывает EntityManager->Defer().AddTag<FTagStruct>(EntitiesInt[1])
127 Вызывает EntityManager->FlushCommands()
129 Вызывает AITEST_EQUAL(TEXT("FTagStruct addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
130 Вызывает EntityManager->Defer().DestroyEntity(EntitiesInt[1])
132 Возвращает true
```

<a id="sym-955807"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeAdd::FMultipleArchetypeAdd

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 139 · function

```
UE::Mass::Test::Observers::FMultipleArchetypeAdd::FMultipleArchetypeAdd()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955808"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeAdd::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 141 · function

```
bool UE::Mass::Test::Observers::FMultipleArchetypeAdd::PerformOperation()
```

AST · строки 141–149

```
143 Записывает в ExpectedEntities значение { EntitiesInt[0], EntitiesInt[2], EntitiesIntsFloat[1] }
144 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
146   Вызывает EntityManager->Defer().AddTag<FTagStruct>(ModifiedEntity)
148 Возвращает true
```

<a id="sym-955809"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeAdd_Sync::FMultipleArchetypeAdd_Sync

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 156 · function

```
UE::Mass::Test::Observers::FMultipleArchetypeAdd_Sync::FMultipleArchetypeAdd_Sync()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–156

```
156 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955810"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeAdd_Sync::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 158 · function

```
bool UE::Mass::Test::Observers::FMultipleArchetypeAdd_Sync::PerformOperation()
```

AST · строки 158–166

```
160 Записывает в ExpectedEntities значение { EntitiesInt[0], EntitiesInt[2], EntitiesIntsFloat[1] }
161 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
163   Вызывает EntityManager->AddTagToEntity(ModifiedEntity, FTagStruct::StaticStruct())
165 Возвращает true
```

<a id="sym-955811"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeRemove::FMultipleArchetypeRemove

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 172 · function

```
UE::Mass::Test::Observers::FMultipleArchetypeRemove::FMultipleArchetypeRemove()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955812"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeRemove::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 174 · function

```
bool UE::Mass::Test::Observers::FMultipleArchetypeRemove::PerformOperation()
```

AST · строки 174–190

```
176 Записывает в ExpectedEntities значение { EntitiesInt[0], EntitiesInt[2], EntitiesIntsFloat[1] }
177 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
179   Вызывает EntityManager->Defer().AddTag<FTagStruct>(ModifiedEntity)
181 Вызывает EntityManager->FlushCommands()
183 Вызывает AITEST_EQUAL(TEXT("FTagStruct addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
184 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
186   Вызывает EntityManager->Defer().RemoveTag<FTagStruct>(ModifiedEntity)
189 Возвращает true
```

<a id="sym-955813"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeRemove_Sync::FMultipleArchetypeRemove_Sync

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 196 · function

```
UE::Mass::Test::Observers::FMultipleArchetypeRemove_Sync::FMultipleArchetypeRemove_Sync()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955814"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeRemove_Sync::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 198 · function

```
bool UE::Mass::Test::Observers::FMultipleArchetypeRemove_Sync::PerformOperation()
```

AST · строки 198–214

```
200 Записывает в ExpectedEntities значение { EntitiesInt[0], EntitiesInt[2], EntitiesIntsFloat[1] }
201 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
203   Вызывает EntityManager->AddTagToEntity(ModifiedEntity, FTagStruct::StaticStruct())
207 Вызывает AITEST_EQUAL(TEXT("FTagStruct addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
208 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
210   Вызывает EntityManager->RemoveTagFromEntity(ModifiedEntity, FTagStruct::StaticStruct())
213 Возвращает true
```

<a id="sym-955815"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeDestroy::FMultipleArchetypeDestroy

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 220 · function

```
UE::Mass::Test::Observers::FMultipleArchetypeDestroy::FMultipleArchetypeDestroy()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–220

```
220 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955816"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeDestroy::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 222 · function

```
bool UE::Mass::Test::Observers::FMultipleArchetypeDestroy::PerformOperation()
```

AST · строки 222–237

```
224 Записывает в ExpectedEntities значение { EntitiesInt[0], EntitiesInt[2], EntitiesIntsFloat[1] }
225 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
227   Вызывает EntityManager->Defer().AddTag<FTagStruct>(ModifiedEntity)
229 Вызывает EntityManager->FlushCommands()
231 Вызывает AITEST_EQUAL(TEXT("Tag addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
232 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
234   Вызывает EntityManager->Defer().DestroyEntity(ModifiedEntity)
236 Возвращает true
```

<a id="sym-955817"></a>

## UE::Mass::Test::Observers::FForbidModifyOnDestroy::FForbidModifyOnDestroy

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 244 · function

```
UE::Mass::Test::Observers::FForbidModifyOnDestroy::FForbidModifyOnDestroy()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–244

```
244 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955818"></a>

## UE::Mass::Test::Observers::FForbidModifyOnDestroy::SetUp

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 246 · function

```
bool UE::Mass::Test::Observers::FForbidModifyOnDestroy::SetUp()
```

AST · строки 246–273

```
248 Если (Super::SetUp())
250   Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [bCommandsFlushedPtr = &bCommandsFlushed, AffectedEntitiesPtr = &AffectedEntities](FMassExecutionContext& Context) { AffectedEntitiesPtr->Append(Context.GetEntities().GetData(), Context.GetEntities().Num()); // try changing the input entities' composition. const bool bIsProcessing = Context.GetEntityManagerChecked().IsProcessing(); //for (int32 EntityIndex = 0; EntityIndex < Context.GetEntities().Num(); ++EntityIndex) for (const FMassEntityHandle EntityHandle : Context.GetEntities()) { //Context.Defer().AddTag<FTestTag_A>(EntityHandle); //Context.GetEntityManagerChecked().AddTagToEntity(EntityHandle, FTestTag_B::StaticStruct()); } Context.Defer().PushCommand<FMassDeferredSetCommand>([&bCommandsFlushedPtr](FMassEntityManager&) { // dummy command, here just to catch if commands issue by observers got executed at all *bCommandsFlushedPtr = true; }); }
270   Возвращает true
272 Возвращает false
```

<a id="sym-955819"></a>

## UE::Mass::Test::Observers::FForbidModifyOnDestroy::SetUp::__anonc3695b7b0402

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 251 · function

```
UE::Mass::Test::Observers::FForbidModifyOnDestroy::SetUp::__anonc3695b7b0402(FMassExecutionContext& Context)
```

Лямбда AST · строки 251–268

```
250 Захват лямбды — [bCommandsFlushedPtr = &bCommandsFlushed, AffectedEntitiesPtr = &AffectedEntities]
252 Вызывает AffectedEntitiesPtr->Append(Context.GetEntities().GetData(), Context.GetEntities().Num())
255 Объявляет — const bool bIsProcessing = Context.GetEntityManagerChecked().IsProcessing();
257 Перебор — for (const FMassEntityHandle EntityHandle : Context.GetEntities())
263 Вызывает Context.Defer().PushCommand<FMassDeferredSetCommand>([&bCommandsFlushedPtr](FMassEntityManager&) { // dummy command, here just to catch if commands issue by observers got executed at all *bCommandsFlushedPtr = true; })
```

<a id="sym-955820"></a>

## UE::Mass::Test::Observers::FForbidModifyOnDestroy::SetUp::__anonc3695b7b0402::__anonc3695b7b0502

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 264 · function

```
UE::Mass::Test::Observers::FForbidModifyOnDestroy::SetUp::__anonc3695b7b0402::__anonc3695b7b0502(FMassEntityManager&)
```

Лямбда AST · строки 264–267

```
263 Захват лямбды — [&bCommandsFlushedPtr]
266 Записывает в *bCommandsFlushedPtr значение true
```

<a id="sym-955821"></a>

## UE::Mass::Test::Observers::FForbidModifyOnDestroy::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 275 · function

```
bool UE::Mass::Test::Observers::FForbidModifyOnDestroy::PerformOperation()
```

AST · строки 275–291

```
277 Записывает в ExpectedEntities значение { EntitiesInt[0], EntitiesInt[2], EntitiesIntsFloat[1] }
278 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
280   Вызывает EntityManager->Defer().AddTag<FTagStruct>(ModifiedEntity)
282 Вызывает EntityManager->FlushCommands()
285 Вызывает AITEST_EQUAL(TEXT("Tag addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
286 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
288   Вызывает EntityManager->Defer().DestroyEntity(ModifiedEntity)
290 Возвращает true
```

<a id="sym-955822"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeSwap::FMultipleArchetypeSwap

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 297 · function

```
UE::Mass::Test::Observers::FMultipleArchetypeSwap::FMultipleArchetypeSwap()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 297–297

```
297 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955823"></a>

## UE::Mass::Test::Observers::FMultipleArchetypeSwap::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 299 · function

```
bool UE::Mass::Test::Observers::FMultipleArchetypeSwap::PerformOperation()
```

AST · строки 299–314

```
301 Записывает в ExpectedEntities значение { EntitiesIntsFloat[1], EntitiesInt[0], EntitiesInt[2] }
302 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
304   Вызывает EntityManager->Defer().AddTag<FTagStruct>(ModifiedEntity)
306 Вызывает EntityManager->FlushCommands()
308 Вызывает AITEST_EQUAL(TEXT("Tag addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
309 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
311   Вызывает EntityManager->Defer().SwapTags<FTagStruct, FTestTag_B>(ModifiedEntity)
313 Возвращает true
```

<a id="sym-955824"></a>

## UE::Mass::Test::Observers::FEntityCreation_Individuals::FEntityCreation_Individuals

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 320 · function

```
UE::Mass::Test::Observers::FEntityCreation_Individuals::FEntityCreation_Individuals()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–320

```
320 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955825"></a>

## UE::Mass::Test::Observers::FEntityCreation_Individuals::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 322 · function

```
bool UE::Mass::Test::Observers::FEntityCreation_Individuals::InstantTest()
```

AST · строки 322–343

```
324 Объявляет — constexpr int32 EntitiesToSpawnCount = 6;
326 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
327 Вызывает ObserverManager.AddObserverInstance(FTagStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
329 Объявляет — int32 ArrayMidPoint = 0;
331 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchCreateEntities(IntsArchetype, EntitiesToSpawnCount, EntitiesInt);
332 Записывает в ArrayMidPoint значение EntitiesInt.Num() / 2
334 Цикл — for (int32 Index = 0; Index < ArrayMidPoint; ++Index)
336   Вызывает EntityManager->AddTagToEntity(EntitiesInt[Index], FTagStruct::StaticStruct())
338 Вызывает AITEST_EQUAL(TEXT("The tag observer is not expected to run yet"), AffectedEntities.Num(), 0)
340 Вызывает AITEST_EQUAL(TEXT("The tag observer is expected to run just after FEntityCreationContext's destruction"), AffectedEntities.Num(), ArrayMidPoint)
342 Возвращает true
```

<a id="sym-955826"></a>

## UE::Mass::Test::Observers::FEntityCreation_Batched::FEntityCreation_Batched

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 349 · function

```
UE::Mass::Test::Observers::FEntityCreation_Batched::FEntityCreation_Batched()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–349

```
349 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955827"></a>

## UE::Mass::Test::Observers::FEntityCreation_Batched::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 351 · function

```
bool UE::Mass::Test::Observers::FEntityCreation_Batched::InstantTest()
```

AST · строки 351–372

```
353 Объявляет — constexpr int32 EntitiesToSpawnCount = 6;
355 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
356 Вызывает ObserverManager.AddObserverInstance(FTagStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
359 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchCreateEntities(IntsArchetype, EntitiesToSpawnCount, EntitiesInt);
361 Вызывает EntityManager->BatchChangeTagsForEntities(CreationContext->GetEntityCollections(*EntityManager.Get()), FMassTagBitSet(FTagStruct::StaticStruct()), FMassTagBitSet())
362 Вызывает AITEST_TRUE(TEXT("The tag observer is not expected to run yet"), AffectedEntities.Num() == 0)
363 Вызывает AITEST_FALSE(TEXT("CreationContext's entity collection should be invalidated at this moment"), CreationContext->DebugAreEntityCollectionsUpToDate())
365 Вызывает EntityManager->BatchChangeTagsForEntities(CreationContext->GetEntityCollections(*EntityManager.Get()), FMassTagBitSet(FTagStruct::StaticStruct()), FMassTagBitSet())
366 Вызывает AITEST_TRUE(TEXT("The tag observer is still not expected to run"), AffectedEntities.Num() == 0)
368 Вызывает AITEST_TRUE(TEXT("The tag observer is expected to run just after FEntityCreationContext's destruction"), AffectedEntities.Num() > 0)
369 Вызывает AITEST_EQUAL(TEXT("The tag observer is expected to process every entity just once"), AffectedEntities.Num(), EntitiesInt.Num())
371 Возвращает true
```

<a id="sym-955828"></a>

## UE::Mass::Test::Observers::FFragmentTestBase::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 394 · function

```
bool UE::Mass::Test::Observers::FFragmentTestBase::PerformOperation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 394–394

```
394 Возвращает false
```

<a id="sym-955829"></a>

## UE::Mass::Test::Observers::FFragmentTestBase::SetUp

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 396 · function

```
bool UE::Mass::Test::Observers::FFragmentTestBase::SetUp()
```

AST · строки 396–415

```
398 Если (FEntityTestBase::SetUp())
400   Записывает в ObserverProcessor значение NewTestProcessor<UMassTestProcessorBase>(EntityManager)
401   Вызывает ObserverProcessor->EntityQuery.AddRequirement(FFragmentStruct::StaticStruct(), EMassFragmentAccess::ReadWrite)
402   Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [bCommandsFlushedPtr = &bCommandsFlushed, AffectedEntitiesPtr = &AffectedEntities](FMassExecutionContext& Context) { AffectedEntitiesPtr->Append(Context.GetEntities().GetData(), Context.GetEntities().Num()); Context.Defer().PushCommand<FMassDeferredSetCommand>([&bCommandsFlushedPtr](FMassEntityManager&) { // dummy command, here just to catch if commands issue by observers got executed at all *bCommandsFlushedPtr = true; }); }
412   Возвращает true
414 Возвращает false
```

<a id="sym-955830"></a>

## UE::Mass::Test::Observers::FFragmentTestBase::SetUp::__anonc3695b7b0602

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 403 · function

```
UE::Mass::Test::Observers::FFragmentTestBase::SetUp::__anonc3695b7b0602(FMassExecutionContext& Context)
```

Лямбда AST · строки 403–410

```
402 Захват лямбды — [bCommandsFlushedPtr = &bCommandsFlushed, AffectedEntitiesPtr = &AffectedEntities]
404 Вызывает AffectedEntitiesPtr->Append(Context.GetEntities().GetData(), Context.GetEntities().Num())
405 Вызывает Context.Defer().PushCommand<FMassDeferredSetCommand>([&bCommandsFlushedPtr](FMassEntityManager&) { // dummy command, here just to catch if commands issue by observers got executed at all *bCommandsFlushedPtr = true; })
```

<a id="sym-955831"></a>

## UE::Mass::Test::Observers::FFragmentTestBase::SetUp::__anonc3695b7b0602::__anonc3695b7b0702

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 406 · function

```
UE::Mass::Test::Observers::FFragmentTestBase::SetUp::__anonc3695b7b0602::__anonc3695b7b0702(FMassEntityManager&)
```

Лямбда AST · строки 406–409

```
405 Захват лямбды — [&bCommandsFlushedPtr]
408 Записывает в *bCommandsFlushedPtr значение true
```

<a id="sym-955832"></a>

## UE::Mass::Test::Observers::FFragmentTestBase::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 417 · function

```
bool UE::Mass::Test::Observers::FFragmentTestBase::InstantTest()
```

AST · строки 417–441

```
419 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 3, EntitiesInt)
420 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, 3, EntitiesIntsFloat)
422 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
423 Вызывает ObserverManager.AddObserverInstance(FFragmentStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
425 Если (PerformOperation())
427   Вызывает EntityManager->FlushCommands()
428   Вызывает AITEST_EQUAL(TEXT("The fragment observer is expected to be run for predicted number of entities"), AffectedEntities.Num(), ExpectedEntities.Num())
429   Вызывает AITEST_TRUE(TEXT("The commands issued by the observer are flushed"), bCommandsFlushed)
431   Вызывает ExpectedEntities.Sort(EntityIndexSorted)
432   Вызывает AffectedEntities.Sort(EntityIndexSorted)
434   Цикл — for (int i = 0; i < ExpectedEntities.Num(); ++i)
436     Вызывает AITEST_EQUAL(TEXT("Expected and affected sets should be the same"), AffectedEntities[i], ExpectedEntities[i])
440 Возвращает true
```

<a id="sym-955833"></a>

## UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeAdd::FFragmentTest_SingleEntitySingleArchetypeAdd

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 446 · function

```
UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeAdd::FFragmentTest_SingleEntitySingleArchetypeAdd()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 446–446

```
446 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955834"></a>

## UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeAdd::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 447 · function

```
bool UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeAdd::PerformOperation()
```

AST · строки 447–452

```
449 Записывает в ExpectedEntities значение { EntitiesInt[1] }
450 Вызывает EntityManager->Defer().AddFragment<FFragmentStruct>(EntitiesInt[1])
451 Возвращает true
```

<a id="sym-955835"></a>

## UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeRemove::FFragmentTest_SingleEntitySingleArchetypeRemove

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 458 · function

```
UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeRemove::FFragmentTest_SingleEntitySingleArchetypeRemove()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 458–458

```
458 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955836"></a>

## UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeRemove::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 459 · function

```
bool UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeRemove::PerformOperation()
```

AST · строки 459–469

```
461 Записывает в ExpectedEntities значение { EntitiesInt[1] }
463 Вызывает EntityManager->Defer().AddFragment<FFragmentStruct>(EntitiesInt[1])
464 Вызывает EntityManager->FlushCommands()
466 Вызывает AITEST_EQUAL(TEXT("Fragment addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
467 Вызывает EntityManager->Defer().RemoveFragment<FFragmentStruct>(EntitiesInt[1])
468 Возвращает true
```

<a id="sym-955837"></a>

## UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeDestroy::FFragmentTest_SingleEntitySingleArchetypeDestroy

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 475 · function

```
UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeDestroy::FFragmentTest_SingleEntitySingleArchetypeDestroy()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 475–475

```
475 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955838"></a>

## UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeDestroy::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 476 · function

```
bool UE::Mass::Test::Observers::FFragmentTest_SingleEntitySingleArchetypeDestroy::PerformOperation()
```

AST · строки 476–485

```
478 Записывает в ExpectedEntities значение { EntitiesInt[1] }
479 Вызывает EntityManager->Defer().AddFragment<FFragmentStruct>(EntitiesInt[1])
480 Вызывает EntityManager->FlushCommands()
482 Вызывает AITEST_EQUAL(TEXT("Fragment addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
483 Вызывает EntityManager->Defer().DestroyEntity(EntitiesInt[1])
484 Возвращает true
```

<a id="sym-955839"></a>

## UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeAdd::FFragmentTest_MultipleArchetypeAdd

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 491 · function

```
UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeAdd::FFragmentTest_MultipleArchetypeAdd()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–491

```
491 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955840"></a>

## UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeAdd::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 493 · function

```
bool UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeAdd::PerformOperation()
```

AST · строки 493–506

```
495 Записывает в ExpectedEntities значение { EntitiesInt[0], EntitiesInt[2], EntitiesInt[1] }
496 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
498   Вызывает EntityManager->Defer().AddFragment<FFragmentStruct>(ModifiedEntity)
501 Перебор — for (const FMassEntityHandle& OtherEntity : EntitiesIntsFloat)
503   Вызывает EntityManager->Defer().AddFragment<FFragmentStruct>(OtherEntity)
505 Возвращает true
```

<a id="sym-955841"></a>

## UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeRemove::FFragmentTest_MultipleArchetypeRemove

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 512 · function

```
UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeRemove::FFragmentTest_MultipleArchetypeRemove()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 512–512

```
512 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955842"></a>

## UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeRemove::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 514 · function

```
bool UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeRemove::PerformOperation()
```

AST · строки 514–529

```
516 Записывает в ExpectedEntities значение { EntitiesInt[0], EntitiesInt[2], EntitiesIntsFloat[1] }
517 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
519   Вызывает EntityManager->Defer().AddFragment<FFragmentStruct>(ModifiedEntity)
521 Вызывает EntityManager->FlushCommands()
523 Вызывает AITEST_EQUAL(TEXT("Fragment addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
524 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
526   Вызывает EntityManager->Defer().RemoveFragment<FFragmentStruct>(ModifiedEntity)
528 Возвращает true
```

<a id="sym-955843"></a>

## UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeDestroy::FFragmentTest_MultipleArchetypeDestroy

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 535 · function

```
UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeDestroy::FFragmentTest_MultipleArchetypeDestroy()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Remove. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 535–535

```
535 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Remove
```

<a id="sym-955844"></a>

## UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeDestroy::PerformOperation

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 537 · function

```
bool UE::Mass::Test::Observers::FFragmentTest_MultipleArchetypeDestroy::PerformOperation()
```

AST · строки 537–552

```
539 Записывает в ExpectedEntities значение { EntitiesInt[0], EntitiesInt[2], EntitiesIntsFloat[1] }
540 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
542   Вызывает EntityManager->Defer().AddFragment<FFragmentStruct>(ModifiedEntity)
544 Вызывает EntityManager->FlushCommands()
546 Вызывает AITEST_EQUAL(TEXT("Fragment addition is not being observed and is not expected to produce results yet"), AffectedEntities.Num(), 0)
547 Перебор — for (const FMassEntityHandle& ModifiedEntity : ExpectedEntities)
549   Вызывает EntityManager->Defer().DestroyEntity(ModifiedEntity)
551 Возвращает true
```

<a id="sym-955845"></a>

## UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individual::FFragmentTest_EntityCreation_Individual

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 558 · function

```
UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individual::FFragmentTest_EntityCreation_Individual()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 558–558

```
558 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955846"></a>

## UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individual::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 560 · function

```
bool UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individual::InstantTest()
```

AST · строки 560–598

```
562 Объявляет — constexpr float TestValue = 123.456f;
563 Объявляет — float ValueOnNotification = 0.f;
565 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [&ValueOnNotification](FMassExecutionContext& Context) //-V1047 - This lambda is cleared before routine exit { const TConstArrayView<FFragmentStruct> Fragments = Context.GetFragmentView<FFragmentStruct>(); for (int32 EntityIndex = 0; EntityIndex < Context.GetNumEntities(); EntityIndex++) { ValueOnNotification = Fragments[EntityIndex].Value; }; }
574 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
575 Вызывает ObserverManager.AddObserverInstance(FFragmentStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
577 Объявляет — TArray<FInstancedStruct> FragmentInstanceList = { FInstancedStruct::Make(FFragmentStruct(TestValue)) };
581 Объявляет — const FMassEntityHandle Entity= EntityManager->ReserveEntity();
582 Вызывает EntityManager->BuildEntity(Entity, FragmentInstanceList)
583 Вызывает AITEST_EQUAL(TEXT("The fragment observer notified by BuildEntity is expected to be able to fetch the initial value"), ValueOnNotification, TestValue)
584 Вызывает EntityManager->DestroyEntity(Entity)
589 Записывает в ValueOnNotification значение 0.f
590 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(FragmentInstanceList);
591 Вызывает AITEST_EQUAL(TEXT("The fragment observer notified by CreateEntity is expected to be able to fetch the initial value"), ValueOnNotification, TestValue)
592 Вызывает EntityManager->DestroyEntity(Entity)
595 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение nullptr
597 Возвращает true
```

<a id="sym-955847"></a>

## UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individual::InstantTest::__anonc3695b7b0802

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 566 · function

```
UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individual::InstantTest::__anonc3695b7b0802(FMassExecutionContext& Context)
```

Лямбда AST · строки 566–572

```
565 Захват лямбды — [&ValueOnNotification]
567 Объявляет — const TConstArrayView<FFragmentStruct> Fragments = Context.GetFragmentView<FFragmentStruct>();
568 Цикл — for (int32 EntityIndex = 0; EntityIndex < Context.GetNumEntities(); EntityIndex++)
570   Записывает в ValueOnNotification значение Fragments[EntityIndex].Value
571 Операция — ;
```

<a id="sym-955848"></a>

## UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individuals::FFragmentTest_EntityCreation_Individuals

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 604 · function

```
UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individuals::FFragmentTest_EntityCreation_Individuals()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 604–604

```
604 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955849"></a>

## UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individuals::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 606 · function

```
bool UE::Mass::Test::Observers::FFragmentTest_EntityCreation_Individuals::InstantTest()
```

AST · строки 606–627

```
608 Объявляет — constexpr int32 EntitiesToSpawnCount = 6;
610 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
611 Вызывает ObserverManager.AddObserverInstance(FFragmentStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
613 Объявляет — int32 ArrayMidPoint = 0;
615 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchCreateEntities(IntsArchetype, EntitiesToSpawnCount, EntitiesInt);
616 Записывает в ArrayMidPoint значение EntitiesInt.Num() / 2
618 Цикл — for (int32 Index = 0; Index < ArrayMidPoint; ++Index)
620   Вызывает EntityManager->AddFragmentToEntity(EntitiesInt[Index], FFragmentStruct::StaticStruct())
622 Вызывает AITEST_EQUAL(TEXT("The fragment observer is not expected to run yet"), AffectedEntities.Num(), 0)
624 Вызывает AITEST_EQUAL(TEXT("The fragment observer is expected to run just after FEntityCreationContext's destruction"), AffectedEntities.Num(), ArrayMidPoint)
626 Возвращает true
```

<a id="sym-955850"></a>

## UE::Mass::Test::Observers::FObserverChangingComposition_Sync::FObserverChangingComposition_Sync

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 634 · function

```
UE::Mass::Test::Observers::FObserverChangingComposition_Sync::FObserverChangingComposition_Sync()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 634–637

```
636 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955851"></a>

## UE::Mass::Test::Observers::FObserverChangingComposition_Sync::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 639 · function

```
bool UE::Mass::Test::Observers::FObserverChangingComposition_Sync::InstantTest()
```

AST · строки 639–675

```
641 Объявляет — constexpr int32 EntitiesToSpawn = 3;
642 Объявляет — const FMassArchetypeHandle OriginalArchetype = FloatsArchetype;
644 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
645 Вызывает ObserverManager.AddObserverInstance(FFragmentStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
648 Вызывает MASS_SCOPED_ENSURE_TEST("Use asynchronous API instead", 1)
650 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [EntityManager = EntityManager](FMassExecutionContext& Context) { EntityManager->AddFragmentToEntity(Context.GetEntity(0), FTestFragment_Int::StaticStruct()); }
655 Вызывает EntityManager->BatchCreateEntities(OriginalArchetype, EntitiesToSpawn, EntitiesInt)
657 Вызывает AITEST_EQUAL("Number of entities in the original archetype, no moves expected", EntityManager->DebugGetArchetypeEntitiesCount(OriginalArchetype), EntitiesToSpawn)
660 Вызывает MASS_SCOPED_ENSURE_TEST("Use asynchronous API instead", 1)
662 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [EntityManager = EntityManager, OriginalArchetype](FMassExecutionContext& Context) { FMassArchetypeEntityCollection EntityCollection(OriginalArchetype, Context.GetEntities(), FMassArchetypeEntityCollection::NoDuplicates); EntityManager->BatchChangeFragmentCompositionForEntities(MakeArrayView(&EntityCollection, 1) , FMassFragmentBitSet(FTestFragment_Int::StaticStruct()), {}); }
669 Вызывает EntityManager->BatchCreateEntities(OriginalArchetype, EntitiesToSpawn, EntitiesInt)
671 Вызывает AITEST_EQUAL("Number of entities in the original archetype, no moves expected", EntityManager->DebugGetArchetypeEntitiesCount(OriginalArchetype), EntitiesToSpawn * 2)
674 Возвращает true
```

<a id="sym-955852"></a>

## UE::Mass::Test::Observers::FObserverChangingComposition_Sync::InstantTest::__anonc3695b7b0902

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 651 · function

```
UE::Mass::Test::Observers::FObserverChangingComposition_Sync::InstantTest::__anonc3695b7b0902(FMassExecutionContext& Context)
```

Лямбда AST · строки 651–653

```
650 Захват лямбды — [EntityManager = EntityManager]
652 Вызывает EntityManager->AddFragmentToEntity(Context.GetEntity(0), FTestFragment_Int::StaticStruct())
```

<a id="sym-955853"></a>

## UE::Mass::Test::Observers::FObserverChangingComposition_Sync::InstantTest::__anonc3695b7b0a02

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 663 · function

```
UE::Mass::Test::Observers::FObserverChangingComposition_Sync::InstantTest::__anonc3695b7b0a02(FMassExecutionContext& Context)
```

Лямбда AST · строки 663–667

```
662 Захват лямбды — [EntityManager = EntityManager, OriginalArchetype]
664 Объявляет — FMassArchetypeEntityCollection EntityCollection(OriginalArchetype, Context.GetEntities(), FMassArchetypeEntityCollection::NoDuplicates);
665 Вызывает EntityManager->BatchChangeFragmentCompositionForEntities(MakeArrayView(&EntityCollection, 1) , FMassFragmentBitSet(FTestFragment_Int::StaticStruct()), {})
```

<a id="sym-955854"></a>

## UE::Mass::Test::Observers::FObserverChangingComposition_Deferred::FObserverChangingComposition_Deferred

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 681 · function

```
UE::Mass::Test::Observers::FObserverChangingComposition_Deferred::FObserverChangingComposition_Deferred()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 681–684

```
683 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955855"></a>

## UE::Mass::Test::Observers::FObserverChangingComposition_Deferred::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 686 · function

```
bool UE::Mass::Test::Observers::FObserverChangingComposition_Deferred::InstantTest()
```

AST · строки 686–705

```
688 Объявляет — constexpr int32 EntitiesToSpawn = 3;
689 Объявляет — const FMassArchetypeHandle OriginalArchetype = FloatsArchetype;
691 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [](FMassExecutionContext& Context) { Context.Defer().PushCommand<FMassCommandAddFragments<FTestFragment_Int>>(Context.GetEntities()); }
696 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
697 Вызывает ObserverManager.AddObserverInstance(FFragmentStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
699 Вызывает EntityManager->BatchCreateEntities(OriginalArchetype, EntitiesToSpawn, EntitiesInt)
701 Вызывает AITEST_EQUAL("Number of entities in the original archetype", EntityManager->DebugGetArchetypeEntitiesCount(OriginalArchetype), 0)
702 Вызывает AITEST_EQUAL("Number of entities in the target archetype", EntityManager->DebugGetArchetypeEntitiesCount(FloatsIntsArchetype), EntitiesToSpawn)
704 Возвращает true
```

<a id="sym-955856"></a>

## UE::Mass::Test::Observers::FObserverChangingComposition_Deferred::InstantTest::__anonc3695b7b0b02

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 692 · function

```
UE::Mass::Test::Observers::FObserverChangingComposition_Deferred::InstantTest::__anonc3695b7b0b02(FMassExecutionContext& Context)
```

Лямбда AST · строки 692–694

```
691 Захват лямбды — []
693 Вызывает Context.Defer().PushCommand<FMassCommandAddFragments<FTestFragment_Int>>(Context.GetEntities())
```

<a id="sym-955857"></a>

## UE::Mass::Test::Observers::FModificationsWhileCreationContextActive::FModificationsWhileCreationContextActive

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 716 · function

```
UE::Mass::Test::Observers::FModificationsWhileCreationContextActive::FModificationsWhileCreationContextActive()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 716–716

```
716 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955858"></a>

## UE::Mass::Test::Observers::FModificationsWhileCreationContextActive::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 718 · function

```
bool UE::Mass::Test::Observers::FModificationsWhileCreationContextActive::InstantTest()
```

AST · строки 718–746

```
720 Объявляет — constexpr int32 EntitiesToSpawnInFirstBatch = 3;
721 Объявляет — constexpr int32 EntitiesToSpawnInSecondBatch = 5;
723 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, EntitiesToSpawnInFirstBatch, EntitiesInt)
724 Объявляет — FMassArchetypeEntityCollection InitialEntitiesCollection(IntsArchetype, EntitiesInt, FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates);
726 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
727 Вызывает ObserverManager.AddObserverInstance(FTagStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
730 Объявляет — TSharedRef<FMassObserverManager::FObserverLock> ObserversLock = EntityManager->GetOrMakeObserversLock();
732 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchCreateEntities(IntsArchetype, EntitiesToSpawnInSecondBatch, EntitiesInt);
733 Вызывает ensure(EntitiesInt.Num() == EntitiesToSpawnInFirstBatch + EntitiesToSpawnInSecondBatch)
737 Вызывает EntityManager->BatchChangeTagsForEntities(MakeArrayView(&InitialEntitiesCollection, 1) , FMassTagBitSet(FTagStruct::StaticStruct()), FMassTagBitSet())
740 Вызывает AITEST_TRUE(TEXT("The tag observer is not expected to run yet"), AffectedEntities.Num() == 0)
742 Вызывает AITEST_TRUE(TEXT("The tag observer is expected to run just after FEntityCreationContext's destruction"), AffectedEntities.Num() > 0)
743 Вызывает AITEST_EQUAL(TEXT("The tag observer is expected to process only the original entities, that had a tag added to them"), AffectedEntities.Num(), EntitiesToSpawnInFirstBatch)
745 Возвращает true
```

<a id="sym-955859"></a>

## UE::Mass::Test::Observers::FCreationOperationOrder::FCreationOperationOrder

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 754 · function

```
UE::Mass::Test::Observers::FCreationOperationOrder::FCreationOperationOrder()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 754–757

```
756 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955860"></a>

## UE::Mass::Test::Observers::FCreationOperationOrder::BuildScenario

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 759 · prototype

```
void UE::Mass::Test::Observers::FCreationOperationOrder::BuildScenario(TArray<FMassEntityHandle> & PreExistingEntities,TArray<FMassEntityHandle> & NewEntities)
```

Явное объявление · строки 759–759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-955861"></a>

## UE::Mass::Test::Observers::FCreationOperationOrder::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 761 · function

```
bool UE::Mass::Test::Observers::FCreationOperationOrder::InstantTest()
```

AST · строки 761–803

```
763 Объявляет — TArray<FMassEntityHandle> PreExistingEntities;
764 Объявляет — TArray<FMassEntityHandle> NewEntities;
766 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [Counter = &this->Counter](FMassExecutionContext& Context) { for (auto EntityId : Context.CreateEntityIterator()) { Context.GetMutableFragmentView<FFragmentStruct>()[EntityId].Value = static_cast<float>(++(*Counter)); } }
774 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 2, PreExistingEntities)
776 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
777 Вызывает ObserverManager.AddObserverInstance(FFragmentStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
779 Вызывает BuildScenario(PreExistingEntities, NewEntities)
783 Объявляет — float FirstBatchValues[] = { EntityManager->GetFragmentDataChecked<FTestFragment_Float>(NewEntities[0]).Value , EntityManager->GetFragmentDataChecked<FTestFragment_Float>(NewEntities[1]).Value };
787 Вызывает AITEST_TRUE("First batch's values match", (FirstBatchValues[0] == 1.f && FirstBatchValues[1] == 2.f) || (FirstBatchValues[1] == 1.f && FirstBatchValues[0] == 2.f))
789 Объявляет — float PreExistingEntitiesValues[] = { EntityManager->GetFragmentDataChecked<FTestFragment_Float>(PreExistingEntities[0]).Value , EntityManager->GetFragmentDataChecked<FTestFragment_Float>(PreExistingEntities[1]).Value };
793 Вызывает AITEST_EQUAL("First preexisting entity's value", PreExistingEntitiesValues[0], 3.f)
794 Вызывает AITEST_EQUAL("Second preexisting entity's value", PreExistingEntitiesValues[1], 6.f)
796 Объявляет — float SecondBatchBatchValues[] = { EntityManager->GetFragmentDataChecked<FTestFragment_Float>(NewEntities[2]).Value , EntityManager->GetFragmentDataChecked<FTestFragment_Float>(NewEntities[3]).Value };
800 Вызывает AITEST_TRUE("First batch's values match", (SecondBatchBatchValues[0] == 4.f && SecondBatchBatchValues[1] == 5.f) || (SecondBatchBatchValues[1] == 4.f && SecondBatchBatchValues[0] == 5.f))
802 Возвращает true
```

<a id="sym-955862"></a>

## UE::Mass::Test::Observers::FCreationOperationOrder::InstantTest::__anonc3695b7b0c02

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 767 · function

```
UE::Mass::Test::Observers::FCreationOperationOrder::InstantTest::__anonc3695b7b0c02(FMassExecutionContext& Context)
```

Лямбда AST · строки 767–772

```
766 Захват лямбды — [Counter = &this->Counter]
768 Перебор — for (auto EntityId : Context.CreateEntityIterator())
770   Записывает в Context.GetMutableFragmentView<FFragmentStruct>()[EntityId].Value значение static_cast<float>(++(*Counter))
```

<a id="sym-955863"></a>

## UE::Mass::Test::Observers::FCreationOperationOrder_Batch::BuildScenario

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 808 · function

```
void UE::Mass::Test::Observers::FCreationOperationOrder_Batch::BuildScenario(TArray<FMassEntityHandle> & PreExistingEntities,TArray<FMassEntityHandle> & NewEntities)
```

AST · строки 808–829

```
810 Объявляет — TSharedRef<FMassObserverManager::FObserverLock> ObserversLock = EntityManager->GetOrMakeObserversLock();
813 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchCreateEntities(FloatsArchetype, 1, NewEntities);
814 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, 1, NewEntities)
817 Объявляет — FMassArchetypeEntityCollection Collection(IntsArchetype, MakeArrayView(&PreExistingEntities[0], 1), FMassArchetypeEntityCollection::NoDuplicates);
818 Вызывает EntityManager->BatchChangeFragmentCompositionForEntities(MakeArrayView(&Collection, 1), FMassFragmentBitSet(FTestFragment_Float::StaticStruct()), {})
822 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchCreateEntities(FloatsArchetype, 1, NewEntities);
823 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, 1, NewEntities)
826 Объявляет — FMassArchetypeEntityCollection Collection(IntsArchetype, MakeArrayView(&PreExistingEntities[1], 1), FMassArchetypeEntityCollection::NoDuplicates);
827 Вызывает EntityManager->BatchChangeFragmentCompositionForEntities(MakeArrayView(&Collection, 1), FMassFragmentBitSet(FTestFragment_Float::StaticStruct()), {})
```

<a id="sym-955864"></a>

## UE::Mass::Test::Observers::FCreationOperationOrder_Individual::BuildScenario

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 835 · function

```
void UE::Mass::Test::Observers::FCreationOperationOrder_Individual::BuildScenario(TArray<FMassEntityHandle> & PreExistingEntities,TArray<FMassEntityHandle> & NewEntities)
```

AST · строки 835–852

```
837 Объявляет — TSharedRef<FMassObserverManager::FObserverLock> ObserversLock = EntityManager->GetOrMakeObserversLock();
840 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->GetOrMakeCreationContext();
841 Вызывает NewEntities.Add(EntityManager->CreateEntity(FloatsArchetype))
842 Вызывает NewEntities.Add(EntityManager->CreateEntity(FloatsArchetype))
844 Вызывает EntityManager->AddFragmentToEntity(PreExistingEntities[0], FTestFragment_Float::StaticStruct())
847 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->GetOrMakeCreationContext();
848 Вызывает NewEntities.Add(EntityManager->CreateEntity(FloatsArchetype))
849 Вызывает NewEntities.Add(EntityManager->CreateEntity(FloatsArchetype))
851 Вызывает EntityManager->AddFragmentToEntity(PreExistingEntities[1], FTestFragment_Float::StaticStruct())
```

<a id="sym-955865"></a>

## UE::Mass::Test::Observers::FCreatedEntitiesUnobservedCompositionChange::FCreatedEntitiesUnobservedCompositionChange

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 862 · function

```
UE::Mass::Test::Observers::FCreatedEntitiesUnobservedCompositionChange::FCreatedEntitiesUnobservedCompositionChange()
```

Выполняет присваивание OperationFlagsObserved из EMassObservedOperationFlags::Add. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 862–862

```
862 Записывает в OperationFlagsObserved значение EMassObservedOperationFlags::Add
```

<a id="sym-955866"></a>

## UE::Mass::Test::Observers::FCreatedEntitiesUnobservedCompositionChange::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 864 · function

```
bool UE::Mass::Test::Observers::FCreatedEntitiesUnobservedCompositionChange::InstantTest()
```

AST · строки 864–881

```
866 Объявляет — constexpr int32 EntitiesToSpawnCount = 6;
868 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
869 Вызывает ObserverManager.AddObserverInstance(FFragmentStruct::StaticStruct(), OperationFlagsObserved, ObserverProcessor)
871 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchCreateEntities(FloatsArchetype, EntitiesToSpawnCount, EntitiesFloats);
874 Вызывает EntityManager->BatchChangeTagsForEntities(CreationContext->GetEntityCollections(*EntityManager.Get()), FMassTagBitSet(FTestTag_A::StaticStruct()), FMassTagBitSet())
876 Вызывает AITEST_EQUAL(TEXT("The fragment observer is not expected to run yet"), AffectedEntities.Num(), 0)
878 Вызывает AITEST_EQUAL(TEXT("The fragment observer is expected to run just after FEntityCreationContext's destruction"), AffectedEntities.Num(), EntitiesToSpawnCount)
880 Возвращает true
```

<a id="sym-955867"></a>

## UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 893 · function

```
bool UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp()
```

AST · строки 893–939

```
895 Если (FEntityTestBase::SetUp() == false)
897   Возвращает false
900 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
902 Объявляет — auto CreateObserver = [this](const TFunction<void(FMassExecutionContext& Context)>& StoreResultFunction) { UMassTestProcessorBase* ObserverProcessor = NewTestProcessor<UMassTestProcessorBase>(EntityManager); ObserverProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly); ObserverProcessor->ForEachEntityChunkExecutionFunction = StoreResultFunction; return ObserverProcessor; };
910 Вызывает ObserverManager.AddObserverInstance(FTestTag_A::StaticStruct(), EMassObservedOperationFlags::Add , CreateObserver([this](FMassExecutionContext& Context) { bTagAdded = true; } ))
917 Вызывает ObserverManager.AddObserverInstance(FTestTag_A::StaticStruct(), EMassObservedOperationFlags::Remove , CreateObserver([this](FMassExecutionContext& Context) { bTagRemoved = true; } ))
924 Вызывает ObserverManager.AddObserverInstance(FTestFragment_Float::StaticStruct(), EMassObservedOperationFlags::Add , CreateObserver([this](FMassExecutionContext& Context) { bFloatAdded = true; } ))
931 Вызывает ObserverManager.AddObserverInstance(FTestFragment_Float::StaticStruct(), EMassObservedOperationFlags::Remove , CreateObserver([this](FMassExecutionContext& Context) { bFloatRemoved = true; } ))
938 Возвращает true
```

<a id="sym-955868"></a>

## UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b0d02

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 903 · function

```
UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b0d02(const TFunction<void(FMassExecutionContext& Context)>& StoreResultFunction)
```

Лямбда AST · строки 903–908

```
902 Захват лямбды — [this]
904 Объявляет — UMassTestProcessorBase* ObserverProcessor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
905 Вызывает ObserverProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
906 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение StoreResultFunction
907 Возвращает ObserverProcessor
```

<a id="sym-955869"></a>

## UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b0e02

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 912 · function

```
UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b0e02(FMassExecutionContext& Context)
```

Лямбда AST · строки 912–914

```
911 Захват лямбды — [this]
913 Записывает в bTagAdded значение true
```

<a id="sym-955870"></a>

## UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b0f02

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 919 · function

```
UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b0f02(FMassExecutionContext& Context)
```

Лямбда AST · строки 919–921

```
918 Захват лямбды — [this]
920 Записывает в bTagRemoved значение true
```

<a id="sym-955871"></a>

## UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b1002

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 926 · function

```
UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b1002(FMassExecutionContext& Context)
```

Лямбда AST · строки 926–928

```
925 Захват лямбды — [this]
927 Записывает в bFloatAdded значение true
```

<a id="sym-955872"></a>

## UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b1102

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 933 · function

```
UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::SetUp::__anonc3695b7b1102(FMassExecutionContext& Context)
```

Лямбда AST · строки 933–935

```
932 Захват лямбды — [this]
934 Записывает в bFloatRemoved значение true
```

<a id="sym-955873"></a>

## UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 941 · function

```
bool UE::Mass::Test::Observers::FMoveToAnotherArchetype_SingleEntity::InstantTest()
```

AST · строки 941–960

```
943 Объявляет — const FMassEntityHandle EntityHandle = EntityManager->CreateEntity(IntsArchetype);
946 Объявляет — const FMassArchetypeHandle TargetArchetypeHandle = EntityManager->CreateArchetype(IntsArchetype, { FTestTag_A::StaticStruct(), FTestFragment_Float::StaticStruct() });
948 Вызывает EntityManager->MoveEntityToAnotherArchetype(EntityHandle, TargetArchetypeHandle)
949 Вызывает AITEST_TRUE("Tag addition observer has been executed", bTagAdded)
950 Вызывает AITEST_TRUE("Fragment addition observer has been executed", bFloatAdded)
951 Вызывает AITEST_FALSE("(NOT) Tag removal observer has been executed", bTagRemoved)
952 Вызывает AITEST_FALSE("(NOT) Fragment addition observer has been executed", bFloatRemoved)
955 Вызывает EntityManager->MoveEntityToAnotherArchetype(EntityHandle, IntsArchetype)
956 Вызывает AITEST_TRUE("Tag removal observer has been executed", bTagRemoved)
957 Вызывает AITEST_TRUE("Fragment addition observer has been executed", bFloatRemoved)
959 Возвращает true
```

<a id="sym-955874"></a>

## UE::Mass::Test::Observers::FCompositeObserver_DeduplicationTwoTypes::SetUp

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1041 · function

```
bool UE::Mass::Test::Observers::FCompositeObserver_DeduplicationTwoTypes::SetUp()
```

AST · строки 1041–1054

```
1043 Если (!FEntityTestBase::SetUp())
1045   Возвращает false
1047 Записывает в ObserverProcessor значение NewTestProcessor<UMassTestProcessorBase>(EntityManager)
1049 Записывает в ObserverProcessor->ExecutionFunction значение [ExecuteCountPtr = &ExecuteCallCount](FMassEntityManager&, FMassExecutionContext&) { ++(*ExecuteCountPtr); }
1053 Возвращает true
```

<a id="sym-955875"></a>

## UE::Mass::Test::Observers::FCompositeObserver_DeduplicationTwoTypes::SetUp::__anonc3695b7b1202

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1050 · function

```
UE::Mass::Test::Observers::FCompositeObserver_DeduplicationTwoTypes::SetUp::__anonc3695b7b1202(FMassEntityManager&, FMassExecutionContext&)
```

Лямбда AST · строки 1050–1052

```
1049 Захват лямбды — [ExecuteCountPtr = &ExecuteCallCount]
1051 Операция — ++(*ExecuteCountPtr)
```

<a id="sym-955876"></a>

## UE::Mass::Test::Observers::FCompositeObserver_DeduplicationTwoTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1056 · function

```
bool UE::Mass::Test::Observers::FCompositeObserver_DeduplicationTwoTypes::InstantTest()
```

AST · строки 1056–1069

```
1058 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
1060 Вызывает ObserverManager.AddObserverInstance(FTestFragment_Float::StaticStruct(), EMassObservedOperationFlags::Add, ObserverProcessor)
1061 Вызывает ObserverManager.AddObserverInstance(FTestFragment_Int::StaticStruct(), EMassObservedOperationFlags::Add, ObserverProcessor)
1064 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(EmptyArchetype);
1065 Вызывает EntityManager->MoveEntityToAnotherArchetype(Entity, FloatsIntsArchetype)
1067 Вызывает AITEST_EQUAL(TEXT("Observer Execute should fire exactly once even though two observed types were added simultaneously"), ExecuteCallCount, 1)
1068 Возвращает true
```

<a id="sym-955877"></a>

## UE::Mass::Test::Observers::FCompositeObserver_PartialTypeMatch::SetUp

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1083 · function

```
bool UE::Mass::Test::Observers::FCompositeObserver_PartialTypeMatch::SetUp()
```

AST · строки 1083–1095

```
1085 Если (!FEntityTestBase::SetUp())
1087   Возвращает false
1089 Записывает в ObserverProcessor значение NewTestProcessor<UMassTestProcessorBase>(EntityManager)
1090 Записывает в ObserverProcessor->ExecutionFunction значение [ExecuteCountPtr = &ExecuteCallCount](FMassEntityManager&, FMassExecutionContext&) { ++(*ExecuteCountPtr); }
1094 Возвращает true
```

<a id="sym-955878"></a>

## UE::Mass::Test::Observers::FCompositeObserver_PartialTypeMatch::SetUp::__anonc3695b7b1302

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1091 · function

```
UE::Mass::Test::Observers::FCompositeObserver_PartialTypeMatch::SetUp::__anonc3695b7b1302(FMassEntityManager&, FMassExecutionContext&)
```

Лямбда AST · строки 1091–1093

```
1090 Захват лямбды — [ExecuteCountPtr = &ExecuteCallCount]
1092 Операция — ++(*ExecuteCountPtr)
```

<a id="sym-955879"></a>

## UE::Mass::Test::Observers::FCompositeObserver_PartialTypeMatch::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1097 · function

```
bool UE::Mass::Test::Observers::FCompositeObserver_PartialTypeMatch::InstantTest()
```

AST · строки 1097–1114

```
1099 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
1100 Вызывает ObserverManager.AddObserverInstance(FTestFragment_Float::StaticStruct(), EMassObservedOperationFlags::Add, ObserverProcessor)
1101 Вызывает ObserverManager.AddObserverInstance(FTestFragment_Int::StaticStruct(), EMassObservedOperationFlags::Add, ObserverProcessor)
1105 Объявляет — TArray<FMassEntityHandle> Entities;
1106 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 1, Entities)
1107 Вызывает AITEST_EQUAL(TEXT("Observer Execute should fire exactly once, for the initial type"), ExecuteCallCount, 1)
1108 Записывает в ExecuteCallCount значение 0
1110 Вызывает EntityManager->MoveEntityToAnotherArchetype(Entities[0], FloatsIntsArchetype)
1112 Вызывает AITEST_EQUAL(TEXT("Observer Execute should fire exactly once, for the single new type"), ExecuteCallCount, 1)
1113 Возвращает true
```

<a id="sym-955880"></a>

## UE::Mass::Test::Observers::FCompositeObserver_BaseApiAddObserver::SetUp

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1128 · function

```
bool UE::Mass::Test::Observers::FCompositeObserver_BaseApiAddObserver::SetUp()
```

AST · строки 1128–1138

```
1130 Если (!FEntityTestBase::SetUp())
1132   Возвращает false
1134 Записывает в CompositeProcessor значение NewTestProcessor<UMassTestCompositeObserverProcessor>(EntityManager)
1135 Вызывает CompositeProcessor->SetObservedTypesForTest({ FTestFragment_Float::StaticStruct(), FTestFragment_Int::StaticStruct() })
1136 Вызывает CompositeProcessor->SetObservedOperationsForTest(EMassObservedOperationFlags::Add)
1137 Возвращает true
```

<a id="sym-955881"></a>

## UE::Mass::Test::Observers::FCompositeObserver_BaseApiAddObserver::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1140 · function

```
bool UE::Mass::Test::Observers::FCompositeObserver_BaseApiAddObserver::InstantTest()
```

AST · строки 1140–1152

```
1142 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
1144 Вызывает ObserverManager.AddObserverInstance(CompositeProcessor)
1147 Объявляет — const FMassEntityHandle Entity = EntityManager->CreateEntity(EmptyArchetype);
1148 Вызывает EntityManager->MoveEntityToAnotherArchetype(Entity, FloatsIntsArchetype)
1150 Вызывает AITEST_EQUAL(TEXT("Composite observer registered via base API should execute exactly once"), CompositeProcessor->ExecuteCallCount, 1)
1151 Возвращает true
```

<a id="sym-955882"></a>

## UE::Mass::Test::Observers::FCompositeObserver_BaseApiRemoveObserver::SetUp

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1165 · function

```
bool UE::Mass::Test::Observers::FCompositeObserver_BaseApiRemoveObserver::SetUp()
```

AST · строки 1165–1175

```
1167 Если (!FEntityTestBase::SetUp())
1169   Возвращает false
1171 Записывает в CompositeProcessor значение NewTestProcessor<UMassTestCompositeObserverProcessor>(EntityManager)
1172 Вызывает CompositeProcessor->SetObservedTypesForTest({ FTestFragment_Float::StaticStruct(), FTestFragment_Int::StaticStruct() })
1173 Вызывает CompositeProcessor->SetObservedOperationsForTest(EMassObservedOperationFlags::Add)
1174 Возвращает true
```

<a id="sym-955883"></a>

## UE::Mass::Test::Observers::FCompositeObserver_BaseApiRemoveObserver::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1177 · function

```
bool UE::Mass::Test::Observers::FCompositeObserver_BaseApiRemoveObserver::InstantTest()
```

AST · строки 1177–1196

```
1179 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
1180 Вызывает ObserverManager.AddObserverInstance(CompositeProcessor)
1183 Объявляет — const FMassEntityHandle Entity1 = EntityManager->CreateEntity(EmptyArchetype);
1184 Вызывает EntityManager->MoveEntityToAnotherArchetype(Entity1, FloatsIntsArchetype)
1185 Вызывает AITEST_EQUAL(TEXT("Observer should fire once before removal"), CompositeProcessor->ExecuteCallCount, 1)
1188 Вызывает ObserverManager.RemoveObserverInstance(CompositeProcessor)
1191 Объявляет — const FMassEntityHandle Entity2 = EntityManager->CreateEntity(EmptyArchetype);
1192 Вызывает EntityManager->MoveEntityToAnotherArchetype(Entity2, FloatsIntsArchetype)
1193 Вызывает AITEST_EQUAL(TEXT("Observer should not fire after removal"), CompositeProcessor->ExecuteCallCount, 1)
1195 Возвращает true
```

<a id="sym-955884"></a>

## UE::Mass::Test::Observers::FCompositeObserver_GetObservedTypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1206 · function

```
bool UE::Mass::Test::Observers::FCompositeObserver_GetObservedTypes::InstantTest()
```

AST · строки 1206–1220

```
1208 Объявляет — UMassTestCompositeObserverProcessor* Proc = NewTestProcessor<UMassTestCompositeObserverProcessor>(EntityManager);
1210 Вызывает AITEST_EQUAL(TEXT("Freshly created composite observer should have no observed types"), Proc->GetObservedTypes().Num(), 0)
1212 Вызывает Proc->SetObservedTypesForTest({ FTestFragment_Float::StaticStruct(), FTestFragment_Int::StaticStruct(), FTestTag_A::StaticStruct() })
1214 Вызывает AITEST_EQUAL(TEXT("Composite observer should report 3 observed types"), Proc->GetObservedTypes().Num(), 3)
1215 Вызывает AITEST_TRUE(TEXT("First observed type should be Float"), Proc->GetObservedTypes()[0] == FTestFragment_Float::StaticStruct())
1216 Вызывает AITEST_TRUE(TEXT("Second observed type should be Int"), Proc->GetObservedTypes()[1] == FTestFragment_Int::StaticStruct())
1217 Вызывает AITEST_TRUE(TEXT("Third observed type should be Tag_A"), Proc->GetObservedTypes()[2] == FTestTag_A::StaticStruct())
1219 Возвращает true
```

<a id="sym-955885"></a>

## UE::Mass::Test::Observers::FBatchAddSharedFragment_ObserverFires::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1229 · function

```
bool UE::Mass::Test::Observers::FBatchAddSharedFragment_ObserverFires::InstantTest()
```

AST · строки 1229–1259

```
1231 Объявляет — TArray<FMassEntityHandle> AffectedEntities;
1232 Объявляет — UMassTestProcessorBase* ObserverProcessor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
1233 Вызывает ObserverProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
1234 Вызывает ObserverProcessor->EntityQuery.AddSharedRequirement<FTestSharedFragment_Int>(EMassFragmentAccess::ReadOnly)
1235 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [&AffectedEntities](FMassExecutionContext& Context) { AffectedEntities.Append(Context.GetEntities().GetData(), Context.GetEntities().Num()); }
1240 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
1241 Вызывает ObserverManager.AddObserverInstance(FTestSharedFragment_Int::StaticStruct(), EMassObservedOperationFlags::Add, ObserverProcessor)
1243 Объявляет — TArray<FMassEntityHandle> Entities;
1244 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 5, Entities)
1246 Объявляет — FTestSharedFragment_Int FragmentInstance;
1247 Записывает в FragmentInstance.Value значение 42
1248 Объявляет — const FSharedStruct SharedFragmentInstance = EntityManager->GetOrCreateSharedFragment(FragmentInstance);
1249 Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
1250 Вызывает SharedValues.Add(SharedFragmentInstance)
1252 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
1253 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager, Entities, FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates, EntityCollections)
1254 Вызывает EntityManager->BatchAddSharedFragmentsForEntities(EntityCollections, SharedValues)
1256 Вызывает AITEST_EQUAL(TEXT("Observer should fire for all entities that received the shared fragment"), AffectedEntities.Num(), Entities.Num())
1258 Возвращает true
```

<a id="sym-955886"></a>

## UE::Mass::Test::Observers::FBatchAddSharedFragment_ObserverFires::InstantTest::__anonc3695b7b1402

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1236 · function

```
UE::Mass::Test::Observers::FBatchAddSharedFragment_ObserverFires::InstantTest::__anonc3695b7b1402(FMassExecutionContext& Context)
```

Лямбда AST · строки 1236–1238

```
1235 Захват лямбды — [&AffectedEntities]
1237 Вызывает AffectedEntities.Append(Context.GetEntities().GetData(), Context.GetEntities().Num())
```

<a id="sym-955887"></a>

## UE::Mass::Test::Observers::FBatchAddConstSharedFragment_ObserverFires::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1268 · function

```
bool UE::Mass::Test::Observers::FBatchAddConstSharedFragment_ObserverFires::InstantTest()
```

AST · строки 1268–1298

```
1270 Объявляет — TArray<FMassEntityHandle> AffectedEntities;
1271 Объявляет — UMassTestProcessorBase* ObserverProcessor = NewTestProcessor<UMassTestProcessorBase>(EntityManager);
1272 Вызывает ObserverProcessor->EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
1273 Вызывает ObserverProcessor->EntityQuery.AddConstSharedRequirement<FTestConstSharedFragment_Int>()
1274 Записывает в ObserverProcessor->ForEachEntityChunkExecutionFunction значение [&AffectedEntities](FMassExecutionContext& Context) { AffectedEntities.Append(Context.GetEntities().GetData(), Context.GetEntities().Num()); }
1279 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
1280 Вызывает ObserverManager.AddObserverInstance(FTestConstSharedFragment_Int::StaticStruct(), EMassObservedOperationFlags::Add, ObserverProcessor)
1282 Объявляет — TArray<FMassEntityHandle> Entities;
1283 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 5, Entities)
1285 Объявляет — FTestConstSharedFragment_Int FragmentInstance;
1286 Записывает в FragmentInstance.Value значение 99
1287 Объявляет — const FConstSharedStruct ConstSharedFragmentInstance = EntityManager->GetOrCreateConstSharedFragment(FragmentInstance);
1288 Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
1289 Вызывает SharedValues.Add(ConstSharedFragmentInstance)
1291 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
1292 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager, Entities, FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates, EntityCollections)
1293 Вызывает EntityManager->BatchAddSharedFragmentsForEntities(EntityCollections, SharedValues)
1295 Вызывает AITEST_EQUAL(TEXT("Observer should fire for all entities that received the const shared fragment"), AffectedEntities.Num(), Entities.Num())
1297 Возвращает true
```

<a id="sym-955888"></a>

## UE::Mass::Test::Observers::FBatchAddConstSharedFragment_ObserverFires::InstantTest::__anonc3695b7b1502

Source/Developer/MassEntityTestSuite/Private/MassObserverTest.cpp, строка 1275 · function

```
UE::Mass::Test::Observers::FBatchAddConstSharedFragment_ObserverFires::InstantTest::__anonc3695b7b1502(FMassExecutionContext& Context)
```

Лямбда AST · строки 1275–1277

```
1274 Захват лямбды — [&AffectedEntities]
1276 Вызывает AffectedEntities.Append(Context.GetEntities().GetData(), Context.GetEntities().Num())
```

<a id="sym-955889"></a>

## FMassQueryTest::FQueryTest_ParallelForBasic::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassParallelQueryTest.cpp, строка 20 · function

```
bool FMassQueryTest::FQueryTest_ParallelForBasic::InstantTest()
```

AST · строки 20–54

```
22 Вызывает CA_ASSUME(EntityManager)
24 Объявляет — const int32 EntitiesPerChunk = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(FloatsArchetype).GetNumEntitiesPerChunk();
26 Объявляет — const int32 NumEntitiesToCreate = 32 * EntitiesPerChunk;
27 Объявляет — TArray<FMassEntityHandle> CreatedEntities;
28 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, NumEntitiesToCreate, CreatedEntities)
30 Объявляет — FMassEntityQuery Query(EntityManager);
31 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite)
33 Объявляет — std::atomic<int32> EntitiesProcessed = 0;
34 Объявляет — std::atomic<int32> ConcurrentAccess = 0;
35 Объявляет — FCriticalSection ParallelDetectionCS;
37 Объявляет — FMassExecutionContext Context = EntityManager->CreateExecutionContext(/*DeltaSeconds=*/0.f);
38 Вызывает Query.ParallelForEachEntityChunk(Context, [&ParallelDetectionCS, &EntitiesProcessed, &ConcurrentAccess](FMassExecutionContext& Context) { EntitiesProcessed += Context.GetNumEntities(); if (ParallelDetectionCS.TryLock() == false) { ++ConcurrentAccess; return; } FPlatformProcess::Sleep(0.01f); }, FMassEntityQuery::EParallelExecutionFlags::Force)
50 Вызывает AITEST_EQUAL("All created entites should have been processed at this point", EntitiesProcessed.load(), NumEntitiesToCreate)
51 Вызывает AITEST_TRUE("Some work is expected to be executed in parallel", ConcurrentAccess.load() > 0)
53 Возвращает true
```

<a id="sym-955890"></a>

## FMassQueryTest::FQueryTest_ParallelForBasic::InstantTest::__anon557fb2760102

Source/Developer/MassEntityTestSuite/Private/MassParallelQueryTest.cpp, строка 39 · function

```
FMassQueryTest::FQueryTest_ParallelForBasic::InstantTest::__anon557fb2760102(FMassExecutionContext& Context)
```

Лямбда AST · строки 39–48

```
38 Захват лямбды — [&ParallelDetectionCS, &EntitiesProcessed, &ConcurrentAccess]
40 Обновляет EntitiesProcessed операцией += с Context.GetNumEntities()
42 Если (ParallelDetectionCS.TryLock() == false)
44   Операция — ++ConcurrentAccess
45   Завершает вызов без значения
47 Вызывает FPlatformProcess::Sleep(0.01f)
```

<a id="sym-955891"></a>

## FMassQueryTest::FQueryTest_ParallelForCollection::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassParallelQueryTest.cpp, строка 60 · function

```
bool FMassQueryTest::FQueryTest_ParallelForCollection::InstantTest()
```

AST · строки 60–112

```
62 Вызывает CA_ASSUME(EntityManager)
64 Объявляет — const int32 NumEntitiesToCreate = 1000;
65 Объявляет — TArray<FMassEntityHandle> CreatedEntities;
66 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, NumEntitiesToCreate, CreatedEntities)
68 Объявляет — TArray<FMassEntityHandle> EntitiesToProcess;
69 Вызывает EntitiesToProcess.Reserve(NumEntitiesToCreate)
71 Объявляет — FRandomStream RandomStream(/*Seed=*/1);
72 Перебор — for (FMassEntityHandle& EntityHandle : CreatedEntities)
74   Если (RandomStream.FRand() < 0.5)
76     Вызывает EntitiesToProcess.Add(EntityHandle)
79 Вызывает ensure(EntitiesToProcess.Num() > 0)
80 Объявляет — const FMassArchetypeEntityCollection EntityCollection(FloatsArchetype, EntitiesToProcess, FMassArchetypeEntityCollection::NoDuplicates);
81 Объявляет — const int32 NumJobs = EntityCollection.GetRanges().Num();
83 Объявляет — FMassEntityQuery Query(EntityManager);
84 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite)
86 Объявляет — std::atomic<int32> EntitiesProcessed = 0;
87 Объявляет — std::atomic<int32> ConcurrentAccess = 0;
88 Объявляет — std::atomic<int32> JobsExecuted = 0;
89 Объявляет — FCriticalSection ParallelDetectionCS;
91 Объявляет — FMassExecutionContext Context = EntityManager->CreateExecutionContext(/*DeltaSeconds=*/0.f);
92 Вызывает Context.SetEntityCollection(EntityCollection)
94 Вызывает Query.ParallelForEachEntityChunk(Context, [&JobsExecuted, &ParallelDetectionCS, &EntitiesProcessed, &ConcurrentAccess](FMassExecutionContext& Context) { ++JobsExecuted; EntitiesProcessed += Context.GetNumEntities(); if (ParallelDetectionCS.TryLock() == false) { ++ConcurrentAccess; return; } FPlatformProcess::Sleep(0.01f); }, FMassEntityQuery::EParallelExecutionFlags::Force)
107 Вызывает AITEST_EQUAL("All entities passed for processing should have been counted", EntitiesProcessed.load(), EntitiesToProcess.Num())
108 Вызывает AITEST_EQUAL("The number of jobs should match expectations", NumJobs, JobsExecuted.load())
109 Вызывает AITEST_TRUE("Some work is expected to be executed in parallel", ConcurrentAccess.load() > 0)
111 Возвращает true
```

<a id="sym-955892"></a>

## FMassQueryTest::FQueryTest_ParallelForCollection::InstantTest::__anon557fb2760202

Source/Developer/MassEntityTestSuite/Private/MassParallelQueryTest.cpp, строка 95 · function

```
FMassQueryTest::FQueryTest_ParallelForCollection::InstantTest::__anon557fb2760202(FMassExecutionContext& Context)
```

Лямбда AST · строки 95–105

```
94 Захват лямбды — [&JobsExecuted, &ParallelDetectionCS, &EntitiesProcessed, &ConcurrentAccess]
96 Операция — ++JobsExecuted
97 Обновляет EntitiesProcessed операцией += с Context.GetNumEntities()
99 Если (ParallelDetectionCS.TryLock() == false)
101   Операция — ++ConcurrentAccess
102   Завершает вызов без значения
104 Вызывает FPlatformProcess::Sleep(0.01f)
```

<a id="sym-955893"></a>

## FMassQueryTest::FQueryTest_ParallelCommands::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassParallelQueryTest.cpp, строка 119 · function

```
bool FMassQueryTest::FQueryTest_ParallelCommands::InstantTest()
```

AST · строки 119–150

```
121 Вызывает CA_ASSUME(EntityManager)
123 Объявляет — const FMassArchetypeHandle TargetArchetype = EntityManager->CreateArchetype(FloatsArchetype, { FTestFragment_Tag::StaticStruct() });
125 Объявляет — const int32 EntitiesPerChunk = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(FloatsArchetype).GetNumEntitiesPerChunk();
127 Объявляет — const int32 NumEntitiesToCreate = 32 * EntitiesPerChunk;
128 Объявляет — TArray<FMassEntityHandle> CreatedEntities;
129 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, NumEntitiesToCreate, CreatedEntities)
131 Объявляет — FMassEntityQuery Query(EntityManager);
132 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite)
133 Вызывает Query.SetParallelCommandBufferEnabled(true)
135 Объявляет — const int32 OriginalEntityCount = EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype);
136 Вызывает AITEST_EQUAL("Target archetype should only contain freshly created entities", OriginalEntityCount, NumEntitiesToCreate)
138 Объявляет — FMassExecutionContext Context = EntityManager->CreateExecutionContext(/*DeltaSeconds=*/0.f);
139 Вызывает Query.ParallelForEachEntityChunk(Context, [](FMassExecutionContext& Context) { Context.Defer().PushCommand<FMassCommandAddTags<FTestFragment_Tag>>(Context.GetEntities()); }, FMassEntityQuery::EParallelExecutionFlags::Force)
144 Объявляет — const int32 OriginalArchetypeCountAfterMove = EntityManager->DebugGetArchetypeEntitiesCount(FloatsArchetype);
145 Вызывает AITEST_EQUAL("Target archetype should be empty after the move", OriginalArchetypeCountAfterMove, 0)
146 Объявляет — const int32 TargetArchetypeCountAfterMove = EntityManager->DebugGetArchetypeEntitiesCount(TargetArchetype);
147 Вызывает AITEST_EQUAL("All entities are expected to be moved over to the target archetype", OriginalEntityCount, TargetArchetypeCountAfterMove)
149 Возвращает true
```

<a id="sym-955894"></a>

## FMassQueryTest::FQueryTest_ParallelCommands::InstantTest::__anon557fb2760302

Source/Developer/MassEntityTestSuite/Private/MassParallelQueryTest.cpp, строка 140 · function

```
FMassQueryTest::FQueryTest_ParallelCommands::InstantTest::__anon557fb2760302(FMassExecutionContext& Context)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — []
141 Вызывает Context.Defer().PushCommand<FMassCommandAddTags<FTestFragment_Tag>>(Context.GetEntities())
```

<a id="sym-955895"></a>

## FProcessingPhasesTestBase::FProcessingPhasesTestBase

Source/Developer/MassEntityTestSuite/Private/MassProcessingPhasesTest.cpp, строка 18 · function

```
UE_DISABLE_OPTIMIZATION_SHIP FProcessingPhasesTestBase::FProcessingPhasesTestBase()
```

Выполняет присваивание bMakeWorldEntityManagersOwner из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в bMakeWorldEntityManagersOwner значение true
```

<a id="sym-955896"></a>

## FProcessingPhasesTestBase::SetUp

Source/Developer/MassEntityTestSuite/Private/MassProcessingPhasesTest.cpp, строка 23 · function

```
bool FProcessingPhasesTestBase::SetUp()
```

AST с фрагментами · строки 23–57

```
25 Если (Super::SetUp())
27   Записывает в PhaseManager значение MakeShareable(new UE::Mass::Testing::FMassTestProcessingPhaseManager())
29   Объявляет — FMassEntityManagerStorageInitParams InitializationParams;
30   Ветка препроцессора — #if WITH_MASS_CONCURRENT_RESERVE
32     Вызывает InitializationParams.Emplace<FMassEntityManager_InitParams_Concurrent>()
33     Ветка препроцессора — #else
34       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InitializationParams.Emplace<FMassEntityManager_InitParams_SingleThreaded>();
36       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
39   Вызывает EntityManager->Initialize(InitializationParams)
41   Если (PopulatePhasesConfig())
43     Записывает в TickIndex значение -1
45     Записывает в World значение FAITestHelpers::GetWorld()
46     Вызывает check(World)
48     Вызывает PhaseManager->Initialize(*World, PhasesConfig)
50     Вызывает PhaseManager->Start(EntityManager)
52     Возвращает true
56 Возвращает false
```

<a id="sym-955897"></a>

## FProcessingPhasesTestBase::Update

Source/Developer/MassEntityTestSuite/Private/MassProcessingPhasesTest.cpp, строка 59 · function

```
bool FProcessingPhasesTestBase::Update()
```

AST · строки 59–75

```
61 Если (CompletionEvent.IsValid())
63   Вызывает CompletionEvent->Wait()
66 Цикл — for (int PhaseIndex = 0; PhaseIndex < (int)EMassProcessingPhase::MAX; ++PhaseIndex)
68   Объявляет — const FGraphEventArray Prerequisites = { CompletionEvent };
69   Записывает в CompletionEvent значение TGraphTask<UE::Mass::Testing::FMassTestPhaseTickTask>::CreateTask(&Prerequisites) .ConstructAndDispatchWhenReady(PhaseManager.ToSharedRef(), EMassProcessingPhase(PhaseIndex), DeltaTime)
73 Операция — ++TickIndex
74 Возвращает false
```

<a id="sym-955898"></a>

## FProcessingPhasesTestBase::TearDown

Source/Developer/MassEntityTestSuite/Private/MassProcessingPhasesTest.cpp, строка 77 · function

```
void FProcessingPhasesTestBase::TearDown()
```

AST · строки 77–87

```
79 Если (CompletionEvent.IsValid())
81   Вызывает CompletionEvent->Wait()
84 Вызывает PhaseManager->Stop()
85 Записывает в PhaseManager значение nullptr
86 Вызывает Super::TearDown()
```

<a id="sym-955899"></a>

## FProcessingPhasesTestBase::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassProcessingPhasesTest.cpp, строка 89 · function

```
void FProcessingPhasesTestBase::VerifyLatentResults()
```

AST · строки 89–96

```
92 Если (CompletionEvent.IsValid())
94   Вызывает CompletionEvent->Wait()
```

<a id="sym-955900"></a>

## FMassProcessingPhasesTest::FTestSetupTest::SetUp

Source/Developer/MassEntityTestSuite/Private/MassProcessingPhasesTest.cpp, строка 110 · function

```
bool FMassProcessingPhasesTest::FTestSetupTest::SetUp()
```

AST · строки 110–118

```
112 Если (Super::SetUp())
114   Записывает в UMassTestStaticCounterProcessor::StaticCounter значение -1
115   Возвращает true
117 Возвращает false
```

<a id="sym-955901"></a>

## FMassProcessingPhasesTest::FTestSetupTest::PopulatePhasesConfig

Source/Developer/MassEntityTestSuite/Private/MassProcessingPhasesTest.cpp, строка 120 · function

```
bool FMassProcessingPhasesTest::FTestSetupTest::PopulatePhasesConfig()
```

AST · строки 120–124

```
122 Вызывает PhasesConfig[0].ProcessorCDOs.Add(GetMutableDefault<UMassTestStaticCounterProcessor>())
123 Возвращает true
```

<a id="sym-955902"></a>

## FMassProcessingPhasesTest::FTestSetupTest::Update

Source/Developer/MassEntityTestSuite/Private/MassProcessingPhasesTest.cpp, строка 126 · function

```
bool FMassProcessingPhasesTest::FTestSetupTest::Update()
```

AST · строки 126–130

```
128 Вызывает Super::Update()
129 Возвращает TickIndex >= 3
```

<a id="sym-955903"></a>

## FMassProcessingPhasesTest::FTestSetupTest::VerifyLatentResults

Source/Developer/MassEntityTestSuite/Private/MassProcessingPhasesTest.cpp, строка 132 · function

```
void FMassProcessingPhasesTest::FTestSetupTest::VerifyLatentResults()
```

AST · строки 132–136

```
134 Вызывает Super::VerifyLatentResults()
135 Вызывает AITEST_EQUAL_LATENT("Expecting the UMassTestStaticCounterProcessor getting ticked as many times as the test ticked", UMassTestStaticCounterProcessor::StaticCounter, TickIndex)
```

<a id="sym-955904"></a>

## FMassProcessorTest::SimpleProcessorRun

Source/Developer/MassEntityTestSuite/Private/MassProcessorTest.cpp, строка 18 · function

```
int32 FMassProcessorTest::SimpleProcessorRun(FMassEntityManager & EntityManager)
```

AST · строки 18–32

```
20 Объявляет — int32 EntityProcessedCount = 0;
21 Объявляет — TProcessor* Processor = NewObject<TProcessor>();
22 Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager.AsShared())
23 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [&EntityProcessedCount](FMassExecutionContext& Context) { EntityProcessedCount += Context.GetNumEntities(); }
28 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*DeltaSeconds=*/0.f);
29 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
31 Возвращает EntityProcessedCount
```

<a id="sym-955905"></a>

## FMassProcessorTest::SimpleProcessorRun::__anonea6e8f730102

Source/Developer/MassEntityTestSuite/Private/MassProcessorTest.cpp, строка 24 · function

```
FMassProcessorTest::SimpleProcessorRun::__anonea6e8f730102(FMassExecutionContext& Context)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [&EntityProcessedCount]
25 Обновляет EntityProcessedCount операцией += с Context.GetNumEntities()
```

<a id="sym-955906"></a>

## FMassProcessorTest::FProcessorTest_NoEntities::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassProcessorTest.cpp, строка 36 · function

```
bool FMassProcessorTest::FProcessorTest_NoEntities::InstantTest()
```

AST · строки 36–44

```
38 Вызывает CA_ASSUME(EntityManager)
40 Объявляет — int32 EntityProcessedCount = SimpleProcessorRun<UMassTestProcessor_Floats>(*EntityManager);
41 Вызывает AITEST_EQUAL("No entities have been created yet so the processor shouldn't do any work.", EntityProcessedCount, 0)
43 Возвращает true
```

<a id="sym-955907"></a>

## FMassProcessorTest::FProcessorTest_NoMatchingEntities::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassProcessorTest.cpp, строка 51 · function

```
bool FMassProcessorTest::FProcessorTest_NoMatchingEntities::InstantTest()
```

AST · строки 51–61

```
53 Вызывает CA_ASSUME(EntityManager)
55 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
56 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 100, EntitiesCreated)
57 Объявляет — int32 EntityProcessedCount = SimpleProcessorRun<UMassTestProcessor_Floats>(*EntityManager);
58 Вызывает AITEST_EQUAL("No matching entities have been created yet so the processor shouldn't do any work.", EntityProcessedCount, 0)
60 Возвращает true
```

<a id="sym-955908"></a>

## FMassProcessorTest::FProcessorTest_OneMatchingArchetype::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassProcessorTest.cpp, строка 67 · function

```
bool FMassProcessorTest::FProcessorTest_OneMatchingArchetype::InstantTest()
```

AST · строки 67–78

```
69 Вызывает CA_ASSUME(EntityManager)
71 Объявляет — const int32 EntitiesToCreate = 100;
72 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
73 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, EntitiesToCreate, EntitiesCreated)
74 Объявляет — int32 EntityProcessedCount = SimpleProcessorRun<UMassTestProcessor_Floats>(*EntityManager);
75 Вызывает AITEST_EQUAL("No matching entities have been created yet so the processor shouldn't do any work.", EntityProcessedCount, EntitiesToCreate)
77 Возвращает true
```

<a id="sym-955909"></a>

## FMassProcessorTest::FProcessorTest_MultipleMatchingArchetype::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassProcessorTest.cpp, строка 85 · function

```
bool FMassProcessorTest::FProcessorTest_MultipleMatchingArchetype::InstantTest()
```

AST · строки 85–99

```
87 Вызывает CA_ASSUME(EntityManager)
89 Объявляет — const int32 EntitiesToCreate = 100;
90 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
91 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, EntitiesToCreate, EntitiesCreated)
92 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, EntitiesToCreate, EntitiesCreated)
93 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, EntitiesToCreate, EntitiesCreated)
95 Объявляет — int32 EntityProcessedCount = SimpleProcessorRun<UMassTestProcessor_Floats>(*EntityManager);
96 Вызывает AITEST_EQUAL("Two of given three archetypes should match.", EntityProcessedCount, EntitiesToCreate * 2)
98 Возвращает true
```

<a id="sym-955910"></a>

## FMassProcessorTest::FProcessorTest_Requirements::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassProcessorTest.cpp, строка 106 · function

```
bool FMassProcessorTest::FProcessorTest_Requirements::InstantTest()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–111

```
110 Возвращает true
```

<a id="sym-955911"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMassPerfTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-955912"></a>

## UMassTestProcessorAutoExecuteQueryComparison::ConfigureQueries

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 21 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UMassTestProcessorAutoExecuteQueryComparison::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 21–28

```
23 Вызывает EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
24 Вызывает EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
25 Вызывает EntityQuery.AddRequirement<FTestFragment_Bool>(EMassFragmentAccess::ReadOnly)
26 Вызывает EntityQuery.AddRequirement<FTestFragment_Large>(EMassFragmentAccess::ReadOnly)
27 Вызывает EntityQuery.AddRequirement<FTestFragment_Array>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-955913"></a>

## UMassTestProcessorAutoExecuteQueryComparison::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 30 · function

```
void UMassTestProcessorAutoExecuteQueryComparison::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 30–80

```
32 Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { const TConstArrayView<FTestFragment_Float> TestFloat = Context.GetFragmentView<FTestFragment_Float>(); const TArrayView<FTestFragment_Int> TestInt = Context.GetMutableFragmentView<FTestFragment_Int>(); const TConstArrayView<FTestFragment_Bool> TestBool = Context.GetFragmentView<FTestFragment_Bool>(); const TConstArrayView<FTestFragment_Large> TestLarge = Context.GetFragmentView<FTestFragment_Large>(); const TConstArrayView<FTestFragment_Array> TestArray = Context.GetFragmentView<FTestFragment_Array>(); for (uint32 EntityIndex : Context.CreateEntityIterator()) { int32& TestIntVal = TestInt[EntityIndex].Value; if (TestFloat[EntityIndex].Value > 0.0f) { ++TestIntVal; } else { --TestIntVal; } if (TestBool[EntityIndex].bValue) { ++TestIntVal; } else { --TestIntVal; } if (TestLarge[EntityIndex].Value[0] > 0) { ++TestIntVal; } else { --TestIntVal; } if (TestArray[EntityIndex].Value.Num() > 0) { ++TestIntVal; } else { --TestIntVal; } } })
```

<a id="sym-955914"></a>

## UMassTestProcessorAutoExecuteQueryComparison::Execute::__anonb01725980102

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 33 · function

```
UMassTestProcessorAutoExecuteQueryComparison::Execute::__anonb01725980102(FMassExecutionContext& Context)
```

Лямбда AST · строки 33–79

```
32 Захват лямбды — []
34 Объявляет — const TConstArrayView<FTestFragment_Float> TestFloat = Context.GetFragmentView<FTestFragment_Float>();
35 Объявляет — const TArrayView<FTestFragment_Int> TestInt = Context.GetMutableFragmentView<FTestFragment_Int>();
36 Объявляет — const TConstArrayView<FTestFragment_Bool> TestBool = Context.GetFragmentView<FTestFragment_Bool>();
37 Объявляет — const TConstArrayView<FTestFragment_Large> TestLarge = Context.GetFragmentView<FTestFragment_Large>();
38 Объявляет — const TConstArrayView<FTestFragment_Array> TestArray = Context.GetFragmentView<FTestFragment_Array>();
40 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
42   Объявляет — int32& TestIntVal = TestInt[EntityIndex].Value;
43   Если (TestFloat[EntityIndex].Value > 0.0f)
45     Операция — ++TestIntVal
47   Иначе
49     Операция — --TestIntVal
52   Если (TestBool[EntityIndex].bValue)
54     Операция — ++TestIntVal
56   Иначе
58     Операция — --TestIntVal
61   Если (TestLarge[EntityIndex].Value[0] > 0)
63     Операция — ++TestIntVal
65   Иначе
67     Операция — --TestIntVal
70   Если (TestArray[EntityIndex].Value.Num() > 0)
72     Операция — ++TestIntVal
74   Иначе
76     Операция — --TestIntVal
```

<a id="sym-955915"></a>

## UMassTestProcessorAutoExecuteQueryComparison_Parallel::ConfigureQueries

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 82 · function

```
void UMassTestProcessorAutoExecuteQueryComparison_Parallel::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 82–89

```
84 Вызывает EntityQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly)
85 Вызывает EntityQuery.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite)
86 Вызывает EntityQuery.AddRequirement<FTestFragment_Bool>(EMassFragmentAccess::ReadOnly)
87 Вызывает EntityQuery.AddRequirement<FTestFragment_Large>(EMassFragmentAccess::ReadOnly)
88 Вызывает EntityQuery.AddRequirement<FTestFragment_Array>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-955916"></a>

## UMassTestProcessorAutoExecuteQueryComparison_Parallel::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 91 · function

```
void UMassTestProcessorAutoExecuteQueryComparison_Parallel::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 91–141

```
93 Вызывает EntityQuery.ParallelForEachEntityChunk(Context, [](FMassExecutionContext& Context) { const TConstArrayView<FTestFragment_Float> TestFloat = Context.GetFragmentView<FTestFragment_Float>(); const TArrayView<FTestFragment_Int> TestInt = Context.GetMutableFragmentView<FTestFragment_Int>(); const TConstArrayView<FTestFragment_Bool> TestBool = Context.GetFragmentView<FTestFragment_Bool>(); const TConstArrayView<FTestFragment_Large> TestLarge = Context.GetFragmentView<FTestFragment_Large>(); const TConstArrayView<FTestFragment_Array> TestArray = Context.GetFragmentView<FTestFragment_Array>(); for (uint32 EntityIndex : Context.CreateEntityIterator()) { int32& TestIntVal = TestInt[EntityIndex].Value; if (TestFloat[EntityIndex].Value > 0.0f) { ++TestIntVal; } else { --TestIntVal; } if (TestBool[EntityIndex].bValue) { ++TestIntVal; } else { --TestIntVal; } if (TestLarge[EntityIndex].Value[0] > 0) { ++TestIntVal; } else { --TestIntVal; } if (TestArray[EntityIndex].Value.Num() > 0) { ++TestIntVal; } else { --TestIntVal; } } })
```

<a id="sym-955917"></a>

## UMassTestProcessorAutoExecuteQueryComparison_Parallel::Execute::__anonb01725980202

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 94 · function

```
UMassTestProcessorAutoExecuteQueryComparison_Parallel::Execute::__anonb01725980202(FMassExecutionContext& Context)
```

Лямбда AST · строки 94–140

```
93 Захват лямбды — []
95 Объявляет — const TConstArrayView<FTestFragment_Float> TestFloat = Context.GetFragmentView<FTestFragment_Float>();
96 Объявляет — const TArrayView<FTestFragment_Int> TestInt = Context.GetMutableFragmentView<FTestFragment_Int>();
97 Объявляет — const TConstArrayView<FTestFragment_Bool> TestBool = Context.GetFragmentView<FTestFragment_Bool>();
98 Объявляет — const TConstArrayView<FTestFragment_Large> TestLarge = Context.GetFragmentView<FTestFragment_Large>();
99 Объявляет — const TConstArrayView<FTestFragment_Array> TestArray = Context.GetFragmentView<FTestFragment_Array>();
101 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
103   Объявляет — int32& TestIntVal = TestInt[EntityIndex].Value;
104   Если (TestFloat[EntityIndex].Value > 0.0f)
106     Операция — ++TestIntVal
108   Иначе
110     Операция — --TestIntVal
113   Если (TestBool[EntityIndex].bValue)
115     Операция — ++TestIntVal
117   Иначе
119     Операция — --TestIntVal
122   Если (TestLarge[EntityIndex].Value[0] > 0)
124     Операция — ++TestIntVal
126   Иначе
128     Операция — --TestIntVal
131   Если (TestArray[EntityIndex].Value.Num() > 0)
133     Операция — ++TestIntVal
135   Иначе
137     Операция — --TestIntVal
```

<a id="sym-955918"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTestSetup::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 157 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTestSetup::Execute(FMassExecutionContext & Context)
```

AST · строки 157–172

```
159 Вызывает ForEachEntityChunk(Context, Accessors, [](FMassExecutionContext& Context, auto& Data) { UMassTestWorldSubsystem& TestSubSys = Data.template Get<UMassTestWorldSubsystem>(); for (uint32 EntityIndex : Context.CreateEntityIterator()) { Data.template Get<FTestFragment_Int>()[EntityIndex].Value = 0; Data.template Get<FTestFragment_Float>()[EntityIndex].Value = FMath::FRandRange(-1.0f, 1.0f); Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue = FMath::RandBool(); Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] = FMath::RandBool() ? 1 : 0; Data.template Get<FTestFragment_Array>()[EntityIndex].Value.SetNum(FMath::RandBool() ? 1 : 0); TestSubSys.Write(0); } })
```

<a id="sym-955919"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTestSetup::Execute::__anonb01725980302

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 160 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTestSetup::Execute::__anonb01725980302(FMassExecutionContext& Context, auto& Data)
```

Лямбда AST · строки 160–171

```
159 Захват лямбды — []
161 Объявляет — UMassTestWorldSubsystem& TestSubSys = Data.template Get<UMassTestWorldSubsystem>();
162 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
164   Записывает в Data.template Get<FTestFragment_Int>()[EntityIndex].Value значение 0
165   Записывает в Data.template Get<FTestFragment_Float>()[EntityIndex].Value значение FMath::FRandRange(-1.0f, 1.0f)
166   Записывает в Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue значение FMath::RandBool()
167   Записывает в Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] значение FMath::RandBool() ? 1 : 0
168   Вызывает Data.template Get<FTestFragment_Array>()[EntityIndex].Value.SetNum(FMath::RandBool() ? 1 : 0)
169   Вызывает TestSubSys.Write(0)
```

<a id="sym-955920"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTestReset::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 181 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTestReset::Execute(FMassExecutionContext & Context)
```

AST · строки 181–190

```
183 Вызывает ParallelForEachEntityChunk(Context, Accessors, [](FMassExecutionContext& Context, auto& Data) { for (uint32 EntityIndex : Context.CreateEntityIterator()) { Data.template Get<FTestFragment_Int>()[EntityIndex].Value = 0; } })
```

<a id="sym-955921"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTestReset::Execute::__anonb01725980402

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 184 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTestReset::Execute::__anonb01725980402(FMassExecutionContext& Context, auto& Data)
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — []
185 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
187   Записывает в Data.template Get<FTestFragment_Int>()[EntityIndex].Value значение 0
```

<a id="sym-955922"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTestValidate::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 201 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTestValidate::Execute(FMassExecutionContext & Context)
```

AST · строки 201–212

```
203 Вызывает ParallelForEachEntityChunk(Context, Accessors, [&Sum = Sum](FMassExecutionContext& Context, auto& Data) { int64 ChunkSum = 0; for (uint32 EntityIndex : Context.CreateEntityIterator()) { ChunkSum += Data.template Get<FTestFragment_Int>()[EntityIndex].Value; } Sum += ChunkSum; })
```

<a id="sym-955923"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTestValidate::Execute::__anonb01725980502

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 204 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTestValidate::Execute::__anonb01725980502(FMassExecutionContext& Context, auto& Data)
```

Лямбда AST · строки 204–211

```
203 Захват лямбды — [&Sum = Sum]
205 Объявляет — int64 ChunkSum = 0;
206 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
208   Обновляет ChunkSum операцией += с Data.template Get<FTestFragment_Int>()[EntityIndex].Value
210 Обновляет Sum операцией += с ChunkSum
```

<a id="sym-955924"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 225 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTest::Execute(FMassExecutionContext & Context)
```

AST · строки 225–270

```
227 Вызывает ForEachEntityChunk(Context, Accessors, [](FMassExecutionContext& Context, auto& Data) { for (uint32 EntityIndex : Context.CreateEntityIterator()) { int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value; if (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0) { ++TestInt; } else { --TestInt; } } })
```

<a id="sym-955925"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest::Execute::__anonb01725980602

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 228 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTest::Execute::__anonb01725980602(FMassExecutionContext& Context, auto& Data)
```

Лямбда AST · строки 228–269

```
227 Захват лямбды — []
229 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
231   Объявляет — int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value;
233   Если (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f)
235     Операция — ++TestInt
237   Иначе
239     Операция — --TestInt
242   Если (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue)
244     Операция — ++TestInt
246   Иначе
248     Операция — --TestInt
251   Если (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0)
253     Операция — ++TestInt
255   Иначе
257     Операция — --TestInt
260   Если (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0)
262     Операция — ++TestInt
264   Иначе
266     Операция — --TestInt
```

<a id="sym-955926"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Parallel::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 283 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Parallel::Execute(FMassExecutionContext & Context)
```

AST · строки 283–328

```
285 Вызывает ParallelForEachEntityChunk(Context, Accessors, [](FMassExecutionContext& Context, auto& Data) { for (uint32 EntityIndex : Context.CreateEntityIterator()) { int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value; if (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0) { ++TestInt; } else { --TestInt; } } })
```

<a id="sym-955927"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Parallel::Execute::__anonb01725980702

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 286 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Parallel::Execute::__anonb01725980702(FMassExecutionContext& Context, auto& Data)
```

Лямбда AST · строки 286–327

```
285 Захват лямбды — []
287 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
289   Объявляет — int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value;
291   Если (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f)
293     Операция — ++TestInt
295   Иначе
297     Операция — --TestInt
300   Если (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue)
302     Операция — ++TestInt
304   Иначе
306     Операция — --TestInt
309   Если (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0)
311     Операция — ++TestInt
313   Иначе
315     Операция — --TestInt
318   Если (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0)
320     Операция — ++TestInt
322   Иначе
324     Операция — --TestInt
```

<a id="sym-955928"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_ByEntity::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 341 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_ByEntity::Execute(FMassExecutionContext & Context)
```

AST · строки 341–383

```
343 Вызывает ForEachEntity(Context, Accessors, [](FMassExecutionContext& Context, auto& Data, uint32 EntityIndex) { int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value; if (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0) { ++TestInt; } else { --TestInt; } })
```

<a id="sym-955929"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_ByEntity::Execute::__anonb01725980802

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 344 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_ByEntity::Execute::__anonb01725980802(FMassExecutionContext& Context, auto& Data, uint32 EntityIndex)
```

Лямбда AST · строки 344–382

```
343 Захват лямбды — []
345 Объявляет — int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value;
347 Если (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f)
349   Операция — ++TestInt
351 Иначе
353   Операция — --TestInt
356 Если (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue)
358   Операция — ++TestInt
360 Иначе
362   Операция — --TestInt
365 Если (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0)
367   Операция — ++TestInt
369 Иначе
371   Операция — --TestInt
374 Если (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0)
376   Операция — ++TestInt
378 Иначе
380   Операция — --TestInt
```

<a id="sym-955930"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_ByEntity_Parallel::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 396 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_ByEntity_Parallel::Execute(FMassExecutionContext & Context)
```

AST · строки 396–438

```
398 Вызывает ParallelForEachEntity(Context, Accessors, [](FMassExecutionContext& Context, auto& Data, uint32 EntityIndex) { int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value; if (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0) { ++TestInt; } else { --TestInt; } if (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0) { ++TestInt; } else { --TestInt; } })
```

<a id="sym-955931"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_ByEntity_Parallel::Execute::__anonb01725980902

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 399 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_ByEntity_Parallel::Execute::__anonb01725980902(FMassExecutionContext& Context, auto& Data, uint32 EntityIndex)
```

Лямбда AST · строки 399–437

```
398 Захват лямбды — []
400 Объявляет — int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value;
402 Если (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f)
404   Операция — ++TestInt
406 Иначе
408   Операция — --TestInt
411 Если (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue)
413   Операция — ++TestInt
415 Иначе
417   Операция — --TestInt
420 Если (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0)
422   Операция — ++TestInt
424 Иначе
426   Операция — --TestInt
429 Если (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0)
431   Операция — ++TestInt
433 Иначе
435   Операция — --TestInt
```

<a id="sym-955932"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_AnyTag::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 449 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_AnyTag::Execute(FMassExecutionContext & Context)
```

AST · строки 449–455

```
451 Вызывает ForEachEntity(Context, Accessors, [this](FMassExecutionContext& Context, auto& Data, uint32 EntityIndex) { ++EntityCount; })
```

<a id="sym-955933"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_AnyTag::Execute::__anonb01725980a02

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 452 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_AnyTag::Execute::__anonb01725980a02(FMassExecutionContext& Context, auto& Data, uint32 EntityIndex)
```

Лямбда AST · строки 452–454

```
451 Захват лямбды — [this]
453 Операция — ++EntityCount
```

<a id="sym-955934"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_NeedTagA::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 467 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_NeedTagA::Execute(FMassExecutionContext & Context)
```

AST · строки 467–473

```
469 Вызывает ForEachEntity(Context, Accessors, [this](FMassExecutionContext& Context, auto& Data, uint32 EntityIndex) { ++EntityCount; })
```

<a id="sym-955935"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_NeedTagA::Execute::__anonb01725980b02

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 470 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_NeedTagA::Execute::__anonb01725980b02(FMassExecutionContext& Context, auto& Data, uint32 EntityIndex)
```

Лямбда AST · строки 470–472

```
469 Захват лямбды — [this]
471 Операция — ++EntityCount
```

<a id="sym-955936"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_BlockTagB::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 485 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_BlockTagB::Execute(FMassExecutionContext & Context)
```

AST · строки 485–491

```
487 Вызывает ForEachEntity(Context, Accessors, [this](FMassExecutionContext& Context, auto& Data, uint32 EntityIndex) { ++EntityCount; })
```

<a id="sym-955937"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_BlockTagB::Execute::__anonb01725980c02

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 488 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_BlockTagB::Execute::__anonb01725980c02(FMassExecutionContext& Context, auto& Data, uint32 EntityIndex)
```

Лямбда AST · строки 488–490

```
487 Захват лямбды — [this]
489 Операция — ++EntityCount
```

<a id="sym-955938"></a>

## FMassQueryExecutorTest::FQueryExecutor_IteratorConsistency::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 496 · function

```
bool FMassQueryExecutorTest::FQueryExecutor_IteratorConsistency::InstantTest()
```

AST · строки 496–569

```
498 Вызывает CA_ASSUME(EntityManager)
500 Объявляет — const int32 EntityCountNoTag = 7;
501 Объявляет — const int32 EntityCountA = 9;
502 Объявляет — const int32 EntityCountB = 13;
503 Объявляет — const int32 EntityCountAB = 17;
505 Объявляет — TArray<FMassEntityHandle> Entities;
506 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, {}, EntityCountNoTag, Entities)
508 Вызывает Entities.Reset()
509 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, {}, EntityCountA, Entities)
510 Перебор — for (FMassEntityHandle& Entity : Entities)
512   Вызывает EntityManager->AddTagToEntity(Entity, FTestTag_A::StaticStruct())
515 Вызывает Entities.Reset()
516 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, {}, EntityCountB, Entities)
517 Перебор — for (FMassEntityHandle& Entity : Entities)
519   Вызывает EntityManager->AddTagToEntity(Entity, FTestTag_B::StaticStruct())
522 Вызывает Entities.Reset()
523 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, {}, EntityCountAB, Entities)
524 Перебор — for (FMassEntityHandle& Entity : Entities)
526   Вызывает EntityManager->AddTagToEntity(Entity, FTestTag_A::StaticStruct())
527   Вызывает EntityManager->AddTagToEntity(Entity, FTestTag_B::StaticStruct())
530 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_AnyTag = NewObject<UMassTestProcessorAutoExecuteQuery>();
531 Вызывает CA_ASSUME(Processor_AnyTag)
532 Объявляет — TSharedPtr<FTestQueryExecutor_AnyTag> TestQuery_AnyTag = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_AnyTag>(Processor_AnyTag->EntityQuery, Processor_AnyTag);
533 Вызывает Processor_AnyTag->SetAutoExecuteQuery(TestQuery_AnyTag)
534 Вызывает Processor_AnyTag->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
536 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_TagA = NewObject<UMassTestProcessorAutoExecuteQuery>();
537 Вызывает CA_ASSUME(Processor_TagA)
538 Объявляет — TSharedPtr<FTestQueryExecutor_NeedTagA> TestQuery_TagA = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_NeedTagA>(Processor_TagA->EntityQuery, Processor_TagA);
539 Вызывает Processor_TagA->SetAutoExecuteQuery(TestQuery_TagA)
540 Вызывает Processor_TagA->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
542 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_TagB = NewObject<UMassTestProcessorAutoExecuteQuery>();
543 Вызывает CA_ASSUME(Processor_TagB)
544 Объявляет — TSharedPtr<FTestQueryExecutor_BlockTagB> TestQuery_TagB = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_BlockTagB>(Processor_TagB->EntityQuery, Processor_TagB);
545 Вызывает Processor_TagB->SetAutoExecuteQuery(TestQuery_TagB)
546 Вызывает Processor_TagB->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
548 Объявляет — TArray<TObjectPtr<UMassProcessor>> Processors;
549 Вызывает Processors.Add(Processor_AnyTag)
550 Вызывает Processors.Add(Processor_TagA)
551 Вызывает Processors.Add(Processor_TagB)
553 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*DeltaSeconds=*/0.f);
555 Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext)
557 Объявляет — const int32 AnyCount = TestQuery_AnyTag->EntityCount;
558 Объявляет — const int32 ExpectedAnyCount = EntityCountNoTag + EntityCountA + EntityCountB + EntityCountAB;
559 Объявляет — const int32 ACount = TestQuery_TagA->EntityCount;
560 Объявляет — const int32 ExpectedACount = EntityCountA + EntityCountAB;
561 Объявляет — const int32 BCount = TestQuery_TagB->EntityCount;
562 Объявляет — const int32 ExpectedBCount = EntityCountNoTag + EntityCountA;
564 Вызывает AITEST_EQUAL(TEXT("Any Tag Entities Processed"), AnyCount, ExpectedAnyCount)
565 Вызывает AITEST_EQUAL(TEXT("Require TagA Entities Processed"), ACount, ExpectedACount)
566 Вызывает AITEST_EQUAL(TEXT("Blocked TagB Entities Processed"), BCount, ExpectedBCount)
568 Возвращает true
```

<a id="sym-955939"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Float::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 580 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Float::Execute(FMassExecutionContext & Context)
```

AST · строки 580–596

```
582 Вызывает ParallelForEachEntityChunk(Context, Accessors, [](FMassExecutionContext& Context, auto& Data) { for (uint32 EntityIndex : Context.CreateEntityIterator()) { if (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f) { ++Data.template Get<FTestFragment_Int>()[EntityIndex].Value; } else { --Data.template Get<FTestFragment_Int>()[EntityIndex].Value; } } })
```

<a id="sym-955940"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Float::Execute::__anonb01725980d02

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 583 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Float::Execute::__anonb01725980d02(FMassExecutionContext& Context, auto& Data)
```

Лямбда AST · строки 583–595

```
582 Захват лямбды — []
584 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
586   Если (Data.template Get<FTestFragment_Float>()[EntityIndex].Value > 0.0f)
588     Операция — ++Data.template Get<FTestFragment_Int>()[EntityIndex].Value
590   Иначе
592     Операция — --Data.template Get<FTestFragment_Int>()[EntityIndex].Value
```

<a id="sym-955941"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Bool::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 606 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Bool::Execute(FMassExecutionContext & Context)
```

AST · строки 606–622

```
608 Вызывает ParallelForEachEntityChunk(Context, Accessors, [](FMassExecutionContext& Context, auto& Data) { for (uint32 EntityIndex : Context.CreateEntityIterator()) { if (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue) { ++Data.template Get<FTestFragment_Int>()[EntityIndex].Value; } else { --Data.template Get<FTestFragment_Int>()[EntityIndex].Value; } } })
```

<a id="sym-955942"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Bool::Execute::__anonb01725980e02

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 609 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Bool::Execute::__anonb01725980e02(FMassExecutionContext& Context, auto& Data)
```

Лямбда AST · строки 609–621

```
608 Захват лямбды — []
610 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
612   Если (Data.template Get<FTestFragment_Bool>()[EntityIndex].bValue)
614     Операция — ++Data.template Get<FTestFragment_Int>()[EntityIndex].Value
616   Иначе
618     Операция — --Data.template Get<FTestFragment_Int>()[EntityIndex].Value
```

<a id="sym-955943"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Large::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 632 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Large::Execute(FMassExecutionContext & Context)
```

AST · строки 632–650

```
634 Вызывает ParallelForEachEntityChunk(Context, Accessors, [](FMassExecutionContext& Context, auto& Data) { for (uint32 EntityIndex : Context.CreateEntityIterator()) { int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value; if (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0) { ++Data.template Get<FTestFragment_Int>()[EntityIndex].Value; } else { --Data.template Get<FTestFragment_Int>()[EntityIndex].Value; } } })
```

<a id="sym-955944"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Large::Execute::__anonb01725980f02

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 635 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Large::Execute::__anonb01725980f02(FMassExecutionContext& Context, auto& Data)
```

Лямбда AST · строки 635–649

```
634 Захват лямбды — []
636 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
638   Объявляет — int32& TestInt = Data.template Get<FTestFragment_Int>()[EntityIndex].Value;
640   Если (Data.template Get<FTestFragment_Large>()[EntityIndex].Value[0] > 0)
642     Операция — ++Data.template Get<FTestFragment_Int>()[EntityIndex].Value
644   Иначе
646     Операция — --Data.template Get<FTestFragment_Int>()[EntityIndex].Value
```

<a id="sym-955945"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Array::Execute

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 660 · function

```
void FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Array::Execute(FMassExecutionContext & Context)
```

AST · строки 660–676

```
662 Вызывает ParallelForEachEntityChunk(Context, Accessors, [](FMassExecutionContext& Context, auto& Data) { for (uint32 EntityIndex : Context.CreateEntityIterator()) { if (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0) { ++Data.template Get<FTestFragment_Int>()[EntityIndex].Value; } else { --Data.template Get<FTestFragment_Int>()[EntityIndex].Value; } } })
```

<a id="sym-955946"></a>

## FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Array::Execute::__anonb01725981002

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 663 · function

```
FMassQueryExecutorTest::FTestQueryExecutor_LoadTest_Array::Execute::__anonb01725981002(FMassExecutionContext& Context, auto& Data)
```

Лямбда AST · строки 663–675

```
662 Захват лямбды — []
664 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
666   Если (Data.template Get<FTestFragment_Array>()[EntityIndex].Value.Num() > 0)
668     Операция — ++Data.template Get<FTestFragment_Int>()[EntityIndex].Value
670   Иначе
672     Операция — --Data.template Get<FTestFragment_Int>()[EntityIndex].Value
```

<a id="sym-955947"></a>

## FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 681 · function

```
bool FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest()
```

AST · строки 681–921

```
683 Вызывает CA_ASSUME(EntityManager)
685 Объявляет — constexpr uint32 NumTags = 5;
686 Объявляет — const UScriptStruct* Tags[NumTags] = { FTestFragment_Tag::StaticStruct(), FTestTag_A::StaticStruct(), FTestTag_B::StaticStruct(), FTestTag_C::StaticStruct(), FTestTag_D::StaticStruct(), };
694 Объявляет — TArray<UScriptStruct*> Fragments;
696 Вызывает Fragments.Add(FTestFragment_Float::StaticStruct())
697 Вызывает Fragments.Add(FTestFragment_Int::StaticStruct())
698 Вызывает Fragments.Add(FTestFragment_Bool::StaticStruct())
699 Вызывает Fragments.Add(FTestFragment_Large::StaticStruct())
700 Вызывает Fragments.Add(FTestFragment_Array::StaticStruct())
702 Объявляет — FMassArchetypeHandle LoadTestArchetype = EntityManager->CreateArchetype(Fragments);
704 Объявляет — TArray<FMassEntityHandle> Entities;
706 Объявляет — auto CreateEntities = [&](uint32 EntityCount) { EntityManager->BatchDestroyEntities(Entities); Entities.Reset(EntityCount); EntityManager->BatchCreateEntities(LoadTestArchetype, {}, EntityCount, Entities); int32 TagMask = 0; for (FMassEntityHandle& Entity : Entities) { // maximize entity fragmentation to test worst-case scenario for (int32 BitIndex = 0; BitIndex < NumTags; ++BitIndex) { if ((TagMask & (1 << BitIndex)) != 0) { EntityManager->AddTagToEntity(Entity, Tags[BitIndex]); } } if (++TagMask >= (1 << NumTags)) { TagMask = 0; } } };
732 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_LoadTest_Parallel = NewObject<UMassTestProcessorAutoExecuteQuery>();
733 Вызывает CA_ASSUME(Processor_LoadTest_Parallel)
734 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTest_Parallel> TestQuery_LoadTest_Parallel = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTest_Parallel>(Processor_LoadTest_Parallel->EntityQuery, Processor_LoadTest_Parallel);
735 Вызывает Processor_LoadTest_Parallel->SetAutoExecuteQuery(TestQuery_LoadTest_Parallel)
736 Вызывает Processor_LoadTest_Parallel->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
738 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_LoadTest_ByEntity_Parallel = NewObject<UMassTestProcessorAutoExecuteQuery>();
739 Вызывает CA_ASSUME(Processor_LoadTest_ByEntity_Parallel)
740 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTest_ByEntity_Parallel> TestQuery_LoadTest_ByEntity_Parallel = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTest_ByEntity_Parallel>(Processor_LoadTest_ByEntity_Parallel->EntityQuery, Processor_LoadTest_ByEntity_Parallel);
741 Вызывает Processor_LoadTest_ByEntity_Parallel->SetAutoExecuteQuery(TestQuery_LoadTest_ByEntity_Parallel)
742 Вызывает Processor_LoadTest_ByEntity_Parallel->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
744 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_LoadTest = NewObject<UMassTestProcessorAutoExecuteQuery>();
745 Вызывает CA_ASSUME(Processor_LoadTest)
746 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTest> TestQuery_LoadTest = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTest>(Processor_LoadTest->EntityQuery, Processor_LoadTest);
747 Вызывает Processor_LoadTest->SetAutoExecuteQuery(TestQuery_LoadTest)
748 Вызывает Processor_LoadTest->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
750 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_LoadTest_ByEntity = NewObject<UMassTestProcessorAutoExecuteQuery>();
751 Вызывает CA_ASSUME(Processor_LoadTest_ByEntity)
752 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTest_ByEntity> TestQuery_LoadTest_ByEntity = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTest_ByEntity>(Processor_LoadTest_ByEntity->EntityQuery, Processor_LoadTest_ByEntity);
753 Вызывает Processor_LoadTest_ByEntity->SetAutoExecuteQuery(TestQuery_LoadTest_ByEntity)
754 Вызывает Processor_LoadTest_ByEntity->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
756 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_Setup = NewObject<UMassTestProcessorAutoExecuteQuery>();
757 Вызывает CA_ASSUME(Processor_Setup)
758 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTestSetup> TestQuery_Setup = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTestSetup>(Processor_Setup->EntityQuery, Processor_Setup);
759 Вызывает Processor_Setup->SetAutoExecuteQuery(TestQuery_Setup)
760 Вызывает Processor_Setup->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
762 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_Reset = NewObject<UMassTestProcessorAutoExecuteQuery>();
763 Вызывает CA_ASSUME(Processor_Reset)
764 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTestReset> TestQuery_Reset = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTestReset>(Processor_Reset->EntityQuery, Processor_Reset);
765 Вызывает Processor_Reset->SetAutoExecuteQuery(TestQuery_Reset)
766 Вызывает Processor_Reset->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
768 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_Validate = NewObject<UMassTestProcessorAutoExecuteQuery>();
769 Вызывает CA_ASSUME(Processor_Validate)
770 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTestValidate> TestQuery_Validate = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTestValidate>(Processor_Validate->EntityQuery, Processor_Validate);
771 Вызывает Processor_Validate->SetAutoExecuteQuery(TestQuery_Validate)
772 Вызывает Processor_Validate->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
774 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_Float = NewObject<UMassTestProcessorAutoExecuteQuery>();
775 Вызывает CA_ASSUME(Processor_Float)
776 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTest_Float> TestQuery_Float = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTest_Float>(Processor_Float->EntityQuery, Processor_Float);
777 Вызывает Processor_Float->SetAutoExecuteQuery(TestQuery_Float)
778 Вызывает Processor_Float->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
780 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_Bool = NewObject<UMassTestProcessorAutoExecuteQuery>();
781 Вызывает CA_ASSUME(Processor_Bool)
782 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTest_Bool> TestQuery_Bool = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTest_Bool>(Processor_Bool->EntityQuery, Processor_Bool);
783 Вызывает Processor_Bool->SetAutoExecuteQuery(TestQuery_Bool)
784 Вызывает Processor_Bool->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
786 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_Large = NewObject<UMassTestProcessorAutoExecuteQuery>();
787 Вызывает CA_ASSUME(Processor_Large)
788 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTest_Large> TestQuery_Large = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTest_Large>(Processor_Large->EntityQuery, Processor_Large);
789 Вызывает Processor_Large->SetAutoExecuteQuery(TestQuery_Large)
790 Вызывает Processor_Large->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
792 Объявляет — TObjectPtr<UMassTestProcessorAutoExecuteQuery> Processor_Array = NewObject<UMassTestProcessorAutoExecuteQuery>();
793 Вызывает CA_ASSUME(Processor_Array)
794 Объявляет — TSharedPtr<FTestQueryExecutor_LoadTest_Array> TestQuery_Array = UE::Mass::FQueryExecutor::CreateQuery<FTestQueryExecutor_LoadTest_Array>(Processor_Array->EntityQuery, Processor_Array);
795 Вызывает Processor_Array->SetAutoExecuteQuery(TestQuery_Array)
796 Вызывает Processor_Array->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
798 Объявляет — TArray<TObjectPtr<UMassProcessor>> IndividualProcessors_LoadTest;
799 Вызывает IndividualProcessors_LoadTest.Add(Processor_Float)
800 Вызывает IndividualProcessors_LoadTest.Add(Processor_Bool)
801 Вызывает IndividualProcessors_LoadTest.Add(Processor_Large)
802 Вызывает IndividualProcessors_LoadTest.Add(Processor_Array)
804 Объявляет — TArray<TObjectPtr<UMassProcessor>> Processors;
805 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*DeltaSeconds=*/0.f);
807 Объявляет — UMassTestProcessorAutoExecuteQueryComparison* DefaultProcessor = NewTestProcessor<UMassTestProcessorAutoExecuteQueryComparison>(EntityManager);
808 Объявляет — UMassTestProcessorAutoExecuteQueryComparison_Parallel* DefaultProcessor_Parallel = NewTestProcessor<UMassTestProcessorAutoExecuteQueryComparison_Parallel>(EntityManager);
810 Вызывает Processors.Reset()
811 Вызывает Processors.Add(Processor_Setup)
812 Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext)
814 Операция — struct TestReturn { const TCHAR* Name; uint64 Sum; double Duration; double NormalizedTime; }
822 Объявляет — auto RunTest = [&](TObjectPtr<UMassProcessor> Proc, TArray<TObjectPtr<UMassProcessor>>* ProcArray, uint32 EntityCount, uint32 RunCount, const TCHAR* Name) -> TestReturn { Processors.Reset(); if (ProcArray != nullptr) { Processors.Append(*ProcArray); } if (Proc) { Processors.Add(Proc); } // warm the cache with a single untimed iteration UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext); const double StartTime = FPlatformTime::Seconds(); for (uint32 i = 0; i < RunCount; i++) { UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext); } const double EndTime = FPlatformTime::Seconds(); const double Duration = EndTime - StartTime; const double NormalizedTime = (Duration) / ((((double)EntityCount)/1000.0) * (((double)RunCount)/1000.0)); Processors.Reset(); Processors.Add(Processor_Validate); UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext); uint64 ProcSum = TestQuery_Validate->Sum; TestQuery_Validate->Sum = 0; Processors.Reset(); Processors.Add(Processor_Reset); UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext); return { Name, ProcSum, Duration, NormalizedTime }; };
860 Объявляет — auto LogResult = [&](TestReturn& Test, const TestReturn& Baseline) { const double PercentDiff = ((Test.NormalizedTime - Baseline.NormalizedTime) / Baseline.NormalizedTime) * 100.0; if (PercentDiff > 0.0) { UE_LOGF(LogMassPerfTest, Log, "%ls: %.4fns/Entity (-%.4f%%).", Test.Name, Test.NormalizedTime, PercentDiff); } else if (PercentDiff <= 0.0) { UE_LOGF(LogMassPerfTest, Log, "%ls: %.4fns/Entity (+%.4f%%).", Test.Name, Test.NormalizedTime, FMath::Abs(PercentDiff)); } };
873 Объявляет — auto LogTime = [&](TestReturn& Test) { UE_LOGF(LogMassPerfTest, Log, "%ls,%.8f", Test.Name, Test.NormalizedTime); };
878 Объявляет — auto SortPredicate = [](const TestReturn& A, const TestReturn& B) { return A.NormalizedTime < B.NormalizedTime; };
883 Объявляет — auto RunBattery = [&](uint32 EntityCount, uint32 RunCount) { UE_LOGF(LogMassPerfTest, Log, "\n%d entities:", EntityCount); CreateEntities(EntityCount); Processors.Reset(); Processors.Add(Processor_Setup); UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext); TArray<TestReturn> Results; int32 DefaultIndex = Results.Emplace(RunTest(DefaultProcessor, nullptr, EntityCount, RunCount, TEXT("Default"))); TestReturn Default = Results[DefaultIndex]; Results.Emplace(RunTest(nullptr, &IndividualProcessors_LoadTest, EntityCount, RunCount, TEXT("Split_Processing_Parallel"))); Results.Emplace(RunTest(Processor_LoadTest, nullptr, EntityCount, RunCount, TEXT("QueryExecutor"))); Results.Emplace(RunTest(Processor_LoadTest_ByEntity, nullptr, EntityCount, RunCount, TEXT("QueryExecutor_ByEntity"))); Results.Emplace(RunTest(Processor_LoadTest_Parallel, nullptr, EntityCount, RunCount, TEXT("QueryExecutor_Parallel"))); Results.Emplace(RunTest(Processor_LoadTest_ByEntity_Parallel, nullptr, EntityCount, RunCount, TEXT("QueryExecutor_ByEntity_Parallel"))); Results.Emplace(RunTest(DefaultProcessor_Parallel, nullptr, EntityCount, RunCount, TEXT("Default_Parallel"))); for (int32 i = 0; i < Results.Num(); i++) { FString TestMessage = FString::Format(TEXT("{0} Sum should match Default"), { Results[i].Name}); AITEST_EQUAL(TestMessage, Results[i].Sum, Default.Sum); } for (TestReturn& Result : Results) { LogTime(Result); } return true; };
915 Вызывает RunBattery(1, 10000)
916 Вызывает RunBattery(10, 1000)
917 Вызывает RunBattery(100, 100)
918 Вызывает RunBattery(1000, 100)
920 Возвращает true
```

<a id="sym-955948"></a>

## FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981102

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 707 · function

```
FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981102(uint32 EntityCount)
```

Лямбда AST · строки 707–730

```
706 Захват лямбды — [&]
708 Вызывает EntityManager->BatchDestroyEntities(Entities)
709 Вызывает Entities.Reset(EntityCount)
710 Вызывает EntityManager->BatchCreateEntities(LoadTestArchetype, {}, EntityCount, Entities)
712 Объявляет — int32 TagMask = 0;
713 Перебор — for (FMassEntityHandle& Entity : Entities)
717   Цикл — for (int32 BitIndex = 0; BitIndex < NumTags; ++BitIndex)
719     Если ((TagMask & (1 << BitIndex)) != 0)
721       Вызывает EntityManager->AddTagToEntity(Entity, Tags[BitIndex])
725   Если (++TagMask >= (1 << NumTags))
727     Записывает в TagMask значение 0
```

<a id="sym-955949"></a>

## FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981202

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 823 · function

```
TestReturn FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981202(TObjectPtr<UMassProcessor> Proc, TArray<TObjectPtr<UMassProcessor>>* ProcArray, uint32 EntityCount, uint32 RunCount, const TCHAR* Name)
```

Лямбда AST · строки 823–857

```
822 Захват лямбды — [&]
824 Вызывает Processors.Reset()
825 Если (ProcArray != nullptr)
827   Вызывает Processors.Append(*ProcArray)
830 Если (Proc)
832   Вызывает Processors.Add(Proc)
836 Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext)
838 Объявляет — const double StartTime = FPlatformTime::Seconds();
839 Цикл — for (uint32 i = 0; i < RunCount; i++)
841   Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext)
843 Объявляет — const double EndTime = FPlatformTime::Seconds();
844 Объявляет — const double Duration = EndTime - StartTime;
845 Объявляет — const double NormalizedTime = (Duration) / ((((double)EntityCount)/1000.0) * (((double)RunCount)/1000.0));
846 Вызывает Processors.Reset()
847 Вызывает Processors.Add(Processor_Validate)
848 Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext)
849 Объявляет — uint64 ProcSum = TestQuery_Validate->Sum;
850 Записывает в TestQuery_Validate->Sum значение 0
852 Вызывает Processors.Reset()
853 Вызывает Processors.Add(Processor_Reset)
854 Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext)
856 Возвращает { Name, ProcSum, Duration, NormalizedTime }
```

<a id="sym-955950"></a>

## FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981302

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 861 · function

```
FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981302(TestReturn& Test, const TestReturn& Baseline)
```

Лямбда AST · строки 861–871

```
860 Захват лямбды — [&]
862 Объявляет — const double PercentDiff = ((Test.NormalizedTime - Baseline.NormalizedTime) / Baseline.NormalizedTime) * 100.0;
863 Если (PercentDiff > 0.0)
865   Вызывает UE_LOGF(LogMassPerfTest, Log, "%ls: %.4fns/Entity (-%.4f%%).", Test.Name, Test.NormalizedTime, PercentDiff)
867 Иначе
867   Если (PercentDiff <= 0.0)
869     Вызывает UE_LOGF(LogMassPerfTest, Log, "%ls: %.4fns/Entity (+%.4f%%).", Test.Name, Test.NormalizedTime, FMath::Abs(PercentDiff))
```

<a id="sym-955951"></a>

## FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981402

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 874 · function

```
FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981402(TestReturn& Test)
```

Лямбда AST · строки 874–876

```
873 Захват лямбды — [&]
875 Вызывает UE_LOGF(LogMassPerfTest, Log, "%ls,%.8f", Test.Name, Test.NormalizedTime)
```

<a id="sym-955952"></a>

## FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981502

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 879 · function

```
FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981502(const TestReturn& A, const TestReturn& B)
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — []
880 Возвращает A.NormalizedTime < B.NormalizedTime
```

<a id="sym-955953"></a>

## FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981602

Source/Developer/MassEntityTestSuite/Private/MassQueryExecutorTest.cpp, строка 884 · function

```
FMassQueryExecutorTest::FQueryExecutor_LoadTest::InstantTest::__anonb01725981602(uint32 EntityCount, uint32 RunCount)
```

Лямбда AST · строки 884–913

```
883 Захват лямбды — [&]
885 Вызывает UE_LOGF(LogMassPerfTest, Log, "\n%d entities:", EntityCount)
886 Вызывает CreateEntities(EntityCount)
887 Вызывает Processors.Reset()
888 Вызывает Processors.Add(Processor_Setup)
889 Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext)
890 Объявляет — TArray<TestReturn> Results;
891 Объявляет — int32 DefaultIndex = Results.Emplace(RunTest(DefaultProcessor, nullptr, EntityCount, RunCount, TEXT("Default")));
892 Объявляет — TestReturn Default = Results[DefaultIndex];
893 Вызывает Results.Emplace(RunTest(nullptr, &IndividualProcessors_LoadTest, EntityCount, RunCount, TEXT("Split_Processing_Parallel")))
894 Вызывает Results.Emplace(RunTest(Processor_LoadTest, nullptr, EntityCount, RunCount, TEXT("QueryExecutor")))
895 Вызывает Results.Emplace(RunTest(Processor_LoadTest_ByEntity, nullptr, EntityCount, RunCount, TEXT("QueryExecutor_ByEntity")))
896 Вызывает Results.Emplace(RunTest(Processor_LoadTest_Parallel, nullptr, EntityCount, RunCount, TEXT("QueryExecutor_Parallel")))
897 Вызывает Results.Emplace(RunTest(Processor_LoadTest_ByEntity_Parallel, nullptr, EntityCount, RunCount, TEXT("QueryExecutor_ByEntity_Parallel")))
898 Вызывает Results.Emplace(RunTest(DefaultProcessor_Parallel, nullptr, EntityCount, RunCount, TEXT("Default_Parallel")))
900 Цикл — for (int32 i = 0; i < Results.Num(); i++)
902   Объявляет — FString TestMessage = FString::Format(TEXT("{0} Sum should match Default"), { Results[i].Name});
903   Вызывает AITEST_EQUAL(TestMessage, Results[i].Sum, Default.Sum)
907 Перебор — for (TestReturn& Result : Results)
909   Вызывает LogTime(Result)
912 Возвращает true
```

<a id="sym-955954"></a>

## FMassQueryTest::FQueryTest_ProcessorRequirements::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 22 · function

```
bool FMassQueryTest::FQueryTest_ProcessorRequirements::InstantTest()
```

AST · строки 22–34

```
24 Вызывает CA_ASSUME(EntityManager)
26 Объявляет — UMassTestProcessor_Floats* Processor = NewTestProcessor<UMassTestProcessor_Floats>(EntityManager);
27 Объявляет — TConstArrayView<FMassFragmentRequirementDescription> Requirements = Processor->EntityQuery.GetFragmentRequirements();
29 Вызывает AITEST_TRUE("Query should have extracted some requirements from the given Processor", Requirements.Num() > 0)
30 Вызывает AITEST_TRUE("There should be exactly one requirement", Requirements.Num() == 1)
31 Вызывает AITEST_TRUE("The requirement should be of the Float fragment type", Requirements[0].StructType == FTestFragment_Float::StaticStruct())
33 Возвращает true
```

<a id="sym-955955"></a>

## FMassQueryTest::FQueryTest_ExplicitRequirements::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 41 · function

```
bool FMassQueryTest::FQueryTest_ExplicitRequirements::InstantTest()
```

AST · строки 41–53

```
43 Вызывает CA_ASSUME(EntityManager)
45 Объявляет — FMassEntityQuery Query(EntityManager.ToSharedRef(), { FTestFragment_Float::StaticStruct()});
46 Объявляет — TConstArrayView<FMassFragmentRequirementDescription> Requirements = Query.GetFragmentRequirements();
48 Вызывает AITEST_TRUE("Query should have extracted some requirements from the given Processor", Requirements.Num() > 0)
49 Вызывает AITEST_TRUE("There should be exactly one requirement", Requirements.Num() == 1)
50 Вызывает AITEST_TRUE("The requirement should be of the Float fragment type", Requirements[0].StructType == FTestFragment_Float::StaticStruct())
52 Возвращает true
```

<a id="sym-955956"></a>

## FMassQueryTest::FQueryTest_FragmentViewBinding::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 60 · function

```
bool FMassQueryTest::FQueryTest_FragmentViewBinding::InstantTest()
```

AST · строки 60–84

```
62 Вызывает CA_ASSUME(EntityManager)
64 Объявляет — FMassEntityHandle Entity = EntityManager->CreateEntity(FloatsArchetype);
65 Объявляет — FTestFragment_Float& TestedFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(Entity);
66 Вызывает AITEST_TRUE("Initial value of the fragment should match expectations", TestedFragment.Value == 0.f)
68 Объявляет — UMassTestProcessor_Floats* Processor = NewTestProcessor<UMassTestProcessor_Floats>(EntityManager);
69 Записывает в Processor->ForEachEntityChunkExecutionFunction значение [](FMassExecutionContext& Context) { TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { Floats[i].Value = 13.f; } }
78 Объявляет — FMassProcessingContext ProcessingContext(*EntityManager, /*DeltaSeconds=*/0.f);
79 Вызывает UE::Mass::Executor::Run(*Processor, ProcessingContext)
81 Вызывает AITEST_EQUAL("Fragment value should have changed to the expected value", TestedFragment.Value, 13.f)
83 Возвращает true
```

<a id="sym-955957"></a>

## FMassQueryTest::FQueryTest_FragmentViewBinding::InstantTest::__anon3ccc2d890102

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 70 · function

```
FMassQueryTest::FQueryTest_FragmentViewBinding::InstantTest::__anon3ccc2d890102(FMassExecutionContext& Context)
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — []
71 Объявляет — TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>();
72 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
74   Записывает в Floats[i].Value значение 13.f
```

<a id="sym-955958"></a>

## FMassQueryTest::FQueryTest_ExecuteSingleArchetype::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 90 · function

```
bool FMassQueryTest::FQueryTest_ExecuteSingleArchetype::InstantTest()
```

AST · строки 90–122

```
92 Вызывает CA_ASSUME(EntityManager)
94 Объявляет — const int32 NumToCreate = 10;
95 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
96 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, NumToCreate, EntitiesCreated)
98 Объявляет — int TotalProcessed = 0;
100 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
101 Объявляет — FMassEntityQuery Query(EntityManager.ToSharedRef(), { FTestFragment_Float::StaticStruct() });
102 Вызывает Query.ForEachEntityChunk(ExecContext, [&TotalProcessed](FMassExecutionContext& Context) { TotalProcessed += Context.GetNumEntities(); TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { Floats[i].Value = 13.f; } })
113 Вызывает AITEST_TRUE("The number of entities processed needs to match expectations", TotalProcessed == NumToCreate)
115 Перебор — for (FMassEntityHandle& Entity : EntitiesCreated)
117   Объявляет — const FTestFragment_Float& TestedFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(Entity);
118   Вызывает AITEST_EQUAL("Every fragment value should have changed to the expected value", TestedFragment.Value, 13.f)
121 Возвращает true
```

<a id="sym-955959"></a>

## FMassQueryTest::FQueryTest_ExecuteSingleArchetype::InstantTest::__anon3ccc2d890202

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 103 · function

```
FMassQueryTest::FQueryTest_ExecuteSingleArchetype::InstantTest::__anon3ccc2d890202(FMassExecutionContext& Context)
```

Лямбда AST · строки 103–111

```
102 Захват лямбды — [&TotalProcessed]
104 Обновляет TotalProcessed операцией += с Context.GetNumEntities()
105 Объявляет — TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>();
107 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
109   Записывает в Floats[i].Value значение 13.f
```

<a id="sym-955960"></a>

## FMassQueryTest::FQueryTest_ExecuteMultipleArchetypes::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 129 · function

```
bool FMassQueryTest::FQueryTest_ExecuteMultipleArchetypes::InstantTest()
```

AST · строки 129–166

```
131 Вызывает CA_ASSUME(EntityManager)
133 Объявляет — const int32 FloatsArchetypeCreated = 7;
134 Объявляет — const int32 IntsArchetypeCreated = 11;
135 Объявляет — const int32 FloatsIntsArchetypeCreated = 13;
136 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
137 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, IntsArchetypeCreated, EntitiesCreated)
139 Вызывает EntitiesCreated.Reset()
140 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, FloatsArchetypeCreated, EntitiesCreated)
141 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, FloatsIntsArchetypeCreated, EntitiesCreated)
143 Объявляет — int TotalProcessed = 0;
144 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
145 Объявляет — FMassEntityQuery Query(EntityManager.ToSharedRef(), { FTestFragment_Float::StaticStruct() });
146 Вызывает Query.ForEachEntityChunk(ExecContext, [&TotalProcessed](FMassExecutionContext& Context) { TotalProcessed += Context.GetNumEntities(); TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { Floats[i].Value = 13.f; } })
157 Вызывает AITEST_TRUE("The number of entities processed needs to match expectations", TotalProcessed == FloatsIntsArchetypeCreated + FloatsArchetypeCreated)
159 Перебор — for (FMassEntityHandle& Entity : EntitiesCreated)
161   Объявляет — const FTestFragment_Float& TestedFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(Entity);
162   Вызывает AITEST_EQUAL("Every fragment value should have changed to the expected value", TestedFragment.Value, 13.f)
165 Возвращает true
```

<a id="sym-955961"></a>

## FMassQueryTest::FQueryTest_ExecuteMultipleArchetypes::InstantTest::__anon3ccc2d890302

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 147 · function

```
FMassQueryTest::FQueryTest_ExecuteMultipleArchetypes::InstantTest::__anon3ccc2d890302(FMassExecutionContext& Context)
```

Лямбда AST · строки 147–155

```
146 Захват лямбды — [&TotalProcessed]
148 Обновляет TotalProcessed операцией += с Context.GetNumEntities()
149 Объявляет — TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>();
151 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
153   Записывает в Floats[i].Value значение 13.f
```

<a id="sym-955962"></a>

## FMassQueryTest::FQueryTest_ExecuteSparse::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 174 · function

```
bool FMassQueryTest::FQueryTest_ExecuteSparse::InstantTest()
```

AST · строки 174–230

```
176 Вызывает CA_ASSUME(EntityManager)
178 Объявляет — const int32 NumToCreate = 10;
179 Объявляет — TArray<FMassEntityHandle> AllEntitiesCreated;
180 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, NumToCreate, AllEntitiesCreated)
182 Объявляет — TArray<int32> IndicesToProcess = { 1, 2, 3, 6, 7};
183 Объявляет — TArray<FMassEntityHandle> EntitiesToProcess;
184 Объявляет — TArray<FMassEntityHandle> EntitiesToIgnore;
185 Цикл — for (int32 i = 0; i < AllEntitiesCreated.Num(); ++i)
187   Если (IndicesToProcess.Find(i) != INDEX_NONE)
189     Вызывает EntitiesToProcess.Add(AllEntitiesCreated[i])
191   Иначе
193     Вызывает EntitiesToIgnore.Add(AllEntitiesCreated[i])
198 Объявляет — int TotalProcessed = 0;
200 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
201 Объявляет — FMassEntityQuery TestQuery(EntityManager);
202 Вызывает TestQuery.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite)
203 Вызывает TestQuery.ForEachEntityChunk(FMassArchetypeEntityCollection(FloatsArchetype, EntitiesToProcess, FMassArchetypeEntityCollection::NoDuplicates) , ExecContext, [&TotalProcessed](FMassExecutionContext& Context) { TotalProcessed += Context.GetNumEntities(); TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { Floats[i].Value = 13.f; } })
215 Вызывает AITEST_TRUE("The number of entities processed needs to match expectations", TotalProcessed == IndicesToProcess.Num())
217 Перебор — for (FMassEntityHandle& Entity : EntitiesToProcess)
219   Объявляет — const FTestFragment_Float& TestedFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(Entity);
220   Вызывает AITEST_EQUAL("Every fragment value should have changed to the expected value", TestedFragment.Value, 13.f)
223 Перебор — for (FMassEntityHandle& Entity : EntitiesToIgnore)
225   Объявляет — const FTestFragment_Float& TestedFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(Entity);
226   Вызывает AITEST_EQUAL("Untouched entities should retain default fragment value ", TestedFragment.Value, 0.f)
229 Возвращает true
```

<a id="sym-955963"></a>

## FMassQueryTest::FQueryTest_ExecuteSparse::InstantTest::__anon3ccc2d890402

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 205 · function

```
FMassQueryTest::FQueryTest_ExecuteSparse::InstantTest::__anon3ccc2d890402(FMassExecutionContext& Context)
```

Лямбда AST · строки 205–213

```
204 Захват лямбды — [&TotalProcessed]
206 Обновляет TotalProcessed операцией += с Context.GetNumEntities()
207 Объявляет — TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>();
209 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
211   Записывает в Floats[i].Value значение 13.f
```

<a id="sym-955964"></a>

## FMassQueryTest::FQueryTest_TagPresent::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 237 · function

```
bool FMassQueryTest::FQueryTest_TagPresent::InstantTest()
```

AST · строки 237–253

```
239 Вызывает CA_ASSUME(EntityManager)
241 Объявляет — TArray<const UScriptStruct*> Fragments = {FTestFragment_Float::StaticStruct(), FTestFragment_Tag::StaticStruct()};
242 Объявляет — const FMassArchetypeHandle FloatsTagArchetype = EntityManager->CreateArchetype(Fragments);
244 Объявляет — FMassEntityQuery Query(EntityManager);
245 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite)
246 Вызывает Query.AddTagRequirement<FTestFragment_Tag>(EMassFragmentPresence::All)
247 Вызывает Query.CacheArchetypes()
249 Вызывает AITEST_EQUAL("There's a single archetype matching the requirements", Query.GetArchetypes().Num(), 1)
250 Вызывает AITEST_TRUE("The only valid archetype is FloatsTagArchetype", FloatsTagArchetype == Query.GetArchetypes()[0])
252 Возвращает true
```

<a id="sym-955965"></a>

## FMassQueryTest::FQueryTest_TagAbsent::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 260 · function

```
bool FMassQueryTest::FQueryTest_TagAbsent::InstantTest()
```

AST · строки 260–277

```
262 Вызывает CA_ASSUME(EntityManager)
264 Объявляет — TArray<const UScriptStruct*> Fragments = { FTestFragment_Float::StaticStruct(), FTestFragment_Tag::StaticStruct() };
265 Объявляет — const FMassArchetypeHandle FloatsTagArchetype = EntityManager->CreateArchetype(Fragments);
267 Объявляет — FMassEntityQuery Query(EntityManager);
268 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite)
269 Вызывает Query.AddTagRequirement<FTestFragment_Tag>(EMassFragmentPresence::None)
270 Вызывает Query.CacheArchetypes()
272 Вызывает AITEST_EQUAL("There are exactly two archetypes matching the requirements", Query.GetArchetypes().Num(), 2)
273 Вызывает AITEST_TRUE("FloatsTagArchetype is not amongst matching archetypes" , !(FloatsTagArchetype == Query.GetArchetypes()[0] || FloatsTagArchetype == Query.GetArchetypes()[1]))
276 Возвращает true
```

<a id="sym-955966"></a>

## FMassQueryTest::FQueryTest_FragmentPresent::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 285 · function

```
bool FMassQueryTest::FQueryTest_FragmentPresent::InstantTest()
```

AST · строки 285–313

```
287 Вызывает CA_ASSUME(EntityManager)
289 Объявляет — FMassEntityQuery Query(EntityManager);
291 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::None, EMassFragmentPresence::Any)
292 Вызывает Query.CacheArchetypes()
294 Вызывает AITEST_EQUAL("There are exactly two archetypes matching the requirements", Query.GetArchetypes().Num(), 2)
295 Вызывает AITEST_TRUE("FloatsArchetype is not amongst matching archetypes" , !(FloatsArchetype == Query.GetArchetypes()[0] || FloatsArchetype == Query.GetArchetypes()[1]))
298 Объявляет — constexpr int32 NumberOfEntitiesToAddA = 5;
299 Объявляет — constexpr int32 NumberOfEntitiesToAddB = 7;
300 Объявляет — TArray<FMassEntityHandle> MatchingEntities;
301 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, NumberOfEntitiesToAddA, MatchingEntities)
302 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, NumberOfEntitiesToAddB, MatchingEntities)
303 Вызывает ensure(MatchingEntities.Num() == NumberOfEntitiesToAddA + NumberOfEntitiesToAddB)
305 Объявляет — int TotalProcessed = 0;
306 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
307 Вызывает Query.ForEachEntityChunk(ExecContext, [&TotalProcessed](FMassExecutionContext& Context) { TotalProcessed += Context.GetNumEntities(); })
310 Вызывает AITEST_EQUAL("We expect the number of entities processed to match number added to matching archetypes", MatchingEntities.Num(), TotalProcessed)
312 Возвращает true
```

<a id="sym-955967"></a>

## FMassQueryTest::FQueryTest_FragmentPresent::InstantTest::__anon3ccc2d890502

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 307 · function

```
FMassQueryTest::FQueryTest_FragmentPresent::InstantTest::__anon3ccc2d890502(FMassExecutionContext& Context)
```

Лямбда AST · строки 307–309

```
307 Захват лямбды — [&TotalProcessed]
308 Обновляет TotalProcessed операцией += с Context.GetNumEntities()
```

<a id="sym-955968"></a>

## FMassQueryTest::FQueryTest_OnlyAbsentFragments::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 320 · function

```
bool FMassQueryTest::FQueryTest_OnlyAbsentFragments::InstantTest()
```

AST · строки 320–344

```
322 Вызывает CA_ASSUME(EntityManager)
324 Объявляет — FMassEntityQuery Query(EntityManager);
325 Вызывает AITEST_FALSE("The empty query is not valid", Query.CheckValidity())
327 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::None)
328 Вызывает AITEST_TRUE("Single negative requirement is valid", Query.CheckValidity())
330 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::None)
331 Вызывает Query.AddRequirement<FTestFragment_Large>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::None)
332 Вызывает AITEST_TRUE("Multiple negative requirement is valid", Query.CheckValidity())
334 Вызывает Query.CacheArchetypes()
335 Вызывает AITEST_EQUAL("There's only one default test archetype matching the query", Query.GetArchetypes().Num(), 1)
336 Вызывает AITEST_TRUE("Only the Empty archetype matches the query", Query.GetArchetypes()[0] == EmptyArchetype)
338 Объявляет — const FMassArchetypeHandle NewMatchingArchetypeHandle = EntityManager->CreateArchetype({ FTestFragment_Bool::StaticStruct() });
339 Вызывает Query.CacheArchetypes()
340 Вызывает AITEST_EQUAL("The number of matching queries matches expectations", Query.GetArchetypes().Num(), 2)
341 Вызывает AITEST_TRUE("The new archetype matches the query", Query.GetArchetypes()[1] == NewMatchingArchetypeHandle)
343 Возвращает true
```

<a id="sym-955969"></a>

## FMassQueryTest::FQueryTest_AbsentAndPresentFragments::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 351 · function

```
bool FMassQueryTest::FQueryTest_AbsentAndPresentFragments::InstantTest()
```

AST · строки 351–365

```
353 Вызывает CA_ASSUME(EntityManager)
355 Объявляет — FMassEntityQuery Query(EntityManager);
356 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::None, EMassFragmentPresence::None)
357 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::All)
359 Вызывает AITEST_TRUE("The query is valid", Query.CheckValidity())
360 Вызывает Query.CacheArchetypes()
361 Вызывает AITEST_EQUAL("There is only one archetype matching the query", Query.GetArchetypes().Num(), 1)
362 Вызывает AITEST_TRUE("FloatsArchetype is the only one matching the query", FloatsArchetype == Query.GetArchetypes()[0])
364 Возвращает true
```

<a id="sym-955970"></a>

## FMassQueryTest::FQueryTest_SingleOptionalFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 372 · function

```
bool FMassQueryTest::FQueryTest_SingleOptionalFragment::InstantTest()
```

AST · строки 372–385

```
374 Вызывает CA_ASSUME(EntityManager)
376 Объявляет — FMassEntityQuery Query(EntityManager);
377 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Optional)
378 Вызывает Query.CacheArchetypes()
380 Вызывает AITEST_EQUAL("There are exactly two archetypes matching the requirements", Query.GetArchetypes().Num(), 2)
381 Вызывает AITEST_TRUE("FloatsArchetype is not amongst matching archetypes" , !(FloatsArchetype == Query.GetArchetypes()[0] || FloatsArchetype == Query.GetArchetypes()[1]))
384 Возвращает true
```

<a id="sym-955971"></a>

## FMassQueryTest::FQueryTest_MultipleOptionalFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 392 · function

```
bool FMassQueryTest::FQueryTest_MultipleOptionalFragment::InstantTest()
```

AST · строки 392–403

```
394 Вызывает CA_ASSUME(EntityManager)
396 Объявляет — FMassEntityQuery Query(EntityManager);
397 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Optional)
398 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Optional)
399 Вызывает Query.CacheArchetypes()
401 Вызывает AITEST_EQUAL("All three archetype meet requirements", Query.GetArchetypes().Num(), 3)
402 Возвращает true
```

<a id="sym-955972"></a>

## FMassQueryTest::FQueryTest_UsingOptionalFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 412 · function

```
bool FMassQueryTest::FQueryTest_UsingOptionalFragment::InstantTest()
```

AST · строки 412–451

```
414 Вызывает CA_ASSUME(EntityManager)
416 Вызывает EntityManager->CreateEntity(FloatsArchetype)
417 Объявляет — const FMassEntityHandle EntityWithFloatsInts = EntityManager->CreateEntity(FloatsIntsArchetype);
418 Вызывает EntityManager->CreateEntity(IntsArchetype)
420 Объявляет — const int32 IntValueSet = 123;
421 Объявляет — int TotalProcessed = 0;
422 Объявляет — int EmptyIntsViewCount = 0;
424 Объявляет — FMassEntityQuery Query(EntityManager);
425 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Optional)
426 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::All)
427 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
428 Вызывает Query.ForEachEntityChunk(ExecContext, [&TotalProcessed, &EmptyIntsViewCount, IntValueSet](FMassExecutionContext& Context) { ++TotalProcessed; TArrayView<FTestFragment_Int> Ints = Context.GetMutableFragmentView<FTestFragment_Int>(); if (Ints.Num() == 0) { ++EmptyIntsViewCount; } else { for (FTestFragment_Int& IntFragment : Ints) { IntFragment.Value = IntValueSet; } } })
444 Вызывает AITEST_EQUAL("Two archetypes total should get processed", TotalProcessed, 2)
445 Вызывает AITEST_EQUAL("Only one of these archetypes should get an empty Ints array view", EmptyIntsViewCount, 1)
447 Объявляет — const FTestFragment_Int& TestFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(EntityWithFloatsInts);
448 Вызывает AITEST_TRUE("The optional fragment\'s value should get modified where present", TestFragment.Value == IntValueSet)
450 Возвращает true
```

<a id="sym-955973"></a>

## FMassQueryTest::FQueryTest_UsingOptionalFragment::InstantTest::__anon3ccc2d890602

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 428 · function

```
FMassQueryTest::FQueryTest_UsingOptionalFragment::InstantTest::__anon3ccc2d890602(FMassExecutionContext& Context)
```

Лямбда AST · строки 428–442

```
428 Захват лямбды — [&TotalProcessed, &EmptyIntsViewCount, IntValueSet]
429 Операция — ++TotalProcessed
430 Объявляет — TArrayView<FTestFragment_Int> Ints = Context.GetMutableFragmentView<FTestFragment_Int>();
431 Если (Ints.Num() == 0)
433   Операция — ++EmptyIntsViewCount
435 Иначе
437   Перебор — for (FTestFragment_Int& IntFragment : Ints)
439     Записывает в IntFragment.Value значение IntValueSet
```

<a id="sym-955974"></a>

## FMassQueryTest::FQueryTest_AnyFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 458 · function

```
bool FMassQueryTest::FQueryTest_AnyFragment::InstantTest()
```

AST · строки 458–494

```
460 Вызывает CA_ASSUME(EntityManager)
466 Объявляет — const FMassArchetypeHandle BoolArchetype = EntityManager->CreateArchetype({ FTestFragment_Bool::StaticStruct() });
467 Объявляет — const FMassArchetypeHandle BoolFloatArchetype = EntityManager->CreateArchetype({ FTestFragment_Bool::StaticStruct(), FTestFragment_Float::StaticStruct() });
469 Объявляет — FMassEntityQuery Query(EntityManager);
470 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Any)
471 Вызывает Query.AddRequirement<FTestFragment_Bool>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Any)
474 Вызывает Query.CacheArchetypes()
476 Вызывает AITEST_EQUAL("Archetypes containing Int or Bool should meet requirements", Query.GetArchetypes().Num(), 4)
479 Перебор — for (auto ArchetypeHandle : Query.GetArchetypes())
481   Вызывает EntityManager->CreateEntity(ArchetypeHandle)
484 Объявляет — FMassExecutionContext TestContext(*EntityManager.Get());
485 Вызывает Query.ForEachEntityChunk(TestContext, [this](FMassExecutionContext& Context) { TArrayView<FTestFragment_Bool> BoolView = Context.GetMutableFragmentView<FTestFragment_Bool>(); TArrayView<FTestFragment_Int> IntView = Context.GetMutableFragmentView<FTestFragment_Int>(); GetTestRunner().TestTrue("Every matching archetype needs to host Bool or Int fragments", BoolView.Num() || IntView.Num()); })
493 Возвращает true
```

<a id="sym-955975"></a>

## FMassQueryTest::FQueryTest_AnyFragment::InstantTest::__anon3ccc2d890702

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 486 · function

```
FMassQueryTest::FQueryTest_AnyFragment::InstantTest::__anon3ccc2d890702(FMassExecutionContext& Context)
```

Лямбда AST · строки 486–491

```
485 Захват лямбды — [this]
487 Объявляет — TArrayView<FTestFragment_Bool> BoolView = Context.GetMutableFragmentView<FTestFragment_Bool>();
488 Объявляет — TArrayView<FTestFragment_Int> IntView = Context.GetMutableFragmentView<FTestFragment_Int>();
490 Вызывает GetTestRunner().TestTrue("Every matching archetype needs to host Bool or Int fragments", BoolView.Num() || IntView.Num())
```

<a id="sym-955976"></a>

## FMassQueryTest::FQueryTest_AnyTag::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 501 · function

```
bool FMassQueryTest::FQueryTest_AnyTag::InstantTest()
```

AST · строки 501–526

```
503 Вызывает CA_ASSUME(EntityManager)
505 Объявляет — const FMassArchetypeHandle ABArchetype = EntityManager->CreateArchetype({ FTestFragment_Int::StaticStruct(), FTestTag_A::StaticStruct(), FTestTag_B::StaticStruct() });
506 Объявляет — const FMassArchetypeHandle ACArchetype = EntityManager->CreateArchetype({ FTestFragment_Int::StaticStruct(), FTestTag_A::StaticStruct(), FTestTag_C::StaticStruct() });
507 Объявляет — const FMassArchetypeHandle BCArchetype = EntityManager->CreateArchetype({ FTestFragment_Int::StaticStruct(), FTestTag_B::StaticStruct(), FTestTag_C::StaticStruct() });
508 Объявляет — const FMassArchetypeHandle BDArchetype = EntityManager->CreateArchetype({ FTestFragment_Int::StaticStruct(), FTestTag_B::StaticStruct(), FTestTag_D::StaticStruct() });
509 Объявляет — const FMassArchetypeHandle FloatACArchetype = EntityManager->CreateArchetype({ FTestFragment_Float::StaticStruct(), FTestTag_A::StaticStruct(), FTestTag_C::StaticStruct() });
511 Объявляет — FMassEntityQuery Query(EntityManager);
513 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
514 Вызывает Query.AddTagRequirement<FTestTag_A>(EMassFragmentPresence::Any)
515 Вызывает Query.AddTagRequirement<FTestTag_C>(EMassFragmentPresence::Any)
518 Вызывает Query.CacheArchetypes()
520 Вызывает AITEST_EQUAL("Only Archetypes tagged with A or C should matched the query", Query.GetArchetypes().Num(), 3)
521 Вызывает AITEST_TRUE("ABArchetype should be amongst the matched archetypes", Query.GetArchetypes().Find(ABArchetype) != INDEX_NONE)
522 Вызывает AITEST_TRUE("ACArchetype should be amongst the matched archetypes", Query.GetArchetypes().Find(ACArchetype) != INDEX_NONE)
523 Вызывает AITEST_TRUE("BCArchetype should be amongst the matched archetypes", Query.GetArchetypes().Find(BCArchetype) != INDEX_NONE)
525 Возвращает true
```

<a id="sym-955977"></a>

## FMassQueryTest::FQueryTest_AutoRecache::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 533 · function

```
bool FMassQueryTest::FQueryTest_AutoRecache::InstantTest()
```

AST · строки 533–575

```
535 Вызывает CA_ASSUME(EntityManager)
537 Объявляет — FMassEntityQuery Query(EntityManager);
539 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
541 Объявляет — int32 EntitiesFound = 0;
542 Объявляет — const FMassExecuteFunction QueryExecFunction = [&EntitiesFound](FMassExecutionContext& Context) { EntitiesFound += Context.GetNumEntities(); };
547 Объявляет — FMassExecutionContext ExecutionContext(*EntityManager, /*DeltaSeconds=*/0.f);
548 Вызывает Query.ForEachEntityChunk(ExecutionContext, QueryExecFunction)
550 Вызывает AITEST_EQUAL("No entities have been created so we expect counting to yield 0", EntitiesFound, 0)
552 Объявляет — constexpr int32 NumberOfEntitiesMatching = 17;
553 Объявляет — TArray<FMassEntityHandle> MatchingEntities;
554 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, NumberOfEntitiesMatching, MatchingEntities)
556 Записывает в EntitiesFound значение 0
557 Вызывает Query.ForEachEntityChunk(ExecutionContext, QueryExecFunction)
558 Вызывает AITEST_EQUAL("The number of entities found should match the number of entities created in the matching archetype", EntitiesFound, MatchingEntities.Num())
561 Объявляет — constexpr int32 NumberOfEntitiesNotMatching = 13;
562 Объявляет — TArray<FMassEntityHandle> NotMatchingEntities;
563 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, NumberOfEntitiesNotMatching, NotMatchingEntities)
564 Записывает в EntitiesFound значение 0
565 Вызывает Query.ForEachEntityChunk(ExecutionContext, QueryExecFunction)
566 Вызывает AITEST_EQUAL("The number of entities found should not change with addition of entities not matching the query", EntitiesFound, MatchingEntities.Num())
569 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, NumberOfEntitiesMatching, MatchingEntities)
570 Записывает в EntitiesFound значение 0
571 Вызывает Query.ForEachEntityChunk(ExecutionContext, QueryExecFunction)
572 Вызывает AITEST_EQUAL("The total number of entities found should include entities from both matching archetypes", EntitiesFound, MatchingEntities.Num())
574 Возвращает true
```

<a id="sym-955978"></a>

## FMassQueryTest::FQueryTest_AutoRecache::InstantTest::__anon3ccc2d890802

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 543 · function

```
FMassQueryTest::FQueryTest_AutoRecache::InstantTest::__anon3ccc2d890802(FMassExecutionContext& Context)
```

Лямбда AST · строки 543–545

```
542 Захват лямбды — [&EntitiesFound]
544 Обновляет EntitiesFound операцией += с Context.GetNumEntities()
```

<a id="sym-955979"></a>

## FMassQueryTest::FQueryTest_AllOptional::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 582 · function

```
bool FMassQueryTest::FQueryTest_AllOptional::InstantTest()
```

AST · строки 582–661

```
584 Вызывает CA_ASSUME(EntityManager)
586 Объявляет — FMassEntityQuery Query(EntityManager);
587 Вызывает Query.AddRequirement<FTestFragment_Float>(EMassFragmentAccess::None, EMassFragmentPresence::Optional)
588 Вызывает Query.AddTagRequirement<FTestTag_A>(EMassFragmentPresence::Optional)
589 Вызывает Query.AddChunkRequirement<FTestChunkFragment_Int>(EMassFragmentAccess::None, EMassFragmentPresence::Optional)
590 Вызывает Query.AddSharedRequirement<FTestSharedFragment_Int>(EMassFragmentAccess::None, EMassFragmentPresence::Optional)
591 Вызывает Query.AddConstSharedRequirement<FTestConstSharedFragment_Int>(EMassFragmentPresence::Optional)
593 Вызывает Query.CacheArchetypes()
595 Объявляет — int32 ExpectedNumOfArchetypes = 2;
597 Вызывает AITEST_TRUE("Initial number of matching archetypes matches expectations", Query.GetArchetypes().Num() == ExpectedNumOfArchetypes)
599 Объявляет — TArray<FMassEntityHandle> Entities;
600 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 10, Entities)
602 Объявляет — int32 CurrentEntityIndex = 0;
604 Вызывает EntityManager->AddTagToEntity(Entities[CurrentEntityIndex++], FTestTag_A::StaticStruct())
605 Операция — ++ExpectedNumOfArchetypes
606 Вызывает EntityManager->AddTagToEntity(Entities[CurrentEntityIndex++], FTestTag_B::StaticStruct())
607 Вызывает Query.CacheArchetypes()
608 Вызывает AITEST_EQUAL("A: number of matching archetypes matches expectations.", Query.GetArchetypes().Num(), ExpectedNumOfArchetypes)
611 Объявляет — FMassArchetypeCompositionDescriptor Descriptor(EntityManager->GetArchetypeComposition(IntsArchetype));
612 Вызывает Descriptor.Add<FTestChunkFragment_Int>()
613 Вызывает EntityManager->CreateArchetype(Descriptor)
614 Операция — ++ExpectedNumOfArchetypes
617 Объявляет — FMassArchetypeCompositionDescriptor Descriptor(EntityManager->GetArchetypeComposition(IntsArchetype));
618 Вызывает Descriptor.Add<FTestChunkFragment_Float>()
619 Вызывает EntityManager->CreateArchetype(Descriptor)
621 Вызывает Query.CacheArchetypes()
622 Вызывает AITEST_EQUAL("B: number of matching archetypes matches expectations.", Query.GetArchetypes().Num(), ExpectedNumOfArchetypes)
625 Объявляет — FTestSharedFragment_Int FragmentInstance;
626 Объявляет — FSharedStruct SharedFragmentInstance = FSharedStruct::Make(FragmentInstance);
627 Объявляет — FMassArchetypeSharedFragmentValues SharedFragmentValues;
628 Вызывает SharedFragmentValues.Add(SharedFragmentInstance)
630 Объявляет — FMassArchetypeEntityCollection Collection(IntsArchetype, MakeArrayView(&Entities[CurrentEntityIndex++], 1), FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates);
631 Вызывает EntityManager->BatchAddSharedFragmentsForEntities(MakeArrayView(&Collection, 1), SharedFragmentValues)
632 Операция — ++ExpectedNumOfArchetypes
635 Объявляет — FTestSharedFragment_Float FragmentInstance;
636 Объявляет — FSharedStruct SharedFragmentInstance = FSharedStruct::Make(FragmentInstance);
637 Объявляет — FMassArchetypeSharedFragmentValues SharedFragmentValues;
638 Вызывает SharedFragmentValues.Add(SharedFragmentInstance)
640 Объявляет — FMassArchetypeEntityCollection Collection(IntsArchetype, MakeArrayView(&Entities[CurrentEntityIndex++], 1), FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates);
641 Вызывает EntityManager->BatchAddSharedFragmentsForEntities(MakeArrayView(&Collection, 1), SharedFragmentValues)
643 Вызывает Query.CacheArchetypes()
644 Вызывает AITEST_EQUAL("C: number of matching archetypes matches expectations.", Query.GetArchetypes().Num(), ExpectedNumOfArchetypes)
647 Объявляет — FTestConstSharedFragment_Int FragmentInstance;
648 Объявляет — FConstSharedStruct SharedFragmentInstance = EntityManager->GetOrCreateConstSharedFragment(FragmentInstance);
649 Вызывает EntityManager->AddConstSharedFragmentToEntity(Entities[CurrentEntityIndex++], SharedFragmentInstance)
650 Операция — ++ExpectedNumOfArchetypes
653 Объявляет — FTestConstSharedFragment_Float FragmentInstance;
654 Объявляет — FConstSharedStruct SharedFragmentInstance = EntityManager->GetOrCreateConstSharedFragment(FragmentInstance);
655 Вызывает EntityManager->AddConstSharedFragmentToEntity(Entities[CurrentEntityIndex++], SharedFragmentInstance)
657 Вызывает Query.CacheArchetypes()
658 Вызывает AITEST_EQUAL("D: number of matching archetypes matches expectations.", Query.GetArchetypes().Num(), ExpectedNumOfArchetypes)
660 Возвращает true
```

<a id="sym-955980"></a>

## FMassQueryTest::FQueryTest_JustATag::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 667 · function

```
bool FMassQueryTest::FQueryTest_JustATag::InstantTest()
```

AST · строки 667–712

```
669 Вызывает CA_ASSUME(EntityManager)
671 Объявляет — FMassEntityQuery Query(EntityManager);
672 Вызывает Query.AddTagRequirement<FTestTag_A>(EMassFragmentPresence::All)
673 Вызывает Query.CacheArchetypes()
675 Объявляет — int32 ExpectedNumOfArchetypes = 0;
677 Вызывает AITEST_TRUE("Initial number of matching archetypes matches expectations", Query.GetArchetypes().Num() == ExpectedNumOfArchetypes)
680 Объявляет — FMassArchetypeCompositionDescriptor Descriptor(EntityManager->GetArchetypeComposition(IntsArchetype));
681 Вызывает Descriptor.Add<FTestTag_A>()
682 Вызывает EntityManager->CreateArchetype(Descriptor)
683 Операция — ++ExpectedNumOfArchetypes
686 Объявляет — FMassArchetypeCompositionDescriptor Descriptor(EntityManager->GetArchetypeComposition(IntsArchetype));
687 Вызывает Descriptor.Add<FTestTag_B>()
688 Вызывает EntityManager->CreateArchetype(Descriptor)
690 Вызывает Query.CacheArchetypes()
691 Вызывает AITEST_EQUAL("A: number of matching archetypes matches expectations.", Query.GetArchetypes().Num(), ExpectedNumOfArchetypes)
694 Объявляет — FMassArchetypeCompositionDescriptor Descriptor(EntityManager->GetArchetypeComposition(IntsArchetype));
695 Вызывает Descriptor.Add<FTestTag_A>()
696 Вызывает Descriptor.Add<FTestTag_C>()
697 Вызывает Descriptor.Add<FTestTag_D>()
698 Вызывает EntityManager->CreateArchetype(Descriptor)
699 Операция — ++ExpectedNumOfArchetypes
702 Объявляет — FMassArchetypeCompositionDescriptor Descriptor(EntityManager->GetArchetypeComposition(IntsArchetype));
703 Вызывает Descriptor.Add<FTestTag_B>()
704 Вызывает Descriptor.Add<FTestTag_C>()
705 Вызывает Descriptor.Add<FTestTag_D>()
706 Вызывает EntityManager->CreateArchetype(Descriptor)
708 Вызывает Query.CacheArchetypes()
709 Вызывает AITEST_EQUAL("B: number of matching archetypes matches expectations.", Query.GetArchetypes().Num(), ExpectedNumOfArchetypes)
711 Возвращает true
```

<a id="sym-955981"></a>

## FMassQueryTest::FQueryTest_JustAChunkFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 718 · function

```
bool FMassQueryTest::FQueryTest_JustAChunkFragment::InstantTest()
```

AST · строки 718–761

```
720 Вызывает CA_ASSUME(EntityManager)
722 Объявляет — FMassArchetypeHandle TargetArchetype;
724 Объявляет — FMassEntityQuery Query(EntityManager);
725 Вызывает Query.AddChunkRequirement<FTestChunkFragment_Int>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::All)
726 Вызывает Query.CacheArchetypes()
728 Объявляет — int32 ExpectedNumOfArchetypes = 0;
730 Вызывает AITEST_TRUE("Initial number of matching archetypes matches expectations", Query.GetArchetypes().Num() == ExpectedNumOfArchetypes)
733 Объявляет — FMassArchetypeCompositionDescriptor Descriptor(EntityManager->GetArchetypeComposition(IntsArchetype));
734 Вызывает Descriptor.Add<FTestChunkFragment_Int>()
735 Записывает в TargetArchetype значение EntityManager->CreateArchetype(Descriptor)
736 Операция — ++ExpectedNumOfArchetypes
739 Объявляет — FMassArchetypeCompositionDescriptor Descriptor(EntityManager->GetArchetypeComposition(IntsArchetype));
740 Вызывает Descriptor.Add<FTestChunkFragment_Float>()
741 Вызывает EntityManager->CreateArchetype(Descriptor)
743 Вызывает Query.CacheArchetypes()
744 Вызывает AITEST_EQUAL("Number of matching archetypes matches expectations.", Query.GetArchetypes().Num(), ExpectedNumOfArchetypes)
748 Вызывает EntityManager->CreateEntity(TargetArchetype)
750 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
751 Объявляет — bool bExecuted = false;
752 Вызывает Query.ForEachEntityChunk(ExecContext, [&bExecuted](FMassExecutionContext& Context) { const FTestChunkFragment_Int& ChunkFragment = Context.GetChunkFragment<FTestChunkFragment_Int>(); bExecuted = true; })
757 Вызывает AITEST_TRUE("The tested query did execute and bounding was successful", bExecuted)
760 Возвращает true
```

<a id="sym-955982"></a>

## FMassQueryTest::FQueryTest_JustAChunkFragment::InstantTest::__anon3ccc2d890902

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 753 · function

```
FMassQueryTest::FQueryTest_JustAChunkFragment::InstantTest::__anon3ccc2d890902(FMassExecutionContext& Context)
```

Лямбда AST · строки 753–756

```
752 Захват лямбды — [&bExecuted]
754 Объявляет — const FTestChunkFragment_Int& ChunkFragment = Context.GetChunkFragment<FTestChunkFragment_Int>();
755 Записывает в bExecuted значение true
```

<a id="sym-955983"></a>

## FMassQueryTest::FQueryTest_JustASharedFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 768 · function

```
bool FMassQueryTest::FQueryTest_JustASharedFragment::InstantTest()
```

AST · строки 768–821

```
770 Вызывает CA_ASSUME(EntityManager)
772 Объявляет — FMassArchetypeHandle TargetArchetype;
774 Объявляет — FMassEntityQuery Query(EntityManager);
775 Вызывает Query.AddSharedRequirement<FTestSharedFragment_Int>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::All)
776 Вызывает Query.CacheArchetypes()
778 Объявляет — int32 ExpectedNumOfArchetypes = 0;
780 Вызывает AITEST_TRUE("Initial number of matching archetypes matches expectations", Query.GetArchetypes().Num() == ExpectedNumOfArchetypes)
782 Объявляет — TArray<FMassEntityHandle> Entities;
783 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 10, Entities)
784 Объявляет — int32 CurrentEntityIndex = 0;
787 Объявляет — FTestSharedFragment_Int FragmentInstance;
788 Объявляет — FSharedStruct SharedFragmentInstance = FSharedStruct::Make(FragmentInstance);
789 Объявляет — FMassArchetypeSharedFragmentValues SharedFragmentValues;
790 Вызывает SharedFragmentValues.Add(SharedFragmentInstance)
792 Объявляет — FMassArchetypeEntityCollection Collection(IntsArchetype, MakeArrayView(&Entities[CurrentEntityIndex++], 1), FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates);
793 Вызывает EntityManager->BatchAddSharedFragmentsForEntities(MakeArrayView(&Collection, 1), SharedFragmentValues)
794 Операция — ++ExpectedNumOfArchetypes
797 Объявляет — FTestSharedFragment_Float FragmentInstance;
798 Объявляет — FSharedStruct SharedFragmentInstance = FSharedStruct::Make(FragmentInstance);
799 Объявляет — FMassArchetypeSharedFragmentValues SharedFragmentValues;
800 Вызывает SharedFragmentValues.Add(SharedFragmentInstance)
802 Объявляет — FMassArchetypeEntityCollection Collection(IntsArchetype, MakeArrayView(&Entities[CurrentEntityIndex++], 1), FMassArchetypeEntityCollection::EDuplicatesHandling::NoDuplicates);
803 Вызывает EntityManager->BatchAddSharedFragmentsForEntities(MakeArrayView(&Collection, 1), SharedFragmentValues)
805 Вызывает Query.CacheArchetypes()
806 Вызывает AITEST_EQUAL("Number of matching archetypes matches expectations.", Query.GetArchetypes().Num(), ExpectedNumOfArchetypes)
810 Объявляет — bool bExecuted = false;
811 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
812 Вызывает Query.ForEachEntityChunk(ExecContext, [&bExecuted](FMassExecutionContext& Context) { const FTestSharedFragment_Int& SharedFragment = Context.GetSharedFragment<FTestSharedFragment_Int>(); bExecuted = true; })
817 Вызывает AITEST_TRUE("The tested query did execute and bounding was successful", bExecuted)
820 Возвращает true
```

<a id="sym-955984"></a>

## FMassQueryTest::FQueryTest_JustASharedFragment::InstantTest::__anon3ccc2d890a02

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 813 · function

```
FMassQueryTest::FQueryTest_JustASharedFragment::InstantTest::__anon3ccc2d890a02(FMassExecutionContext& Context)
```

Лямбда AST · строки 813–816

```
812 Захват лямбды — [&bExecuted]
814 Объявляет — const FTestSharedFragment_Int& SharedFragment = Context.GetSharedFragment<FTestSharedFragment_Int>();
815 Записывает в bExecuted значение true
```

<a id="sym-955985"></a>

## FMassQueryTest::FQueryTest_JustAConstSharedFragment::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 828 · function

```
bool FMassQueryTest::FQueryTest_JustAConstSharedFragment::InstantTest()
```

AST · строки 828–873

```
830 Вызывает CA_ASSUME(EntityManager)
832 Объявляет — FMassArchetypeHandle TargetArchetype;
834 Объявляет — FMassEntityQuery Query(EntityManager);
835 Вызывает Query.AddConstSharedRequirement<FTestConstSharedFragment_Int>(EMassFragmentPresence::All)
836 Вызывает Query.CacheArchetypes()
838 Объявляет — int32 ExpectedNumOfArchetypes = 0;
840 Вызывает AITEST_TRUE("Initial number of matching archetypes matches expectations", Query.GetArchetypes().Num() == ExpectedNumOfArchetypes)
842 Объявляет — TArray<FMassEntityHandle> Entities;
843 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 10, Entities)
844 Объявляет — int32 CurrentEntityIndex = 0;
847 Объявляет — FTestConstSharedFragment_Int FragmentInstance;
848 Объявляет — FConstSharedStruct SharedFragmentInstance = EntityManager->GetOrCreateConstSharedFragment(FragmentInstance);
849 Вызывает EntityManager->AddConstSharedFragmentToEntity(Entities[CurrentEntityIndex++], SharedFragmentInstance)
850 Операция — ++ExpectedNumOfArchetypes
853 Объявляет — FTestConstSharedFragment_Float FragmentInstance;
854 Объявляет — FConstSharedStruct SharedFragmentInstance = EntityManager->GetOrCreateConstSharedFragment(FragmentInstance);
855 Вызывает EntityManager->AddConstSharedFragmentToEntity(Entities[CurrentEntityIndex++], SharedFragmentInstance)
857 Вызывает Query.CacheArchetypes()
858 Вызывает AITEST_EQUAL("Number of matching archetypes matches expectations.", Query.GetArchetypes().Num(), ExpectedNumOfArchetypes)
862 Объявляет — bool bExecuted = false;
863 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
864 Вызывает Query.ForEachEntityChunk(ExecContext, [&bExecuted](FMassExecutionContext& Context) { const FTestConstSharedFragment_Int& SharedFragment = Context.GetConstSharedFragment<FTestConstSharedFragment_Int>(); bExecuted = true; })
869 Вызывает AITEST_TRUE("The tested query did execute and bounding was successful", bExecuted)
872 Возвращает true
```

<a id="sym-955986"></a>

## FMassQueryTest::FQueryTest_JustAConstSharedFragment::InstantTest::__anon3ccc2d890b02

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 865 · function

```
FMassQueryTest::FQueryTest_JustAConstSharedFragment::InstantTest::__anon3ccc2d890b02(FMassExecutionContext& Context)
```

Лямбда AST · строки 865–868

```
864 Захват лямбды — [&bExecuted]
866 Объявляет — const FTestConstSharedFragment_Int& SharedFragment = Context.GetConstSharedFragment<FTestConstSharedFragment_Int>();
867 Записывает в bExecuted значение true
```

<a id="sym-955987"></a>

## FMassQueryTest::FQueryTest_GameThreadOnly::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 880 · function

```
bool FMassQueryTest::FQueryTest_GameThreadOnly::InstantTest()
```

AST · строки 880–909

```
882 Вызывает CA_ASSUME(EntityManager)
884 Вызывает EntityManager->GetTypeManager().RegisterType<FTestSharedFragment_Int>()
885 Вызывает EntityManager->GetTypeManager().RegisterType<UMassTestWorldSubsystem>()
888 Объявляет — FMassEntityQuery Query(EntityManager);
889 Вызывает Query.AddSharedRequirement<FTestSharedFragment_Int>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::All)
890 Вызывает AITEST_EQUAL("Statically typed shared fragment", Query.DoesRequireGameThreadExecution(), TMassSharedFragmentTraits<FTestSharedFragment_Int>::GameThreadOnly)
893 Объявляет — FMassEntityQuery Query(EntityManager);
894 Вызывает Query.AddSharedRequirement(FTestSharedFragment_Int::StaticStruct(), EMassFragmentAccess::ReadWrite, EMassFragmentPresence::All)
895 Вызывает AITEST_EQUAL("Statically typed shared fragment", Query.DoesRequireGameThreadExecution(), TMassSharedFragmentTraits<FTestSharedFragment_Int>::GameThreadOnly)
898 Объявляет — FMassEntityQuery Query(EntityManager);
899 Вызывает Query.AddSubsystemRequirement<UMassTestWorldSubsystem>(EMassFragmentAccess::ReadWrite)
900 Вызывает AITEST_EQUAL("Statically typed shared fragment", Query.DoesRequireGameThreadExecution(), TMassSharedFragmentTraits<UMassTestWorldSubsystem>::GameThreadOnly)
903 Объявляет — FMassEntityQuery Query(EntityManager);
904 Вызывает Query.AddSubsystemRequirement(UMassTestWorldSubsystem::StaticClass(), EMassFragmentAccess::ReadWrite)
905 Вызывает AITEST_EQUAL("Statically typed shared fragment", Query.DoesRequireGameThreadExecution(), TMassSharedFragmentTraits<UMassTestWorldSubsystem>::GameThreadOnly)
908 Возвращает true
```

<a id="sym-955988"></a>

## FMassQueryTest::FQueryTest_ExportHandles::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 915 · function

```
bool FMassQueryTest::FQueryTest_ExportHandles::InstantTest()
```

AST · строки 915–950

```
917 Объявляет — constexpr int32 EntitiesPerChunk = 16384;
918 Объявляет — constexpr int32 Count = static_cast<int32>(static_cast<float>(EntitiesPerChunk) * 2.5f);
920 Объявляет — TArray<FMassEntityHandle> Entities;
921 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, Count, Entities)
922 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, Count, Entities)
923 Вызывает check(Entities.Num() == 2*Count)
925 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
926 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
927 Вызывает EntityManager->BatchChangeTagsForEntities(EntityCollections, FMassTagBitSet(FTestTag_A::StaticStruct()), FMassTagBitSet())
929 Объявляет — FMassEntityQuery Query(EntityManager.ToSharedRef());
930 Вызывает Query.AddTagRequirement<FTestTag_A>(EMassFragmentPresence::All)
932 Объявляет — TArray<FMassEntityHandle> QueryMatchingEntities = Query.GetMatchingEntityHandles();
934 Вызывает Entities.Sort()
935 Вызывает QueryMatchingEntities.Sort()
936 Вызывает AITEST_TRUE("Exported handle list contain all the expected handles", Algo::Compare(Entities, QueryMatchingEntities))
938 Объявляет — TArray<FMassArchetypeEntityCollection> MatchingCollections = Query.CreateMatchingEntitiesCollection();
939 Вызывает AITEST_EQUAL("Expected number of archetypes in resulting collections", MatchingCollections.Num(), 2)
941 Объявляет — TArray<FMassEntityHandle> HandlesFromCollections;
942 Перебор — for (const FMassArchetypeEntityCollection& Collection : MatchingCollections)
944   Вызывает Collection.ExportEntityHandles(HandlesFromCollections)
946 Вызывает HandlesFromCollections.Sort()
947 Вызывает AITEST_TRUE("Handles exported from the collections contain all the expected handles", Algo::Compare(Entities, HandlesFromCollections))
949 Возвращает true
```

<a id="sym-955989"></a>

## FMassQueryTest::FQueryTest_ExecutionLimiter::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 956 · function

```
bool FMassQueryTest::FQueryTest_ExecutionLimiter::InstantTest()
```

AST · строки 956–1034

```
958 Вызывает CA_ASSUME(EntityManager)
960 Объявляет — const int32 EntityLimit = 1;
961 Объявляет — const int32 CyclesToSaturate = 20;
962 Объявляет — const int32 FloatsArchetypeCreated = 7;
963 Объявляет — const int32 IntsArchetypeCreated = 11;
964 Объявляет — const int32 FloatsIntsArchetypeCreated = 13;
965 Объявляет — TArray<FMassEntityHandle> EntitiesCreated;
966 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, IntsArchetypeCreated, EntitiesCreated)
968 Вызывает EntitiesCreated.Reset()
969 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, FloatsArchetypeCreated, EntitiesCreated)
970 Вызывает EntityManager->BatchCreateEntities(FloatsIntsArchetype, FloatsIntsArchetypeCreated, EntitiesCreated)
972 Объявляет — int TotalProcessed = 0;
973 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
974 Объявляет — FMassEntityQuery Query(EntityManager.ToSharedRef(), { FTestFragment_Float::StaticStruct() });
976 Объявляет — UE::Mass::FExecutionLimiter Limiter(EntityLimit);
977 Вызывает Query.ForEachEntityChunk(ExecContext, Limiter, [&TotalProcessed](FMassExecutionContext& Context) { TotalProcessed += Context.GetNumEntities(); TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { Floats[i].Value = 13.f; } })
988 Вызывает AITEST_TRUE("Limiter should prevent all entities from being processed", TotalProcessed < FloatsIntsArchetypeCreated + FloatsArchetypeCreated)
989 Вызывает AITEST_TRUE("Limiter should process at least as many entities as requested", TotalProcessed >= EntityLimit)
992 Цикл — for (int i = 0; i < CyclesToSaturate; i++)
994   Вызывает Query.ForEachEntityChunk(ExecContext, Limiter, [&TotalProcessed](FMassExecutionContext& Context) { TotalProcessed += Context.GetNumEntities(); TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { Floats[i].Value = 13.f; } })
1006 Перебор — for (FMassEntityHandle& Entity : EntitiesCreated)
1008   Объявляет — const FTestFragment_Float& TestedFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(Entity);
1009   Вызывает AITEST_EQUAL("Every fragment value should have changed to the expected value", TestedFragment.Value, 13.f)
1012 Записывает в Limiter.EntityLimit значение 1000000
1013 Записывает в TotalProcessed значение 0
1014 Вызывает Query.ForEachEntityChunk(ExecContext, Limiter, [&TotalProcessed](FMassExecutionContext& Context) { TotalProcessed += Context.GetNumEntities(); TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>(); for (int32 i = 0; i < Context.GetNumEntities(); ++i) { Floats[i].Value = 13.f; } })
1025 Вызывает AITEST_TRUE("All entities should be processed with a high enough limit", TotalProcessed == FloatsIntsArchetypeCreated + FloatsArchetypeCreated)
1027 Перебор — for (FMassEntityHandle& Entity : EntitiesCreated)
1029   Объявляет — const FTestFragment_Float& TestedFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(Entity);
1030   Вызывает AITEST_EQUAL("Every fragment value should have changed to the expected value", TestedFragment.Value, 13.f)
1033 Возвращает true
```

<a id="sym-955990"></a>

## FMassQueryTest::FQueryTest_ExecutionLimiter::InstantTest::__anon3ccc2d890c02

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 978 · function

```
FMassQueryTest::FQueryTest_ExecutionLimiter::InstantTest::__anon3ccc2d890c02(FMassExecutionContext& Context)
```

Лямбда AST · строки 978–986

```
977 Захват лямбды — [&TotalProcessed]
979 Обновляет TotalProcessed операцией += с Context.GetNumEntities()
980 Объявляет — TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>();
982 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
984   Записывает в Floats[i].Value значение 13.f
```

<a id="sym-955991"></a>

## FMassQueryTest::FQueryTest_ExecutionLimiter::InstantTest::__anon3ccc2d890d02

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 995 · function

```
FMassQueryTest::FQueryTest_ExecutionLimiter::InstantTest::__anon3ccc2d890d02(FMassExecutionContext& Context)
```

Лямбда AST · строки 995–1003

```
994 Захват лямбды — [&TotalProcessed]
996 Обновляет TotalProcessed операцией += с Context.GetNumEntities()
997 Объявляет — TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>();
999 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
1001   Записывает в Floats[i].Value значение 13.f
```

<a id="sym-955992"></a>

## FMassQueryTest::FQueryTest_ExecutionLimiter::InstantTest::__anon3ccc2d890e02

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 1015 · function

```
FMassQueryTest::FQueryTest_ExecutionLimiter::InstantTest::__anon3ccc2d890e02(FMassExecutionContext& Context)
```

Лямбда AST · строки 1015–1023

```
1014 Захват лямбды — [&TotalProcessed]
1016 Обновляет TotalProcessed операцией += с Context.GetNumEntities()
1017 Объявляет — TArrayView<FTestFragment_Float> Floats = Context.GetMutableFragmentView<FTestFragment_Float>();
1019 Цикл — for (int32 i = 0; i < Context.GetNumEntities(); ++i)
1021   Записывает в Floats[i].Value значение 13.f
```

<a id="sym-955993"></a>

## FMassQueryTest::FQueryTest_LinkedFragmentAccess::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 1041 · function

```
bool FMassQueryTest::FQueryTest_LinkedFragmentAccess::InstantTest()
```

AST · строки 1041–1106

```
1043 Вызывает CA_ASSUME(EntityManager)
1044 Объявляет — const int32 DirectIntValue = 1234;
1045 Объявляет — const int32 LinkedIntValue = 9898;
1046 Объявляет — const float DirectFloatValue = 10.0f;
1047 Объявляет — const float InirectFloatValue = -10.0f;
1049 Объявляет — TArray<const UScriptStruct*> Fragments = { FTestFragment_Float::StaticStruct(), FTestFragment_Int::StaticStruct() };
1050 Объявляет — const FMassArchetypeHandle Archetype = EntityManager->CreateArchetype(Fragments);
1051 Объявляет — FMassEntityHandle LinkedEntity = EntityManager->CreateEntity(Archetype);
1052 Объявляет — FTestFragment_Float& LinkedFloatFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(LinkedEntity);
1053 Объявляет — FTestFragment_Int& LinkedIntFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(LinkedEntity);
1054 Записывает в LinkedFloatFragment.Value значение InirectFloatValue
1055 Записывает в LinkedIntFragment.Value значение LinkedIntValue
1057 Объявляет — FMassEntityLinkFragment LinkedEntityFragment;
1058 Записывает в LinkedEntityFragment.LinkedEntityHandle значение LinkedEntity
1059 Объявляет — FConstSharedStruct SharedLinkedEntityFragment = EntityManager->GetOrCreateConstSharedFragment(LinkedEntityFragment);
1061 Объявляет — TArray<FMassEntityHandle> Entities;
1062 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, 10, Entities)
1063 Перебор — for (FMassEntityHandle& Entity : Entities)
1065   Вызывает EntityManager->AddConstSharedFragmentToEntity(Entity, SharedLinkedEntityFragment)
1066   Объявляет — FTestFragment_Int& DirectIntFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(Entity);
1067   Записывает в DirectIntFragment.Value значение DirectIntValue
1070 Вызывает Entities.Reset()
1071 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, 10, Entities)
1072 Перебор — for (FMassEntityHandle& Entity : Entities)
1074   Вызывает EntityManager->AddConstSharedFragmentToEntity(Entity, SharedLinkedEntityFragment)
1075   Объявляет — FTestFragment_Float& DirectFloatFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(Entity);
1076   Записывает в DirectFloatFragment.Value значение DirectFloatValue
1079 Объявляет — FMassEntityQuery Query(EntityManager);
1080 Вызывает Query.AddRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
1081 Вызывает Query.AddLinkedEntityRequirement<FTestFragment_Int, FMassEntityLinkFragment>(EMassFragmentAccess::ReadOnly)
1082 Вызывает Query.CacheArchetypes()
1084 Объявляет — bool bAnyMatch = false;
1085 Объявляет — bool bFoundShared = true;
1086 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
1087 Вызывает Query.ForEachEntityChunk(ExecContext, [this, &bAnyMatch, &bFoundShared](FMassExecutionContext& Context) { const FTestFragment_Int* SharedInt = Context.GetLinkedEntityConstFragmentPtr<FTestFragment_Int>(); if (!SharedInt) { bFoundShared = false; return; } const TConstArrayView<FTestFragment_Int> IntFragments = Context.GetFragmentView<FTestFragment_Int>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FTestFragment_Int& IntFragment = IntFragments[EntityIt]; bAnyMatch |= IntFragment.Value == SharedInt->Value; } })
1103 Вызывает AITEST_TRUE("linked fragment should be discoverable", bFoundShared)
1104 Вызывает AITEST_FALSE("owned fragment should be independent from linked fragment", bAnyMatch)
1105 Возвращает true
```

<a id="sym-955994"></a>

## FMassQueryTest::FQueryTest_LinkedFragmentAccess::InstantTest::__anon3ccc2d890f02

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 1088 · function

```
FMassQueryTest::FQueryTest_LinkedFragmentAccess::InstantTest::__anon3ccc2d890f02(FMassExecutionContext& Context)
```

Лямбда AST · строки 1088–1102

```
1087 Захват лямбды — [this, &bAnyMatch, &bFoundShared]
1089 Объявляет — const FTestFragment_Int* SharedInt = Context.GetLinkedEntityConstFragmentPtr<FTestFragment_Int>();
1090 Если (!SharedInt)
1092   Записывает в bFoundShared значение false
1093   Завершает вызов без значения
1095 Объявляет — const TConstArrayView<FTestFragment_Int> IntFragments = Context.GetFragmentView<FTestFragment_Int>();
1097 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
1099   Объявляет — const FTestFragment_Int& IntFragment = IntFragments[EntityIt];
1100   Обновляет bAnyMatch операцией |= с IntFragment.Value == SharedInt->Value
```

<a id="sym-955995"></a>

## FMassQueryTest::FQueryTest_IndirectFragmentAccess::InstantTest

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 1112 · function

```
bool FMassQueryTest::FQueryTest_IndirectFragmentAccess::InstantTest()
```

AST · строки 1112–1168

```
1114 Вызывает CA_ASSUME(EntityManager)
1115 Объявляет — const int32 IntValue = 1234;
1116 Объявляет — const float FloatValue = 10.0f;
1117 Объявляет — const int32 EntityCount = 100;
1119 Объявляет — TArray<FMassEntityHandle> IntEntities;
1120 Вызывает EntityManager->BatchCreateEntities(IntsArchetype, EntityCount, IntEntities)
1121 Перебор — for (FMassEntityHandle& Entity : IntEntities)
1123   Объявляет — FTestFragment_Int& IntFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Int>(Entity);
1124   Записывает в IntFragment.Value значение IntValue
1127 Объявляет — TArray<FMassEntityHandle> FloatEntities;
1128 Вызывает EntityManager->BatchCreateEntities(FloatsArchetype, EntityCount, FloatEntities)
1129 Объявляет — int HandleIndex = 0;
1130 Перебор — for (FMassEntityHandle& Entity : FloatEntities)
1132   Вызывает EntityManager->AddFragmentToEntity(Entity, FTestFragment_EntityHandle::StaticStruct())
1133   Объявляет — FTestFragment_Float& FloatFragment = EntityManager->GetFragmentDataChecked<FTestFragment_Float>(Entity);
1134   Объявляет — FTestFragment_EntityHandle& EntityhandleFragment = EntityManager->GetFragmentDataChecked<FTestFragment_EntityHandle>(Entity);
1135   Записывает в FloatFragment.Value значение FloatValue
1136   Записывает в EntityhandleFragment.Value значение IntEntities[HandleIndex++]
1139 Объявляет — FMassEntityQuery Query(EntityManager);
1140 Вызывает Query.AddRequirement<FTestFragment_EntityHandle>(EMassFragmentAccess::ReadOnly)
1141 Вызывает Query.AddIndirectFragmentRequirement<FTestFragment_Int>(EMassFragmentAccess::ReadOnly)
1142 Вызывает Query.CacheArchetypes()
1144 Объявляет — bool bAllMatch = true;
1145 Объявляет — bool bFoundIndirect = true;
1146 Объявляет — FMassExecutionContext ExecContext(*EntityManager.Get());
1147 Вызывает Query.ForEachEntityChunk(ExecContext, [this, &bAllMatch, &bFoundIndirect](FMassExecutionContext& Context) { const TConstArrayView<FTestFragment_EntityHandle> HandleFragments = Context.GetFragmentView<FTestFragment_EntityHandle>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FTestFragment_EntityHandle& HandleFragment = HandleFragments[EntityIt]; const FTestFragment_Int* IntFragmentPtr = Context.GetIndirectConstFragmentPtr<FTestFragment_Int>(HandleFragment.Value); if (IntFragmentPtr) { bAllMatch |= IntFragmentPtr->Value == IntValue; } else { bFoundIndirect = false; } } })
1165 Вызывает AITEST_TRUE("Indirect fragment should be discoverable", bFoundIndirect)
1166 Вызывает AITEST_TRUE("Indirect fragment should have correct value", bAllMatch)
1167 Возвращает true
```

<a id="sym-955996"></a>

## FMassQueryTest::FQueryTest_IndirectFragmentAccess::InstantTest::__anon3ccc2d891002

Source/Developer/MassEntityTestSuite/Private/MassQueryTest.cpp, строка 1148 · function

```
FMassQueryTest::FQueryTest_IndirectFragmentAccess::InstantTest::__anon3ccc2d891002(FMassExecutionContext& Context)
```

Лямбда AST · строки 1148–1164

```
1147 Захват лямбды — [this, &bAllMatch, &bFoundIndirect]
1149 Объявляет — const TConstArrayView<FTestFragment_EntityHandle> HandleFragments = Context.GetFragmentView<FTestFragment_EntityHandle>();
1151 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
1153   Объявляет — const FTestFragment_EntityHandle& HandleFragment = HandleFragments[EntityIt];
1154   Объявляет — const FTestFragment_Int* IntFragmentPtr = Context.GetIndirectConstFragmentPtr<FTestFragment_Int>(HandleFragment.Value);
1155   Если (IntFragmentPtr)
1157     Обновляет bAllMatch операцией |= с IntFragmentPtr->Value == IntValue
1159   Иначе
1161     Записывает в bFoundIndirect значение false
```

<a id="sym-955997"></a>

## UE::Mass::Test::Relations::FRelationTestBase::MakeRelationType

Source/Developer/MassEntityTestSuite/Private/MassRelationTest.cpp, строка 23 · function

```
TNotNull<UScriptStruct * > UE::Mass::Test::Relations::FRelationTestBase::MakeRelationType(FName TypeName)
```

AST · строки 23–29

```
25 Объявляет — UScriptStruct* NewStruct = NewObject<UScriptStruct>(UScriptStruct::StaticClass(), FName(*FString::Printf(TEXT("Relation_%s"), *TypeName.ToString())), RF_Public);
26 Вызывает NewStruct->SetSuperStruct(FMassRelation::StaticStruct())
28 Возвращает NewStruct
```

<a id="sym-955998"></a>

## UE::Mass::Test::Relations::FRelationTestBase::MakeElementType

Source/Developer/MassEntityTestSuite/Private/MassRelationTest.cpp, строка 32 · function

```
TNotNull<UScriptStruct * > UE::Mass::Test::Relations::FRelationTestBase::MakeElementType(FName TypeName)
```

AST · строки 32–37

```
34 Объявляет — UScriptStruct* NewStruct = NewObject<UScriptStruct>(UScriptStruct::StaticClass(), FName(*FString::Printf(TEXT("%s"), *TypeName.ToString())), RF_Public);
35 Вызывает NewStruct->SetSuperStruct(TBase::StaticStruct())
36 Возвращает NewStruct
```

<a id="sym-955999"></a>

## UE::Mass::Test::Relations::FRelationTestBase::CreateRelationTypeDescription

Source/Developer/MassEntityTestSuite/Private/MassRelationTest.cpp, строка 39 · function

```
FRelationTypeTraits UE::Mass::Test::Relations::FRelationTestBase::CreateRelationTypeDescription(const FName FragmentName)
```

AST · строки 39–43

```
41 Объявляет — UScriptStruct* FragmentType = MakeRelationType(FragmentName);
42 Возвращает CreateRelationTypeDescription(FragmentType)
```

<a id="sym-956000"></a>

## UE::Mass::Test::Relations::FRelationTestBase::CreateRelationTypeDescription

Source/Developer/MassEntityTestSuite/Private/MassRelationTest.cpp, строка 45 · function

```
FRelationTypeTraits UE::Mass::Test::Relations::FRelationTestBase::CreateRelationTypeDescription(TNotNull<UScriptStruct * > RelationType)
```

AST · строки 45–54

```
47 Объявляет — FRelationTypeTraits RelationTraits(RelationType);
48 Записывает в RelationTraits.RoleTraits[static_cast<uint8>(ERelationRole::Object)].DestructionPolicy значение ERemovalPolicy::Destroy
49 Записывает в RelationTraits.RoleTraits[static_cast<uint8>(ERelationRole::Object)].bExclusive значение true
50 Записывает в RelationTraits.RoleTraits[static_cast<uint8>(ERelationRole::Subject)].DestructionPolicy значение ERemovalPolicy::CleanUp
51 Записывает в RelationTraits.RoleTraits[static_cast<uint8>(ERelationRole::Subject)].bExclusive значение false
52 Записывает в RelationTraits.bHierarchical значение true
53 Возвращает RelationTraits
```

