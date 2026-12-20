# Записи 1152001–1153000

[По модулям](README.md) · [Предыдущий том](symbols-1152.md) · [Следующий том](symbols-1154.md)

<a id="sym-1152001"></a>

## uba::RootPaths::GetRoot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 31 · prototype

```
const TString & uba::RootPaths::GetRoot(u32 index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152002"></a>

## uba::RootPaths::GetAllRoots

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 33 · prototype

```
TString uba::RootPaths::GetAllRoots() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152003"></a>

## uba::RootPaths::NormalizeString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 36 · prototype

```
bool uba::RootPaths::NormalizeString(Logger & logger,const CharType * str,u64 strLen,const Func & func,bool allowPathsWithoutRoot,const tchar * hint,const tchar * hint2=TC ("")) const
```

[Разбор связанной реализации](symbols-1153.md#sym-1152008)

<a id="sym-1152004"></a>

## uba::RootPaths::NormalizeAndHashFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 38 · prototype

```
CasKey uba::RootPaths::NormalizeAndHashFile(Logger & logger,const tchar * filename,bool warnOnFileNotFound=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152005"></a>

## uba::RootPaths::InternalRegisterRoot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 49 · prototype

```
bool uba::RootPaths::InternalRegisterRoot(Logger & logger,Roots & roots,const tchar * rootPath,bool includeInKey,u8 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152006"></a>

## uba::RootPaths::InternalRegisterRoot2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 50 · prototype

```
bool uba::RootPaths::InternalRegisterRoot2(Logger & logger,Roots & roots,const tchar * rootPath,bool includeInKey,u8 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152007"></a>

## uba::RootPaths::InternalFindRoot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 51 · prototype

```
const Root * uba::RootPaths::InternalFindRoot(const Roots & roots,const StringView & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152008"></a>

## uba::RootPaths::NormalizeString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 60 · function

```
bool uba::RootPaths::NormalizeString(Logger & logger,const CharType * str,u64 strLen,const Func & func,bool allowPathsWithoutRoot,const tchar * hint,const tchar * hint2) const
```

AST · строки 60–155

```
62 Объявляет — auto strEnd = str + strLen;
63 Объявляет — auto searchPos = str;
65 Объявляет — u32 destPos = 0;
67 Ветка препроцессора — #if !PLATFORM_WINDOWS
68   Записывает в allowPathsWithoutRoot значение true
71 Цикл с условием — while (true)
73   Объявляет — auto absPathChars = searchPos;
74   Объявляет — CharType lastChar = 0;
75   Ветка препроцессора — #if PLATFORM_WINDOWS
76     Цикл с условием — while (absPathChars < strEnd && !(lastChar == ':' && (*absPathChars == '\\' || *absPathChars == '/')))
78       Записывает в lastChar значение *absPathChars
79       Операция — ++absPathChars
81     Ветка препроцессора — #else
82       Цикл с условием — while (absPathChars < strEnd && *absPathChars != '/')
84         Записывает в lastChar значение *absPathChars
85         Операция — ++absPathChars
89   Если (absPathChars == strEnd)
91     Вызывает func(searchPos, strEnd - searchPos, ~0u)
92     Возвращает true
95   Объявляет — auto pathStart = absPathChars - (IsWindows ? 2 : 0);
97   Объявляет — auto pathEndOrMore = pathStart;
98   Цикл с условием — while (pathEndOrMore < strEnd && *pathEndOrMore != '\n')
99     Операция — ++pathEndOrMore
101   Объявляет — u32 lenOrMore = u32(pathEndOrMore - pathStart);
102   Объявляет — u32 toCopy = Min(lenOrMore, m_roots.longestRoot);
103   Объявляет — StringBuffer<512> path;
104   Вызывает path.Append(pathStart, toCopy)
106   Объявляет — auto root = FindRoot(path);
107   Если (!root)
109     Объявляет — bool skip = allowPathsWithoutRoot;
110     Ветка препроцессора — #if PLATFORM_WINDOWS
111       Если (str + 2 <= absPathChars)
113         Объявляет — CharType driveLetter = absPathChars[-2];
114         Если (!(driveLetter >= 'a' && driveLetter <= 'z' || driveLetter >= 'A' && driveLetter <= 'Z'))
115           Записывает в skip значение true
116         Иначе
116           Если (str + 3 <= absPathChars && absPathChars[0] == '/' && absPathChars[1] == '/')
118             Объявляет — CharType preDrive = absPathChars[-3];
119             Если (preDrive >= 'a' && preDrive <= 'z' || preDrive >= 'A' && preDrive <= 'Z')
120               Записывает в skip значение true
125     Если (skip || InternalFindRoot(m_ignoredRoots, path))
127       Объявляет — u32 len = u32(absPathChars - searchPos) + 1;
128       Обновляет destPos операцией += с len
129       Вызывает func(searchPos, len, ~0u)
130       Обновляет searchPos операцией += с len
131       Переходит к следующей итерации — continue;
134     Если (auto lastQuote = path.Last('\"'))
135       Вызывает path.Resize(lastQuote - path.data)
136     Если (auto lineEnd = path.Last('\r'))
137       Вызывает path.Resize(lineEnd - path.data)
138     Ветка препроцессора — #if PLATFORM_WINDOWS
139       Вызывает logger.Info(TC("PATH WITHOUT ROOT: %s (inside %s at offset %u%s)"), path.data, hint, destPos, hint2)
141     Возвращает false
144   Если (u32 len = u32(pathStart - searchPos))
146     Обновляет destPos операцией += с len
147     Вызывает func(searchPos, len, ~0u)
149   Объявляет — CharType temp = RootStartByte + CharType(root->index);
150   Вызывает func(&temp, 1, destPos)
151   Обновляет destPos операцией += с 1
153   Записывает в searchPos значение pathStart + root->path.size()
```

<a id="sym-1152009"></a>

## uba::SchedulerCreateInfo::SchedulerCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 29 · function

```
uba::SchedulerCreateInfo::SchedulerCreateInfo(SessionServer & s)
```

AST · строки 29–29

```
29 Инициализирует — : session(s)
29 Пустое тело функции.
```

<a id="sym-1152010"></a>

## uba::SchedulerCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 31 · prototype

```
void uba::SchedulerCreateInfo::Apply(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152011"></a>

## uba::EnqueueProcessInfo::EnqueueProcessInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 61 · function

```
uba::EnqueueProcessInfo::EnqueueProcessInfo(const ProcessStartInfo & i)
```

AST · строки 61–61

```
61 Инициализирует — : info(i)
61 Пустое тело функции.
```

<a id="sym-1152012"></a>

## uba::Scheduler::Scheduler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 128 · prototype

```
uba::Scheduler::Scheduler(const SchedulerCreateInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152013"></a>

## uba::Scheduler::~Scheduler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 129 · prototype

```
uba::Scheduler::~Scheduler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152014"></a>

## uba::Scheduler::Start

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 131 · prototype

```
void uba::Scheduler::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152015"></a>

## uba::Scheduler::Stop

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 132 · prototype

```
void uba::Scheduler::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152016"></a>

## uba::Scheduler::Cancel

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 133 · prototype

```
void uba::Scheduler::Cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152017"></a>

## uba::Scheduler::SetMaxLocalProcessors

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 134 · prototype

```
void uba::Scheduler::SetMaxLocalProcessors(u32 maxLocalProcessors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152018"></a>

## uba::Scheduler::SetAllowDisableRemoteExecution

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 135 · prototype

```
void uba::Scheduler::SetAllowDisableRemoteExecution(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152019"></a>

## uba::Scheduler::EnqueueProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 137 · prototype

```
u32 uba::Scheduler::EnqueueProcess(const EnqueueProcessInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152020"></a>

## uba::Scheduler::EnqueueSuspendedProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 139 · prototype

```
u32 uba::Scheduler::EnqueueSuspendedProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152021"></a>

## uba::Scheduler::ResumeQueuedProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 140 · prototype

```
void uba::Scheduler::ResumeQueuedProcess(u32 index,const EnqueueProcessInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152022"></a>

## uba::Scheduler::GetTotalProcesses

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 142 · prototype

```
u32 uba::Scheduler::GetTotalProcesses()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152023"></a>

## uba::Scheduler::GetStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 143 · prototype

```
void uba::Scheduler::GetStats(u32 & outQueued,u32 & outActiveLocal,u32 & outActiveRemote,u32 & outFinished)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152024"></a>

## uba::Scheduler::GetStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 144 · prototype

```
void uba::Scheduler::GetStats(SchedulerStats & outStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152025"></a>

## uba::Scheduler::GetResults

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 145 · prototype

```
void uba::Scheduler::GetResults(u32 & outSucceeded,u32 & outFailed,u32 & outSkipped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152026"></a>

## uba::Scheduler::IsEmpty

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 147 · prototype

```
bool uba::Scheduler::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152027"></a>

## uba::Scheduler::EnqueueFromFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 149 · prototype

```
bool uba::Scheduler::EnqueueFromFile(const tchar * yamlFilename,const Function<void (EnqueueProcessInfo &)> & enqueued={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1152028"></a>

## uba::Scheduler::EnqueueFromSpecialJson

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 150 · prototype

```
bool uba::Scheduler::EnqueueFromSpecialJson(const tchar * jsonFilename,const tchar * workingDir,const tchar * description,RootsHandle rootsHandle,void * userData=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152029"></a>

## uba::Scheduler::SetProcessFinishedCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 152 · prototype

```
void uba::Scheduler::SetProcessFinishedCallback(const Function<void (const ProcessHandle &)> & processFinished)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152030"></a>

## uba::Scheduler::SetPredictedMemoryCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 153 · prototype

```
void uba::Scheduler::SetPredictedMemoryCallback(const Function<u64 (void * userData)> & predictedMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152031"></a>

## uba::Scheduler::GetSession

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 155 · function

```
SessionServer & uba::Scheduler::GetSession()
```

Границы Ctags · строки 155–155

```
155 Возвращает m_session
```

<a id="sym-1152032"></a>

## uba::Scheduler::GetCacheClientCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 156 · function

```
u32 uba::Scheduler::GetCacheClientCount()
```

AST · строки 156–156

```
156 Возвращает u32(m_cacheClients.size())
```

<a id="sym-1152033"></a>

## uba::Scheduler::GetCacheClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 157 · function

```
CacheClient & uba::Scheduler::GetCacheClient(u32 index)
```

Границы Ctags · строки 157–157

```
157 Возвращает *m_cacheClients[index]
```

<a id="sym-1152034"></a>

## uba::Scheduler::GetProcessCountThatCanRunRemotelyNow

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 159 · prototype

```
u32 uba::Scheduler::GetProcessCountThatCanRunRemotelyNow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152035"></a>

## uba::Scheduler::GetProcessWeightThatCanRunRemotelyNow

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 160 · prototype

```
void uba::Scheduler::GetProcessWeightThatCanRunRemotelyNow(float & outTotal,float & outCrossArchitecture,float & outCrossPlatform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152036"></a>

## uba::Scheduler::ThreadLoop

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 199 · prototype

```
UBA_NOINLINE void uba::Scheduler::ThreadLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152037"></a>

## uba::Scheduler::CreateProcessEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 205 · prototype

```
ProcessEntry uba::Scheduler::CreateProcessEntry(const EnqueueProcessInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152038"></a>

## uba::Scheduler::GetReadyToRunQueue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 206 · prototype

```
ProcessQueue & uba::Scheduler::GetReadyToRunQueue(ProcessEntry & entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152039"></a>

## uba::Scheduler::AddToQueue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 207 · prototype

```
void uba::Scheduler::AddToQueue(ProcessQueue & queue,u32 entryIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152040"></a>

## uba::Scheduler::PopFromQueue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 208 · prototype

```
u32 uba::Scheduler::PopFromQueue(ProcessQueue & queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152041"></a>

## uba::Scheduler::PeekFromQueue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 209 · prototype

```
ProcessEntry * uba::Scheduler::PeekFromQueue(ProcessQueue & queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152042"></a>

## uba::Scheduler::EraseFromQueue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 210 · prototype

```
void uba::Scheduler::EraseFromQueue(ProcessQueue & queue,u32 entryIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152043"></a>

## uba::Scheduler::GetQueueCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 211 · prototype

```
u32 uba::Scheduler::GetQueueCount(ProcessQueue & queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152044"></a>

## uba::Scheduler::ClearQueue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 212 · prototype

```
void uba::Scheduler::ClearQueue(ProcessQueue & queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152045"></a>

## uba::Scheduler::SetupDependents

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 213 · prototype

```
void uba::Scheduler::SetupDependents(ProcessEntry & entry,u32 entryIndex,const EnqueueProcessInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152046"></a>

## uba::Scheduler::UpdateDependents

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 214 · prototype

```
void uba::Scheduler::UpdateDependents(RunStatus newRunStatus,ProcessLink * firstDependent,bool hadCacheHit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152047"></a>

## uba::Scheduler::UpdateSpeculativeDependentsOnCacheHit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 215 · prototype

```
void uba::Scheduler::UpdateSpeculativeDependentsOnCacheHit(ProcessLink * firstDependent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152048"></a>

## uba::Scheduler::DrainCompleteFromCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 216 · prototype

```
bool uba::Scheduler::DrainCompleteFromCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152049"></a>

## uba::Scheduler::SkipAllQueued

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 217 · prototype

```
void uba::Scheduler::SkipAllQueued()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152050"></a>

## uba::Scheduler::ProcessReturned

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 218 · prototype

```
bool uba::Scheduler::ProcessReturned(Process & process,bool isLocal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152051"></a>

## uba::Scheduler::HandleCacheMissed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 219 · prototype

```
void uba::Scheduler::HandleCacheMissed(u32 processIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152052"></a>

## uba::Scheduler::RemoteSlotAvailable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 220 · prototype

```
void uba::Scheduler::RemoteSlotAvailable(bool isCrossArchitecture,bool isCrossPlatform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152053"></a>

## uba::Scheduler::ProcessExited

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 221 · prototype

```
void uba::Scheduler::ProcessExited(ExitProcessInfo * info,const ProcessHandle & handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152054"></a>

## uba::Scheduler::CanRun

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 222 · prototype

```
bool uba::Scheduler::CanRun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152055"></a>

## uba::Scheduler::PopProcessNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 223 · prototype

```
u32 uba::Scheduler::PopProcessNoLock(bool isLocal,bool isCrossArchitecture,bool isCrossPlatform,RunStatus & outPrevStatus,bool forReuse,bool & outShouldSleep,ProcessLink * & outSkipFirstDependent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152056"></a>

## uba::Scheduler::RunCacheQuery

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 224 · prototype

```
bool uba::Scheduler::RunCacheQuery()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152057"></a>

## uba::Scheduler::RunQueuedProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 225 · prototype

```
bool uba::Scheduler::RunQueuedProcess(bool isLocal,bool isCrossArchitecture,bool isCrossPlatform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152058"></a>

## uba::Scheduler::RaceRemoteProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 226 · prototype

```
bool uba::Scheduler::RaceRemoteProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152059"></a>

## uba::Scheduler::HandleGetNextProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 227 · prototype

```
bool uba::Scheduler::HandleGetNextProcess(Process & process,NextProcessInfo & outNextProcess,u32 prevExitCode,BinaryReader & prevStats,u32 timeoutMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152060"></a>

## uba::Scheduler::ExitProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 228 · prototype

```
void uba::Scheduler::ExitProcess(ExitProcessInfo & info,Process & process,u32 exitCode,bool fromCache,bool forReuse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152061"></a>

## uba::Scheduler::SkipProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 229 · prototype

```
void uba::Scheduler::SkipProcess(ProcessStartInfo2 & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152062"></a>

## uba::Scheduler::UpdateStatusHitMissCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 230 · prototype

```
void uba::Scheduler::UpdateStatusHitMissCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152063"></a>

## uba::Scheduler::UpdateQueueCounter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 231 · prototype

```
void uba::Scheduler::UpdateQueueCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152064"></a>

## uba::Scheduler::StatsActive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 232 · prototype

```
void uba::Scheduler::StatsActive(SchedulerStats & s,Category cat,int d,float w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152065"></a>

## uba::Scheduler::StatsReady

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 233 · prototype

```
void uba::Scheduler::StatsReady(SchedulerStats & s,Category cat,int d,float w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152066"></a>

## uba::Scheduler::StatsPending

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 234 · prototype

```
void uba::Scheduler::StatsPending(SchedulerStats & s,Category cat,int d,float w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152067"></a>

## uba::Scheduler::StatsRunning

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 235 · prototype

```
void uba::Scheduler::StatsRunning(SchedulerStats & s,Category cat,int d,float w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152068"></a>

## uba::Scheduler::TransitionStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 236 · prototype

```
void uba::Scheduler::TransitionStats(ProcessEntry & entry,StatsState newState,float weight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152069"></a>

## uba::Scheduler::FinishProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 237 · prototype

```
void uba::Scheduler::FinishProcess(const ProcessHandle & handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152070"></a>

## uba::Scheduler::CreateCacheInputsAndOutputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 238 · prototype

```
void uba::Scheduler::CreateCacheInputsAndOutputs(Vector<u8> & outInputs,Vector<u8> & outOutputs,ProcessStartInfo2 & info,Process & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152071"></a>

## uba::Scheduler::WriteTrackedInputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 239 · prototype

```
void uba::Scheduler::WriteTrackedInputs(const Vector<u8> & inputs,const Vector<u8> & outputs,Process & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152072"></a>

## uba::Scheduler::KillNewestLocalProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 240 · prototype

```
void uba::Scheduler::KillNewestLocalProcess(StringView reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152073"></a>

## uba::Scheduler::NativeProcessCreated

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 241 · prototype

```
void uba::Scheduler::NativeProcessCreated(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152074"></a>

## uba::Scheduler::LocalProcessStart

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 242 · prototype

```
void uba::Scheduler::LocalProcessStart(ProcessStartInfo2 & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152075"></a>

## uba::Scheduler::UpdatePredictedMemoryUsage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 243 · prototype

```
void uba::Scheduler::UpdatePredictedMemoryUsage(ProcessStartInfo2 & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152076"></a>

## uba::Scheduler::LocalProcessMemoryOkToSpawn

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 244 · prototype

```
bool uba::Scheduler::LocalProcessMemoryOkToSpawn(u32 runningLocalCount,u64 predictedMemoryUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152077"></a>

## uba::Scheduler::SetMemDelaySpawning

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 245 · prototype

```
void uba::Scheduler::SetMemDelaySpawning(bool delaySpawning)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152078"></a>

## uba::Scheduler::LocalProcessOkToSpawn

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 246 · prototype

```
bool uba::Scheduler::LocalProcessOkToSpawn(u32 runningLocalCount,u64 predictedMemoryUsage=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152079"></a>

## uba::Scheduler::LocalProcessExit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 247 · prototype

```
void uba::Scheduler::LocalProcessExit(ProcessStartInfo2 & info,const ProcessHandle & handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152080"></a>

## uba::Scheduler::LoadMemTrackTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 248 · prototype

```
void uba::Scheduler::LoadMemTrackTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152081"></a>

## uba::Scheduler::SaveMemTrackTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 249 · prototype

```
void uba::Scheduler::SaveMemTrackTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152082"></a>

## uba::Scheduler::ThreadMemoryCheckLoop

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 250 · prototype

```
UBA_NOINLINE void uba::Scheduler::ThreadMemoryCheckLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152083"></a>

## uba::Scheduler::Scheduler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 354 · prototype

```
uba::Scheduler::Scheduler(const Scheduler &)
```

Явное объявление · строки 354–354

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1152084"></a>

## uba::Scheduler::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaScheduler.h, строка 355 · prototype

```
void uba::Scheduler::operator =(const Scheduler &)
```

Явное объявление · строки 355–355

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1152085"></a>

## uba::Session::RunProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 70 · prototype

```
ProcessHandle uba::Session::RunProcess(const ProcessStartInfo & startInfo,bool async=true,bool enableDetour=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152086"></a>

## uba::Session::CancelAllProcessesAndWait

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 71 · prototype

```
void uba::Session::CancelAllProcessesAndWait(bool terminate=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152087"></a>

## uba::Session::CancelAllProcesses

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 72 · prototype

```
void uba::Session::CancelAllProcesses()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152088"></a>

## uba::Session::PrintSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 74 · prototype

```
void uba::Session::PrintSummary(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152089"></a>

## uba::Session::RegisterVirtualFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 75 · prototype

```
bool uba::Session::RegisterVirtualFile(const tchar * filePath,const tchar * sourceFile,u64 sourceOffset,u64 sourceSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152090"></a>

## uba::Session::CreateVirtualFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 76 · prototype

```
bool uba::Session::CreateVirtualFile(const tchar * filePath,const void * memory,u64 memorySize,bool transient,bool registerToDir=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152091"></a>

## uba::Session::DeleteVirtualFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 77 · prototype

```
bool uba::Session::DeleteVirtualFile(const tchar * filePath,bool registerToDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152092"></a>

## uba::Session::RegisterRoots

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 79 · prototype

```
RootsHandle uba::Session::RegisterRoots(const void * rootsData,uba::u64 rootsDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152093"></a>

## uba::Session::RegisterCustomService

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 82 · prototype

```
void uba::Session::RegisterCustomService(CustomServiceFunction && function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152094"></a>

## uba::Session::RegisterGetNextProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 85 · prototype

```
void uba::Session::RegisterGetNextProcess(GetNextProcessFunction && function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152095"></a>

## uba::Session::AddEnvironmentVariable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 87 · prototype

```
bool uba::Session::AddEnvironmentVariable(const tchar * name,const tchar * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152096"></a>

## uba::Session::GetOutputFileSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 89 · prototype

```
bool uba::Session::GetOutputFileSize(u64 & outSize,const tchar * filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152097"></a>

## uba::Session::GetOutputFileData

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 90 · prototype

```
bool uba::Session::GetOutputFileData(void * outData,const tchar * filePath,bool deleteInternalMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152098"></a>

## uba::Session::WriteOutputFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 91 · prototype

```
bool uba::Session::WriteOutputFile(const tchar * filePath,bool deleteInternalMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152099"></a>

## uba::Session::GetId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 93 · prototype

```
const tchar * uba::Session::GetId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152100"></a>

## uba::Session::GetActiveProcessCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 94 · prototype

```
u32 uba::Session::GetActiveProcessCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152101"></a>

## uba::Session::GetStorage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 95 · prototype

```
Storage & uba::Session::GetStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152102"></a>

## uba::Session::GetLogger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 96 · prototype

```
MutableLogger & uba::Session::GetLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152103"></a>

## uba::Session::GetLogWriter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 97 · prototype

```
LogWriter & uba::Session::GetLogWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152104"></a>

## uba::Session::GetWorkManager

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 98 · prototype

```
WorkManager & uba::Session::GetWorkManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152105"></a>

## uba::Session::GetTrace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 99 · prototype

```
Trace & uba::Session::GetTrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152106"></a>

## uba::Session::GetSearchPathCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 100 · prototype

```
SearchPathCache & uba::Session::GetSearchPathCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152107"></a>

## uba::Session::GetRules

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 101 · prototype

```
const ApplicationRules * uba::Session::GetRules(const ProcessStartInfo & si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152108"></a>

## uba::Session::GetTempPath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 102 · prototype

```
const tchar * uba::Session::GetTempPath()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152109"></a>

## uba::Session::GetRootDir

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 103 · prototype

```
const tchar * uba::Session::GetRootDir()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152110"></a>

## uba::Session::GetSessionDir

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 104 · prototype

```
const tchar * uba::Session::GetSessionDir()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152111"></a>

## uba::Session::ShouldStoreIntermediateFilesCompressed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 105 · function

```
bool uba::Session::ShouldStoreIntermediateFilesCompressed() const
```

AST · строки 105–105

```
105 Возвращает m_storeIntermediateFilesCompressed
```

<a id="sym-1152112"></a>

## uba::Session::WritePlaceholders

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 106 · function

```
bool uba::Session::WritePlaceholders() const
```

AST · строки 106–106

```
106 Возвращает m_writePlaceholders
```

<a id="sym-1152113"></a>

## uba::Session::HasDetailedtrace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 107 · function

```
bool uba::Session::HasDetailedtrace() const
```

AST · строки 107–107

```
107 Возвращает m_detailedTrace
```

<a id="sym-1152114"></a>

## uba::Session::AllowKeepFilesInMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 108 · function

```
bool uba::Session::AllowKeepFilesInMemory() const
```

AST · строки 108–108

```
108 Возвращает m_allowKeepFilesInMemory
```

<a id="sym-1152115"></a>

## uba::Session::SaveSnapshotOfTrace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 111 · prototype

```
bool uba::Session::SaveSnapshotOfTrace()
```

Комментарий исходника

```
Will write current state of trace directly to disk
```

<a id="sym-1152116"></a>

## uba::Session::~Session

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 113 · prototype

```
uba::Session::~Session()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152117"></a>

## uba::Session::CreateProcessId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 115 · prototype

```
u32 uba::Session::CreateProcessId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152118"></a>

## uba::Session::VirtualizePath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 117 · prototype

```
bool uba::Session::VirtualizePath(StringBufferBase & inOut,RootsHandle rootsHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152119"></a>

## uba::Session::DevirtualizePath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 118 · prototype

```
bool uba::Session::DevirtualizePath(StringBufferBase & inOut,RootsHandle rootsHandle,bool reportError=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152120"></a>

## uba::Session::DevirtualizeString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 119 · prototype

```
bool uba::Session::DevirtualizeString(TString & inOut,RootsHandle rootsHandle,bool allowPathsWithoutRoot,const tchar * hint=TC (""))
```

Реализация для этой записи пока не установлена.

<a id="sym-1152121"></a>

## uba::Session::PopulateLocalToIndexRoots

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 120 · prototype

```
bool uba::Session::PopulateLocalToIndexRoots(RootPaths & out,RootsHandle rootsHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152122"></a>

## uba::Session::PopulateOverlayFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 122 · prototype

```
bool uba::Session::PopulateOverlayFiles(DirectoryTableOverlay & overlay,StringView overlayFiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152123"></a>

## uba::Session::FlushDeadProcesses

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 124 · prototype

```
void uba::Session::FlushDeadProcesses(bool reapZombies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152124"></a>

## uba::Session::UpdateDirTableSnapshot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 126 · prototype

```
bool uba::Session::UpdateDirTableSnapshot(bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152125"></a>

## uba::Session::FixLogFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 128 · prototype

```
const tchar * uba::Session::FixLogFile(const tchar * logFile,StringBufferBase & temp,const tchar * processArguments,u32 processId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152126"></a>

## uba::Session::SetProcessAsIdle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 129 · prototype

```
void uba::Session::SetProcessAsIdle(ProcessImpl & process,BinaryReader & prevStats,u32 prevExitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152127"></a>

## uba::Session::Session

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 132 · prototype

```
uba::Session::Session(const SessionCreateInfo & info,const tchar * logPrefix,bool runningRemote,WorkManager & workManager)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152128"></a>

## uba::Session::Create

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 133 · prototype

```
bool uba::Session::Create(const SessionCreateInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152129"></a>

## uba::Session::ValidateStartInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 135 · prototype

```
void uba::Session::ValidateStartInfo(const ProcessStartInfo & startInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152130"></a>

## uba::Session::InternalRunProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 136 · prototype

```
ProcessHandle uba::Session::InternalRunProcess(const ProcessStartInfo & startInfo,bool async,ProcessImpl * parent,bool enableDetour,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152131"></a>

## uba::Session::ProcessAdded

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 137 · prototype

```
void uba::Session::ProcessAdded(Process & process,u32 sessionId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152132"></a>

## uba::Session::ProcessExited

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 138 · prototype

```
void uba::Session::ProcessExited(ProcessImpl & process,u64 executionTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152133"></a>

## uba::Session::PrintProcessStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 139 · prototype

```
void uba::Session::PrintProcessStats(ProcessStats & stats,const tchar * logName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152134"></a>

## uba::Session::GetFileMappingSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 140 · prototype

```
u32 uba::Session::GetFileMappingSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152135"></a>

## uba::Session::GetMemoryMapAlignment

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 141 · prototype

```
u32 uba::Session::GetMemoryMapAlignment(const StringView & fileName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152136"></a>

## uba::Session::GetMemoryMapAlignment

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 142 · prototype

```
u32 uba::Session::GetMemoryMapAlignment(const StringView & fileName,bool runningRemote) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152137"></a>

## uba::Session::Stats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 144 · prototype

```
SessionStats & uba::Session::Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152138"></a>

## uba::Session::GetBinaryModules

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 148 · prototype

```
bool uba::Session::GetBinaryModules(BinaryAndDeps & out,const tchar * application,bool isLinuxBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152139"></a>

## uba::Session::Free

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 149 · prototype

```
void uba::Session::Free(BinaryAndDeps & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152140"></a>

## uba::Session::IsRarelyRead

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 150 · prototype

```
bool uba::Session::IsRarelyRead(ProcessImpl & process,const StringView & fileName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152141"></a>

## uba::Session::IsMaybeReadAfterWritten

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 151 · prototype

```
bool uba::Session::IsMaybeReadAfterWritten(ProcessImpl & process,const StringView & fileName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152142"></a>

## uba::Session::IsKnownSystemFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 152 · prototype

```
bool uba::Session::IsKnownSystemFile(const tchar * applicationName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152143"></a>

## uba::Session::IsInTemp

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 153 · prototype

```
bool uba::Session::IsInTemp(StringView path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152144"></a>

## uba::Session::ShouldWriteToDisk

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 154 · prototype

```
bool uba::Session::ShouldWriteToDisk(StringView fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152145"></a>

## uba::Session::InvalidateCachedFileInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 155 · prototype

```
void uba::Session::InvalidateCachedFileInfo(const StringKey & fileNameKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152146"></a>

## uba::Session::AddFileMapping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 157 · prototype

```
u32 uba::Session::AddFileMapping(StringKey fileNameKey,const tchar * fileName,const tchar * newFileName,u64 fileSize=InvalidValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152147"></a>

## uba::Session::GetOrCreateMemoryMapFromFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 161 · prototype

```
bool uba::Session::GetOrCreateMemoryMapFromFile(MemoryMap & out,StringKey fileNameKey,const tchar * fileName,bool isCompressedCas,u64 alignment,const tchar * hint,ProcessImpl * requestingProcess,bool canBeFreed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152148"></a>

## uba::Session::GetOrCreateMemoryMapFromStorage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 162 · prototype

```
bool uba::Session::GetOrCreateMemoryMapFromStorage(MemoryMap & out,StringKey fileNameKey,const tchar * fileName,const CasKey & casKey,u64 alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152149"></a>

## uba::Session::ThreadGcFileMappings

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 163 · prototype

```
void uba::Session::ThreadGcFileMappings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152150"></a>

## uba::Session::PrepareProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 165 · prototype

```
bool uba::Session::PrepareProcess(ProcessImpl & process,bool isChild,StringBufferBase & outRealApplication,const tchar * & outRealWorkingDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152151"></a>

## uba::Session::GetProcessEnvironmentVariables

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 166 · prototype

```
Vector<tchar> & uba::Session::GetProcessEnvironmentVariables()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152152"></a>

## uba::Session::PrintSessionStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 167 · prototype

```
void uba::Session::PrintSessionStats(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152153"></a>

## uba::Session::RegisterVirtualFileInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 169 · prototype

```
bool uba::Session::RegisterVirtualFileInternal(const StringKey & fileNameKey,const StringView & filePath,const tchar * sourceFile,u64 sourceOffset,u64 sourceSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152154"></a>

## uba::Session::CreateVirtualFileInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 170 · prototype

```
bool uba::Session::CreateVirtualFileInternal(const StringKey & fileNameKey,const StringView & filePath,const void * memory,u64 memorySize,bool transient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152155"></a>

## uba::Session::RegisterVirtualFileInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 171 · prototype

```
bool uba::Session::RegisterVirtualFileInternal(const StringKey & fileNameKey,const StringView & filePath,SharedMemoryHandle memoryHandle,u64 mappingSize,u64 mappingOffset,bool transient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152156"></a>

## uba::Session::GetOutputFileSizeInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 173 · prototype

```
bool uba::Session::GetOutputFileSizeInternal(u64 & outSize,const StringKey & fileNameKey,StringView filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152157"></a>

## uba::Session::GetOutputFileDataInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 174 · prototype

```
bool uba::Session::GetOutputFileDataInternal(void * outData,const StringKey & fileNameKey,StringView filePath,bool deleteInternalMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152158"></a>

## uba::Session::WriteOutputFileInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 175 · prototype

```
bool uba::Session::WriteOutputFileInternal(const StringKey & fileNameKey,StringView filePath,bool deleteInternalMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152159"></a>

## uba::Session::ProcessThreadStart

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 177 · prototype

```
bool uba::Session::ProcessThreadStart(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152160"></a>

## uba::Session::ProcessNativeCreated

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 178 · prototype

```
bool uba::Session::ProcessNativeCreated(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152161"></a>

## uba::Session::ProcessCancelled

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 179 · prototype

```
bool uba::Session::ProcessCancelled(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152162"></a>

## uba::Session::GetInitResponse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 180 · prototype

```
bool uba::Session::GetInitResponse(InitResponse & out,const InitMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152163"></a>

## uba::Session::CreateFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 181 · prototype

```
bool uba::Session::CreateFile(CreateFileResponse & out,const CreateFileMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152164"></a>

## uba::Session::CreateFileForRead

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 182 · prototype

```
bool uba::Session::CreateFileForRead(CreateFileResponse & out,TrackWorkScope & tws,StringView fileName,StringKey fileNameKey,ProcessImpl & process,const ApplicationRules & rules)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152165"></a>

## uba::Session::CloseFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 183 · prototype

```
bool uba::Session::CloseFile(CloseFileResponse & out,const CloseFileMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152166"></a>

## uba::Session::DeleteFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 184 · prototype

```
bool uba::Session::DeleteFile(DeleteFileResponse & out,const DeleteFileMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152167"></a>

## uba::Session::CopyFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 185 · prototype

```
bool uba::Session::CopyFile(CopyFileResponse & out,const CopyFileMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152168"></a>

## uba::Session::MoveFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 186 · prototype

```
bool uba::Session::MoveFile(MoveFileResponse & out,const MoveFileMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152169"></a>

## uba::Session::Chmod

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 187 · prototype

```
bool uba::Session::Chmod(ChmodResponse & out,const ChmodMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152170"></a>

## uba::Session::Symlink

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 188 · prototype

```
bool uba::Session::Symlink(SymlinkResponse & out,const SymlinkMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152171"></a>

## uba::Session::CreateDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 189 · prototype

```
bool uba::Session::CreateDirectory(CreateDirectoryResponse & out,const CreateDirectoryMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152172"></a>

## uba::Session::RemoveDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 190 · prototype

```
bool uba::Session::RemoveDirectory(RemoveDirectoryResponse & out,const RemoveDirectoryMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152173"></a>

## uba::Session::GetFullFileName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 191 · prototype

```
bool uba::Session::GetFullFileName(GetFullFileNameResponse & out,const GetFullFileNameMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152174"></a>

## uba::Session::GetLongPathName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 192 · prototype

```
bool uba::Session::GetLongPathName(GetLongPathNameResponse & out,const GetLongPathNameMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152175"></a>

## uba::Session::GetListDirectoryInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 193 · prototype

```
bool uba::Session::GetListDirectoryInfo(ListDirectoryResponse & out,const StringView & dirName,const StringKey & dirKey,DirectoryTableOverlay * overlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152176"></a>

## uba::Session::WriteFilesToDisk

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 194 · prototype

```
bool uba::Session::WriteFilesToDisk(ProcessImpl & process,WrittenFile ** files,u32 fileCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152177"></a>

## uba::Session::AllocFailed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 195 · prototype

```
bool uba::Session::AllocFailed(Process & process,const tchar * allocType,u32 error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152178"></a>

## uba::Session::GetNextProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 196 · prototype

```
bool uba::Session::GetNextProcess(Process & process,bool & outNewProcess,bool & outShouldExit,NextProcessInfo & outNextProcess,u32 prevExitCode,BinaryReader & prevStats,u32 timeoutMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152179"></a>

## uba::Session::CustomMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 197 · prototype

```
bool uba::Session::CustomMessage(Process & process,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152180"></a>

## uba::Session::SHGetKnownFolderPath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 198 · prototype

```
bool uba::Session::SHGetKnownFolderPath(Process & process,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152181"></a>

## uba::Session::HostRun

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 199 · prototype

```
bool uba::Session::HostRun(BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152182"></a>

## uba::Session::GetSymbols

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 200 · prototype

```
bool uba::Session::GetSymbols(const tchar * application,bool isLinux,bool isArm,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152183"></a>

## uba::Session::CheckRemapping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 201 · prototype

```
bool uba::Session::CheckRemapping(ProcessImpl & process,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152184"></a>

## uba::Session::RunSpecialProgram

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 202 · prototype

```
bool uba::Session::RunSpecialProgram(ProcessImpl & process,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152185"></a>

## uba::Session::FlushWrittenFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 203 · prototype

```
bool uba::Session::FlushWrittenFiles(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152186"></a>

## uba::Session::UpdateEnvironment

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 204 · prototype

```
bool uba::Session::UpdateEnvironment(ProcessImpl & process,const StringView & reason,bool resetStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152187"></a>

## uba::Session::LogLine

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 205 · prototype

```
bool uba::Session::LogLine(ProcessImpl & process,const tchar * line,LogEntryType logType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152188"></a>

## uba::Session::EmergencyShutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 206 · prototype

```
void uba::Session::EmergencyShutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152189"></a>

## uba::Session::RemoveWrittenFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 210 · prototype

```
void uba::Session::RemoveWrittenFile(ProcessImpl & process,const StringKey & fileKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152190"></a>

## uba::Session::WriteFileToDisk

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 211 · prototype

```
bool uba::Session::WriteFileToDisk(ProcessImpl & process,WrittenFile & file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152191"></a>

## uba::Session::WriteMemoryToDisk

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 212 · prototype

```
bool uba::Session::WriteMemoryToDisk(FileAccessor & destinationFile,const void * fileMem,u64 fileSize,StringBufferBase * outWriteMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152192"></a>

## uba::Session::GetFileMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 213 · prototype

```
bool uba::Session::GetFileMemory(const Function<bool (const void *,u64)> & func,const StringKey & fileNameKey,StringView filePath,bool deleteInternalMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152193"></a>

## uba::Session::AddEnvironmentVariableNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 214 · prototype

```
void uba::Session::AddEnvironmentVariableNoLock(StringView key,StringView value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152194"></a>

## uba::Session::CopyImports

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 215 · prototype

```
bool uba::Session::CopyImports(BinaryAndDeps & out,const tchar * library,tchar * applicationDir,tchar * applicationDirEnd,UnorderedSet<TString> & handledImports,const tchar * const * loaderPaths,bool isLinuxBinary,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152195"></a>

## uba::Session::CreateProcessJobObject

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 216 · prototype

```
bool uba::Session::CreateProcessJobObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152196"></a>

## uba::Session::GetSessionInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 217 · prototype

```
void uba::Session::GetSessionInfo(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152197"></a>

## uba::Session::HasVfs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 219 · prototype

```
bool uba::Session::HasVfs(RootsHandle handle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152198"></a>

## uba::Session::WithVfs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 220 · prototype

```
RootsHandle uba::Session::WithVfs(RootsHandle key,bool vfs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152199"></a>

## uba::Session::GetRootsEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 222 · prototype

```
const RootsEntry * uba::Session::GetRootsEntry(RootsHandle rootsHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152200"></a>

## uba::Session::PopulateRootsEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 223 · prototype

```
void uba::Session::PopulateRootsEntry(RootsEntry & entry,const void * rootsData,uba::u64 rootsDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152201"></a>

## uba::Session::PopTempDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 225 · prototype

```
u32 uba::Session::PopTempDirectory(TString & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152202"></a>

## uba::Session::PushTempDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 226 · prototype

```
void uba::Session::PushTempDirectory(u32 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152203"></a>

## uba::Session::ClearTempDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 227 · prototype

```
void uba::Session::ClearTempDirectory(u32 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152204"></a>

## uba::Session::CreateSnapshot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 229 · prototype

```
bool uba::Session::CreateSnapshot(u32 currSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152205"></a>

## uba::Session::ReferenceDirTableSnapshot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 230 · prototype

```
DirTableSnapshot * uba::Session::ReferenceDirTableSnapshot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152206"></a>

## uba::Session::ReleaseDirTableSnapshot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 231 · prototype

```
void uba::Session::ReleaseDirTableSnapshot(DirTableSnapshot * snapshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152207"></a>

## uba::Session::ExtractSymbolsFromObjectFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 233 · prototype

```
bool uba::Session::ExtractSymbolsFromObjectFile(ProcessImpl & process,const tchar * fileName,const tchar * backedName,u64 fileSize,SharedMemoryHandle memoryHandle,u32 attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152208"></a>

## uba::Session::ExtractSymbolsForProcessTree

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 234 · prototype

```
bool uba::Session::ExtractSymbolsForProcessTree(ProcessImpl & rootProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152209"></a>

## uba::Session::DevirtualizeDepsFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 235 · prototype

```
bool uba::Session::DevirtualizeDepsFile(RootsHandle rootsHandle,MemoryBlock & destData,const void * sourceData,u64 sourceSize,bool escapeSpaces,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152210"></a>

## uba::Session::TryPatchBinary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 238 · prototype

```
bool uba::Session::TryPatchBinary(StringBufferBase & out,StringView in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152211"></a>

## uba::Session::TraceWrittenFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 241 · prototype

```
void uba::Session::TraceWrittenFile(u32 processId,const StringView & file,u64 size=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152212"></a>

## uba::Session::RunDependencyCrawler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 243 · prototype

```
void uba::Session::RunDependencyCrawler(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152213"></a>

## uba::Session::OpenFileForDependencyCrawler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 244 · prototype

```
bool uba::Session::OpenFileForDependencyCrawler(TrackWorkScope & tracker,StringView fileName,const DependencyCrawler::AccessFileFunc & func,bool & stopCrawling,ProcessHandle & ph,bool isLinkCrawler,const ApplicationRules & rules)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152214"></a>

## uba::Session::GetSessionId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 388 · prototype

```
u32 uba::Session::GetSessionId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152215"></a>

## uba::Session::StartSemaphoreService

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 389 · prototype

```
bool uba::Session::StartSemaphoreService()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152216"></a>

## uba::Session::StopSemaphoreService

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 390 · prototype

```
void uba::Session::StopSemaphoreService()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152217"></a>

## uba::Session::ThreadSemaphoreService

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 391 · prototype

```
void uba::Session::ThreadSemaphoreService()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152218"></a>

## uba::GenerateNameForProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 425 · prototype

```
void uba::GenerateNameForProcess(StringBufferBase & out,const tchar * arguments,u32 counterSuffix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152219"></a>

## uba::GetZone

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 426 · prototype

```
bool uba::GetZone(StringBufferBase & outZone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152220"></a>

## std::hash::operator ()

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSession.h, строка 703 · function

```
size_t std::hash::operator ()(const uba::ProcessHandle & g) const
```

Возвращает результат g.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–703

```
703 Возвращает g.GetHash()
```

<a id="sym-1152221"></a>

## uba::SessionClientCreateInfo::SessionClientCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 14 · prototype

```
uba::SessionClientCreateInfo::SessionClientCreateInfo(Storage & s,NetworkClient & c,LogWriter & writer=g_consoleLogWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152222"></a>

## uba::SessionClientCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 15 · prototype

```
void uba::SessionClientCreateInfo::Apply(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152223"></a>

## uba::SessionClient::SessionClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 40 · prototype

```
uba::SessionClient::SessionClient(const SessionClientCreateInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152224"></a>

## uba::SessionClient::~SessionClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 41 · prototype

```
uba::SessionClient::~SessionClient()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152225"></a>

## uba::SessionClient::Start

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 43 · prototype

```
bool uba::SessionClient::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152226"></a>

## uba::SessionClient::Stop

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 44 · prototype

```
void uba::SessionClient::Stop(bool wait=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152227"></a>

## uba::SessionClient::Wait

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 45 · prototype

```
bool uba::SessionClient::Wait(u32 milliseconds=0xFFFFFFFF,Event * wakeupEvent=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152228"></a>

## uba::SessionClient::SendSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 46 · prototype

```
void uba::SessionClient::SendSummary(const Function<void (Logger &)> & extraInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152229"></a>

## uba::SessionClient::SetIsTerminating

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 47 · prototype

```
void uba::SessionClient::SetIsTerminating(const tchar * reason=TC ("Terminating"),u64 delayMs=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152230"></a>

## uba::SessionClient::SetMaxProcessCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 48 · prototype

```
void uba::SessionClient::SetMaxProcessCount(u32 count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152231"></a>

## uba::SessionClient::SetMaxIdleTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 49 · prototype

```
void uba::SessionClient::SetMaxIdleTime(u32 seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152232"></a>

## uba::SessionClient::SetAllowSpawn

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 50 · prototype

```
void uba::SessionClient::SetAllowSpawn(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152233"></a>

## uba::SessionClient::GetBestPing

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 52 · prototype

```
u64 uba::SessionClient::GetBestPing()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152234"></a>

## uba::SessionClient::GetMaxProcessCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 53 · prototype

```
u32 uba::SessionClient::GetMaxProcessCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152235"></a>

## uba::SessionClient::GetDesiredConnectionCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 54 · prototype

```
u32 uba::SessionClient::GetDesiredConnectionCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152236"></a>

## uba::SessionClient::Exists

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 56 · prototype

```
bool uba::SessionClient::Exists(const StringView & path,u32 & outAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152237"></a>

## uba::SessionClient::SendNotification

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 58 · prototype

```
void uba::SessionClient::SendNotification(StringView text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152238"></a>

## uba::SessionClient::RetrieveCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 61 · prototype

```
bool uba::SessionClient::RetrieveCasFile(CasKey & outNewKey,u64 & outSize,const CasKey & casKey,StringKey keyHint,const tchar * hint,bool storeUncompressed,bool allowProxy=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152239"></a>

## uba::SessionClient::PrepareProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 63 · prototype

```
bool uba::SessionClient::PrepareProcess(ProcessImpl & process,bool isChild,StringBufferBase & outRealApplication,const tchar * & outRealWorkingDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152240"></a>

## uba::SessionClient::GetProcessEnvironmentVariables

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 64 · prototype

```
Vector<tchar> & uba::SessionClient::GetProcessEnvironmentVariables()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152241"></a>

## uba::SessionClient::ProcessThreadStart

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 65 · prototype

```
bool uba::SessionClient::ProcessThreadStart(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152242"></a>

## uba::SessionClient::CreateFileForRead

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 66 · prototype

```
bool uba::SessionClient::CreateFileForRead(CreateFileResponse & out,TrackWorkScope & tws,StringView fileName,StringKey fileNameKey,ProcessImpl & process,const ApplicationRules & rules)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152243"></a>

## uba::SessionClient::DeleteFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 67 · prototype

```
bool uba::SessionClient::DeleteFile(DeleteFileResponse & out,const DeleteFileMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152244"></a>

## uba::SessionClient::MoveFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 68 · prototype

```
bool uba::SessionClient::MoveFile(MoveFileResponse & out,const MoveFileMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152245"></a>

## uba::SessionClient::Chmod

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 69 · prototype

```
bool uba::SessionClient::Chmod(ChmodResponse & out,const ChmodMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152246"></a>

## uba::SessionClient::GetFullFileName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 70 · prototype

```
bool uba::SessionClient::GetFullFileName(GetFullFileNameResponse & out,const GetFullFileNameMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152247"></a>

## uba::SessionClient::GetLongPathName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 71 · prototype

```
bool uba::SessionClient::GetLongPathName(GetLongPathNameResponse & out,const GetLongPathNameMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152248"></a>

## uba::SessionClient::GetListDirectoryInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 72 · prototype

```
bool uba::SessionClient::GetListDirectoryInfo(ListDirectoryResponse & out,const StringView & dirName,const StringKey & dirKey,DirectoryTableOverlay * overlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152249"></a>

## uba::SessionClient::WriteFilesToDisk

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 73 · prototype

```
bool uba::SessionClient::WriteFilesToDisk(ProcessImpl & process,WrittenFile ** files,u32 fileCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152250"></a>

## uba::SessionClient::AllocFailed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 74 · prototype

```
bool uba::SessionClient::AllocFailed(Process & process,const tchar * allocType,u32 error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152251"></a>

## uba::SessionClient::PrintSessionStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 75 · prototype

```
void uba::SessionClient::PrintSessionStats(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152252"></a>

## uba::SessionClient::GetNextProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 76 · prototype

```
bool uba::SessionClient::GetNextProcess(Process & process,bool & outNewProcess,bool & outShouldExit,NextProcessInfo & outNextProcess,u32 prevExitCode,BinaryReader & statsReader,u32 timeoutMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152253"></a>

## uba::SessionClient::CustomMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 77 · prototype

```
bool uba::SessionClient::CustomMessage(Process & process,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152254"></a>

## uba::SessionClient::SHGetKnownFolderPath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 78 · prototype

```
bool uba::SessionClient::SHGetKnownFolderPath(Process & process,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152255"></a>

## uba::SessionClient::HostRun

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 79 · prototype

```
bool uba::SessionClient::HostRun(BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152256"></a>

## uba::SessionClient::GetSymbols

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 80 · prototype

```
bool uba::SessionClient::GetSymbols(const tchar * application,bool isLinux,bool isArm,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152257"></a>

## uba::SessionClient::FlushWrittenFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 81 · prototype

```
bool uba::SessionClient::FlushWrittenFiles(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152258"></a>

## uba::SessionClient::UpdateEnvironment

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 82 · prototype

```
bool uba::SessionClient::UpdateEnvironment(ProcessImpl & process,const StringView & reason,bool resetStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152259"></a>

## uba::SessionClient::LogLine

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 83 · prototype

```
bool uba::SessionClient::LogLine(ProcessImpl & process,const tchar * line,LogEntryType logType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152260"></a>

## uba::SessionClient::TraceSessionUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 85 · prototype

```
void uba::SessionClient::TraceSessionUpdate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152261"></a>

## uba::SessionClient::GetCasKeyForFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 90 · prototype

```
bool uba::SessionClient::GetCasKeyForFile(CasKey & out,u32 processId,const StringView & fileName,const StringKey & fileNameKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152262"></a>

## uba::SessionClient::ReadModules

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 91 · prototype

```
bool uba::SessionClient::ReadModules(List<ModuleInfo> & outModules,bool & outIsShebang,StringBufferBase & outVirtualApplication,u32 processId,StringView application,StringView workingDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152263"></a>

## uba::SessionClient::EnsureBinaryFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 92 · prototype

```
bool uba::SessionClient::EnsureBinaryFile(StringBufferBase & out,StringBufferBase & outVirtual,u32 processId,StringView fileName,const StringKey & fileNameKey,StringView applicationDir,StringView workingDir,const u8 * loaderPaths,u32 loaderPathsSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152264"></a>

## uba::SessionClient::WriteBinFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 93 · prototype

```
bool uba::SessionClient::WriteBinFile(StringBufferBase & out,const StringView & binaryName,const CasKey & casKey,const KeyToString & applicationDir,u32 fileAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152265"></a>

## uba::SessionClient::ShouldSend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 94 · prototype

```
bool uba::SessionClient::ShouldSend(ProcessImpl & process,StringView path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152266"></a>

## uba::SessionClient::SendFileSystemOperations

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 95 · prototype

```
bool uba::SessionClient::SendFileSystemOperations(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152267"></a>

## uba::SessionClient::SendFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 96 · prototype

```
bool uba::SessionClient::SendFiles(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152268"></a>

## uba::SessionClient::SendFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 97 · prototype

```
bool uba::SessionClient::SendFile(WrittenFile & file,u32 processId,bool keepMappingInMemory,bool compressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152269"></a>

## uba::SessionClient::SendUpdateDirectoryTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 98 · prototype

```
bool uba::SessionClient::SendUpdateDirectoryTable(StackBinaryReader<SendMaxSize> & reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152270"></a>

## uba::SessionClient::UpdateDirectoryTableFromServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 99 · prototype

```
bool uba::SessionClient::UpdateDirectoryTableFromServer(StackBinaryReader<SendMaxSize> & reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152271"></a>

## uba::SessionClient::SendUpdateNameToHashTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 100 · prototype

```
bool uba::SessionClient::SendUpdateNameToHashTable(StackBinaryReader<SendMaxSize> & reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152272"></a>

## uba::SessionClient::UpdateNameToHashTableFromServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 101 · prototype

```
bool uba::SessionClient::UpdateNameToHashTableFromServer(StackBinaryReader<SendMaxSize> & reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152273"></a>

## uba::SessionClient::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 102 · prototype

```
void uba::SessionClient::Connect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152274"></a>

## uba::SessionClient::BuildEnvironmentVariables

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 103 · prototype

```
void uba::SessionClient::BuildEnvironmentVariables(BinaryReader & reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152275"></a>

## uba::SessionClient::SendProcessAvailable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 104 · prototype

```
bool uba::SessionClient::SendProcessAvailable(Vector<InternalProcessStartInfo> & outStartInfos,Vector<u32> & outCancelled,float availableWeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152276"></a>

## uba::SessionClient::SendGetNextMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 105 · prototype

```
bool uba::SessionClient::SendGetNextMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152277"></a>

## uba::SessionClient::CancelGetNextMessageQueue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 106 · prototype

```
void uba::SessionClient::CancelGetNextMessageQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152278"></a>

## uba::SessionClient::HandleGetNextResponse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 107 · prototype

```
bool uba::SessionClient::HandleGetNextResponse(BinaryReader & reader,u32 processId,bool & outNewProcess,bool & outShouldExit,NextProcessInfo & outNextProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152279"></a>

## uba::SessionClient::SendReturnProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 108 · prototype

```
void uba::SessionClient::SendReturnProcess(u32 processId,const tchar * reason,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152280"></a>

## uba::SessionClient::SendProcessInputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 109 · prototype

```
bool uba::SessionClient::SendProcessInputs(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152281"></a>

## uba::SessionClient::SendProcessFinished

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 110 · prototype

```
bool uba::SessionClient::SendProcessFinished(ProcessImpl & process,u32 exitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152282"></a>

## uba::SessionClient::SendPing

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 111 · prototype

```
void uba::SessionClient::SendPing(u64 memAvail,u64 memTotal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152283"></a>

## uba::SessionClient::SendLogEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 112 · prototype

```
void uba::SessionClient::SendLogEntry(StringView text,LogEntryType type=LogEntryType_Info,bool ack=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152284"></a>

## uba::SessionClient::SendRootsHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 113 · prototype

```
bool uba::SessionClient::SendRootsHandle(RootsHandle rootsHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152285"></a>

## uba::SessionClient::SendLogFilesToServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 114 · prototype

```
void uba::SessionClient::SendLogFilesToServer(ProcessImpl & pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152286"></a>

## uba::SessionClient::GetLogFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 115 · prototype

```
void uba::SessionClient::GetLogFiles(List<WrittenFile> & outLogFiles,ProcessImpl & pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152287"></a>

## uba::SessionClient::GetLogFileName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 116 · prototype

```
void uba::SessionClient::GetLogFileName(StringBufferBase & out,const tchar * logFile,const tchar * arguments,u32 processId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152288"></a>

## uba::SessionClient::WriteLogLines

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 117 · prototype

```
u32 uba::SessionClient::WriteLogLines(BinaryWriter & writer,ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152289"></a>

## uba::SessionClient::ParseDirectoryTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 118 · prototype

```
bool uba::SessionClient::ParseDirectoryTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152290"></a>

## uba::SessionClient::EntryExists

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 119 · prototype

```
bool uba::SessionClient::EntryExists(StringView path,DirTableOffset & outTableOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152291"></a>

## uba::SessionClient::RunSpeedTest

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 120 · prototype

```
void uba::SessionClient::RunSpeedTest(StringView args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152292"></a>

## uba::SessionClient::ThreadCreateProcessLoop

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionClient.h, строка 122 · prototype

```
void uba::SessionClient::ThreadCreateProcessLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152293"></a>

## uba::SessionCreateInfo::SessionCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionCreateInfo.h, строка 15 · function

```
uba::SessionCreateInfo::SessionCreateInfo(Storage & s,LogWriter & w=g_consoleLogWriter)
```

AST · строки 15–15

```
15 Инициализирует — : storage(s), logWriter(w)
15 Пустое тело функции.
```

<a id="sym-1152294"></a>

## uba::SessionCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionCreateInfo.h, строка 17 · prototype

```
void uba::SessionCreateInfo::Apply(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152295"></a>

## uba::SessionServer::SessionServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 20 · prototype

```
uba::SessionServer::SessionServer(const SessionServerCreateInfo & info,const u8 * environment=nullptr,u32 environmentSize=0)
```

Комментарий исходника

```
Ctor/dtor. "environmnent" should be an array of utf8-written strings. This is really only needed for posix platforms where process is a c# process
```

<a id="sym-1152296"></a>

## uba::SessionServer::~SessionServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 21 · prototype

```
uba::SessionServer::~SessionServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152297"></a>

## uba::SessionServer::RunProcessRemote

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 28 · prototype

```
ProcessHandle uba::SessionServer::RunProcessRemote(const ProcessStartInfo & startInfo,float weight=1.0f,const void * knownInputs=nullptr,u32 knownInputsCount=0,bool canCrossArchitecture=false,bool canCrossPlatform=false)
```

Комментарий исходника

```
Run process remotely.
startInfo contains info about the process to run remotely
weight is the expected core usage of the process. If processes are multithreaded it makes sense to increase weight. As an example, in UnrealBuildTool we see cl.exe as 1.5 and clang.exe as 1.0
knownInputs is a memory block with null terminated tchar strings followed by an empty null terminated string to end. knownInputsCount is the number of strings in the memory block
strings should be absolute or relative to working dir.
```

<a id="sym-1152298"></a>

## uba::SessionServer::RunProcessRacing

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 33 · prototype

```
ProcessHandle uba::SessionServer::RunProcessRacing(const ProcessToRaceCallback & callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152299"></a>

## uba::SessionServer::DisableRemoteExecution

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 36 · prototype

```
void uba::SessionServer::DisableRemoteExecution()
```

Комментарий исходника

```
Disable remote execution. This will tell all clients to stop taking on new processes and disconnect as soon as their current processes are finished
```

<a id="sym-1152300"></a>

## uba::SessionServer::IsRemoteExecutionDisabled

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 37 · prototype

```
bool uba::SessionServer::IsRemoteExecutionDisabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152301"></a>

## uba::SessionServer::ReenableRemoteExecution

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 38 · prototype

```
void uba::SessionServer::ReenableRemoteExecution()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152302"></a>

## uba::SessionServer::DisableRemoteExecutionOnAgent

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 39 · prototype

```
bool uba::SessionServer::DisableRemoteExecutionOnAgent(const tchar * agentName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152303"></a>

## uba::SessionServer::SetCustomCasKeyFromTrackedInputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 44 · prototype

```
void uba::SessionServer::SetCustomCasKeyFromTrackedInputs(const tchar * fileName,const tchar * workingDir,const u8 * trackedInputs,u32 trackedInputsBytes)
```

Комментарий исходника

```
This can be used to set a custom cas key based on a file and its inputs. Can be used for non-deterministic outputs to still be able to use cached cas content on clients
For example, when a pch is built on the host we can use all the input involved to create the pch and use that as the cas key for the resulting huge file
This means that if a remote machine has a pch from an older run where all the input matches, it can reuse the cas content even though the output differs
```

<a id="sym-1152304"></a>

## uba::SessionServer::GetCasKeyFromTrackedInputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 45 · prototype

```
bool uba::SessionServer::GetCasKeyFromTrackedInputs(CasKey & out,const tchar * fileName,const tchar * workingDir,const u8 * data,u32 dataLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152305"></a>

## uba::SessionServer::SetRemoteProcessSlotAvailableEvent

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 49 · prototype

```
void uba::SessionServer::SetRemoteProcessSlotAvailableEvent(const RemoteProcessAvailableCallback & remoteProcessSlotAvailableEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152306"></a>

## uba::SessionServer::SetRemoteProcessReturnedEvent

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 52 · prototype

```
void uba::SessionServer::SetRemoteProcessReturnedEvent(const Function<void (Process &)> & remoteProcessReturnedEvent)
```

Комментарий исходника

```
Callback that is called when process is returned. This could be because a client unexpectedly disconnected or is running out of memory
```

<a id="sym-1152307"></a>

## uba::SessionServer::SetNativeProcessCreatedFunc

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 55 · prototype

```
void uba::SessionServer::SetNativeProcessCreatedFunc(const Function<void (ProcessImpl &)> & func)
```

Комментарий исходника

```
Callback that is called when process is returned. This could be because a client unexpectedly disconnected or is running out of memory
```

<a id="sym-1152308"></a>

## uba::SessionServer::WaitOnAllTasks

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 58 · prototype

```
void uba::SessionServer::WaitOnAllTasks()
```

Комментарий исходника

```
Wait for all queued up/active tasks to finish
```

<a id="sym-1152309"></a>

## uba::SessionServer::WaitOnAllClients

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 61 · prototype

```
void uba::SessionServer::WaitOnAllClients()
```

Комментарий исходника

```
Wait for all clients to disconnect.
```

<a id="sym-1152310"></a>

## uba::SessionServer::SetMaxRemoteProcessCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 64 · prototype

```
void uba::SessionServer::SetMaxRemoteProcessCount(u32 count)
```

Комментарий исходника

```
Can be used to hint the session how many processes (that can run remotely that are left.. session can then start disabling remote execution on clients not needed anymore
```

<a id="sym-1152311"></a>

## uba::SessionServer::BeginExternalProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 67 · prototype

```
u32 uba::SessionServer::BeginExternalProcess(const tchar * description,const tchar * breadcrumbs=TC (""))
```

Комментарий исходника

```
Report an external process just to get it visible in the trace stream/visualizer. Returns an unique id that should be sent in to EndExternalProcess
```

<a id="sym-1152312"></a>

## uba::SessionServer::EndExternalProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 70 · prototype

```
void uba::SessionServer::EndExternalProcess(u32 id,u32 exitCode)
```

Комментарий исходника

```
End external process.
```

<a id="sym-1152313"></a>

## uba::SessionServer::UpdateProgress

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 73 · prototype

```
void uba::SessionServer::UpdateProgress(u32 processesTotal,u32 processesDone,u32 errorCount)
```

Комментарий исходника

```
Update progress. Will show in visualizer
```

<a id="sym-1152314"></a>

## uba::SessionServer::UpdateStatus

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 76 · prototype

```
void uba::SessionServer::UpdateStatus(u32 statusRow,u32 statusColumn,const tchar * statusText,LogEntryType statusType,const tchar * statusLink)
```

Комментарий исходника

```
Add external status information to trace stream. Will show in visualizer
```

<a id="sym-1152315"></a>

## uba::SessionServer::AddProcessBreadcrumbs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 79 · prototype

```
void uba::SessionServer::AddProcessBreadcrumbs(u32 processId,const tchar * breadcrumbs,bool deleteOld=false)
```

Комментарий исходника

```
Add additional breadcrumbs to process. Can be done while process is running or after it is done
```

<a id="sym-1152316"></a>

## uba::SessionServer::GetServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 82 · prototype

```
NetworkServer & uba::SessionServer::GetServer()
```

Комментарий исходника

```
Get the network server used by this session
```

<a id="sym-1152317"></a>

## uba::SessionServer::RegisterNetworkTrafficProvider

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 86 · prototype

```
void uba::SessionServer::RegisterNetworkTrafficProvider(u64 key,const NetworkTrafficProvider & provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152318"></a>

## uba::SessionServer::UnregisterNetworkTrafficProvider

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 87 · prototype

```
void uba::SessionServer::UnregisterNetworkTrafficProvider(u64 key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152319"></a>

## uba::SessionServer::RegisterCrossArchitectureMapping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 90 · prototype

```
bool uba::SessionServer::RegisterCrossArchitectureMapping(const tchar * from,const tchar * to)
```

Комментарий исходника

```
Register mappings for cross architecture helpers (helpers with different architecture will use the mapping)
```

<a id="sym-1152320"></a>

## uba::SessionServer::SetOuterScheduler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 92 · prototype

```
void uba::SessionServer::SetOuterScheduler(Scheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152321"></a>

## uba::SessionServer::GetOuterScheduler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 93 · prototype

```
Scheduler * uba::SessionServer::GetOuterScheduler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152322"></a>

## uba::SessionServer::GetRemoteTraceEnabled

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 95 · prototype

```
bool uba::SessionServer::GetRemoteTraceEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152323"></a>

## uba::SessionServer::GetNewestLocalProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 97 · prototype

```
ProcessHandle uba::SessionServer::GetNewestLocalProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152324"></a>

## uba::SessionServer::WasEverConnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 98 · prototype

```
bool uba::SessionServer::WasEverConnected()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152325"></a>

## uba::SessionServer::OnDisconnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 103 · prototype

```
void uba::SessionServer::OnDisconnected(const Guid & clientUid,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152326"></a>

## uba::SessionServer::StoreCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 108 · prototype

```
UBA_SESSION_MESSAGES bool uba::SessionServer::StoreCasFile(CasKey & out,const StringKey & fileNameKey,const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152327"></a>

## uba::SessionServer::WriteDirectoryTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 109 · prototype

```
bool uba::SessionServer::WriteDirectoryTable(ClientSession & session,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152328"></a>

## uba::SessionServer::WriteNameToHashTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 110 · prototype

```
bool uba::SessionServer::WriteNameToHashTable(BinaryReader & reader,BinaryWriter & writer,u32 requestedSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152329"></a>

## uba::SessionServer::DequeueProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 115 · prototype

```
RemoteProcess * uba::SessionServer::DequeueProcess(ClientSession & session,u32 sessionId,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152330"></a>

## uba::SessionServer::OnCancelled

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 116 · prototype

```
void uba::SessionServer::OnCancelled(RemoteProcess * process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152331"></a>

## uba::SessionServer::OnRaceLost

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 117 · prototype

```
void uba::SessionServer::OnRaceLost(RemoteProcess & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152332"></a>

## uba::SessionServer::ProcessRemoved

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 118 · prototype

```
ProcessHandle uba::SessionServer::ProcessRemoved(u32 processId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152333"></a>

## uba::SessionServer::GetProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 120 · prototype

```
ProcessHandle uba::SessionServer::GetProcess(u32 processId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152334"></a>

## uba::SessionServer::GetProcessDescription

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 121 · prototype

```
TString uba::SessionServer::GetProcessDescription(u32 processId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152335"></a>

## uba::SessionServer::ProcessNativeCreated

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 123 · prototype

```
bool uba::SessionServer::ProcessNativeCreated(ProcessImpl & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152336"></a>

## uba::SessionServer::CreateFileForRead

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 124 · prototype

```
bool uba::SessionServer::CreateFileForRead(CreateFileResponse & out,TrackWorkScope & tws,StringView fileName,StringKey fileNameKey,ProcessImpl & process,const ApplicationRules & rules)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152337"></a>

## uba::SessionServer::GetOutputFileSizeInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 125 · prototype

```
bool uba::SessionServer::GetOutputFileSizeInternal(u64 & outSize,const StringKey & fileNameKey,StringView filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152338"></a>

## uba::SessionServer::GetOutputFileDataInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 126 · prototype

```
bool uba::SessionServer::GetOutputFileDataInternal(void * outData,const StringKey & fileNameKey,StringView filePath,bool deleteInternalMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152339"></a>

## uba::SessionServer::WriteOutputFileInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 127 · prototype

```
bool uba::SessionServer::WriteOutputFileInternal(const StringKey & fileNameKey,StringView filePath,bool deleteInternalMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152340"></a>

## uba::SessionServer::FileEntryAdded

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 128 · prototype

```
void uba::SessionServer::FileEntryAdded(StringKey fileNameKey,u64 lastWritten,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152341"></a>

## uba::SessionServer::RunSpecialProgram

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 129 · prototype

```
bool uba::SessionServer::RunSpecialProgram(ProcessImpl & process,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152342"></a>

## uba::SessionServer::PrintSessionStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 130 · prototype

```
void uba::SessionServer::PrintSessionStats(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152343"></a>

## uba::SessionServer::WriteReceivedFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 133 · prototype

```
bool uba::SessionServer::WriteReceivedFile(ReceivedFile & file,RemoteProcess * process,const ConnectionInfo & connectionInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152344"></a>

## uba::SessionServer::WriteReceivedFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 134 · prototype

```
bool uba::SessionServer::WriteReceivedFiles(Vector<ReceivedFile> & receivedFiles,RemoteProcess & process,Timer & writeFilesTimer,const ConnectionInfo & connectionInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152345"></a>

## uba::SessionServer::SkipReceivedFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 135 · prototype

```
void uba::SessionServer::SkipReceivedFiles(Vector<ReceivedFile> & receivedFiles,const ConnectionInfo & connectionInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152346"></a>

## uba::SessionServer::ReleaseReceivedFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 136 · prototype

```
void uba::SessionServer::ReleaseReceivedFiles(Vector<ReceivedFile> & receivedFiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152347"></a>

## uba::SessionServer::TraceSessionUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 138 · prototype

```
void uba::SessionServer::TraceSessionUpdate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152348"></a>

## uba::SessionServer::WriteRemoteEnvironmentVariables

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 140 · prototype

```
void uba::SessionServer::WriteRemoteEnvironmentVariables(BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152349"></a>

## uba::SessionServer::InitializeNameToHashTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 141 · prototype

```
bool uba::SessionServer::InitializeNameToHashTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152350"></a>

## uba::SessionServer::SessionServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 242 · prototype

```
uba::SessionServer::SessionServer(const SessionServer &)
```

Явное объявление · строки 242–242

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1152351"></a>

## uba::SessionServer::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServer.h, строка 243 · prototype

```
void uba::SessionServer::operator =(const SessionServer &)
```

Явное объявление · строки 243–243

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1152352"></a>

## uba::SessionServerCreateInfo::SessionServerCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServerCreateInfo.h, строка 13 · function

```
uba::SessionServerCreateInfo::SessionServerCreateInfo(Storage & s,NetworkServer & c,LogWriter & writer=g_consoleLogWriter)
```

AST · строки 13–13

```
13 Инициализирует — : SessionCreateInfo(s, writer), server(c)
13 Пустое тело функции.
```

<a id="sym-1152353"></a>

## uba::SessionServerCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSessionServerCreateInfo.h, строка 15 · prototype

```
void uba::SessionServerCreateInfo::Apply(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152354"></a>

## uba::SharedMemoryAllocator::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 26 · prototype

```
bool uba::SharedMemoryAllocator::Init(u64 capacity,u64 commitStepSize=16ull* 1024* 1024,const tchar * tempFile=TC (""),bool tempFileSparse=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152355"></a>

## uba::SharedMemoryAllocator::Deinit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 27 · prototype

```
void uba::SharedMemoryAllocator::Deinit(bool keepFileMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152356"></a>

## uba::SharedMemoryAllocator::Reserve

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 28 · prototype

```
void uba::SharedMemoryAllocator::Reserve(u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152357"></a>

## uba::SharedMemoryAllocator::operator SharedMemoryAllocatorHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 30 · prototype

```
uba::SharedMemoryAllocator::operator SharedMemoryAllocatorHandle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152358"></a>

## uba::SharedMemoryAllocator::GetCapacity

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 31 · prototype

```
u64 uba::SharedMemoryAllocator::GetCapacity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152359"></a>

## uba::SharedMemoryAllocator::GetUsed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 32 · prototype

```
u64 uba::SharedMemoryAllocator::GetUsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152360"></a>

## uba::SharedMemoryAllocator::CreateHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 34 · prototype

```
SharedMemoryHandle uba::SharedMemoryAllocator::CreateHandle(Logger & logger,const tchar * hint,bool priority=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152361"></a>

## uba::SharedMemoryAllocator::DuplicateHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 35 · prototype

```
SharedMemoryHandle uba::SharedMemoryAllocator::DuplicateHandle(SharedMemoryHandle handle,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152362"></a>

## uba::SharedMemoryAllocator::ClearHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 36 · prototype

```
void uba::SharedMemoryAllocator::ClearHandle(SharedMemoryHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152363"></a>

## uba::SharedMemoryAllocator::CloseHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 37 · prototype

```
void uba::SharedMemoryAllocator::CloseHandle(Logger & logger,SharedMemoryHandle handle,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152364"></a>

## uba::SharedMemoryAllocator::ExtendMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 39 · prototype

```
void uba::SharedMemoryAllocator::ExtendMemory(BinaryWriter & out,SharedMemoryHandle handle,u64 size,const tchar * hint=TC (""),bool zeroMemory=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152365"></a>

## uba::SharedMemoryAllocator::ExtendMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 40 · prototype

```
void uba::SharedMemoryAllocator::ExtendMemory(SharedMemoryHandle handle,u64 size,const tchar * hint=TC (""),bool zeroMemory=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152366"></a>

## uba::SharedMemoryAllocator::ExtendMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 41 · prototype

```
void uba::SharedMemoryAllocator::ExtendMemory(SharedMemoryView & view,SharedMemoryHandle handle,u64 size,const tchar * hint=TC (""),bool zeroMemory=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152367"></a>

## uba::SharedMemoryAllocator::TrimMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 42 · prototype

```
void uba::SharedMemoryAllocator::TrimMemory(SharedMemoryHandle handle,u64 usedSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152368"></a>

## uba::SharedMemoryAllocator::ReserveMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 44 · prototype

```
u8 * uba::SharedMemoryAllocator::ReserveMemory(SharedMemoryHandle handle,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152369"></a>

## uba::SharedMemoryAllocator::CommitMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 45 · prototype

```
void uba::SharedMemoryAllocator::CommitMemory(SharedMemoryHandle handle,u64 offset,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152370"></a>

## uba::SharedMemoryAllocator::DecommitMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 46 · prototype

```
void uba::SharedMemoryAllocator::DecommitMemory(SharedMemoryHandle handle,u64 offset,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152371"></a>

## uba::SharedMemoryAllocator::UnreserveMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 47 · prototype

```
void uba::SharedMemoryAllocator::UnreserveMemory(SharedMemoryHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152372"></a>

## uba::SharedMemoryAllocator::GetCommitted

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 49 · prototype

```
u64 uba::SharedMemoryAllocator::GetCommitted(SharedMemoryHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152373"></a>

## uba::SharedMemoryAllocator::GetRefCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 50 · prototype

```
u64 uba::SharedMemoryAllocator::GetRefCount(SharedMemoryHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152374"></a>

## uba::SharedMemoryAllocator::GetFileMappingBackend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 51 · prototype

```
FileMappingBackend & uba::SharedMemoryAllocator::GetFileMappingBackend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152375"></a>

## uba::SharedMemoryAllocator::WriteViewSlices

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 53 · prototype

```
void uba::SharedMemoryAllocator::WriteViewSlices(BinaryWriter & out,SharedMemoryHandle handle,u64 offset=0,u64 size=~0llu)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152376"></a>

## uba::SharedMemoryAllocator::MapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 54 · prototype

```
bool uba::SharedMemoryAllocator::MapView(SharedMemoryView & view,SharedMemoryHandle handle,const tchar * hint,SharedMemoryMapType mapType=SharedMemoryMapType_ReadOnly,u64 offset=0,u64 size=~0llu)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152377"></a>

## uba::SharedMemoryAllocator::MapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 57 · prototype

```
u8 * uba::SharedMemoryAllocator::MapView(SharedMemoryHandle handle,const tchar * hint,SharedMemoryMapType mapType=SharedMemoryMapType_ReadOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152378"></a>

## uba::SharedMemoryAllocator::UnmapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 58 · prototype

```
void uba::SharedMemoryAllocator::UnmapView(SharedMemoryHandle handle,u8 * memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152379"></a>

## uba::SharedMemoryAllocator::TraceStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 61 · prototype

```
void uba::SharedMemoryAllocator::TraceStats(Trace & trace,u32 startRow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152380"></a>

## uba::SharedMemoryAllocator::SharedMemoryAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 63 · prototype

```
uba::SharedMemoryAllocator::SharedMemoryAllocator(Logger & logger,FileMappingBackend & fileMappingBackend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152381"></a>

## uba::SharedMemoryAllocator::~SharedMemoryAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 64 · prototype

```
uba::SharedMemoryAllocator::~SharedMemoryAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152382"></a>

## uba::SharedMemoryAllocator::RegisterExternalMapping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 67 · prototype

```
SharedMemoryHandle uba::SharedMemoryAllocator::RegisterExternalMapping(FileMappingHandle file)
```

Комментарий исходника

```
This is really ugly. But very contained for virtual file mappings
```

<a id="sym-1152383"></a>

## uba::SharedMemoryAllocator::IsExternalMapping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 68 · prototype

```
bool uba::SharedMemoryAllocator::IsExternalMapping(SharedMemoryHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152384"></a>

## uba::SharedMemoryAllocator::UnmapExternalMapping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 69 · prototype

```
void uba::SharedMemoryAllocator::UnmapExternalMapping(SharedMemoryHandle handle,u8 * memory,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152385"></a>

## uba::SharedMemoryAllocator::GetHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 75 · prototype

```
InternalHandle & uba::SharedMemoryAllocator::GetHandle(SharedMemoryHandle h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152386"></a>

## uba::SharedMemoryAllocator::ReleaseHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 76 · prototype

```
void uba::SharedMemoryAllocator::ReleaseHandle(SharedMemoryHandle h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152387"></a>

## uba::SharedMemoryAllocator::ExtendHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 77 · prototype

```
void uba::SharedMemoryAllocator::ExtendHandle(InternalHandle & handle,u64 size,const tchar * hint,bool zeroMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152388"></a>

## uba::SharedMemoryAllocator::ClearHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 78 · prototype

```
void uba::SharedMemoryAllocator::ClearHandle(InternalHandle & handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152389"></a>

## uba::SharedMemoryAllocator::AllocateNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 79 · prototype

```
Slice uba::SharedMemoryAllocator::AllocateNoLock(u64 desiredSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152390"></a>

## uba::SharedMemoryAllocator::FreeNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 80 · prototype

```
void uba::SharedMemoryAllocator::FreeNoLock(Slice slice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152391"></a>

## uba::SharedMemoryAllocator::SizeAndOffset::operator <

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 99 · function

```
bool uba::SharedMemoryAllocator::SizeAndOffset::operator <(const SizeAndOffset & o) const
```

AST · строки 99–99

```
99 Возвращает size != o.size ? size < o.size : offset < o.offset
```

<a id="sym-1152392"></a>

## uba::SharedMemoryAllocator::SharedMemoryAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 107 · prototype

```
uba::SharedMemoryAllocator::SharedMemoryAllocator(const SharedMemoryAllocator &)
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1152393"></a>

## uba::SharedMemoryAllocator::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 108 · prototype

```
SharedMemoryAllocator & uba::SharedMemoryAllocator::operator =(const SharedMemoryAllocator &)
```

Явное объявление · строки 108–108

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1152394"></a>

## uba::GetMappingString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSharedMemoryAllocator.h, строка 119 · prototype

```
void uba::GetMappingString(StringBufferBase & out,SharedMemoryHandle handle,u64 offset,bool canBeFreed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152395"></a>

## uba::Socket::operator ==

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 11 · function

```
bool uba::Socket::operator ==(const Socket & o) const
```

Результат определяет оператор == для левого операнда internal и правого операнда o.internal.

AST · строки 11–11

```
11 Возвращает internal == o.internal
```

<a id="sym-1152396"></a>

## uba::ToPlatformSocket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 15 · function

```
SOCKET uba::ToPlatformSocket(Socket socket)
```

AST · строки 15–15

```
15 Возвращает (SOCKET)socket.internal
```

<a id="sym-1152397"></a>

## uba::FromPlatformSocket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 16 · function

```
Socket uba::FromPlatformSocket(SOCKET socket)
```

AST · строки 16–16

```
16 Возвращает { u64(socket) }
```

<a id="sym-1152398"></a>

## uba::ToPlatformSocket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 18 · function

```
int uba::ToPlatformSocket(Socket socket)
```

AST · строки 18–18

```
18 Возвращает (int)socket.internal
```

<a id="sym-1152399"></a>

## uba::FromPlatformSocket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 19 · function

```
Socket uba::FromPlatformSocket(int socket)
```

AST · строки 19–19

```
19 Возвращает { u64(socket) }
```

<a id="sym-1152400"></a>

## uba::SocketCreate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 47 · prototype

```
Socket uba::SocketCreate(int family=AF_INET,int type=SOCK_STREAM,int protocol=IPPROTO_TCP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152401"></a>

## uba::SocketConnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 48 · prototype

```
int uba::SocketConnect(Socket s,const sockaddr * addr,u32 addrSize,bool isBlocking=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152402"></a>

## uba::SocketClose

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 49 · prototype

```
int uba::SocketClose(Socket s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152403"></a>

## uba::SocketSetBlocking

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 50 · prototype

```
int uba::SocketSetBlocking(Socket s,bool blocking)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152404"></a>

## uba::SocketReuseAddr

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 51 · prototype

```
int uba::SocketReuseAddr(Socket s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152405"></a>

## uba::SocketBind

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 52 · prototype

```
int uba::SocketBind(Socket s,const sockaddr * addr,u32 addrSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152406"></a>

## uba::SocketListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 53 · prototype

```
int uba::SocketListen(Socket s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152407"></a>

## uba::SocketSetKeepAlive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 54 · prototype

```
int uba::SocketSetKeepAlive(Socket s,int keepAliveTime,int keepAliveTimeInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152408"></a>

## uba::SocketSetUserTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 55 · prototype

```
int uba::SocketSetUserTimeout(Socket s,int timeoutMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152409"></a>

## uba::SocketGetLastError

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 56 · prototype

```
int uba::SocketGetLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152410"></a>

## uba::SocketSetNoDelay

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 57 · prototype

```
int uba::SocketSetNoDelay(Socket s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152411"></a>

## uba::SocketSetLinger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 58 · prototype

```
int uba::SocketSetLinger(Socket s,int lingerSeconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152412"></a>

## uba::SocketSetTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 59 · prototype

```
int uba::SocketSetTimeout(Socket s,int timeoutMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152413"></a>

## uba::SocketSetRecvBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 60 · prototype

```
int uba::SocketSetRecvBuf(Socket s,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152414"></a>

## uba::SocketSetSendBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 61 · prototype

```
int uba::SocketSetSendBuf(Socket s,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152415"></a>

## uba::SocketSetPriority

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 62 · prototype

```
int uba::SocketSetPriority(Socket s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152416"></a>

## uba::SocketPoll

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 63 · prototype

```
int uba::SocketPoll(Socket s,int events,int timeoutMs,int * outRevents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152417"></a>

## uba::SocketPoll2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 64 · prototype

```
int uba::SocketPoll2(Socket s,int events,int timeoutMs,Socket wakeupSocket,int * outRevents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152418"></a>

## uba::SocketCreateWakeupSocket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 65 · prototype

```
Socket uba::SocketCreateWakeupSocket()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152419"></a>

## uba::SocketWakeup

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 66 · prototype

```
int uba::SocketWakeup(Socket wakeupSocket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152420"></a>

## uba::SocketAccept

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 67 · prototype

```
Socket uba::SocketAccept(Socket s,sockaddr * outAddr,int addrLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152421"></a>

## uba::SocketRecv

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 68 · prototype

```
int uba::SocketRecv(Socket s,void * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152422"></a>

## uba::SocketRecv2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 69 · prototype

```
int uba::SocketRecv2(Socket s,RecvBuf * bufs,int bufCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152423"></a>

## uba::SocketSend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 70 · prototype

```
int uba::SocketSend(Socket s,SendBuf * bufs,int bufCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152424"></a>

## uba::SocketShouldPoll

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 71 · prototype

```
bool uba::SocketShouldPoll(bool * outRetry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152425"></a>

## uba::SocketCheckConnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 72 · prototype

```
int uba::SocketCheckConnect(Socket s,bool * outTimedOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152426"></a>

## uba::SocketShutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 73 · prototype

```
int uba::SocketShutdown(Socket s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152427"></a>

## uba::SocketGetCongestionAlgorithm

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 74 · prototype

```
int uba::SocketGetCongestionAlgorithm(Socket s,char * out,int outCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152428"></a>

## uba::SocketGetRecvBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 75 · prototype

```
int uba::SocketGetRecvBuf(Socket s,int & outSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152429"></a>

## uba::SocketGetSendBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.h, строка 76 · prototype

```
int uba::SocketGetSendBuf(Socket s,int & outSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152430"></a>

## SocketCreate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 7 · function

```
Socket SocketCreate(int family,int type,int protocol)
```

AST · строки 7–16

```
9 Ветка препроцессора — #if PLATFORM_WINDOWS
10   Возвращает FromPlatformSocket(WSASocketW(family, type, protocol, NULL, 0, WSA_FLAG_OVERLAPPED))
11   Ветка препроцессора — #elif PLATFORM_LINUX
12     Возвращает FromPlatformSocket(::socket(family, type | SOCK_CLOEXEC, protocol))
13     Ветка препроцессора — #else
14       Возвращает FromPlatformSocket(::socket(family, type, protocol))
```

<a id="sym-1152431"></a>

## SocketConnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 18 · function

```
int SocketConnect(Socket s,const sockaddr * addr,u32 addrSize,bool isBlocking)
```

AST · строки 18–31

```
20 Объявляет — int res = ::connect(ToPlatformSocket(s), addr, addrSize);
21 Если (isBlocking)
22   Возвращает res
23 Ветка препроцессора — #if PLATFORM_WINDOWS
24   Если (WSAGetLastError() != WSAEWOULDBLOCK)
25     Возвращает -1
26   Ветка препроцессора — #else
27     Если (errno != EINPROGRESS)
28       Возвращает -1
30 Возвращает 0
```

<a id="sym-1152432"></a>

## SocketClose

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 33 · function

```
int SocketClose(Socket s)
```

AST · строки 33–40

```
35 Ветка препроцессора — #if PLATFORM_WINDOWS
36   Возвращает closesocket(ToPlatformSocket(s))
37   Ветка препроцессора — #else
38     Возвращает close(ToPlatformSocket(s))
```

<a id="sym-1152433"></a>

## SocketSetBlocking

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 42 · function

```
int SocketSetBlocking(Socket s,bool blocking)
```

AST · строки 42–55

```
44 Ветка препроцессора — #if PLATFORM_WINDOWS
45   Объявляет — u_long value = blocking ? 0 : 1;
46   Возвращает ioctlsocket(ToPlatformSocket(s), FIONBIO, &value)
47   Ветка препроцессора — #else
48     Объявляет — int flags = fcntl(ToPlatformSocket(s), F_GETFL, 0);
49     Если (flags == -1)
49       Возвращает -1
50     Записывает в flags значение blocking ? (flags & ~O_NONBLOCK) : (flags | O_NONBLOCK)
51     Если (fcntl(ToPlatformSocket(s), F_SETFL, flags) != 0)
52       Возвращает -1
53     Возвращает 0
```

<a id="sym-1152434"></a>

## SocketReuseAddr

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 57 · function

```
int SocketReuseAddr(Socket s)
```

AST · строки 57–61

```
59 Объявляет — u32 reuseAddr = 1;
60 Возвращает ::setsockopt(ToPlatformSocket(s), SOL_SOCKET, SO_REUSEADDR, (const char*)&reuseAddr, sizeof reuseAddr)
```

<a id="sym-1152435"></a>

## SocketBind

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 63 · function

```
int SocketBind(Socket s,const sockaddr * addr,u32 addrSize)
```

AST · строки 63–66

```
65 Возвращает bind(ToPlatformSocket(s), addr, (socklen_t)addrSize)
```

<a id="sym-1152436"></a>

## SocketListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 67 · function

```
int SocketListen(Socket s)
```

AST · строки 67–70

```
69 Возвращает listen(ToPlatformSocket(s), SOMAXCONN)
```

<a id="sym-1152437"></a>

## SocketSetKeepAlive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 71 · function

```
int SocketSetKeepAlive(Socket s,int keepAliveTime,int keepAliveTimeInterval)
```

AST · строки 71–100

```
73 Объявляет — u32 value = 1;
74 Объявляет — int res = setsockopt(ToPlatformSocket(s), SOL_SOCKET, SO_KEEPALIVE, (const char*)&value, sizeof(value));
75 Если (res != 0)
76   Возвращает res
78 Ветка препроцессора — #if PLATFORM_WINDOWS
79   Объявляет — struct tcp_keepalive kaSettings;
80   Объявляет — DWORD bytesReturned;
81   Записывает в kaSettings.onoff значение 1
82   Записывает в kaSettings.keepalivetime значение keepAliveTime * 1000
83   Записывает в kaSettings.keepaliveinterval значение keepAliveTimeInterval * 1000
84   Записывает в res значение WSAIoctl(ToPlatformSocket(s), SIO_KEEPALIVE_VALS, &kaSettings, sizeof(kaSettings), NULL, 0, &bytesReturned, NULL, NULL)
85   Если (res != 0)
86     Возвращает res
87   Ветка препроцессора — #elif PLATFORM_LINUX
88     Если (setsockopt(ToPlatformSocket(s), IPPROTO_TCP, TCP_KEEPIDLE, &keepAliveTime, sizeof(int)) < 0)
89       Возвращает -1
90     Если (setsockopt(ToPlatformSocket(s), IPPROTO_TCP, TCP_KEEPINTVL, &keepAliveTimeInterval, sizeof(int)) < 0)
91       Возвращает -1
92     Объявляет — int keepAliveProbes = KeepAliveProbeCount;
93     Если (setsockopt(ToPlatformSocket(s), IPPROTO_TCP, TCP_KEEPCNT, &keepAliveProbes, sizeof(int)) < 0)
94       Возвращает -1
95     Ветка препроцессора — #else // PLATFORM_MAC
96       Если (setsockopt(ToPlatformSocket(s), IPPROTO_TCP, TCP_KEEPALIVE, &keepAliveTime, sizeof(int)) < 0)
97         Возвращает -1
99 Возвращает 0
```

<a id="sym-1152438"></a>

## SocketSetUserTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 102 · function

```
int SocketSetUserTimeout(Socket s,int timeoutMs)
```

AST · строки 102–114

```
104 Ветка препроцессора — #if PLATFORM_WINDOWS
105   Объявляет — DWORD maxrtSec = (DWORD)((timeoutMs + 999) / 1000);
106   Возвращает setsockopt(ToPlatformSocket(s), IPPROTO_TCP, TCP_MAXRT, (const char*)&maxrtSec, sizeof(maxrtSec))
107   Ветка препроцессора — #elif PLATFORM_LINUX
108     Объявляет — unsigned int ms = (unsigned int)timeoutMs;
109     Возвращает setsockopt(ToPlatformSocket(s), IPPROTO_TCP, TCP_USER_TIMEOUT, &ms, sizeof(ms))
110     Ветка препроцессора — #else
111       Операция — (void)s
111       Операция — (void)timeoutMs
112       Возвращает 0
```

<a id="sym-1152439"></a>

## SocketGetLastError

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 116 · function

```
int SocketGetLastError()
```

AST · строки 116–123

```
118 Ветка препроцессора — #if PLATFORM_WINDOWS
119   Возвращает WSAGetLastError()
120   Ветка препроцессора — #else
121     Возвращает errno
```

<a id="sym-1152440"></a>

## SocketSetNoDelay

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 125 · function

```
int SocketSetNoDelay(Socket s)
```

AST · строки 125–133

```
127 Ветка препроцессора — #if !PLATFORM_MAC
128   Объявляет — u32 value = 1;
129   Возвращает setsockopt(ToPlatformSocket(s), IPPROTO_TCP, TCP_NODELAY, (const char*)&value, sizeof(value))
130   Ветка препроцессора — #else
131     Возвращает 0
```

<a id="sym-1152441"></a>

## SocketSetLinger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 135 · function

```
int SocketSetLinger(Socket s,int lingerSeconds)
```

AST · строки 135–141

```
137 Объявляет — struct linger so_linger;
138 Записывает в so_linger.l_onoff значение 1
139 Записывает в so_linger.l_linger значение u16(lingerSeconds)
140 Возвращает setsockopt(ToPlatformSocket(s), SOL_SOCKET, SO_LINGER, (const char*)&so_linger, sizeof(so_linger))
```

<a id="sym-1152442"></a>

## SocketSetTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 143 · function

```
int SocketSetTimeout(Socket s,int timeoutMs)
```

AST · строки 143–157

```
145 Ветка препроцессора — #if PLATFORM_WINDOWS
146   Объявляет — DWORD timeout = timeoutMs;
147   Ветка препроцессора — #else
148     Объявляет — struct timeval timeout;
149     Записывает в timeout.tv_sec значение timeoutMs / 1000
150     Записывает в timeout.tv_usec значение (timeoutMs % 1000)*1000
152 Если (setsockopt(ToPlatformSocket(s), SOL_SOCKET, SO_SNDTIMEO, (const char*)&timeout, sizeof timeout) != 0)
153   Возвращает -1
154 Если (setsockopt(ToPlatformSocket(s), SOL_SOCKET, SO_RCVTIMEO, (const char*)&timeout, sizeof timeout) != 0)
155   Возвращает -1
156 Возвращает 0
```

<a id="sym-1152443"></a>

## SocketSetRecvBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 159 · function

```
int SocketSetRecvBuf(Socket s,int size)
```

AST · строки 159–166

```
161 Объявляет — int optname = SO_RCVBUF;
162 Ветка препроцессора — #if PLATFORM_LINUX
163   Записывает в optname значение SO_RCVBUFFORCE
165 Возвращает setsockopt(ToPlatformSocket(s), SOL_SOCKET, optname, (const char*)&size, sizeof(size))
```

<a id="sym-1152444"></a>

## SocketSetSendBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 168 · function

```
int SocketSetSendBuf(Socket s,int size)
```

AST · строки 168–175

```
170 Объявляет — int optname = SO_SNDBUF;
171 Ветка препроцессора — #if PLATFORM_LINUX
172   Записывает в optname значение SO_SNDBUFFORCE
174 Возвращает setsockopt(ToPlatformSocket(s), SOL_SOCKET, optname, (const char*)&size, sizeof(size))
```

<a id="sym-1152445"></a>

## SocketSetPriority

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 177 · function

```
int SocketSetPriority(Socket s)
```

AST · строки 177–202

```
179 Ветка препроцессора — #if PLATFORM_WINDOWS
180   Объявляет — static HANDLE s_qosHandle = []() { HANDLE h = INVALID_HANDLE_VALUE; QOS_VERSION ver = {1, 0}; QOSCreateHandle(&ver, &h); return h; }();
187   Если (s_qosHandle == INVALID_HANDLE_VALUE)
188     Возвращает -1
189   Объявляет — QOS_FLOWID flowId = 0;
190   Если (!QOSAddSocketToFlow(s_qosHandle, ToPlatformSocket(s), NULL, QOSTrafficTypeExcellentEffort, QOS_NON_ADAPTIVE_FLOW, &flowId))
191     Возвращает -1
192   Возвращает 0
193   Ветка препроцессора — #elif PLATFORM_LINUX
194     Объявляет — int prio = 6;
195     Возвращает setsockopt(ToPlatformSocket(s), SOL_SOCKET, SO_PRIORITY, &prio, sizeof(prio))
199     Ветка препроцессора — #else
200       Возвращает 0
```

<a id="sym-1152446"></a>

## SocketSetPriority::__anondac396020102

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 181 · function

```
SocketSetPriority::__anondac396020102()
```

Лямбда AST · строки 181–186

```
180 Захват лямбды — []
182 Объявляет — HANDLE h = INVALID_HANDLE_VALUE;
183 Объявляет — QOS_VERSION ver = {1, 0};
184 Вызывает QOSCreateHandle(&ver, &h)
185 Возвращает h
```

<a id="sym-1152447"></a>

## SocketPoll

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 204 · function

```
int SocketPoll(Socket s,int events,int timeoutMs,int * outRevents)
```

AST · строки 204–242

```
206 Объявляет — int realEvents = 0;
207 Обновляет realEvents операцией |= с (events & PollIN) ? POLLIN : 0
208 Обновляет realEvents операцией |= с (events & PollPRI) ? POLLPRI : 0
209 Обновляет realEvents операцией |= с (events & PollOUT) ? POLLOUT : 0
210 Обновляет realEvents операцией |= с (events & PollRDNORM) ? POLLRDNORM : 0
211 Обновляет realEvents операцией |= с (events & PollWRNORM) ? POLLWRNORM : 0
212 Обновляет realEvents операцией |= с (events & PollWRBAND) ? POLLWRBAND : 0
214 Ветка препроцессора — #if PLATFORM_WINDOWS
215   Объявляет — WSAPOLLFD p;
216   Записывает в p.fd значение ToPlatformSocket(s)
217   Записывает в p.revents значение 0
218   Записывает в p.events значение (SHORT)realEvents
219   Объявляет — int res = WSAPoll(&p, 1, timeoutMs);
220   Ветка препроцессора — #else
221     Объявляет — pollfd p;
222     Записывает в p.fd значение ToPlatformSocket(s)
223     Записывает в p.revents значение 0
224     Записывает в p.events значение (short)realEvents
225     Объявляет — int res = poll(&p, 1, timeoutMs);
228 Если (!outRevents)
229   Возвращает res
230 Записывает в realEvents значение 0
231 Обновляет realEvents операцией |= с (p.revents & POLLIN) ? PollIN : 0
232 Обновляет realEvents операцией |= с (p.revents & POLLPRI) ? PollPRI : 0
233 Обновляет realEvents операцией |= с (p.revents & POLLOUT) ? PollOUT : 0
234 Обновляет realEvents операцией |= с (p.revents & POLLERR) ? PollERR : 0
235 Обновляет realEvents операцией |= с (p.revents & POLLHUP) ? PollHUP : 0
236 Обновляет realEvents операцией |= с (p.revents & POLLNVAL) ? PollNVAL : 0
237 Обновляет realEvents операцией |= с (p.revents & POLLRDNORM) ? PollRDNORM : 0
238 Обновляет realEvents операцией |= с (p.revents & POLLWRNORM) ? PollWRNORM : 0
239 Обновляет realEvents операцией |= с (p.revents & POLLWRBAND) ? PollWRBAND : 0
240 Записывает в *outRevents значение realEvents
241 Возвращает res
```

<a id="sym-1152448"></a>

## SocketPoll2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 244 · function

```
int SocketPoll2(Socket s,int events,int timeoutMs,Socket wakeupSocket,int * outRevents)
```

AST · строки 244–293

```
246 Объявляет — int realEvents = 0;
247 Обновляет realEvents операцией |= с (events & PollIN) ? POLLIN : 0
248 Обновляет realEvents операцией |= с (events & PollPRI) ? POLLPRI : 0
249 Обновляет realEvents операцией |= с (events & PollOUT) ? POLLOUT : 0
250 Обновляет realEvents операцией |= с (events & PollRDNORM) ? POLLRDNORM : 0
251 Обновляет realEvents операцией |= с (events & PollWRNORM) ? POLLWRNORM : 0
252 Обновляет realEvents операцией |= с (events & PollWRBAND) ? POLLWRBAND : 0
254 Ветка препроцессора — #if PLATFORM_WINDOWS
255   Объявляет — WSAPOLLFD p[2];
256   Записывает в p[0].fd значение ToPlatformSocket(s)
257   Записывает в p[0].revents значение 0
258   Записывает в p[0].events значение (SHORT)realEvents
259   Записывает в p[1].fd значение ToPlatformSocket(wakeupSocket)
260   Записывает в p[1].revents значение 0
261   Записывает в p[1].events значение POLLRDNORM
262   Объявляет — int res = WSAPoll(p, 2, timeoutMs);
263   Ветка препроцессора — #else
264     Объявляет — pollfd p[2];
265     Записывает в p[0].fd значение ToPlatformSocket(s)
266     Записывает в p[0].revents значение 0
267     Записывает в p[0].events значение (short)realEvents
268     Записывает в p[1].fd значение ToPlatformSocket(wakeupSocket)
269     Записывает в p[1].revents значение 0
270     Записывает в p[1].events значение POLLIN
271     Объявляет — int res = poll(p, 2, timeoutMs);
273 Если (res > 0 && (p[1].revents & POLLIN))
276   Объявляет — char drain[64];
277   Цикл с условием — while (::recv(ToPlatformSocket(wakeupSocket), drain, sizeof(drain), 0) > 0)
279 Если (!outRevents)
280   Возвращает res
281 Записывает в realEvents значение 0
282 Обновляет realEvents операцией |= с (p[0].revents & POLLIN) ? PollIN : 0
283 Обновляет realEvents операцией |= с (p[0].revents & POLLPRI) ? PollPRI : 0
284 Обновляет realEvents операцией |= с (p[0].revents & POLLOUT) ? PollOUT : 0
285 Обновляет realEvents операцией |= с (p[0].revents & POLLERR) ? PollERR : 0
286 Обновляет realEvents операцией |= с (p[0].revents & POLLHUP) ? PollHUP : 0
287 Обновляет realEvents операцией |= с (p[0].revents & POLLNVAL) ? PollNVAL : 0
288 Обновляет realEvents операцией |= с (p[0].revents & POLLRDNORM) ? PollRDNORM : 0
289 Обновляет realEvents операцией |= с (p[0].revents & POLLWRNORM) ? PollWRNORM : 0
290 Обновляет realEvents операцией |= с (p[0].revents & POLLWRBAND) ? PollWRBAND : 0
291 Записывает в *outRevents значение realEvents
292 Возвращает res
```

<a id="sym-1152449"></a>

## SocketCreateWakeupSocket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 295 · function

```
Socket SocketCreateWakeupSocket()
```

AST · строки 295–336

```
299 Ветка препроцессора — #if PLATFORM_WINDOWS
300   Объявляет — SOCKET fd = WSASocketW(AF_INET, SOCK_DGRAM, IPPROTO_UDP, NULL, 0, WSA_FLAG_OVERLAPPED);
301   Если (fd == INVALID_SOCKET)
302     Возвращает InvalidSocket
303   Ветка препроцессора — #elif PLATFORM_LINUX
304     Объявляет — int fd = ::socket(AF_INET, SOCK_DGRAM | SOCK_CLOEXEC, IPPROTO_UDP);
305     Если (fd == -1)
306       Возвращает InvalidSocket
307     Ветка препроцессора — #else
308       Объявляет — int fd = ::socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
309       Если (fd == -1)
310         Возвращает InvalidSocket
311       Объявляет — int fdFlags = fcntl(fd, F_GETFD, 0);
312       Если (fdFlags != -1)
312         Вызывает fcntl(fd, F_SETFD, fdFlags | FD_CLOEXEC)
314 Объявляет — sockaddr_in addr = {};
315 Записывает в addr.sin_family значение AF_INET
316 Записывает в addr.sin_addr.s_addr значение htonl(INADDR_LOOPBACK)
317 Записывает в addr.sin_port значение 0
318 Объявляет — socklen_t alen = sizeof(addr);
319 Если (::bind(fd, (sockaddr*)&addr, sizeof(addr)) != 0 || ::getsockname(fd, (sockaddr*)&addr, &alen) != 0 || ::connect(fd, (sockaddr*)&addr, sizeof(addr)) != 0)
321   Ветка препроцессора — #if PLATFORM_WINDOWS
322     Вызывает closesocket(fd)
323     Ветка препроцессора — #else
324       Вызывает close(fd)
326   Возвращает InvalidSocket
328 Ветка препроцессора — #if PLATFORM_WINDOWS
329   Объявляет — u_long nb = 1;
330   Вызывает ioctlsocket(fd, FIONBIO, &nb)
331   Ветка препроцессора — #else
332     Объявляет — int flags = fcntl(fd, F_GETFL, 0);
333     Если (flags != -1)
333       Вызывает fcntl(fd, F_SETFL, flags | O_NONBLOCK)
335 Возвращает FromPlatformSocket(fd)
```

<a id="sym-1152450"></a>

## SocketWakeup

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 338 · function

```
int SocketWakeup(Socket wakeupSocket)
```

AST · строки 338–344

```
340 Объявляет — char one = 'x';
343 Возвращает (int)::send(ToPlatformSocket(wakeupSocket), &one, 1, 0)
```

<a id="sym-1152451"></a>

## SocketAccept

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 346 · function

```
Socket SocketAccept(Socket s,sockaddr * outAddr,int addrLen)
```

AST · строки 346–354

```
348 Объявляет — socklen_t remoteSockAddrLen = addrLen;
349 Ветка препроцессора — #if PLATFORM_LINUX
350   Возвращает FromPlatformSocket(accept4(ToPlatformSocket(s), outAddr, &remoteSockAddrLen, SOCK_CLOEXEC))
351   Ветка препроцессора — #else
352     Возвращает FromPlatformSocket(accept(ToPlatformSocket(s), outAddr, &remoteSockAddrLen))
```

<a id="sym-1152452"></a>

## SocketRecv

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 356 · function

```
int SocketRecv(Socket s,void * data,int len)
```

AST · строки 356–359

```
358 Возвращает (int)recv(ToPlatformSocket(s), (char*)data, len, 0)
```

<a id="sym-1152453"></a>

## SocketRecv2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 361 · function

```
int SocketRecv2(Socket s,RecvBuf * bufs,int bufCount)
```

AST · строки 361–379

```
363 Ветка препроцессора — #if PLATFORM_WINDOWS
364   Объявляет — DWORD flags = 0;
365   Объявляет — DWORD received = 0;
366   Объявляет — int res = WSARecv(ToPlatformSocket(s), (LPWSABUF)bufs, bufCount, &received, &flags, NULL, NULL);
367   Если (!res)
368     Возвращает int(received)
369   Возвращает SOCKET_ERROR
370   Ветка препроцессора — #else
371     Объявляет — iovec bufs2[2];
372     Цикл — for (int i=0; i!=bufCount; ++i)
373       Записывает в bufs2[i] значение { (void*)bufs[i].data, bufs[i].len }
374     Объявляет — msghdr msg = {};
375     Записывает в msg.msg_iov значение bufs2
376     Записывает в msg.msg_iovlen значение bufCount
377     Возвращает recvmsg(ToPlatformSocket(s), &msg, 0)
```

<a id="sym-1152454"></a>

## SocketSend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 381 · function

```
int SocketSend(Socket s,SendBuf * bufs,int bufCount)
```

AST · строки 381–398

```
383 Если (bufCount == 1)
384   Возвращает (int)send(ToPlatformSocket(s), (char*)bufs[0].data, bufs[0].len, 0)
385 Ветка препроцессора — #if PLATFORM_WINDOWS
386   Объявляет — DWORD bytesSent = 0;
387   Объявляет — int res = WSASend(ToPlatformSocket(s), (LPWSABUF)bufs, bufCount, &bytesSent, 0, NULL, NULL);
388   Если (!res)
389     Записывает в res значение int(bytesSent)
390   Возвращает res
391   Ветка препроцессора — #else
392     Объявляет — iovec bufs2[256];
393     Цикл — for (int i=0; i!=bufCount; ++i)
394       Записывает в bufs2[i] значение { (void*)bufs[i].data, bufs[i].len }
395     Возвращает writev(ToPlatformSocket(s), bufs2, bufCount)
```

<a id="sym-1152455"></a>

## SocketShouldPoll

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 400 · function

```
bool SocketShouldPoll(bool * outRetry)
```

AST · строки 400–410

```
402 Записывает в *outRetry значение false
403 Ветка препроцессора — #if PLATFORM_WINDOWS
404   Возвращает WSAGetLastError() == WSAEWOULDBLOCK
405   Ветка препроцессора — #else
406     Если (errno == EINTR)
407       Записывает в *outRetry значение true
408     Возвращает errno == EWOULDBLOCK || errno == EAGAIN
```

<a id="sym-1152456"></a>

## SocketCheckConnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 412 · function

```
int SocketCheckConnect(Socket s,bool * outTimedOut)
```

AST · строки 412–441

```
414 Ветка препроцессора — #if !PLATFORM_WINDOWS
419   Объявляет — struct sockaddr_in junk = { 0 };
420   Объявляет — socklen_t length = sizeof(junk);
421   Если (getpeername(ToPlatformSocket(s), (struct sockaddr *)&junk, &length) != 0)
423     Если (outTimedOut)
424       Записывает в *outTimedOut значение true
425     Возвращает -1
428   Объявляет — int sent = (int)send(ToPlatformSocket(s), nullptr, 0, 0);
429   Если (sent < 0)
431     Если (errno == ECONNREFUSED || errno == EPIPE)
433       Если (outTimedOut)
434         Записывает в *outTimedOut значение true
435       Возвращает -1
437     Возвращает -1
440 Возвращает 0
```

<a id="sym-1152457"></a>

## SocketShutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 443 · function

```
int SocketShutdown(Socket s)
```

AST · строки 443–459

```
445 Если (s == InvalidSocket)
446   Возвращает 0
447 Ветка препроцессора — #if PLATFORM_WINDOWS
448   Если (shutdown(ToPlatformSocket(s), SD_BOTH) != SOCKET_ERROR)
449     Возвращает 0
450   Если (WSAGetLastError() == WSAENOTCONN)
451     Возвращает 0
452   Ветка препроцессора — #else
453     Если (shutdown(ToPlatformSocket(s), SHUT_RDWR) == 0)
454       Возвращает 0
455     Если (errno == ENOTCONN)
456       Возвращает 0
458 Возвращает -1
```

<a id="sym-1152458"></a>

## SocketGetCongestionAlgorithm

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 461 · function

```
int SocketGetCongestionAlgorithm(Socket s,char * out,int outCapacity)
```

AST · строки 461–470

```
463 Ветка препроцессора — #if PLATFORM_LINUX
464   Объявляет — socklen_t len = outCapacity;
465   Возвращает getsockopt(ToPlatformSocket(s), IPPROTO_TCP, TCP_CONGESTION, out, &len)
466   Ветка препроцессора — #else
467     Вызывает strcpy_s(out, outCapacity, "Default")
468     Возвращает 0
```

<a id="sym-1152459"></a>

## SocketGetRecvBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 472 · function

```
int SocketGetRecvBuf(Socket s,int & outSize)
```

AST · строки 472–476

```
474 Объявляет — socklen_t optlen = sizeof(int);
475 Возвращает getsockopt(ToPlatformSocket(s), SOL_SOCKET, SO_RCVBUF, (char*)&outSize, &optlen)
```

<a id="sym-1152460"></a>

## SocketGetSendBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocket.inl, строка 478 · function

```
int SocketGetSendBuf(Socket s,int & outSize)
```

AST · строки 478–482

```
480 Объявляет — socklen_t optlen = sizeof(int);
481 Возвращает getsockopt(ToPlatformSocket(s), SOL_SOCKET, SO_SNDBUF, (char*)&outSize, &optlen)
```

<a id="sym-1152461"></a>

## uba::SocketCreate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 54 · function

```
SOCKET_FUNCTIONS Socket uba::SocketCreate(int family,int type,int protocol)
```

Возвращает результат g_socketCreateFunc с аргументами family, type, protocol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает g_socketCreateFunc(family, type, protocol)
```

<a id="sym-1152462"></a>

## uba::SocketConnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 55 · function

```
int uba::SocketConnect(Socket s,const sockaddr * addr,u32 addrSize,bool isBlocking)
```

Возвращает результат g_socketConnectFunc с аргументами s, addr, addrSize, isBlocking. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает g_socketConnectFunc(s, addr, addrSize, isBlocking)
```

<a id="sym-1152463"></a>

## uba::SocketClose

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 56 · function

```
int uba::SocketClose(Socket s)
```

Возвращает результат g_socketCloseFunc с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает g_socketCloseFunc(s)
```

<a id="sym-1152464"></a>

## uba::SocketSetBlocking

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 57 · function

```
int uba::SocketSetBlocking(Socket s,bool blocking)
```

Возвращает результат g_socketSetBlockingFunc с аргументами s, blocking. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает g_socketSetBlockingFunc(s, blocking)
```

<a id="sym-1152465"></a>

## uba::SocketReuseAddr

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 58 · function

```
int uba::SocketReuseAddr(Socket s)
```

Возвращает результат g_socketReuseAddrFunc с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает g_socketReuseAddrFunc(s)
```

<a id="sym-1152466"></a>

## uba::SocketBind

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 59 · function

```
int uba::SocketBind(Socket s,const sockaddr * addr,u32 addrSize)
```

Возвращает результат g_socketBindFunc с аргументами s, addr, addrSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает g_socketBindFunc(s, addr, addrSize)
```

<a id="sym-1152467"></a>

## uba::SocketListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 60 · function

```
int uba::SocketListen(Socket s)
```

Возвращает результат g_socketListenFunc с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает g_socketListenFunc(s)
```

<a id="sym-1152468"></a>

## uba::SocketSetKeepAlive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 61 · function

```
int uba::SocketSetKeepAlive(Socket s,int keepAliveTime,int keepAliveTimeInterval)
```

Возвращает результат g_socketSetKeepAliveFunc с аргументами s, keepAliveTime, keepAliveTimeInterval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает g_socketSetKeepAliveFunc(s, keepAliveTime, keepAliveTimeInterval)
```

<a id="sym-1152469"></a>

## uba::SocketSetUserTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 62 · function

```
int uba::SocketSetUserTimeout(Socket s,int timeoutMs)
```

Возвращает результат g_socketSetUserTimeoutFunc с аргументами s, timeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает g_socketSetUserTimeoutFunc(s, timeoutMs)
```

<a id="sym-1152470"></a>

## uba::SocketGetLastError

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 63 · function

```
int uba::SocketGetLastError()
```

Возвращает результат g_socketGetLastErrorFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает g_socketGetLastErrorFunc()
```

<a id="sym-1152471"></a>

## uba::SocketSetNoDelay

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 64 · function

```
int uba::SocketSetNoDelay(Socket s)
```

Возвращает результат g_socketSetNoDelayFunc с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает g_socketSetNoDelayFunc(s)
```

<a id="sym-1152472"></a>

## uba::SocketSetLinger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 65 · function

```
int uba::SocketSetLinger(Socket s,int lingerSeconds)
```

Возвращает результат g_socketSetLingerFunc с аргументами s, lingerSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает g_socketSetLingerFunc(s, lingerSeconds)
```

<a id="sym-1152473"></a>

## uba::SocketSetTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 66 · function

```
int uba::SocketSetTimeout(Socket s,int timeoutMs)
```

Возвращает результат g_socketSetTimeoutFunc с аргументами s, timeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает g_socketSetTimeoutFunc(s, timeoutMs)
```

<a id="sym-1152474"></a>

## uba::SocketSetRecvBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 67 · function

```
int uba::SocketSetRecvBuf(Socket s,int size)
```

Возвращает результат g_socketSetRecvBufFunc с аргументами s, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает g_socketSetRecvBufFunc(s, size)
```

<a id="sym-1152475"></a>

## uba::SocketSetSendBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 68 · function

```
int uba::SocketSetSendBuf(Socket s,int size)
```

Возвращает результат g_socketSetSendBufFunc с аргументами s, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает g_socketSetSendBufFunc(s, size)
```

<a id="sym-1152476"></a>

## uba::SocketPoll

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 69 · function

```
int uba::SocketPoll(Socket s,int events,int timeoutMs,int * outRevents)
```

Возвращает результат g_socketPollFunc с аргументами s, events, timeoutMs, outRevents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает g_socketPollFunc(s, events, timeoutMs, outRevents)
```

<a id="sym-1152477"></a>

## uba::SocketPoll2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 70 · function

```
int uba::SocketPoll2(Socket s,int events,int timeoutMs,Socket wakeupSocket,int * outRevents)
```

Возвращает результат g_socketPoll2Func с аргументами s, events, timeoutMs, wakeupSocket, outRevents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает g_socketPoll2Func(s, events, timeoutMs, wakeupSocket, outRevents)
```

<a id="sym-1152478"></a>

## uba::SocketCreateWakeupSocket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 71 · function

```
Socket uba::SocketCreateWakeupSocket()
```

Возвращает результат g_socketCreateWakeupSocketFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает g_socketCreateWakeupSocketFunc()
```

<a id="sym-1152479"></a>

## uba::SocketWakeup

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 72 · function

```
int uba::SocketWakeup(Socket wakeupSocket)
```

Возвращает результат g_socketWakeupFunc с аргументами wakeupSocket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает g_socketWakeupFunc(wakeupSocket)
```

<a id="sym-1152480"></a>

## uba::SocketAccept

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 73 · function

```
Socket uba::SocketAccept(Socket s,sockaddr * outAddr,int addrLen)
```

Возвращает результат g_socketAcceptFunc с аргументами s, outAddr, addrLen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает g_socketAcceptFunc(s, outAddr, addrLen)
```

<a id="sym-1152481"></a>

## uba::SocketRecv

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 74 · function

```
int uba::SocketRecv(Socket s,void * data,int len)
```

Возвращает результат g_socketRecvFunc с аргументами s, data, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает g_socketRecvFunc(s, data, len)
```

<a id="sym-1152482"></a>

## uba::SocketRecv2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 75 · function

```
int uba::SocketRecv2(Socket s,RecvBuf * bufs,int bufCount)
```

Возвращает результат g_socketRecv2Func с аргументами s, bufs, bufCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает g_socketRecv2Func(s, bufs, bufCount)
```

<a id="sym-1152483"></a>

## uba::SocketSend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 76 · function

```
int uba::SocketSend(Socket s,SendBuf * bufs,int bufCount)
```

Возвращает результат g_socketSendFunc с аргументами s, bufs, bufCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает g_socketSendFunc(s, bufs, bufCount)
```

<a id="sym-1152484"></a>

## uba::SocketCheckConnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 77 · function

```
int uba::SocketCheckConnect(Socket s,bool * outTimedOut)
```

Возвращает результат g_socketCheckConnectFunc с аргументами s, outTimedOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает g_socketCheckConnectFunc(s, outTimedOut)
```

<a id="sym-1152485"></a>

## uba::SocketShouldPoll

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 78 · function

```
bool uba::SocketShouldPoll(bool * outRetry)
```

Возвращает результат g_socketShouldPollFunc с аргументами outRetry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает g_socketShouldPollFunc(outRetry)
```

<a id="sym-1152486"></a>

## uba::SocketShutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 79 · function

```
int uba::SocketShutdown(Socket s)
```

Возвращает результат g_socketShutdownFunc с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает g_socketShutdownFunc(s)
```

<a id="sym-1152487"></a>

## uba::SocketGetCongestionAlgorithm

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 80 · function

```
int uba::SocketGetCongestionAlgorithm(Socket s,char * out,int outCapacity)
```

Возвращает результат g_socketGetCongestionAlgorithmFunc с аргументами s, out, outCapacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает g_socketGetCongestionAlgorithmFunc(s, out, outCapacity)
```

<a id="sym-1152488"></a>

## uba::SocketGetRecvBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 81 · function

```
int uba::SocketGetRecvBuf(Socket s,int & outSize)
```

Возвращает результат g_socketSetRecvBufFunc с аргументами s, outSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает g_socketSetRecvBufFunc(s, outSize)
```

<a id="sym-1152489"></a>

## uba::SocketGetSendBuf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 82 · function

```
int uba::SocketGetSendBuf(Socket s,int & outSize)
```

Возвращает результат g_socketSetSendBufFunc с аргументами s, outSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает g_socketSetSendBufFunc(s, outSize)
```

<a id="sym-1152490"></a>

## uba::SocketSetPriority

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 83 · function

```
int uba::SocketSetPriority(Socket s)
```

Возвращает результат g_socketSetPriorityFunc с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает g_socketSetPriorityFunc(s)
```

<a id="sym-1152491"></a>

## uba::SocketInitWine

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 87 · function

```
bool uba::SocketInitWine(Logger & logger,HMODULE wineDll)
```

AST с фрагментами · строки 87–100

```
89 Операция — #define SOCKET_FUNCTION(func) \ auto func##Func = (decltype(Socket##func)*)(void*)GetProcAddress(wineDll, "Socket" #func); \ if (!func##Func) return logger.Warning(TC("Socket" #func " is not exported from wine dll"));
92 Операция — SOCKET_FUNCTIONS
93 Операция — #undef SOCKET_FUNCTION
95 Операция — #define SOCKET_FUNCTION(func) g_socket##func##Func = func##Func;
96 Операция — SOCKET_FUNCTIONS
97 Операция — #undef SOCKET_FUNCTION
99 Возвращает true
```

<a id="sym-1152492"></a>

## uba::UsingNativeSockets

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaSocketWin.h, строка 102 · function

```
bool uba::UsingNativeSockets()
```

Результат определяет оператор != для левого операнда g_socketCreateFunc и правого операнда impl::SocketCreate.

AST · строки 102–105

```
104 Возвращает g_socketCreateFunc != impl::SocketCreate
```

<a id="sym-1152493"></a>

## uba::BinaryRequiresPatching

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStaticPatcher.h, строка 28 · prototype

```
bool uba::BinaryRequiresPatching(Logger & logger,StringView inputPath,const u8 * inputData,u32 inputSize)
```

Комментарий исходника

```
Returns true if `path` is a statically-linked ELF that UBA can
detour by injecting the static stub blob — i.e. either:
* a Go-static binary (has internal/runtime/syscall.Syscall6 in
its .symtab so the stub can hook it), OR
* a glibc-static binary (has a usable .symtab AND ≥ 5 of the 9
MVP libc wrappers: __libc_open / __openat / __libc_read /
__libc_write / __libc_close / __libc_lseek / __fxstat / __mmap
/ __access — STT_FUNC GLOBAL/WEAK, first byte not 0x0F 0x05).

Returns false for everything else: dynamic ELFs (use the normal
LD_PRELOAD path), non-ELFs, missing files, plain static ELFs that
have neither the Go nor the glibc fingerprint (musl-static and
stripped statics land here — we can't hook by name without a
symtab), and any parse error. All errors are logged at Info level
so this can be called speculatively on every launch.
```

<a id="sym-1152494"></a>

## uba::PatchStaticBinary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStaticPatcher.h, строка 46 · prototype

```
bool uba::PatchStaticBinary(Logger & logger,StringView inputPath,const u8 * inputData,u32 inputSize,StringView outputPath,StringView stubBlobPath)
```

Комментарий исходника

```
Produces a patched copy of a statically-linked ELF binary with the
UBA static-detour stub embedded. Internally dispatches to the
Go-static path (e_entry rewrite + Syscall6 / runtime.exit baking)
or the glibc-static path (Go-style stub injection plus per-libc-
wrapper JMP installation and ImportSlot stamping for the target's
__errno_location). The stub blob is loaded from disk
(UbaStaticStub.bin, shipped alongside UbaCli / UbaAgent).

The caller is expected to have already filtered with
RequiresPatching(); calling PatchBinary on a binary that doesn't
pass that filter will fail.

Intended call sites:
- UbaCli -patchbinary=<in> -out=<out>
- UbaSession::CookProcessAndIo (local/native launches)
- UbaSessionServer remote-binary serving path
```

<a id="sym-1152495"></a>

## uba::IsGoStaticBinary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStaticPatcher.h, строка 58 · prototype

```
bool uba::IsGoStaticBinary(Logger & logger,StringView inputPath,const u8 * inputData,u32 inputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152496"></a>

## uba::IsGlibcStaticBinary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStaticPatcher.h, строка 59 · prototype

```
bool uba::IsGlibcStaticBinary(Logger & logger,StringView inputPath,const u8 * inputData,u32 inputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152497"></a>

## uba::PatchStaticBinary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStaticPatcher.h, строка 60 · prototype

```
bool uba::PatchStaticBinary(Logger & logger,StringView inputPath,const u8 * inputData,u32 inputSize,StringView outputPath,StringView stubBlobPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152498"></a>

## uba::PatchGlibcStaticBinary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStaticPatcher.h, строка 61 · prototype

```
bool uba::PatchGlibcStaticBinary(Logger & logger,StringView inputPath,const u8 * inputData,u32 inputSize,StringView outputPath,StringView stubBlobPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152499"></a>

## uba::LooksAlreadyPatched

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStaticPatcher.h, строка 62 · prototype

```
bool uba::LooksAlreadyPatched(const u8 * data,u32 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152500"></a>

## uba::StorageStats::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 38 · prototype

```
UBA_STORAGE_STATS void uba::StorageStats::Write(BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152501"></a>

## uba::StorageStats::Read

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 39 · prototype

```
void uba::StorageStats::Read(BinaryReader & reader,u32 version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152502"></a>

## uba::StorageStats::Add

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 40 · prototype

```
void uba::StorageStats::Add(const StorageStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152503"></a>

## uba::StorageStats::Print

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 41 · prototype

```
void uba::StorageStats::Print(Logger & logger,u64 frequency=GetFrequency ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1152504"></a>

## uba::StorageStats::IsEmpty

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 42 · prototype

```
bool uba::StorageStats::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152505"></a>

## uba::StorageStats::GetCurrent

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 43 · prototype

```
StorageStats * uba::StorageStats::GetCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152506"></a>

## uba::StorageStatsScope::StorageStatsScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 55 · prototype

```
uba::StorageStatsScope::StorageStatsScope(StorageStats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152507"></a>

## uba::StorageStatsScope::~StorageStatsScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 56 · prototype

```
uba::StorageStatsScope::~StorageStatsScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152508"></a>

## uba::StorageStatsScope::StorageStatsScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 57 · prototype

```
uba::StorageStatsScope::StorageStatsScope(const StorageStatsScope &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1152509"></a>

## uba::StorageStatsScope::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 58 · prototype

```
void uba::StorageStatsScope::operator =(const StorageStatsScope &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1152510"></a>

## uba::SessionStats::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 84 · prototype

```
UBA_SESSION_STATS void uba::SessionStats::Write(BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152511"></a>

## uba::SessionStats::Read

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 85 · prototype

```
void uba::SessionStats::Read(BinaryReader & reader,u32 version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152512"></a>

## uba::SessionStats::Add

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 86 · prototype

```
void uba::SessionStats::Add(const SessionStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152513"></a>

## uba::SessionStats::Print

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 87 · prototype

```
void uba::SessionStats::Print(Logger & logger,u64 frequency=GetFrequency ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1152514"></a>

## uba::SessionStats::IsEmpty

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 88 · prototype

```
bool uba::SessionStats::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152515"></a>

## uba::SessionStats::GetCurrent

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 89 · prototype

```
SessionStats * uba::SessionStats::GetCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152516"></a>

## uba::SessionStatsScope::SessionStatsScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 101 · prototype

```
uba::SessionStatsScope::SessionStatsScope(SessionStats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152517"></a>

## uba::SessionStatsScope::~SessionStatsScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 102 · prototype

```
uba::SessionStatsScope::~SessionStatsScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152518"></a>

## uba::SessionStatsScope::SessionStatsScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 103 · prototype

```
uba::SessionStatsScope::SessionStatsScope(const SessionStatsScope &)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1152519"></a>

## uba::SessionStatsScope::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 104 · prototype

```
void uba::SessionStatsScope::operator =(const SessionStatsScope &)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1152520"></a>

## uba::SessionSummaryStats::SessionSummaryStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 129 · function

```
UBA_SESSION_SUMMARY_STATS uba::SessionSummaryStats::SessionSummaryStats()
```

AST · строки 129–129

```
129 Инициализирует — : waitMemPressure(0), killCount(0)
129 Пустое тело функции.
```

<a id="sym-1152521"></a>

## uba::SessionSummaryStats::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 130 · prototype

```
void uba::SessionSummaryStats::Write(BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152522"></a>

## uba::SessionSummaryStats::Read

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 131 · prototype

```
void uba::SessionSummaryStats::Read(BinaryReader & reader,u32 version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152523"></a>

## uba::SessionSummaryStats::Print

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 132 · prototype

```
void uba::SessionSummaryStats::Print(Logger & logger,u64 frequency=GetFrequency ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1152524"></a>

## uba::CacheFetchStats::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 150 · prototype

```
UBA_CACHE_FETCH_STATS void uba::CacheFetchStats::Write(BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152525"></a>

## uba::CacheFetchStats::Read

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 151 · prototype

```
void uba::CacheFetchStats::Read(BinaryReader & reader,u32 version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152526"></a>

## uba::CacheFetchStats::Print

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 152 · prototype

```
void uba::CacheFetchStats::Print(Logger & logger,u64 frequency=GetFrequency ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1152527"></a>

## uba::CacheFetchStats::IsEmpty

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 153 · prototype

```
bool uba::CacheFetchStats::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152528"></a>

## uba::CacheSendStats::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 172 · prototype

```
UBA_CACHE_SEND_STATS void uba::CacheSendStats::Write(BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152529"></a>

## uba::CacheSendStats::Read

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 173 · prototype

```
void uba::CacheSendStats::Read(BinaryReader & reader,u32 version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152530"></a>

## uba::CacheSendStats::Print

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 174 · prototype

```
void uba::CacheSendStats::Print(Logger & logger,u64 frequency=GetFrequency ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1152531"></a>

## uba::CacheSendStats::IsEmpty

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStats.h, строка 175 · prototype

```
bool uba::CacheSendStats::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152532"></a>

## uba::MappedView2::MappedView2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 29 · prototype

```
uba::MappedView2::MappedView2()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1152533"></a>

## uba::MappedView2::MappedView2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 30 · prototype

```
uba::MappedView2::MappedView2(const MappedView2 &)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1152534"></a>

## uba::MappedView2::MappedView2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 31 · function

```
uba::MappedView2::MappedView2(const MappedView & v)
```

AST · строки 31–31

```
31 Записывает в *(MappedView*)this значение v
```

<a id="sym-1152535"></a>

## uba::Storage::~Storage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 38 · function

```
uba::Storage::~Storage()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1152536"></a>

## uba::Storage::StoreCompressed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 39 · prototype

```
bool uba::Storage::StoreCompressed() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152537"></a>

## uba::Storage::PrintSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 40 · prototype

```
void uba::Storage::PrintSummary(Logger & logger)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152538"></a>

## uba::Storage::Reset

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 41 · prototype

```
bool uba::Storage::Reset()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152539"></a>

## uba::Storage::SaveCasTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 42 · prototype

```
bool uba::Storage::SaveCasTable(bool deleteIsRunningfile,bool deleteDropped=true)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152540"></a>

## uba::Storage::GetStorageCapacity

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 43 · prototype

```
u64 uba::Storage::GetStorageCapacity()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152541"></a>

## uba::Storage::GetStorageUsed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 44 · prototype

```
u64 uba::Storage::GetStorageUsed()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152542"></a>

## uba::Storage::GetZone

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 45 · prototype

```
bool uba::Storage::GetZone(StringBufferBase & out)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152543"></a>

## uba::Storage::HasProxy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 46 · function

```
bool uba::Storage::HasProxy(u32 clientId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1152544"></a>

## uba::Storage::DecompressFileToMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 48 · prototype

```
bool uba::Storage::DecompressFileToMemory(const tchar * fileName,FileHandle fileHandle,u8 * dest,u64 decompressedSize,const tchar * writeHint,u64 fileStartOffset)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152545"></a>

## uba::Storage::DecompressMemoryToMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 49 · prototype

```
bool uba::Storage::DecompressMemoryToMemory(const u8 * compressedData,u64 compressedSize,u8 * writeData,u64 decompressedSize,const tchar * readHint,const tchar * writeHint)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152546"></a>

## uba::Storage::CreateDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 50 · prototype

```
bool uba::Storage::CreateDirectory(const tchar * dir,bool * outAlreadyExists=nullptr)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152547"></a>

## uba::Storage::DeleteCasForFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 51 · prototype

```
bool uba::Storage::DeleteCasForFile(const tchar * file)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152548"></a>

## uba::Storage::GetFileSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 52 · prototype

```
bool uba::Storage::GetFileSize(u64 & outSize,const CasKey & casKey,const tchar * hint)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152549"></a>

## uba::Storage::GetFileData

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 53 · prototype

```
bool uba::Storage::GetFileData(void * outData,const CasKey & casKey,const tchar * hint)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152550"></a>

## uba::Storage::RetrieveCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 56 · prototype

```
bool uba::Storage::RetrieveCasFile(RetrieveResult & out,const CasKey & casKey,StringKey keyHint,const tchar * hint,FileMappingBuffer * mappingBuffer=nullptr,bool createIndependentMapping=false,u64 memoryMapAlignment=1,bool allowProxy=true,u32 clientId=0)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152551"></a>

## uba::Storage::AddRef

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 58 · prototype

```
bool uba::Storage::AddRef(const CasKey & casKey)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152552"></a>

## uba::Storage::ReleaseRef

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 59 · prototype

```
bool uba::Storage::ReleaseRef(const CasKey & casKey,bool dropIfZero)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152553"></a>

## uba::Storage::VerifyAndGetCachedFileInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 62 · prototype

```
bool uba::Storage::VerifyAndGetCachedFileInfo(CachedFileInfo & out,StringKey fileNameKey,u64 verifiedLastWriteTime,u64 verifiedSize)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152554"></a>

## uba::Storage::InvalidateCachedFileInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 63 · prototype

```
bool uba::Storage::InvalidateCachedFileInfo(StringKey fileNameKey)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152555"></a>

## uba::Storage::StoreCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 65 · prototype

```
bool uba::Storage::StoreCasFile(CasKey & out,const tchar * fileName,const CasKey & casKeyOverride,bool deferCreation)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152556"></a>

## uba::Storage::StoreCasFileClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 66 · prototype

```
bool uba::Storage::StoreCasFileClient(CasKey & out,StringKey fileNameKey,const tchar * fileName,SharedMemoryHandle memoryHandle,u64 memoryOffset,u64 fileSize,const tchar * hint,bool keepMappingInMemory=false,bool storeCompressed=true)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152557"></a>

## uba::Storage::DropCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 67 · prototype

```
bool uba::Storage::DropCasFile(const CasKey & casKey,bool forceDelete,const tchar * hint,bool reduceRefCount=false)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152558"></a>

## uba::Storage::ReportBadCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 68 · prototype

```
bool uba::Storage::ReportBadCasFile(const CasKey & casKey)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152559"></a>

## uba::Storage::CalculateCasKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 69 · prototype

```
bool uba::Storage::CalculateCasKey(CasKey & out,StringKey fileNameKey,const tchar * fileName)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152560"></a>

## uba::Storage::CopyOrLink

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 72 · prototype

```
bool uba::Storage::CopyOrLink(const CasKey & casKey,const tchar * destination,u32 fileAttributes,bool writeCompressed=false,u32 clientId=0,const FormattingFunc & formattingFunc={},bool isTemp=false,bool allowHardLink=true)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152561"></a>

## uba::Storage::WritePlaceholder

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 73 · prototype

```
bool uba::Storage::WritePlaceholder(const CasKey & casKey,const tchar * destination,u32 fileAttributes,u32 clientId)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152562"></a>

## uba::Storage::FakeCopy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 74 · prototype

```
bool uba::Storage::FakeCopy(const CasKey & casKey,const tchar * destination,u64 size,u64 lastWritten,u32 fileAttributes,bool deleteExisting=true)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152563"></a>

## uba::Storage::SkipWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 75 · function

```
bool uba::Storage::SkipWrite(const CasKey & casKey,u32 clientId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-1152564"></a>

## uba::Storage::GetCasFileName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 76 · prototype

```
bool uba::Storage::GetCasFileName(StringBufferBase & out,const CasKey & casKey)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152565"></a>

## uba::Storage::MapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 78 · prototype

```
MappedView2 uba::Storage::MapView(const CasKey & casKey,const tchar * hint)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152566"></a>

## uba::Storage::UnmapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 79 · prototype

```
void uba::Storage::UnmapView(const MappedView & view,const tchar * hint)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152567"></a>

## uba::Storage::ReportFileWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 81 · prototype

```
void uba::Storage::ReportFileWrite(StringKey fileNameKey,const tchar * fileName)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152568"></a>

## uba::Storage::Stats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 83 · prototype

```
StorageStats & uba::Storage::Stats()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152569"></a>

## uba::Storage::AddStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 84 · prototype

```
void uba::Storage::AddStats(StorageStats & stats)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152570"></a>

## uba::Storage::TraceUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 85 · prototype

```
void uba::Storage::TraceUpdate(Trace & trace,u32 startRow)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152571"></a>

## uba::Storage::SetTrace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 87 · function

```
void uba::Storage::SetTrace(Trace * trace,bool detailed)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1152572"></a>

## uba::Storage::Ping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 88 · function

```
void uba::Storage::Ping()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1152573"></a>

## uba::Storage::GetSharedMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 90 · prototype

```
SharedMemoryAllocator & uba::Storage::GetSharedMemory()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152574"></a>

## uba::Storage::WriteCompressedFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 100 · prototype

```
bool uba::Storage::WriteCompressedFile(WriteResult & out,const tchar * from,FileHandle readHandle,u8 * readMem,u64 fileSize,const tchar * toFile,const void * header,u64 headerSize,u64 lastWriteTime=0)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152575"></a>

## uba::Storage::RegisterExternalFileMappingsProvider

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 113 · function

```
void uba::Storage::RegisterExternalFileMappingsProvider(ExternalFileMappingsProvider && provider)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1152576"></a>

## uba::Storage::DeleteExternalFileMapping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 114 · function

```
void uba::Storage::DeleteExternalFileMapping(StringKey fileNameKey,const tchar * fileName)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1152577"></a>

## uba::StorageCreateInfo::StorageCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 119 · prototype

```
uba::StorageCreateInfo::StorageCreateInfo(const tchar * rootDir_,LogWriter & w,WorkManager & wm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152578"></a>

## uba::StorageCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 121 · prototype

```
void uba::StorageCreateInfo::Apply(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152579"></a>

## uba::StorageImpl::StorageImpl

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 156 · prototype

```
uba::StorageImpl::StorageImpl(const StorageCreateInfo & info,const tchar * logPrefix=TC ("UbaStorage"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1152580"></a>

## uba::StorageImpl::~StorageImpl

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 157 · prototype

```
uba::StorageImpl::~StorageImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152581"></a>

## uba::StorageImpl::LoadCasTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 159 · prototype

```
bool uba::StorageImpl::LoadCasTable(bool logStats=true,bool alwaysCheckAllFiles=false,bool * outWasTerminated=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152582"></a>

## uba::StorageImpl::CheckCasContent

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 160 · prototype

```
bool uba::StorageImpl::CheckCasContent(Vector<TString> * badFiles=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152583"></a>

## uba::StorageImpl::CheckFileTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 161 · prototype

```
bool uba::StorageImpl::CheckFileTable(const tchar * searchPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152584"></a>

## uba::StorageImpl::GetTempPath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 162 · prototype

```
const tchar * uba::StorageImpl::GetTempPath()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152585"></a>

## uba::StorageImpl::SaveCasTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 164 · prototype

```
bool uba::StorageImpl::SaveCasTable(bool deleteIsRunningfile,bool deleteDropped=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152586"></a>

## uba::StorageImpl::GetStorageCapacity

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 165 · prototype

```
u64 uba::StorageImpl::GetStorageCapacity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152587"></a>

## uba::StorageImpl::GetStorageUsed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 166 · prototype

```
u64 uba::StorageImpl::GetStorageUsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152588"></a>

## uba::StorageImpl::GetZone

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 167 · prototype

```
bool uba::StorageImpl::GetZone(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152589"></a>

## uba::StorageImpl::Reset

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 168 · prototype

```
bool uba::StorageImpl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152590"></a>

## uba::StorageImpl::DeleteAllCas

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 169 · prototype

```
bool uba::StorageImpl::DeleteAllCas()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152591"></a>

## uba::StorageImpl::IsCasTableLoaded

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 170 · function

```
bool uba::StorageImpl::IsCasTableLoaded() const
```

AST · строки 170–170

```
170 Возвращает m_casTableLoaded
```

<a id="sym-1152592"></a>

## uba::StorageImpl::StoreCompressed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 172 · function

```
bool uba::StorageImpl::StoreCompressed() const
```

AST · строки 172–172

```
172 Возвращает m_storeCompressed
```

<a id="sym-1152593"></a>

## uba::StorageImpl::PrintSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 173 · prototype

```
void uba::StorageImpl::PrintSummary(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152594"></a>

## uba::StorageImpl::DecompressFileToMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 175 · prototype

```
bool uba::StorageImpl::DecompressFileToMemory(const tchar * fileName,FileHandle fileHandle,u8 * dest,u64 decompressedSize,const tchar * writeHint,u64 fileStartOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152595"></a>

## uba::StorageImpl::CreateDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 176 · prototype

```
bool uba::StorageImpl::CreateDirectory(const tchar * dir,bool * outAlreadyExists=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152596"></a>

## uba::StorageImpl::DeleteCasForFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 177 · prototype

```
bool uba::StorageImpl::DeleteCasForFile(const tchar * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152597"></a>

## uba::StorageImpl::GetFileSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 178 · prototype

```
bool uba::StorageImpl::GetFileSize(u64 & outSize,const CasKey & casKey,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152598"></a>

## uba::StorageImpl::GetFileData

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 179 · prototype

```
bool uba::StorageImpl::GetFileData(void * outData,const CasKey & casKey,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152599"></a>

## uba::StorageImpl::RetrieveCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 180 · prototype

```
bool uba::StorageImpl::RetrieveCasFile(RetrieveResult & out,const CasKey & casKey,StringKey keyHint,const tchar * hint,FileMappingBuffer * mappingBuffer=nullptr,bool createIndependentMapping=false,u64 memoryMapAlignment=1,bool allowProxy=true,u32 clientId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152600"></a>

## uba::StorageImpl::AddRef

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 181 · prototype

```
bool uba::StorageImpl::AddRef(const CasKey & casKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152601"></a>

## uba::StorageImpl::ReleaseRef

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 182 · prototype

```
bool uba::StorageImpl::ReleaseRef(const CasKey & casKey,bool dropIfZero)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152602"></a>

## uba::StorageImpl::VerifyAndGetCachedFileInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 183 · prototype

```
bool uba::StorageImpl::VerifyAndGetCachedFileInfo(CachedFileInfo & out,StringKey fileNameKey,u64 verifiedLastWriteTime,u64 verifiedSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152603"></a>

## uba::StorageImpl::InvalidateCachedFileInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 184 · prototype

```
bool uba::StorageImpl::InvalidateCachedFileInfo(StringKey fileNameKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152604"></a>

## uba::StorageImpl::StoreCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 185 · prototype

```
bool uba::StorageImpl::StoreCasFile(CasKey & out,const tchar * fileName,const CasKey & casKeyOverride,bool deferCreation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152605"></a>

## uba::StorageImpl::StoreCasFileClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 186 · prototype

```
bool uba::StorageImpl::StoreCasFileClient(CasKey & out,StringKey fileNameKey,const tchar * fileName,SharedMemoryHandle memoryHandle,u64 memoryOffset,u64 fileSize,const tchar * hint,bool keepMappingInMemory=false,bool storeCompressed=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152606"></a>

## uba::StorageImpl::DropCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 187 · prototype

```
bool uba::StorageImpl::DropCasFile(const CasKey & casKey,bool forceDelete,const tchar * hint,bool reduceRefCount=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152607"></a>

## uba::StorageImpl::ReportBadCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 188 · prototype

```
bool uba::StorageImpl::ReportBadCasFile(const CasKey & casKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152608"></a>

## uba::StorageImpl::CalculateCasKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 189 · prototype

```
bool uba::StorageImpl::CalculateCasKey(CasKey & out,StringKey fileNameKey,const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152609"></a>

## uba::StorageImpl::CopyOrLink

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 190 · prototype

```
bool uba::StorageImpl::CopyOrLink(const CasKey & casKey,const tchar * destination,u32 fileAttributes,bool writeCompressed=false,u32 clientId=0,const FormattingFunc & formattingFunc={},bool isTemp=false,bool allowHardLink=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152610"></a>

## uba::StorageImpl::WritePlaceholder

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 191 · prototype

```
bool uba::StorageImpl::WritePlaceholder(const CasKey & casKey,const tchar * destination,u32 fileAttributes,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152611"></a>

## uba::StorageImpl::FakeCopy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 192 · prototype

```
bool uba::StorageImpl::FakeCopy(const CasKey & casKey,const tchar * destination,u64 size,u64 lastWritten,u32 fileAttributes,bool deleteExisting=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152612"></a>

## uba::StorageImpl::GetCasFileName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 193 · prototype

```
bool uba::StorageImpl::GetCasFileName(StringBufferBase & out,const CasKey & casKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152613"></a>

## uba::StorageImpl::MapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 194 · prototype

```
MappedView2 uba::StorageImpl::MapView(const CasKey & casKey,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152614"></a>

## uba::StorageImpl::UnmapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 195 · prototype

```
void uba::StorageImpl::UnmapView(const MappedView & view,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152615"></a>

## uba::StorageImpl::GetSharedMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 196 · prototype

```
SharedMemoryAllocator & uba::StorageImpl::GetSharedMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152616"></a>

## uba::StorageImpl::ReportFileWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 198 · prototype

```
void uba::StorageImpl::ReportFileWrite(StringKey fileNameKey,const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152617"></a>

## uba::StorageImpl::Stats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 200 · prototype

```
StorageStats & uba::StorageImpl::Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152618"></a>

## uba::StorageImpl::AddStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 201 · prototype

```
void uba::StorageImpl::AddStats(StorageStats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152619"></a>

## uba::StorageImpl::TraceUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 202 · prototype

```
void uba::StorageImpl::TraceUpdate(Trace & trace,u32 startRow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152620"></a>

## uba::StorageImpl::StoreCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 208 · prototype

```
bool uba::StorageImpl::StoreCasFile(CasKey & out,const tchar * fileName,const CasKey & casKeyOverride,bool deferCreation,CasEntry ** outEntry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152621"></a>

## uba::StorageImpl::HasCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 209 · prototype

```
bool uba::StorageImpl::HasCasFile(const CasKey & casKey,CasEntry ** out,bool useMapping,bool allowFail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152622"></a>

## uba::StorageImpl::EnsureCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 211 · prototype

```
bool uba::StorageImpl::EnsureCasFile(const CasKey & casKey,const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152623"></a>

## uba::StorageImpl::CalculateCasKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 212 · prototype

```
CasKey uba::StorageImpl::CalculateCasKey(const tchar * fileName,FileHandle fileHandle,u64 fileSize,bool storeCompressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152624"></a>

## uba::StorageImpl::CalculateCasKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 213 · prototype

```
CasKey uba::StorageImpl::CalculateCasKey(const u8 * fileMem,u64 fileSize,bool storeCompressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152625"></a>

## uba::StorageImpl::StoreCasKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 214 · prototype

```
bool uba::StorageImpl::StoreCasKey(CasKey & out,const tchar * fileName,const CasKey & casKeyOverride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152626"></a>

## uba::StorageImpl::StoreCasKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 215 · prototype

```
bool uba::StorageImpl::StoreCasKey(CasKey & out,const StringKey & fileNameKey,const tchar * fileName,const CasKey & casKeyOverride,bool showErrors=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152627"></a>

## uba::StorageImpl::IsFileVerified

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 216 · prototype

```
bool uba::StorageImpl::IsFileVerified(const StringKey & fileNameKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152628"></a>

## uba::StorageImpl::ReportFileInfoWeak

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 217 · prototype

```
void uba::StorageImpl::ReportFileInfoWeak(const StringKey & fileNameKey,u64 verifiedLastWriteTime,u64 verifiedSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152629"></a>

## uba::StorageImpl::HasBeenSeen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 218 · prototype

```
bool uba::StorageImpl::HasBeenSeen(const CasKey & casKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152630"></a>

## uba::StorageImpl::ReleaseCasEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 219 · prototype

```
void uba::StorageImpl::ReleaseCasEntry(CasEntry & casEntry,bool dropIfZero)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152631"></a>

## uba::StorageImpl::ReleaseCasEntryNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 220 · prototype

```
void uba::StorageImpl::ReleaseCasEntryNoLock(CasEntry & casEntry,bool dropIfZero)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152632"></a>

## uba::StorageImpl::RegisterExternalFileMappingsProvider

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 227 · prototype

```
void uba::StorageImpl::RegisterExternalFileMappingsProvider(ExternalFileMappingsProvider && provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152633"></a>

## uba::StorageImpl::DeleteExternalFileMapping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 228 · prototype

```
void uba::StorageImpl::DeleteExternalFileMapping(StringKey fileNameKey,const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152634"></a>

## uba::StorageImpl::WriteCompressedFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 229 · prototype

```
bool uba::StorageImpl::WriteCompressedFile(WriteResult & out,const tchar * from,FileHandle readHandle,u8 * readMem,u64 fileSize,const tchar * toFile,const void * header,u64 headerSize,u64 lastWriteTime=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152635"></a>

## uba::StorageImpl::WriteCasFileNoCheck

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 230 · prototype

```
bool uba::StorageImpl::WriteCasFileNoCheck(WriteCasResult & out,const StringKey & fileNameKey,const tchar * fileName,const CasKey & casKey,const tchar * casFile,bool storeCompressed,bool useMapping,DeferredSource * deferredSource,bool allowFail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152636"></a>

## uba::StorageImpl::WriteCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 231 · prototype

```
bool uba::StorageImpl::WriteCasFile(WriteCasResult & out,const tchar * fileName,const CasKey & casKey,bool useMapping,DeferredSource * deferredSouirce,bool allowFail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152637"></a>

## uba::StorageImpl::VerifyExisting

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 232 · prototype

```
bool uba::StorageImpl::VerifyExisting(bool & outReturnValue,CasEntryWriteLock & casEntryLock,const CasKey & casKey,CasEntry & casEntry,StringBufferBase & casFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152638"></a>

## uba::StorageImpl::AddCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 233 · prototype

```
bool uba::StorageImpl::AddCasFile(StringKey fileNameKey,const tchar * fileName,const CasKey & casKey,bool deferCreation,u64 fileSize,u64 lastWriteTime,CasEntry ** outEntry,bool dropCasAfterUse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152639"></a>

## uba::StorageImpl::CasEntryAccessed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 234 · prototype

```
void uba::StorageImpl::CasEntryAccessed(const CasKey & casKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152640"></a>

## uba::StorageImpl::IsDisallowedPath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 235 · prototype

```
bool uba::StorageImpl::IsDisallowedPath(const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152641"></a>

## uba::StorageImpl::DecompressMemoryToMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 236 · prototype

```
bool uba::StorageImpl::DecompressMemoryToMemory(const u8 * compressedData,u64 compressedSize,u8 * writeData,u64 decompressedSize,const tchar * readHint,const tchar * writeHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152642"></a>

## uba::StorageImpl::CasEntryAccessed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 238 · prototype

```
void uba::StorageImpl::CasEntryAccessed(CasEntry & entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152643"></a>

## uba::StorageImpl::CasEntryWritten

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 239 · prototype

```
void uba::StorageImpl::CasEntryWritten(CasEntry & entry,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152644"></a>

## uba::StorageImpl::CasEntryDeleted

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 240 · prototype

```
void uba::StorageImpl::CasEntryDeleted(CasEntry & entry,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152645"></a>

## uba::StorageImpl::AttachEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 241 · prototype

```
void uba::StorageImpl::AttachEntry(CasEntry & entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152646"></a>

## uba::StorageImpl::DetachEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 242 · prototype

```
void uba::StorageImpl::DetachEntry(CasEntry & entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152647"></a>

## uba::StorageImpl::TraverseAllCasFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 243 · prototype

```
void uba::StorageImpl::TraverseAllCasFiles(const tchar * dir,const Function<void (const StringBufferBase & fullPath,const DirectoryEntry & e)> & func,bool allowParallel=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152648"></a>

## uba::StorageImpl::TraverseAllCasFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 244 · prototype

```
void uba::StorageImpl::TraverseAllCasFiles(const Function<void (const CasKey & key,u64 size)> & func,bool allowParallel=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152649"></a>

## uba::StorageImpl::CheckAllCasFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 245 · prototype

```
bool uba::StorageImpl::CheckAllCasFiles(u64 checkContentOfFilesNewerThanTime=~u64 (0))
```

Реализация для этой записи пока не установлена.

<a id="sym-1152650"></a>

## uba::StorageImpl::HandleOverflow

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 246 · prototype

```
void uba::StorageImpl::HandleOverflow(UnorderedSet<CasKey> * outDeletedFiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152651"></a>

## uba::StorageImpl::DeleteOldestCasEntries

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 247 · prototype

```
void uba::StorageImpl::DeleteOldestCasEntries()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152652"></a>

## uba::StorageImpl::GetExclusiveAccess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 249 · prototype

```
MutexHandle uba::StorageImpl::GetExclusiveAccess(Logger & logger,const StringView & rootDir,bool reportError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152653"></a>

## uba::StorageImpl::DeleteIsRunningFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 250 · prototype

```
bool uba::StorageImpl::DeleteIsRunningFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152654"></a>

## uba::StorageImpl::TouchIsRunningFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 251 · prototype

```
bool uba::StorageImpl::TouchIsRunningFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152655"></a>

## uba::StorageImpl::GetOrCreateFileEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 254 · prototype

```
FileEntry & uba::StorageImpl::GetOrCreateFileEntry(const StringKey & fileNameKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152656"></a>

## uba::StorageImpl::GetOrCreateCasEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 255 · prototype

```
CasEntry & uba::StorageImpl::GetOrCreateCasEntry(const CasKey & casKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152657"></a>

## uba::StorageImpl::GetFileEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 256 · prototype

```
bool uba::StorageImpl::GetFileEntry(FileEntry * & out,const tchar * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152658"></a>

## uba::StorageImpl::CasEntryReadLock::CasEntryReadLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 286 · prototype

```
uba::StorageImpl::CasEntryReadLock::CasEntryReadLock(CasEntry & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152659"></a>

## uba::StorageImpl::CasEntryReadLock::~CasEntryReadLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 287 · prototype

```
uba::StorageImpl::CasEntryReadLock::~CasEntryReadLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152660"></a>

## uba::StorageImpl::CasEntryWriteLock::CasEntryWriteLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 294 · prototype

```
uba::StorageImpl::CasEntryWriteLock::CasEntryWriteLock(CasEntry & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152661"></a>

## uba::StorageImpl::CasEntryWriteLock::~CasEntryWriteLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 295 · prototype

```
uba::StorageImpl::CasEntryWriteLock::~CasEntryWriteLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152662"></a>

## uba::StorageImpl::CasEntryWriteLock::Enter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 296 · prototype

```
void uba::StorageImpl::CasEntryWriteLock::Enter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152663"></a>

## uba::StorageImpl::CasEntryWriteLock::Leave

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 297 · prototype

```
void uba::StorageImpl::CasEntryWriteLock::Leave()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152664"></a>

## uba::StorageImpl::CasEntry::CasEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 304 · function

```
uba::StorageImpl::CasEntry::CasEntry(const CasKey & k)
```

AST · строки 304–304

```
304 Инициализирует — : key(k)
304 Пустое тело функции.
```

<a id="sym-1152665"></a>

## uba::StorageImpl::StorageImpl

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 373 · prototype

```
uba::StorageImpl::StorageImpl(const StorageImpl &)
```

Явное объявление · строки 373–373

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1152666"></a>

## uba::StorageImpl::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorage.h, строка 374 · prototype

```
void uba::StorageImpl::operator =(const StorageImpl &)
```

Явное объявление · строки 374–374

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1152667"></a>

## uba::StorageClientCreateInfo::StorageClientCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 17 · function

```
uba::StorageClientCreateInfo::StorageClientCreateInfo(NetworkClient & c,const tchar * rootDir_)
```

AST · строки 17–17

```
17 Инициализирует — : StorageCreateInfo(rootDir_, c.GetLogWriter(), c), client(c)
17 Пустое тело функции.
```

<a id="sym-1152668"></a>

## uba::StorageClientCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 19 · prototype

```
void uba::StorageClientCreateInfo::Apply(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152669"></a>

## uba::StorageClient::StorageClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 43 · prototype

```
uba::StorageClient::StorageClient(const StorageClientCreateInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152670"></a>

## uba::StorageClient::~StorageClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 44 · prototype

```
uba::StorageClient::~StorageClient()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152671"></a>

## uba::StorageClient::Start

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 46 · prototype

```
bool uba::StorageClient::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152672"></a>

## uba::StorageClient::IsUsingProxy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 48 · prototype

```
bool uba::StorageClient::IsUsingProxy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152673"></a>

## uba::StorageClient::StopProxy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 49 · prototype

```
void uba::StorageClient::StopProxy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152674"></a>

## uba::StorageClient::PopulateCasFromDirs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 52 · prototype

```
bool uba::StorageClient::PopulateCasFromDirs(const DirVector & directories,u32 workerCount,const Function<bool ()> & shouldExit={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1152675"></a>

## uba::StorageClient::GetCasFileName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 54 · prototype

```
bool uba::StorageClient::GetCasFileName(StringBufferBase & out,const CasKey & casKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152676"></a>

## uba::StorageClient::MapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 56 · prototype

```
MappedView2 uba::StorageClient::MapView(const CasKey & casKey,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152677"></a>

## uba::StorageClient::GetZone

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 58 · prototype

```
bool uba::StorageClient::GetZone(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152678"></a>

## uba::StorageClient::RetrieveCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 59 · prototype

```
bool uba::StorageClient::RetrieveCasFile(RetrieveResult & out,const CasKey & casKey,StringKey keyHint,const tchar * hint,FileMappingBuffer * mappingBuffer=nullptr,bool createIndependentMapping=false,u64 memoryMapAlignment=1,bool allowProxy=true,u32 clientId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152679"></a>

## uba::StorageClient::StoreCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 60 · prototype

```
bool uba::StorageClient::StoreCasFile(CasKey & out,const tchar * fileName,const CasKey & casKeyOverride,bool deferCreation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152680"></a>

## uba::StorageClient::StoreCasFileClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 61 · prototype

```
bool uba::StorageClient::StoreCasFileClient(CasKey & out,StringKey fileNameKey,const tchar * fileName,SharedMemoryHandle mappingFile,u64 mappingOffset,u64 fileSize,const tchar * hint,bool keepMappingInMemory=false,bool storeCompressed=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152681"></a>

## uba::StorageClient::HasCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 62 · prototype

```
bool uba::StorageClient::HasCasFile(const CasKey & casKey,CasEntry ** out,bool useMapping,bool allowFail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152682"></a>

## uba::StorageClient::Ping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 63 · prototype

```
void uba::StorageClient::Ping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152683"></a>

## uba::StorageClient::PrintSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 64 · prototype

```
void uba::StorageClient::PrintSummary(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152684"></a>

## uba::StorageClient::PopulateCasFromDirsRecursive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 67 · prototype

```
bool uba::StorageClient::PopulateCasFromDirsRecursive(const tchar * dir,WorkManager & workManager,UnorderedSet<u64> & seenIds,Futex & seenIdsLock,const Function<bool ()> & shouldExit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152685"></a>

## uba::StorageClient::LocalFile::LocalFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageClient.h, строка 82 · function

```
uba::StorageClient::LocalFile::LocalFile()
```

AST · строки 82–82

```
82 Инициализирует — : casEntry(CasKeyZero)
82 Пустое тело функции.
```

<a id="sym-1152686"></a>

## uba::StorageProxyCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 31 · prototype

```
void uba::StorageProxyCreateInfo::Apply(Config & config,const tchar * tableName=TC ("StorageProxy"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1152687"></a>

## uba::StorageProxy::StorageProxy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 37 · prototype

```
uba::StorageProxy::StorageProxy(const StorageProxyCreateInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152688"></a>

## uba::StorageProxy::~StorageProxy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 38 · prototype

```
uba::StorageProxy::~StorageProxy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152689"></a>

## uba::StorageProxy::PrintSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 39 · prototype

```
void uba::StorageProxy::PrintSummary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152690"></a>

## uba::StorageProxy::GetActiveFetchCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 41 · prototype

```
u32 uba::StorageProxy::GetActiveFetchCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152691"></a>

## uba::StorageProxy::PopId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 44 · prototype

```
u16 uba::StorageProxy::PopId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152692"></a>

## uba::StorageProxy::PushId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 45 · prototype

```
void uba::StorageProxy::PushId(u16 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152693"></a>

## uba::StorageProxy::HandleMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 46 · prototype

```
bool uba::StorageProxy::HandleMessage(const ConnectionInfo & connectionInfo,const WorkContext & workContext,MessageInfo & messageInfo,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152694"></a>

## uba::StorageProxy::HandleConnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 47 · prototype

```
bool uba::StorageProxy::HandleConnect(const ConnectionInfo & connectionInfo,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152695"></a>

## uba::StorageProxy::HandleFetchBegin

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 50 · prototype

```
bool uba::StorageProxy::HandleFetchBegin(const ConnectionInfo & connectionInfo,const WorkContext & workContext,MessageInfo & messageInfo,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152696"></a>

## uba::StorageProxy::HandleFetchBeginReceived

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 51 · prototype

```
void uba::StorageProxy::HandleFetchBeginReceived(BeginMessage & m,bool error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152697"></a>

## uba::StorageProxy::HandleFetchSegment

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 54 · prototype

```
bool uba::StorageProxy::HandleFetchSegment(const ConnectionInfo & connectionInfo,const WorkContext & workContext,MessageInfo & messageInfo,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152698"></a>

## uba::StorageProxy::HandleFetchSegmentReceived

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 55 · prototype

```
void uba::StorageProxy::HandleFetchSegmentReceived(SegmentMessage & mif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152699"></a>

## uba::StorageProxy::HandleDefault

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 57 · prototype

```
bool uba::StorageProxy::HandleDefault(MessageInfo & messageInfo,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152700"></a>

## uba::StorageProxy::GetFileFromLocalStorage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 60 · prototype

```
bool uba::StorageProxy::GetFileFromLocalStorage(u32 clientId,const CasKey & casKey,FileEntry & file,ScopedFutex & fileLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152701"></a>

## uba::StorageProxy::SendFetchBeginResponse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 61 · prototype

```
bool uba::StorageProxy::SendFetchBeginResponse(u32 clientId,FileEntry & file,BinaryWriter & writer,bool writeData=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152702"></a>

## uba::StorageProxy::UpdateFetch

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 62 · prototype

```
bool uba::StorageProxy::UpdateFetch(u32 clientId,u16 fetchId,u64 segmentSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152703"></a>

## uba::StorageProxy::SendEnd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageProxy.h, строка 63 · prototype

```
bool uba::StorageProxy::SendEnd(const CasKey & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152704"></a>

## uba::StorageServerCreateInfo::StorageServerCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 14 · function

```
uba::StorageServerCreateInfo::StorageServerCreateInfo(NetworkServer & s,const tchar * rootDir_,LogWriter & writer)
```

AST · строки 14–14

```
14 Инициализирует — : StorageCreateInfo(rootDir_, writer, s), server(s)
14 Пустое тело функции.
```

<a id="sym-1152705"></a>

## uba::StorageServerCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 16 · prototype

```
void uba::StorageServerCreateInfo::Apply(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152706"></a>

## uba::StorageServer::StorageServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 29 · prototype

```
uba::StorageServer::StorageServer(const StorageServerCreateInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152707"></a>

## uba::StorageServer::~StorageServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 30 · prototype

```
uba::StorageServer::~StorageServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152708"></a>

## uba::StorageServer::RegisterDisallowedPath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 32 · prototype

```
bool uba::StorageServer::RegisterDisallowedPath(const tchar * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152709"></a>

## uba::StorageServer::GetServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 35 · function

```
NetworkServer & uba::StorageServer::GetServer()
```

Границы Ctags · строки 35–35

```
35 Возвращает m_server
```

<a id="sym-1152710"></a>

## uba::StorageServer::WaitForActiveWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 39 · prototype

```
void uba::StorageServer::WaitForActiveWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152711"></a>

## uba::StorageServer::WaitForCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 40 · prototype

```
bool uba::StorageServer::WaitForCasFile(const CasKey & casKey,const tchar * hint,u32 clientId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152712"></a>

## uba::StorageServer::CopyOrLink

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 42 · prototype

```
bool uba::StorageServer::CopyOrLink(const CasKey & casKey,const tchar * destination,u32 fileAttributes,bool writeCompressed=false,u32 clientId=0,const FormattingFunc & formattingFunc={},bool isTemp=false,bool allowHardLink=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152713"></a>

## uba::StorageServer::WritePlaceholder

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 43 · prototype

```
bool uba::StorageServer::WritePlaceholder(const CasKey & casKey,const tchar * destination,u32 fileAttributes,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152714"></a>

## uba::StorageServer::SkipWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 44 · prototype

```
bool uba::StorageServer::SkipWrite(const CasKey & casKey,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152715"></a>

## uba::StorageServer::GetZone

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 48 · prototype

```
bool uba::StorageServer::GetZone(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152716"></a>

## uba::StorageServer::RetrieveCasFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 49 · prototype

```
bool uba::StorageServer::RetrieveCasFile(RetrieveResult & out,const CasKey & casKey,StringKey keyHint,const tchar * hint,FileMappingBuffer * mappingBuffer=nullptr,bool createIndependentMapping=false,u64 memoryMapAlignment=1,bool allowProxy=true,u32 clientId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152717"></a>

## uba::StorageServer::IsDisallowedPath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 50 · prototype

```
bool uba::StorageServer::IsDisallowedPath(const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152718"></a>

## uba::StorageServer::SetTrace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 51 · prototype

```
void uba::StorageServer::SetTrace(Trace * trace,bool detailed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152719"></a>

## uba::StorageServer::HasProxy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 52 · prototype

```
bool uba::StorageServer::HasProxy(u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152720"></a>

## uba::StorageServer::OnDisconnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 54 · prototype

```
void uba::StorageServer::OnDisconnected(u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152721"></a>

## uba::StorageServer::ReleaseActiveRefCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 55 · prototype

```
void uba::StorageServer::ReleaseActiveRefCount(const CasKey & casKey,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152722"></a>

## uba::StorageServer::UpdateWaitEntries

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 56 · prototype

```
void uba::StorageServer::UpdateWaitEntries(const CasKey & casKey,bool success)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152723"></a>

## uba::StorageServer::HandleMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 57 · prototype

```
bool uba::StorageServer::HandleMessage(const ConnectionInfo & connectionInfo,const WorkContext & workContext,u8 messageType,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152724"></a>

## uba::StorageServer::WaitForWritten

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 58 · prototype

```
bool uba::StorageServer::WaitForWritten(CasEntry & casEntry,CasEntryWriteLock & casEntryLock,const ConnectionInfo & connectionInfo,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152725"></a>

## uba::StorageServer::VerifyExists

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 59 · prototype

```
bool uba::StorageServer::VerifyExists(bool & outExists,CasEntry & casEntry,CasEntryWriteLock & casEntryLock,const CasKey & casKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152726"></a>

## uba::StorageServer::GetProxy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 60 · prototype

```
bool uba::StorageServer::GetProxy(BinaryWriter & writer,u32 clientId,bool writeCasHeader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152727"></a>

## uba::StorageServer::PopId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 62 · prototype

```
u16 uba::StorageServer::PopId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152728"></a>

## uba::StorageServer::PushId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 63 · prototype

```
void uba::StorageServer::PushId(u16 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152729"></a>

## uba::StorageServer::GetProxyName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 66 · prototype

```
void uba::StorageServer::GetProxyName(StringBufferBase & out,const Info & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152730"></a>

## uba::StorageServer::WaitEntry::WaitEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 81 · function

```
uba::StorageServer::WaitEntry::WaitEntry()
```

AST · строки 81–81

```
81 Инициализирует — : done(EventResetType_Manual)
81 Пустое тело функции.
```

<a id="sym-1152731"></a>

## uba::StorageServer::ActiveFetch::Release

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageServer.h, строка 127 · prototype

```
void uba::StorageServer::ActiveFetch::Release(StorageServer & server,const tchar * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152732"></a>

## uba::GetCompressor

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 24 · prototype

```
u8 uba::GetCompressor(const tchar * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152733"></a>

## uba::GetCompressionLevel

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 25 · prototype

```
u8 uba::GetCompressionLevel(const tchar * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152734"></a>

## uba::CalculateCasKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 27 · prototype

```
CasKey uba::CalculateCasKey(const u8 * fileMem,u64 fileSize,bool storeCompressed,WorkManager * workManager,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152735"></a>

## uba::SendBatchMessages

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 28 · prototype

```
bool uba::SendBatchMessages(Logger & logger,NetworkClient & client,u16 fetchId,u8 * slot,u64 capacity,u64 left,u32 messageMaxSize,u32 & readIndex,u32 & responseSize,const Function<bool ()> & runInWaitFunc={},const tchar * hint=TC (""),u32 * outError=nullptr,const Function<bool (u64)> & progressFunc={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1152736"></a>

## uba::SendFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 29 · prototype

```
bool uba::SendFile(Logger & logger,NetworkClient & client,WorkManager * workManager,const CasKey & casKey,const u8 * sourceMem,u64 sourceSize,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152737"></a>

## uba::FileSender::SendFileCompressed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 35 · prototype

```
bool uba::FileSender::SendFileCompressed(const CasKey & casKey,const tchar * fileName,const u8 * sourceMem,u64 sourceSize,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152738"></a>

## uba::FileFetcher::RetrieveFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 53 · prototype

```
bool uba::FileFetcher::RetrieveFile(Logger & logger,NetworkClient & client,const CasKey & casKey,const tchar * destination,bool writeCompressed,MemoryBlock * destinationMem=nullptr,u32 attributes=DefaultAttributes ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1152739"></a>

## uba::LinearWriter::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 69 · prototype

```
bool uba::LinearWriter::Write(const void * data,u64 dataLen)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152740"></a>

## uba::LinearWriter::GetWritten

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 70 · prototype

```
u64 uba::LinearWriter::GetWritten()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152741"></a>

## uba::LinearWriter::GetHint

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 71 · prototype

```
const tchar * uba::LinearWriter::GetHint()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152742"></a>

## uba::CompressWriter::CompressWriter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 78 · prototype

```
uba::CompressWriter::CompressWriter(Logger & l,SharedMemoryAllocator & a,BufferCache & bs,WorkManager & wm,StorageStats & s,u8 cc=DefaultCompressor,u8 ccl=DefaultCompressionLevel,bool avof=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152743"></a>

## uba::CompressWriter::CompressToFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 80 · prototype

```
bool uba::CompressWriter::CompressToFile(u64 & outCompressedSize,const tchar * from,FileHandle readHandle,u8 * readMem,u64 fileSize,const tchar * toFile,const void * header,u64 headerSize,u64 lastWriteTime,const tchar * tempPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152744"></a>

## uba::CompressWriter::CompressToMapping

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 81 · prototype

```
bool uba::CompressWriter::CompressToMapping(SharedMemoryHandle & outMappingHandle,u64 & outMappingSize,u8 * readMem,u64 fileSize,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152745"></a>

## uba::CompressWriter::CompressToMappingFromFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 82 · prototype

```
bool uba::CompressWriter::CompressToMappingFromFile(SharedMemoryHandle & outMappingHandle,u64 & outMappingSize,FileHandle readHandle,u64 fileSize,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152746"></a>

## uba::CompressWriter::CompressFromMem

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 83 · prototype

```
bool uba::CompressWriter::CompressFromMem(LinearWriter & destination,u32 workCount,const u8 * uncompressedData,u64 fileSize,u64 maxUncompressedBlock,u64 & totalWritten)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152747"></a>

## uba::CompressWriter::CompressFromMemOrFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 84 · prototype

```
bool uba::CompressWriter::CompressFromMemOrFile(LinearWriter & destination,const tchar * from,FileHandle readHandle,u8 * readMem,u64 fileSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152748"></a>

## uba::LinearWriterFile::LinearWriterFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 100 · prototype

```
uba::LinearWriterFile::LinearWriterFile(FileAccessor & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152749"></a>

## uba::LinearWriterFile::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 101 · prototype

```
bool uba::LinearWriterFile::Write(const void * data,u64 dataLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152750"></a>

## uba::LinearWriterFile::GetWritten

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 102 · prototype

```
u64 uba::LinearWriterFile::GetWritten()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152751"></a>

## uba::LinearWriterFile::GetHint

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 103 · prototype

```
const tchar * uba::LinearWriterFile::GetHint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152752"></a>

## uba::LinearWriterMem::LinearWriterMem

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 112 · prototype

```
uba::LinearWriterMem::LinearWriterMem(u8 * d,u64 c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152753"></a>

## uba::LinearWriterMem::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 113 · prototype

```
bool uba::LinearWriterMem::Write(const void * data,u64 dataLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152754"></a>

## uba::LinearWriterMem::GetWritten

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 114 · prototype

```
u64 uba::LinearWriterMem::GetWritten()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152755"></a>

## uba::LinearWriterMem::GetHint

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 115 · prototype

```
const tchar * uba::LinearWriterMem::GetHint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152756"></a>

## uba::DecompressWriter::DecompressMemoryToMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 125 · prototype

```
bool uba::DecompressWriter::DecompressMemoryToMemory(const u8 * compressedData,u64 compressedSize,u8 * writeData,u64 decompressedSize,const tchar * readHint,const tchar * writeHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152757"></a>

## uba::DecompressWriter::DecompressMemoryToFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 126 · prototype

```
bool uba::DecompressWriter::DecompressMemoryToFile(const u8 * compressedData,FileAccessor & destination,u64 decompressedSize,bool useNoBuffering)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152758"></a>

## uba::DecompressWriter::DecompressFileToMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaStorageUtils.h, строка 127 · prototype

```
bool uba::DecompressWriter::DecompressFileToMemory(const tchar * fileName,FileHandle fileHandle,u8 * dest,u64 decompressedSize,const tchar * writeHint,u64 fileStartOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152759"></a>

## uba::Thread::Thread

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 20 · prototype

```
uba::Thread::Thread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152760"></a>

## uba::Thread::Thread

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 21 · prototype

```
uba::Thread::Thread(Function<u32 ()> && func,const tchar * description=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152761"></a>

## uba::Thread::~Thread

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 22 · prototype

```
uba::Thread::~Thread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152762"></a>

## uba::Thread::Start

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 23 · prototype

```
void uba::Thread::Start(Function<u32 ()> && func,const tchar * description=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152763"></a>

## uba::Thread::Wait

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 24 · prototype

```
bool uba::Thread::Wait(u32 milliseconds=~0u,Event * wakeupEvent=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152764"></a>

## uba::Thread::IsInside

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 25 · prototype

```
bool uba::Thread::IsInside() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152765"></a>

## uba::Thread::GetNativeHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 26 · function

```
void * uba::Thread::GetNativeHandle() const
```

AST · строки 26–26

```
26 Возвращает m_handle
```

<a id="sym-1152766"></a>

## uba::Thread::Thread

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 42 · prototype

```
uba::Thread::Thread(const Thread &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1152767"></a>

## uba::Thread::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 43 · prototype

```
void uba::Thread::operator =(const Thread &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1152768"></a>

## uba::AlternateThreadGroupAffinity

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 48 · prototype

```
bool uba::AlternateThreadGroupAffinity(void * nativeThreadHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152769"></a>

## uba::DistributeProcessSoft

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 52 · prototype

```
bool uba::DistributeProcessSoft(void * nativeProcessHandle,void * nativeMainThreadHandle)
```

Комментарий исходника

```
Distribute a process across processor groups via CPU sets + ideal-processor hint. Returns false
pre-Win10-1607 / when CpuSet APIs are unavailable; caller falls back to GROUP_AFFINITY.
```

<a id="sym-1152770"></a>

## uba::TraverseAllThreads

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaThread.h, строка 54 · prototype

```
bool uba::TraverseAllThreads(const TraverseThreadFunc & func,const TraverseThreadErrorFunc & errorFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152771"></a>

## uba::Trace::Trace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 78 · prototype

```
uba::Trace::Trace(LogWriter & logWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152772"></a>

## uba::Trace::~Trace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 79 · prototype

```
uba::Trace::~Trace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152773"></a>

## uba::Trace::StartWriteAndThread

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 81 · prototype

```
bool uba::Trace::StartWriteAndThread(const tchar * namedTrace,u64 traceMemCapacity,bool logStart,const tchar * channelName=TC ("Default"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1152774"></a>

## uba::Trace::StartThread

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 83 · prototype

```
void uba::Trace::StartThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152775"></a>

## uba::Trace::StopThread

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 84 · prototype

```
void uba::Trace::StopThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152776"></a>

## uba::Trace::SetThreadUpdateCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 86 · prototype

```
void uba::Trace::SetThreadUpdateCallback(Function<void ()> && callback,u32 traceIntervalMs=500)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152777"></a>

## uba::Trace::StartWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 89 · prototype

```
bool uba::Trace::StartWrite(const tchar * namedTrace,u64 traceMemCapacity,const tchar * channelName=TC ("Default"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1152778"></a>

## uba::Trace::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 92 · prototype

```
bool uba::Trace::Write(const tchar * writeFileName,bool writeSummary)
```

Комментарий исходника

```
Writes the current state of the trace to the specified output file without stopping anything
```

<a id="sym-1152779"></a>

## uba::Trace::StopWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 95 · prototype

```
bool uba::Trace::StopWrite(const tchar * writeFileName)
```

Комментарий исходника

```
Stops the trace and writes it to the specified output file. This releases the internal memory buffer.
```

<a id="sym-1152780"></a>

## uba::Trace::GetNamedTrace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 98 · function

```
const TString & uba::Trace::GetNamedTrace()
```

Границы Ctags · строки 98–98

```
98 Возвращает m_namedTrace
```

<a id="sym-1152781"></a>

## uba::Trace::IsWriting

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 99 · function

```
bool uba::Trace::IsWriting() const
```

Результат определяет оператор != для левого операнда m_memoryBegin и правого операнда nullptr.

AST · строки 99–99

```
99 Возвращает m_memoryBegin != nullptr
```

<a id="sym-1152782"></a>

## uba::Trace::GetChannel

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 100 · function

```
TraceChannel & uba::Trace::GetChannel()
```

Границы Ctags · строки 100–100

```
100 Возвращает m_channel
```

<a id="sym-1152783"></a>

## uba::Trace::SessionAdded

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 102 · prototype

```
void uba::Trace::SessionAdded(u32 sessionId,u32 clientId,StringView name,StringView machineId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152784"></a>

## uba::Trace::SessionInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 103 · prototype

```
void uba::Trace::SessionInfo(u32 sessionId,StringView info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152785"></a>

## uba::Trace::SessionUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 104 · prototype

```
void uba::Trace::SessionUpdate(u32 sessionId,u32 connectionCount,u64 send,u64 recv,u64 lastPing,u64 memAvail,u64 memTotal,float cpuLoad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152786"></a>

## uba::Trace::SessionNotification

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 105 · prototype

```
void uba::Trace::SessionNotification(u32 sessionId,const tchar * text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152787"></a>

## uba::Trace::SessionSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 106 · prototype

```
void uba::Trace::SessionSummary(u32 sessionId,const u8 * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152788"></a>

## uba::Trace::SessionDisconnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 107 · prototype

```
void uba::Trace::SessionDisconnect(u32 sessionId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152789"></a>

## uba::Trace::ProcessAdded

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 108 · prototype

```
void uba::Trace::ProcessAdded(u32 sessionId,u32 processId,StringView description,StringView breadcrumbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152790"></a>

## uba::Trace::ProcessEnvironmentUpdated

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 109 · prototype

```
void uba::Trace::ProcessEnvironmentUpdated(u32 processId,StringView reason,u32 prevExitCode,const u8 * prevStats,u64 prevStatsSize,StringView breadcrumbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152791"></a>

## uba::Trace::ProcessExited

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 110 · prototype

```
void uba::Trace::ProcessExited(u32 processId,u32 exitCode,const u8 * data,u64 dataSize,const Vector<ProcessLogLine> & logLines)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152792"></a>

## uba::Trace::ProcessExited

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 111 · prototype

```
void uba::Trace::ProcessExited(u32 processId,u32 exitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152793"></a>

## uba::Trace::ProcessReturned

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 112 · prototype

```
void uba::Trace::ProcessReturned(u32 processId,StringView reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152794"></a>

## uba::Trace::ProcessAddBreadcrumbs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 113 · prototype

```
void uba::Trace::ProcessAddBreadcrumbs(u32 processId,StringView breadcrumbs,bool deleteOld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152795"></a>

## uba::Trace::ProcessRace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 114 · prototype

```
void uba::Trace::ProcessRace(u32 processId,u32 remoteProcess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152796"></a>

## uba::Trace::ProxyCreated

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 115 · prototype

```
void uba::Trace::ProxyCreated(u32 clientId,const tchar * proxyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152797"></a>

## uba::Trace::ProxyUsed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 116 · prototype

```
void uba::Trace::ProxyUsed(u32 clientId,const tchar * proxyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152798"></a>

## uba::Trace::FileFetchLight

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 117 · prototype

```
void uba::Trace::FileFetchLight(u32 clientId,const CasKey & key,u64 fileSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152799"></a>

## uba::Trace::FileFetchBegin

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 118 · prototype

```
void uba::Trace::FileFetchBegin(u32 clientId,const CasKey & key,StringView hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152800"></a>

## uba::Trace::FileFetchSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 119 · prototype

```
void uba::Trace::FileFetchSize(u32 clientId,const CasKey & key,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152801"></a>

## uba::Trace::FileFetchEnd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 120 · prototype

```
void uba::Trace::FileFetchEnd(u32 clientId,const CasKey & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152802"></a>

## uba::Trace::FileStoreBegin

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 121 · prototype

```
void uba::Trace::FileStoreBegin(u32 clientId,const CasKey & key,u64 size,StringView hint,bool detailed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152803"></a>

## uba::Trace::FileStoreEnd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 122 · prototype

```
void uba::Trace::FileStoreEnd(u32 clientId,const CasKey & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152804"></a>

## uba::Trace::WorkBegin

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 123 · prototype

```
void uba::Trace::WorkBegin(u32 workIndex,StringView desc,const Color & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152805"></a>

## uba::Trace::WorkHint

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 124 · prototype

```
void uba::Trace::WorkHint(u32 workIndex,StringView hint,u64 startTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152806"></a>

## uba::Trace::WorkEnd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 125 · prototype

```
void uba::Trace::WorkEnd(u32 workIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152807"></a>

## uba::Trace::ProgressUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 126 · prototype

```
void uba::Trace::ProgressUpdate(u32 processesTotal,u32 processesDone,u32 errorCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152808"></a>

## uba::Trace::StatusUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 127 · prototype

```
void uba::Trace::StatusUpdate(u32 statusRow,u32 statusColumn,StringView statusText,LogEntryType statusType,StringView statusLink={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1152809"></a>

## uba::Trace::StringAdd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 128 · prototype

```
u32 uba::Trace::StringAdd(StringView string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152810"></a>

## uba::Trace::StatusUpdate2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 129 · prototype

```
void uba::Trace::StatusUpdate2(u32 statusRow,u32 statusColumn,u32 stringId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152811"></a>

## uba::Trace::DriveUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 130 · prototype

```
void uba::Trace::DriveUpdate(const tchar drive,u8 busyPercent,u32 readCount,u64 readBytes,u32 writeCount,u64 writeBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152812"></a>

## uba::Trace::RemoteExecutionDisabled

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 131 · prototype

```
void uba::Trace::RemoteExecutionDisabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152813"></a>

## uba::Trace::SchedulerUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 132 · prototype

```
void uba::Trace::SchedulerUpdate(bool spawnPaused)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152814"></a>

## uba::Trace::SchedulerKillProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 133 · prototype

```
void uba::Trace::SchedulerKillProcess(u32 processId,StringView reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152815"></a>

## uba::Trace::CacheBeginFetch

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 135 · prototype

```
void uba::Trace::CacheBeginFetch(u32 fetchId,const tchar * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152816"></a>

## uba::Trace::CacheEndFetch

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 136 · prototype

```
void uba::Trace::CacheEndFetch(u32 fetchId,bool success,const u8 * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152817"></a>

## uba::Trace::CacheBeginWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 137 · prototype

```
void uba::Trace::CacheBeginWrite(u32 processId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152818"></a>

## uba::Trace::CacheEndWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 138 · prototype

```
void uba::Trace::CacheEndWrite(u32 processId,bool success,const u8 * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152819"></a>

## uba::Trace::CacheSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 139 · prototype

```
void uba::Trace::CacheSummary(const u8 * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152820"></a>

## uba::Trace::TaskBegin

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 141 · prototype

```
void uba::Trace::TaskBegin(u32 processId,StringView description,StringView details,const Color & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152821"></a>

## uba::Trace::TaskHint

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 142 · prototype

```
void uba::Trace::TaskHint(u32 processId,StringView hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152822"></a>

## uba::Trace::TaskEnd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 143 · prototype

```
void uba::Trace::TaskEnd(u32 processId,bool success)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152823"></a>

## uba::Trace::TableUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 145 · prototype

```
void uba::Trace::TableUpdate(u32 name,u32 rowCharWidth,u32 rowMaxCount,const u32 * items,u32 itemCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152824"></a>

## uba::Trace::TrackWorkStart

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 147 · prototype

```
u32 uba::Trace::TrackWorkStart(const StringView & desc,const Color & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152825"></a>

## uba::Trace::TrackWorkHint

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 148 · prototype

```
void uba::Trace::TrackWorkHint(u32 id,const StringView & hint,u64 startTime=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152826"></a>

## uba::Trace::TrackWorkEnd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 149 · prototype

```
void uba::Trace::TrackWorkEnd(u32 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152827"></a>

## uba::Trace::WriteSessionSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 151 · prototype

```
void uba::Trace::WriteSessionSummary(const Function<void (Logger & logger)> & summaryFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152828"></a>

## uba::Trace::WriteSummaryText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 152 · prototype

```
void uba::Trace::WriteSummaryText(BinaryWriter & writer,const Function<void (Logger & logger)> & summaryFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152829"></a>

## uba::Trace::UpdateCpuLoad

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 154 · prototype

```
float uba::Trace::UpdateCpuLoad()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152830"></a>

## uba::Trace::PublishIfQuiet

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 159 · prototype

```
void uba::Trace::PublishIfQuiet()
```

Комментарий исходника

```
Backstop publish hook. Called from SessionServer::TraceSessionUpdate so the size
header keeps advancing under steady write pressure even when no single writer
happens to be the last-out.
```

<a id="sym-1152831"></a>

## uba::Trace::GetPublishedSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 163 · prototype

```
u32 uba::Trace::GetPublishedSize()
```

Комментарий исходника

```
Snapshot of the published size header. Drives PublishIfQuiet first so callers
streaming the trace to remote consumers see a fresh value.
```

<a id="sym-1152832"></a>

## uba::Trace::ThreadLoop

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 167 · prototype

```
void uba::Trace::ThreadLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152833"></a>

## uba::Trace::FreeMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 168 · prototype

```
void uba::Trace::FreeMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152834"></a>

## uba::Trace::CommitTo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 169 · prototype

```
bool uba::Trace::CommitTo(u64 endPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152835"></a>

## uba::Trace::PublishHeaderTo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 170 · prototype

```
void uba::Trace::PublishHeaderTo(u64 desired)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152836"></a>

## uba::Trace::AddString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 171 · prototype

```
u32 uba::Trace::AddString(StringView string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152837"></a>

## uba::GetOwnerInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTrace.h, строка 213 · prototype

```
const OwnerInfo & uba::GetOwnerInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152838"></a>

## uba::TraceChannel::TraceChannel

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTraceChannel.h, строка 18 · prototype

```
uba::TraceChannel::TraceChannel(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152839"></a>

## uba::TraceChannel::~TraceChannel

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTraceChannel.h, строка 19 · prototype

```
uba::TraceChannel::~TraceChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152840"></a>

## uba::TraceChannel::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTraceChannel.h, строка 21 · prototype

```
bool uba::TraceChannel::Init(const tchar * channelName=TC ("Default"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1152841"></a>

## uba::TraceChannel::Deinit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTraceChannel.h, строка 22 · prototype

```
void uba::TraceChannel::Deinit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152842"></a>

## uba::TraceChannel::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTraceChannel.h, строка 23 · prototype

```
bool uba::TraceChannel::Write(const tchar * traceName,const tchar * ifMatching=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152843"></a>

## uba::TraceChannel::Read

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTraceChannel.h, строка 24 · prototype

```
bool uba::TraceChannel::Read(StringBufferBase & outTraceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152844"></a>

## uba::TraceChannel::IsInitialized

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTraceChannel.h, строка 25 · prototype

```
bool uba::TraceChannel::IsInitialized()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152845"></a>

## uba::TraceChannel::StartListening

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTraceChannel.h, строка 30 · prototype

```
bool uba::TraceChannel::StartListening()
```

Комментарий исходника

```
Register that the current process is actively listening on this channel.
The registration is held for the lifetime of the TraceChannel and is
automatically released by the OS if the process exits.
```

<a id="sym-1152846"></a>

## uba::TraceChannel::IsListenerActive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaTraceChannel.h, строка 33 · prototype

```
bool uba::TraceChannel::IsListenerActive()
```

Комментарий исходника

```
True if some process has called StartListening on this channel and is still alive.
```

<a id="sym-1152847"></a>

## uba::ToColor

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 26 · function

```
Color uba::ToColor(u8 r,u8 g,u8 b)
```

AST · строки 26–26

```
26 Возвращает (r << 16) + (g << 8) + b
```

<a id="sym-1152848"></a>

## uba::WorkTracker::TrackWorkStart

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 35 · prototype

```
u32 uba::WorkTracker::TrackWorkStart(const StringView & desc,const Color & color)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152849"></a>

## uba::WorkTracker::TrackWorkHint

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 36 · prototype

```
void uba::WorkTracker::TrackWorkHint(u32 id,const StringView & hint,u64 startTime=0)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152850"></a>

## uba::WorkTracker::TrackWorkEnd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 37 · prototype

```
void uba::WorkTracker::TrackWorkEnd(u32 id)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152851"></a>

## uba::WorkManager::AddWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 64 · prototype

```
void uba::WorkManager::AddWork(WorkFunction && work,u32 count,const tchar * desc,const Color & color=ColorWork,WorkPriority priority=WorkPriority_Normal,Bottleneck * bottleneck=nullptr)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152852"></a>

## uba::WorkManager::GetWorkerCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 65 · prototype

```
u32 uba::WorkManager::GetWorkerCount()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152853"></a>

## uba::WorkManager::DoWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 66 · prototype

```
void uba::WorkManager::DoWork(u32 count=1)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152854"></a>

## uba::WorkManager::FlushWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 67 · prototype

```
bool uba::WorkManager::FlushWork(u32 timeoutMs=0)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1152855"></a>

## uba::WorkManager::TrackWorkStart

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 69 · prototype

```
u32 uba::WorkManager::TrackWorkStart(const StringView & desc,const Color & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152856"></a>

## uba::WorkManager::TrackWorkHint

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 70 · prototype

```
void uba::WorkManager::TrackWorkHint(u32 id,const StringView & hint,u64 startTime=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152857"></a>

## uba::WorkManager::TrackWorkEnd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 71 · prototype

```
void uba::WorkManager::TrackWorkEnd(u32 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152858"></a>

## uba::WorkManager::SetWorkTracker

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 73 · prototype

```
void uba::WorkManager::SetWorkTracker(WorkTracker * workTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152859"></a>

## uba::WorkManager::GetWorkTracker

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 74 · function

```
WorkTracker * uba::WorkManager::GetWorkTracker()
```

AST · строки 74–74

```
74 Возвращает m_workTracker
```

<a id="sym-1152860"></a>

## uba::WorkManager::ParallelFor

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 77 · prototype

```
void uba::WorkManager::ParallelFor(u32 workCount,TContainer & container,TFunc && func,const StringView & description=AsView (TC ("")),WorkPriority priority=WorkPriority_Normal,Bottleneck * bottleneck=nullptr)
```

[Разбор связанной реализации](symbols-1153.md#sym-1152882)

<a id="sym-1152861"></a>

## uba::WorkQueue::~WorkQueue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 89 · prototype

```
uba::WorkQueue::~WorkQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152862"></a>

## uba::WorkQueue::Enqueue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 90 · prototype

```
void uba::WorkQueue::Enqueue(WorkFunction && func,u32 count,const tchar * desc,const Color & color,WorkPriority priority,Bottleneck * bottleneck,bool trackWork)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152863"></a>

## uba::WorkQueue::Dequeue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 91 · prototype

```
Work * uba::WorkQueue::Dequeue(BottleneckTicket & ticket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152864"></a>

## uba::WorkQueue::Finish

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 92 · prototype

```
void uba::WorkQueue::Finish(Work * work,BottleneckTicket & ticket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152865"></a>

## uba::WorkQueue::IsEmpty

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 93 · prototype

```
bool uba::WorkQueue::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152866"></a>

## uba::WorkQueue::IsEmptyNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 95 · prototype

```
bool uba::WorkQueue::IsEmptyNoLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152867"></a>

## uba::WorkManagerImpl::WorkManagerImpl

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 108 · prototype

```
uba::WorkManagerImpl::WorkManagerImpl(u32 maxWorkerCount,const tchar * workerDesc=TC ("UbaWrk"),u32 precreateWorkerCount=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152868"></a>

## uba::WorkManagerImpl::~WorkManagerImpl

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 109 · prototype

```
uba::WorkManagerImpl::~WorkManagerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152869"></a>

## uba::WorkManagerImpl::AddWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 110 · prototype

```
void uba::WorkManagerImpl::AddWork(WorkFunction && work,u32 count,const tchar * desc,const Color & color=ColorWork,WorkPriority priority=WorkPriority_Normal,Bottleneck * bottleneck=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152870"></a>

## uba::WorkManagerImpl::GetWorkerCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 111 · prototype

```
u32 uba::WorkManagerImpl::GetWorkerCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152871"></a>

## uba::WorkManagerImpl::DoWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 112 · prototype

```
void uba::WorkManagerImpl::DoWork(u32 count=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152872"></a>

## uba::WorkManagerImpl::FlushWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 113 · prototype

```
bool uba::WorkManagerImpl::FlushWork(u32 timeoutMs=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152873"></a>

## uba::WorkManagerImpl::PushWorkerNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 117 · prototype

```
void uba::WorkManagerImpl::PushWorkerNoLock(Worker * worker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152874"></a>

## uba::WorkManagerImpl::PopWorkerNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 118 · prototype

```
Worker * uba::WorkManagerImpl::PopWorkerNoLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152875"></a>

## uba::TrackWorkScope::TrackWorkScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 134 · prototype

```
uba::TrackWorkScope::TrackWorkScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152876"></a>

## uba::TrackWorkScope::TrackWorkScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 135 · prototype

```
uba::TrackWorkScope::TrackWorkScope(WorkTracker & t,StringView desc,const Color & color=ColorWork)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152877"></a>

## uba::TrackWorkScope::AddHint

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 136 · prototype

```
void uba::TrackWorkScope::AddHint(StringView hint,u64 startTime=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152878"></a>

## uba::TrackWorkScope::~TrackWorkScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 137 · prototype

```
uba::TrackWorkScope::~TrackWorkScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152879"></a>

## uba::TrackWorkScope::GetActiveScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 138 · prototype

```
TrackWorkScope * uba::TrackWorkScope::GetActiveScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152880"></a>

## uba::TrackHintScope::TrackHintScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 148 · function

```
uba::TrackHintScope::TrackHintScope(TrackWorkScope & t,StringView h)
```

AST · строки 148–148

```
148 Инициализирует — : tws(t), hint(h), startTime(GetTime())
148 Пустое тело функции.
```

<a id="sym-1152881"></a>

## uba::TrackHintScope::~TrackHintScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 149 · function

```
uba::TrackHintScope::~TrackHintScope()
```

Передаёт управление tws.AddHint с аргументами hint, startTime. Сам вызов записан как отдельная инструкция.

AST · строки 149–149

```
149 Вызывает tws.AddHint(hint, startTime)
```

<a id="sym-1152882"></a>

## uba::WorkManager::ParallelFor

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 158 · function

```
void uba::WorkManager::ParallelFor(u32 workCount,TContainer & container,TFunc && func,const StringView & description,WorkPriority priority,Bottleneck * bottleneck)
```

AST · строки 158–262

```
160 Ветка препроцессора — #if !defined( __clang_analyzer__ ) // Static analyzer claims context can leak but it can only leak when process terminates (and then it doesn't matter)
162   Операция — typedef typename TContainer::iterator iterator;
164   Объявляет — auto size = container.size();
166   Если (size <= BatchSize)
168     Ветка препроцессора — #if UBA_TRACK_WORK
169       Объявляет — TrackWorkScope tws(*this, description, ColorWork);
170       Ветка препроцессора — #else
171         Объявляет — TrackWorkScope tws;
173     Объявляет — WorkContext wc{tws};
174     Цикл — for (iterator i=container.begin(), e=container.end(); i!=e; i++)
175       Вызывает func(wc, i)
176     Завершает вызов без значения
179   Записывает в workCount значение Min(workCount, u32(size - 1)/BatchSize)
181   Объявляет — EventSlim doneEvent(EventResetType_Manual);
183   Операция — struct Context { iterator it; iterator end; u32 activeCount; bool isDone; Futex lock; EventSlim* doneEvent; }
199   Объявляет — auto context = std::make_shared<Context>();
200   Записывает в context->it значение container.begin()
201   Записывает в context->end значение container.end()
202   Записывает в context->activeCount значение 0
203   Записывает в context->isDone значение false
204   Записывает в context->doneEvent значение &doneEvent
206   Объявляет — auto work = [context, funcCopy = func](const WorkContext& wc) mutable { iterator itBatch[BatchSize]; u32 active = 0; while (true) { SCOPED_FUTEX(context->lock, l); context->activeCount -= active; context->isDone = context->it == context->end; if (context->isDone) { if (context->activeCount == 0 && context->doneEvent) { context->doneEvent->Set(); context->doneEvent = nullptr; } return; } itBatch[0] = context->it++; active = 1; if constexpr (BatchSize > 1) for (;active < BatchSize && context->it != context->end;) itBatch[active++] = context->it++; context->activeCount += active; l.Leave(); funcCopy(wc, itBatch[0]); if constexpr (BatchSize > 1) for (u32 i=1; i!=active; ++i) funcCopy(wc, itBatch[i]); } };
247   Объявляет — auto workCopy = work;
248   Вызывает AddWork(std::move(workCopy), workCount, description.data, ColorWork, priority, bottleneck)
251   Ветка препроцессора — #if UBA_TRACK_WORK
252     Объявляет — TrackWorkScope tws(*this, description, ColorWork);
253     Ветка препроцессора — #else
254       Объявляет — TrackWorkScope tws;
256   Вызывает work({tws})
259   Вызывает doneEvent.IsSet()
```

<a id="sym-1152883"></a>

## uba::WorkManager::ParallelFor::__anon9ee7a31c0102

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 207 · function

```
uba::WorkManager::ParallelFor::__anon9ee7a31c0102(const WorkContext& wc)
```

Лямбда AST · строки 207–242

```
206 Захват лямбды — [context, funcCopy = func]
208 Объявляет — iterator itBatch[BatchSize];
210 Объявляет — u32 active = 0;
211 Цикл с условием — while (true)
213   Вызывает SCOPED_FUTEX(context->lock, l)
214   Обновляет context->activeCount операцией -= с active
215   Записывает в context->isDone значение context->it == context->end
216   Если (context->isDone)
218     Если (context->activeCount == 0 && context->doneEvent)
220       Вызывает context->doneEvent->Set()
221       Записывает в context->doneEvent значение nullptr
223     Завершает вызов без значения
226   Записывает в itBatch[0] значение context->it++
227   Записывает в active значение 1
229   Если (BatchSize > 1)
230     Цикл — for (;active < BatchSize && context->it != context->end;)
231       Записывает в itBatch[active++] значение context->it++
233   Обновляет context->activeCount операцией += с active
234   Вызывает l.Leave()
236   Вызывает funcCopy(wc, itBatch[0])
238   Если (BatchSize > 1)
239     Цикл — for (u32 i=1; i!=active; ++i)
240       Вызывает funcCopy(wc, itBatch[i])
```

<a id="sym-1152884"></a>

## uba::IndexContainer::iterator::iterator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 270 · function

```
uba::IndexContainer::iterator::iterator()
```

AST · строки 270–270

```
270 Инициализирует — : index(0)
270 Пустое тело функции.
```

<a id="sym-1152885"></a>

## uba::IndexContainer::iterator::iterator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 271 · function

```
uba::IndexContainer::iterator::iterator(u32 i)
```

AST · строки 271–271

```
271 Инициализирует — : index(i)
271 Пустое тело функции.
```

<a id="sym-1152886"></a>

## uba::IndexContainer::iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 272 · function

```
iterator uba::IndexContainer::iterator::operator ++(int)
```

Возвращает результат iterator с аргументами index++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает iterator(index++)
```

<a id="sym-1152887"></a>

## uba::IndexContainer::iterator::operator ==

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 273 · function

```
bool uba::IndexContainer::iterator::operator ==(const iterator & o) const
```

Результат определяет оператор == для левого операнда index и правого операнда o.index.

AST · строки 273–273

```
273 Возвращает index == o.index
```

<a id="sym-1152888"></a>

## uba::IndexContainer::IndexContainer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 276 · function

```
uba::IndexContainer::IndexContainer(u64 c)
```

AST · строки 276–276

```
276 Инициализирует — : count(u32(c))
276 Пустое тело функции.
```

<a id="sym-1152889"></a>

## uba::IndexContainer::begin

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 277 · function

```
iterator uba::IndexContainer::begin() const
```

Возвращает результат iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает iterator(0)
```

<a id="sym-1152890"></a>

## uba::IndexContainer::end

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 278 · function

```
iterator uba::IndexContainer::end() const
```

Возвращает результат iterator с аргументами count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает iterator(count)
```

<a id="sym-1152891"></a>

## uba::IndexContainer::size

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaWorkManager.h, строка 279 · function

```
u32 uba::IndexContainer::size() const
```

AST · строки 279–279

```
279 Возвращает count
```

<a id="sym-1152892"></a>

## uba::EventDispatchSemaphore::EventDispatchSemaphore

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 16 · prototype

```
uba::EventDispatchSemaphore::EventDispatchSemaphore()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1152893"></a>

## uba::EventDispatchSemaphore::EventDispatchSemaphore

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 18 · function

```
uba::EventDispatchSemaphore::EventDispatchSemaphore(EventResetType resetType)
```

Передаёт управление Create с аргументами resetType. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Create(resetType)
```

<a id="sym-1152894"></a>

## uba::EventDispatchSemaphore::~EventDispatchSemaphore

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 23 · function

```
uba::EventDispatchSemaphore::~EventDispatchSemaphore()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Destroy()
```

<a id="sym-1152895"></a>

## uba::EventDispatchSemaphore::Create

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 28 · function

```
void uba::EventDispatchSemaphore::Create(EventResetType resetType)
```

AST · строки 28–41

```
30 Записывает в m_resetType.value значение resetType
31 Записывает в m_triggered значение TriggerType_None
33 Ветка препроцессора — #if PLATFORM_WINDOWS
34   Записывает в m_sem значение CreateSemaphoreExW(nullptr, 0, 100000, nullptr, 0, SEMAPHORE_MODIFY_STATE | SYNCHRONIZE)
35   Ветка препроцессора — #elif PLATFORM_LINUX
36     Записывает в m_sem значение new sem_t
37     Вызывает sem_init(m_sem, 0, 0)
38     Ветка препроцессора — #else
39       Записывает в m_sem значение dispatch_semaphore_create(0)
```

<a id="sym-1152896"></a>

## uba::EventDispatchSemaphore::Destroy

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 43 · function

```
void uba::EventDispatchSemaphore::Destroy()
```

AST · строки 43–57

```
45 Если (m_sem)
47   Ветка препроцессора — #if PLATFORM_WINDOWS
49     Ветка препроцессора — #elif PLATFORM_LINUX
50       Вызывает sem_destroy(m_sem)
51       Операция — delete m_sem
52       Ветка препроцессора — #else
55   Записывает в m_sem значение 0
```

<a id="sym-1152897"></a>

## uba::EventDispatchSemaphore::Set

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 59 · function

```
void uba::EventDispatchSemaphore::Set()
```

AST · строки 59–80

```
61 Вызывает UBA_ASSERT(m_sem)
63 Вызывает SCOPED_FUTEX(m_lock, lock)
65 Если (m_resetType.value == EventResetType_Manual)
67   Записывает в m_triggered значение TriggerType_All
70   Цикл — for (Waiter* it=m_oldestWaiter; it; it = it->next)
71     Вызывает Signal()
73 Иначе
75   Если (m_oldestWaiter)
76     Вызывает Signal()
77   Иначе
78     Записывает в m_triggered значение TriggerType_One
```

<a id="sym-1152898"></a>

## uba::EventDispatchSemaphore::Reset

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 82 · function

```
void uba::EventDispatchSemaphore::Reset()
```

AST · строки 82–91

```
84 Вызывает UBA_ASSERT(m_sem)
86 Вызывает UBA_ASSERT(!m_oldestWaiter)
88 Вызывает Drain()
90 Записывает в m_triggered значение TriggerType_None
```

<a id="sym-1152899"></a>

## uba::EventDispatchSemaphore::IsSet

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 93 · function

```
bool uba::EventDispatchSemaphore::IsSet(u64 timeoutMs=~0u)
```

AST · строки 93–139

```
95 Вызывает UBA_ASSERT(m_sem)
97 Вызывает SCOPED_FUTEX(m_lock, lock)
98 Если (m_triggered == TriggerType_All)
99   Возвращает true
101 Если (timeoutMs == 0 && m_triggered == TriggerType_None)
102   Возвращает false
104 Объявляет — Waiter waiter;
105 Если (m_newestWaiter)
107   Записывает в m_newestWaiter->next значение &waiter
108   Записывает в waiter.prev значение m_newestWaiter
110 Иначе
110   Если (m_triggered == TriggerType_One)
112     Записывает в m_triggered значение TriggerType_None
113     Возвращает true
115   Иначе
116     Записывает в m_oldestWaiter значение &waiter
118 Записывает в m_newestWaiter значение &waiter
121 Вызывает lock.Leave()
123 Объявляет — bool success = Wait(timeoutMs);
126 Вызывает lock.Enter()
128 Если (waiter.prev)
129   Записывает в waiter.prev->next значение waiter.next
130 Иначе
131   Записывает в m_oldestWaiter значение waiter.next
133 Если (waiter.next)
134   Записывает в waiter.next->prev значение waiter.prev
135 Иначе
136   Записывает в m_newestWaiter значение waiter.prev
138 Возвращает success || m_triggered == TriggerType_All
```

<a id="sym-1152900"></a>

## uba::EventDispatchSemaphore::Signal

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 141 · function

```
void uba::EventDispatchSemaphore::Signal()
```

AST · строки 141–151

```
143 Ветка препроцессора — #if PLATFORM_WINDOWS
144   Объявляет — LONG prev = 0;
145   Вызывает ReleaseSemaphore(m_sem, 1, &prev)
146   Ветка препроцессора — #elif PLATFORM_LINUX
147     Вызывает sem_post(m_sem)
148     Ветка препроцессора — #else
149       Вызывает dispatch_semaphore_signal(m_sem)
```

<a id="sym-1152901"></a>

## uba::EventDispatchSemaphore::Wait

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 153 · function

```
bool uba::EventDispatchSemaphore::Wait(u64 timeoutMs)
```

AST · строки 153–184

```
155 Ветка препроцессора — #if PLATFORM_WINDOWS
156   Объявляет — DWORD timeout = INFINITE;
157   Если (timeoutMs != ~0u)
158     Записывает в timeout значение DWORD(timeoutMs)
160   Объявляет — DWORD r = WaitForSingleObject(m_sem, timeout);
161   Возвращает r == WAIT_OBJECT_0
162   Ветка препроцессора — #elif PLATFORM_LINUX
163     Если (timeoutMs == ~0u)
164       Записывает в timeoutMs значение 24llu*60*60*1000
165     Объявляет — u64 timeoutNs = u64(timeoutMs) * 1'000'000;
166     Объявляет — struct timespec now;
167     Вызывает clock_gettime(CLOCK_REALTIME, &now)
168     Объявляет — u64 absTimeNano = ToNanoSeconds(now) + timeoutNs;
169     Объявляет — auto absTime = ToTimeSpecFromNano<timespec>(absTimeNano);
170     Цикл с условием — while (sem_timedwait(m_sem, &absTime) == -1)
172       Если (errno == EINTR)
173         Переходит к следующей итерации — continue;
174       Вызывает UBA_ASSERTF(errno == ETIMEDOUT, "sem_wait failed")
175       Возвращает false
177     Возвращает true
178     Ветка препроцессора — #else
179       Если (timeoutMs == ~0u)
180         Записывает в timeoutMs значение 24llu*60*60*1000
181       Объявляет — dispatch_time_t t = dispatch_time(DISPATCH_TIME_NOW, (int64_t)timeoutMs * 1000000ll);
182       Возвращает dispatch_semaphore_wait(m_sem, t) == 0
```

<a id="sym-1152902"></a>

## uba::EventDispatchSemaphore::Drain

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 186 · function

```
void uba::EventDispatchSemaphore::Drain()
```

AST с фрагментами · строки 186–197

```
188 Ветка препроцессора — #if PLATFORM_WINDOWS
189   Цикл с условием — while (WaitForSingleObject(m_sem, 0) == WAIT_OBJECT_0)
189     Операция — 
190   Ветка препроцессора — #elif PLATFORM_LINUX
191     Цикл с условием — while (sem_trywait(m_sem) == 0) #else
193       Цикл с условием — while (dispatch_semaphore_wait(m_sem, DISPATCH_TIME_NOW) == 0)
193         Операция —
```

<a id="sym-1152903"></a>

## uba::EventDispatchSemaphore::GetHandle

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventDispatchSemaphore.inl, строка 199 · function

```
void * uba::EventDispatchSemaphore::GetHandle()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 199–202

```
201 Возвращает nullptr
```

<a id="sym-1152904"></a>

## uba::EventFutex::EventFutex

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 73 · function

```
uba::EventFutex::EventFutex()
```

Выполняет присваивание m_resetType.padding из 3. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в m_resetType.padding значение 3
```

<a id="sym-1152905"></a>

## uba::EventFutex::~EventFutex

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 74 · function

```
uba::EventFutex::~EventFutex()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает Destroy()
```

<a id="sym-1152906"></a>

## uba::EventFutex::Create

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 76 · function

```
bool uba::EventFutex::Create(EventResetType rt,bool=true)
```

AST · строки 76–87

```
78 Операция — static_assert(Atomic<u32>::is_always_lock_free, "atomic<u32> not lock free; can't live in shared mem");
80 Вызывает UBA_ASSERTF(!m_initialized.load(std::memory_order_acquire), "EventFutex already created")
82 Записывает в m_resetType.value значение rt
83 Вызывает m_state.store(EventFutexState_Reset, std::memory_order_relaxed)
84 Вызывает m_autoCount.store(0, std::memory_order_relaxed)
85 Вызывает m_initialized.store(true, std::memory_order_release)
86 Возвращает true
```

<a id="sym-1152907"></a>

## uba::EventFutex::Destroy

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 89 · function

```
void uba::EventFutex::Destroy()
```

AST · строки 89–103

```
91 Если (!m_initialized.exchange(false, std::memory_order_acq_rel))
92   Завершает вызов без значения
97 Вызывает m_state.store(EventFutexState_Destroyed, std::memory_order_release)
98 Вызывает FutexWakeAll(&m_state)
101 Вызывает m_autoCount.fetch_add(1, std::memory_order_release)
102 Вызывает FutexWakeAll(&m_autoCount)
```

<a id="sym-1152908"></a>

## uba::EventFutex::Set

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 105 · function

```
void uba::EventFutex::Set()
```

AST · строки 105–125

```
107 Если (!m_initialized.load(std::memory_order_acquire))
108   Завершает вызов без значения
110 Если (m_resetType.value == EventResetType_Manual)
113   Объявляет — u32 prev = m_state.exchange(EventFutexState_Signaled, std::memory_order_release);
114   Если (prev != EventFutexState_Signaled)
115     Вызывает FutexWakeAll(&m_state)
116   Завершает вызов без значения
123 Вызывает m_autoCount.fetch_add(1, std::memory_order_release)
124 Вызывает FutexWakeOne(&m_autoCount)
```

<a id="sym-1152909"></a>

## uba::EventFutex::IsSet

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 127 · function

```
bool uba::EventFutex::IsSet(u32 timeoutMs=~0u)
```

AST · строки 127–136

```
129 Если (!m_initialized.load(std::memory_order_acquire))
130   Возвращает false
132 Если (m_resetType.value == EventResetType_Manual)
133   Возвращает WaitManual(timeoutMs)
134 Иначе
135   Возвращает WaitAuto(timeoutMs)
```

<a id="sym-1152910"></a>

## uba::EventFutex::Reset

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 142 · function

```
void uba::EventFutex::Reset()
```

AST · строки 142–162

```
144 Если (!m_initialized.load(std::memory_order_acquire))
145   Завершает вызов без значения
147 Если (m_resetType.value == EventResetType_Manual)
151   Объявляет — u32 expected = EventFutexState_Signaled;
152   Вызывает m_state.compare_exchange_strong(expected, EventFutexState_Reset, std::memory_order_acq_rel, std::memory_order_relaxed)
155 Иначе
160   Вызывает m_autoCount.store(0, std::memory_order_release)
```

<a id="sym-1152911"></a>

## uba::EventFutex::GetHandle

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 164 · function

```
void * uba::EventFutex::GetHandle()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 164–167

```
166 Возвращает nullptr
```

<a id="sym-1152912"></a>

## uba::EventFutex::WaitManual

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 170 · function

```
bool uba::EventFutex::WaitManual(u32 timeoutMs)
```

AST · строки 170–213

```
174 Объявляет — u64 deadlineNs = 0;
175 Если (timeoutMs != ~0u && timeoutMs != 0)
176   Записывает в deadlineNs значение MonotonicNs() + u64(timeoutMs) * 1'000'000ull
178 Цикл — for (;;)
180   Объявляет — u32 s = m_state.load(std::memory_order_acquire);
181   Если (s == EventFutexState_Signaled)
182     Возвращает true
183   Если (s == EventFutexState_Destroyed)
184     Возвращает false
186   Если (timeoutMs == 0)
187     Возвращает false
189   Объявляет — struct timespec ts;
190   Объявляет — const struct timespec* tsPtr = nullptr;
191   Если (timeoutMs != ~0u)
193     Объявляет — u64 nowNs = MonotonicNs();
194     Если (nowNs >= deadlineNs)
195       Возвращает false
196     Записывает в ts значение NsToTimespec(deadlineNs - nowNs)
197     Записывает в tsPtr значение &ts
203   Объявляет — long r = syscall(SYS_futex, &m_state, FUTEX_WAIT, s, tsPtr, nullptr, 0);
204   Если (r == 0)
205     Переходит к следующей итерации — continue;
206   Объявляет — int e = errno;
207   Если (e == ETIMEDOUT)
208     Возвращает false
209   Если (e == EAGAIN || e == EINTR)
210     Переходит к следующей итерации — continue;
```

<a id="sym-1152913"></a>

## uba::EventFutex::WaitAuto

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 215 · function

```
bool uba::EventFutex::WaitAuto(u32 timeoutMs)
```

AST · строки 215–264

```
217 Объявляет — u64 deadlineNs = 0;
218 Если (timeoutMs != ~0u && timeoutMs != 0)
219   Записывает в deadlineNs значение MonotonicNs() + u64(timeoutMs) * 1'000'000ull
221 Цикл — for (;;)
225   Если (m_state.load(std::memory_order_acquire) == EventFutexState_Destroyed)
226     Возвращает false
228   Объявляет — u32 c = m_autoCount.load(std::memory_order_acquire);
229   Если (c != 0)
232     Если (m_autoCount.compare_exchange_strong(c, c - 1, std::memory_order_acquire, std::memory_order_relaxed))
235       Возвращает true
238     Переходит к следующей итерации — continue;
241   Если (timeoutMs == 0)
242     Возвращает false
244   Объявляет — struct timespec ts;
245   Объявляет — const struct timespec* tsPtr = nullptr;
246   Если (timeoutMs != ~0u)
248     Объявляет — u64 nowNs = MonotonicNs();
249     Если (nowNs >= deadlineNs)
250       Возвращает false
251     Записывает в ts значение NsToTimespec(deadlineNs - nowNs)
252     Записывает в tsPtr значение &ts
255   Объявляет — long r = syscall(SYS_futex, &m_autoCount, FUTEX_WAIT, 0u, tsPtr, nullptr, 0);
256   Если (r == 0)
257     Переходит к следующей итерации — continue;
258   Объявляет — int e = errno;
259   Если (e == ETIMEDOUT)
260     Возвращает false
261   Если (e == EAGAIN || e == EINTR)
262     Переходит к следующей итерации — continue;
```

<a id="sym-1152914"></a>

## uba::EventFutex::FutexWakeOne

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 266 · function

```
void uba::EventFutex::FutexWakeOne(Atomic<u32> * addr)
```

Передаёт управление syscall с аргументами SYS_futex, addr, FUTEX_WAKE, 1, nullptr, nullptr, 0. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает syscall(SYS_futex, addr, FUTEX_WAKE, 1, nullptr, nullptr, 0)
```

<a id="sym-1152915"></a>

## uba::EventFutex::FutexWakeAll

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 271 · function

```
void uba::EventFutex::FutexWakeAll(Atomic<u32> * addr)
```

Передаёт управление syscall с аргументами SYS_futex, addr, FUTEX_WAKE, INT_MAX, nullptr, nullptr, 0. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает syscall(SYS_futex, addr, FUTEX_WAKE, INT_MAX, nullptr, nullptr, 0)
```

<a id="sym-1152916"></a>

## uba::EventFutex::MonotonicNs

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 276 · function

```
u64 uba::EventFutex::MonotonicNs()
```

AST · строки 276–281

```
278 Объявляет — struct timespec ts;
279 Вызывает clock_gettime(CLOCK_MONOTONIC, &ts)
280 Возвращает u64(ts.tv_sec) * 1'000'000'000ull + u64(ts.tv_nsec)
```

<a id="sym-1152917"></a>

## uba::EventFutex::NsToTimespec

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventFutex.inl, строка 283 · function

```
struct:timespec uba::EventFutex::NsToTimespec(u64 ns)
```

AST · строки 283–289

```
285 Объявляет — struct timespec ts;
286 Записывает в ts.tv_sec значение time_t(ns / 1'000'000'000ull)
287 Записывает в ts.tv_nsec значение long(ns % 1'000'000'000ull)
288 Возвращает ts
```

<a id="sym-1152918"></a>

## uba::EventMachSemaphore::~EventMachSemaphore

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventMachSemaphore.inl, строка 13 · function

```
uba::EventMachSemaphore::~EventMachSemaphore()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Destroy()
```

<a id="sym-1152919"></a>

## uba::EventMachSemaphore::Create

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventMachSemaphore.inl, строка 18 · function

```
bool uba::EventMachSemaphore::Create(StringView name,bool isOwner)
```

AST · строки 18–38

```
20 Вызывает UBA_ASSERT(!m_sem && !m_isOwner)
21 Если (isOwner)
23   Объявляет — kern_return_t kr;
24   Записывает в kr значение semaphore_create(mach_task_self(), &m_sem, SYNC_POLICY_FIFO, 0)
25   Вызывает UBA_ASSERT(kr == KERN_SUCCESS)
26   Вызывает mach_port_insert_right(mach_task_self(), m_sem, m_sem, MACH_MSG_TYPE_MAKE_SEND)
27   Записывает в m_isOwner значение true
30 Иначе
32   Объявляет — u64 sem;
33   Вызывает Parse(sem, name.data, name.count)
34   Записывает в m_sem значение (semaphore_t)sem
37 Возвращает true
```

<a id="sym-1152920"></a>

## uba::EventMachSemaphore::Destroy

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventMachSemaphore.inl, строка 40 · function

```
void uba::EventMachSemaphore::Destroy()
```

AST · строки 40–46

```
42 Если (!m_sem)
43   Завершает вызов без значения
44 Если (m_isOwner)
45   Вызывает semaphore_destroy(mach_task_self(), m_sem)
```

<a id="sym-1152921"></a>

## uba::EventMachSemaphore::Set

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventMachSemaphore.inl, строка 48 · function

```
void uba::EventMachSemaphore::Set()
```

Передаёт управление semaphore_signal с аргументами m_sem. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает semaphore_signal(m_sem)
```

<a id="sym-1152922"></a>

## uba::EventMachSemaphore::IsSet

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventMachSemaphore.inl, строка 53 · function

```
bool uba::EventMachSemaphore::IsSet(u32 timeoutMs=~0u)
```

AST · строки 53–60

```
55 Если (timeoutMs == ~0u)
56   Возвращает semaphore_wait(m_sem) == KERN_SUCCESS
57 Объявляет — mach_timespec_t ts = ToTimeSpecFromNano<mach_timespec_t>(u64(timeoutMs) * 1'000'000);
58 Объявляет — kern_return_t kr = semaphore_timedwait(m_sem, ts);
59 Возвращает kr == KERN_SUCCESS
```

<a id="sym-1152923"></a>

## uba::EventMachSemaphore::ToString

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventMachSemaphore.inl, строка 62 · function

```
void uba::EventMachSemaphore::ToString(StringBufferBase & out)
```

Передаёт управление out.AppendValue с аргументами m_sem. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает out.AppendValue(m_sem)
```

<a id="sym-1152924"></a>

## uba::EventPosixSemaphore::~EventPosixSemaphore

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventPosixSemaphore.inl, строка 14 · function

```
uba::EventPosixSemaphore::~EventPosixSemaphore()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Destroy()
```

<a id="sym-1152925"></a>

## uba::EventPosixSemaphore::Create

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventPosixSemaphore.inl, строка 19 · function

```
bool uba::EventPosixSemaphore::Create(StringView name,bool isOwner)
```

AST · строки 19–47

```
21 Вызывает UBA_ASSERT(!m_snd && !m_isOwner)
22 Объявляет — StringBuffer<> n1(name);
23 Объявляет — StringBuffer<> n2(name);
24 Вызывает n1.Append(TCV("_cl"))
25 Вызывает n2.Append(TCV("_sv"))
27 Объявляет — const tchar* sndName = n1.data;
28 Объявляет — const tchar* rvcName = n2.data;
29 Объявляет — int flags = 0;
30 Объявляет — mode_t mode = 0600;
32 Если (isOwner)
34   Обновляет flags операцией |= с O_CREAT
35   Записывает в sndName значение n2.data
36   Записывает в rvcName значение n1.data
37   Записывает в m_name значение TStrdup(name.data)
38   Записывает в m_isOwner значение true
39 Операция — ;
41 Записывает в m_snd значение sem_open(sndName, flags, mode, 0)
42 Записывает в m_rcv значение sem_open(rvcName, flags, mode, 0)
44 Вызывает UBA_ASSERTF(m_snd != SEM_FAILED, "sem_open failed")
45 Вызывает UBA_ASSERTF(m_rcv != SEM_FAILED, "sem_open failed")
46 Возвращает true
```

<a id="sym-1152926"></a>

## uba::EventPosixSemaphore::Destroy

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventPosixSemaphore.inl, строка 49 · function

```
void uba::EventPosixSemaphore::Destroy()
```

AST · строки 49–70

```
51 Если (!m_snd)
52   Завершает вызов без значения
53 Вызывает sem_close(m_snd)
54 Записывает в m_snd значение nullptr
56 Вызывает sem_close(m_rcv)
57 Записывает в m_rcv значение nullptr
59 Если (m_isOwner)
61   Объявляет — StringBuffer<> n1(m_name);
62   Объявляет — StringBuffer<> n2(m_name);
63   Вызывает n1.Append(TCV("_cl"))
64   Вызывает n2.Append(TCV("_sv"))
65   Вызывает sem_unlink(n1.data)
66   Вызывает sem_unlink(n2.data)
67   Вызывает free(m_name)
68   Записывает в m_isOwner значение false
```

<a id="sym-1152927"></a>

## uba::EventPosixSemaphore::Set

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventPosixSemaphore.inl, строка 72 · function

```
void uba::EventPosixSemaphore::Set()
```

AST · строки 72–77

```
74 Если (!sem_post(m_snd))
75   Завершает вызов без значения
76 Вызывает UBA_ASSERTF(false, "sem_post failed")
```

<a id="sym-1152928"></a>

## uba::EventPosixSemaphore::IsSet

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventPosixSemaphore.inl, строка 79 · function

```
bool uba::EventPosixSemaphore::IsSet(u32 timeoutMs=~0u)
```

AST · строки 79–141

```
81 Если (timeoutMs == ~0u)
83   Цикл с условием — while (sem_wait(m_rcv) == -1)
85     Если (errno == EINTR)
86       Переходит к следующей итерации — continue;
87     Вызывает UBA_ASSERTF(false, "sem_wait failed")
89   Возвращает errno == 0
92 Объявляет — u64 timeoutNs = u64(timeoutMs) * 1'000'000;
94 Объявляет — struct timespec now;
95 Вызывает clock_gettime(CLOCK_REALTIME, &now)
97 Объявляет — u64 absTimeNano = ToNanoSeconds(now) + timeoutNs;
99 Ветка препроцессора — #if PLATFORM_LINUX
100   Объявляет — auto absTime = ToTimeSpecFromNano<timespec>(absTimeNano);
101   Цикл с условием — while (sem_timedwait(m_rcv, &absTime) == -1)
103     Если (errno == EINTR)
104       Переходит к следующей итерации — continue;
105     Если (errno == ETIMEDOUT)
106       Возвращает false
107     Вызывает UBA_ASSERTF(false, "sem_wait failed")
109   Ветка препроцессора — #else
111     Объявляет — u64 sleepNs = 50 * 1000;
112     Объявляет — const u64 sleepCapNs = 10 * 1000 * 1000;
114     Цикл с условием — while (true)
116       Если (sem_trywait(m_rcv) == 0)
117         Возвращает true
118       Если (errno != EAGAIN)
119         Возвращает false
121       Вызывает clock_gettime(CLOCK_REALTIME, &now)
122       Объявляет — u64 nowNano = ToNanoSeconds(now);
123       Если (nowNano > absTimeNano)
124         Возвращает false
126       Объявляет — u64 remaining = absTimeNano - nowNano;
127       Объявляет — u64 nap = sleepNs < remaining ? sleepNs : remaining;
128       Объявляет — auto deltaNs = ToTimeSpecFromNano<timespec>(nap);
129       Вызывает nanosleep(&deltaNs, nullptr)
131       Если (sleepNs < sleepCapNs)
133         Обновляет sleepNs операцией <<= с 1
134         Если (sleepNs > sleepCapNs)
135           Записывает в sleepNs значение sleepCapNs
140 Возвращает true
```

<a id="sym-1152929"></a>

## uba::EventPosixSemaphore::ToString

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventPosixSemaphore.inl, строка 143 · function

```
void uba::EventPosixSemaphore::ToString(StringBufferBase & out)
```

Передаёт управление out.Append с аргументами m_name. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает out.Append(m_name)
```

<a id="sym-1152930"></a>

## __ulock_wait2

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 15 · prototype

```
int __ulock_wait2(uint32_t operation,void * addr,uint64_t value,uint64_t timeout_ns,uint64_t value2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152931"></a>

## __ulock_wake

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 16 · prototype

```
int __ulock_wake(uint32_t operation,void * addr,uint64_t wake_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152932"></a>

## uba::EventUlock::EventUlock

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 77 · prototype

```
uba::EventUlock::EventUlock()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1152933"></a>

## uba::EventUlock::~EventUlock

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 78 · function

```
uba::EventUlock::~EventUlock()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает Destroy()
```

<a id="sym-1152934"></a>

## uba::EventUlock::Create

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 80 · function

```
bool uba::EventUlock::Create(EventResetType rt,bool=true)
```

AST · строки 80–95

```
82 Операция — static_assert(Atomic<u32>::is_always_lock_free, "atomic<u32> not lock free; can't live in shared mem");
84 Вызывает UBA_ASSERTF(m_initialized.load(std::memory_order_acquire) == 0, "EventUlock already created")
86 Записывает в m_resetType.value значение rt
87 Вызывает m_state.store(EventUlockState_Reset, std::memory_order_relaxed)
88 Вызывает m_autoCount.store(0, std::memory_order_relaxed)
89 Вызывает m_initialized.store(1, std::memory_order_release)
93 Вызывает WakeAll(&m_initialized)
94 Возвращает true
```

<a id="sym-1152935"></a>

## uba::EventUlock::Destroy

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 97 · function

```
void uba::EventUlock::Destroy()
```

AST · строки 97–114

```
99 Если (m_initialized.exchange(0, std::memory_order_acq_rel) == 0)
100   Завершает вызов без значения
104 Вызывает m_state.store(EventUlockState_Destroyed, std::memory_order_release)
105 Вызывает WakeAll(&m_state)
108 Вызывает m_autoCount.fetch_add(1, std::memory_order_release)
109 Вызывает WakeAll(&m_autoCount)
113 Вызывает WakeAll(&m_initialized)
```

<a id="sym-1152936"></a>

## uba::EventUlock::Set

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 116 · function

```
void uba::EventUlock::Set()
```

AST · строки 116–133

```
118 Если (m_initialized.load(std::memory_order_acquire) == 0)
119   Завершает вызов без значения
121 Если (m_resetType.value == EventResetType_Manual)
124   Объявляет — u32 prev = m_state.exchange(EventUlockState_Signaled, std::memory_order_release);
125   Если (prev != EventUlockState_Signaled)
126     Вызывает WakeAll(&m_state)
127   Завершает вызов без значения
131 Вызывает m_autoCount.fetch_add(1, std::memory_order_release)
132 Вызывает WakeOne(&m_autoCount)
```

<a id="sym-1152937"></a>

## uba::EventUlock::Reset

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 135 · function

```
void uba::EventUlock::Reset()
```

AST · строки 135–150

```
137 Если (m_initialized.load(std::memory_order_acquire) == 0)
138   Завершает вызов без значения
140 Если (m_resetType.value == EventResetType_Manual)
142   Объявляет — u32 expected = EventUlockState_Signaled;
143   Вызывает m_state.compare_exchange_strong(expected, EventUlockState_Reset, std::memory_order_acq_rel, std::memory_order_relaxed)
146 Иначе
148   Вызывает m_autoCount.store(0, std::memory_order_release)
```

<a id="sym-1152938"></a>

## uba::EventUlock::IsSet

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 152 · function

```
bool uba::EventUlock::IsSet(u32 timeoutMs=~0u)
```

AST · строки 152–210

```
167 Если (m_initialized.load(std::memory_order_acquire) == 0)
169   Объявляет — u64 deadlineNs = 0;
170   Если (timeoutMs != ~0u && timeoutMs != 0)
171     Записывает в deadlineNs значение MonotonicNs() + u64(timeoutMs) * 1'000'000ull
173   Цикл с условием — while (m_initialized.load(std::memory_order_acquire) == 0)
175     Если (timeoutMs == 0)
176       Возвращает false
178     Объявляет — u64 timeoutNs = 0;
179     Если (timeoutMs != ~0u)
181       Объявляет — u64 nowNs = MonotonicNs();
182       Если (nowNs >= deadlineNs)
183         Возвращает false
184       Записывает в timeoutNs значение deadlineNs - nowNs
187     Объявляет — int r = __ulock_wait2(UL_COMPARE_AND_WAIT_SHARED | ULF_NO_ERRNO, &m_initialized, 0ull, timeoutNs, 0);
189     Если (r >= 0)
190       Переходит к следующей итерации — continue;
191     Объявляет — int e = -r;
192     Если (e == ETIMEDOUT)
193       Возвращает false
194     Если (e == EINTR || e == EFAULT)
195       Переходит к следующей итерации — continue;
199   Если (timeoutMs != ~0u && timeoutMs != 0)
201     Объявляет — u64 nowNs = MonotonicNs();
202     Записывает в timeoutMs значение nowNs >= deadlineNs ? 0u : u32((deadlineNs - nowNs) / 1'000'000ull)
206 Если (m_resetType.value == EventResetType_Manual)
207   Возвращает WaitManual(timeoutMs)
208 Иначе
209   Возвращает WaitAuto(timeoutMs)
```

<a id="sym-1152939"></a>

## uba::EventUlock::GetHandle

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 212 · function

```
void * uba::EventUlock::GetHandle()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 212–215

```
214 Возвращает nullptr
```

<a id="sym-1152940"></a>

## uba::EventUlock::WaitManual

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 218 · function

```
bool uba::EventUlock::WaitManual(u32 timeoutMs)
```

AST · строки 218–256

```
220 Объявляет — u64 deadlineNs = 0;
221 Если (timeoutMs != ~0u && timeoutMs != 0)
222   Записывает в deadlineNs значение MonotonicNs() + u64(timeoutMs) * 1'000'000ull
224 Цикл — for (;;)
226   Объявляет — u32 s = m_state.load(std::memory_order_acquire);
227   Если (s == EventUlockState_Signaled)
228     Возвращает true
229   Если (s == EventUlockState_Destroyed)
230     Возвращает false
232   Если (timeoutMs == 0)
233     Возвращает false
235   Объявляет — u64 timeoutNs = 0;
236   Если (timeoutMs != ~0u)
238     Объявляет — u64 nowNs = MonotonicNs();
239     Если (nowNs >= deadlineNs)
240       Возвращает false
241     Записывает в timeoutNs значение deadlineNs - nowNs
245   Объявляет — int r = __ulock_wait2(UL_COMPARE_AND_WAIT_SHARED | ULF_NO_ERRNO, &m_state, u64(s), timeoutNs, 0);
247   Если (r >= 0)
248     Переходит к следующей итерации — continue;
249   Объявляет — int e = -r;
250   Если (e == ETIMEDOUT)
251     Возвращает false
252   Если (e == EINTR || e == EFAULT)
253     Переходит к следующей итерации — continue;
```

<a id="sym-1152941"></a>

## uba::EventUlock::WaitAuto

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 258 · function

```
bool uba::EventUlock::WaitAuto(u32 timeoutMs)
```

AST · строки 258–306

```
260 Объявляет — u64 deadlineNs = 0;
261 Если (timeoutMs != ~0u && timeoutMs != 0)
262   Записывает в deadlineNs значение MonotonicNs() + u64(timeoutMs) * 1'000'000ull
264 Цикл — for (;;)
268   Если (m_state.load(std::memory_order_acquire) == EventUlockState_Destroyed)
269     Возвращает false
271   Объявляет — u32 c = m_autoCount.load(std::memory_order_acquire);
272   Если (c != 0)
275     Если (m_autoCount.compare_exchange_strong(c, c - 1, std::memory_order_acquire, std::memory_order_relaxed))
278       Возвращает true
281     Переходит к следующей итерации — continue;
284   Если (timeoutMs == 0)
285     Возвращает false
287   Объявляет — u64 timeoutNs = 0;
288   Если (timeoutMs != ~0u)
290     Объявляет — u64 nowNs = MonotonicNs();
291     Если (nowNs >= deadlineNs)
292       Возвращает false
293     Записывает в timeoutNs значение deadlineNs - nowNs
296   Объявляет — int r = __ulock_wait2(UL_COMPARE_AND_WAIT_SHARED | ULF_NO_ERRNO, &m_autoCount, 0ull, timeoutNs, 0);
298   Если (r >= 0)
299     Переходит к следующей итерации — continue;
300   Объявляет — int e = -r;
301   Если (e == ETIMEDOUT)
302     Возвращает false
303   Если (e == EINTR || e == EFAULT)
304     Переходит к следующей итерации — continue;
```

<a id="sym-1152942"></a>

## uba::EventUlock::WakeOne

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 308 · function

```
void uba::EventUlock::WakeOne(Atomic<u32> * addr)
```

Передаёт управление __ulock_wake с аргументами UL_COMPARE_AND_WAIT_SHARED | ULF_NO_ERRNO, addr, 0. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает __ulock_wake(UL_COMPARE_AND_WAIT_SHARED | ULF_NO_ERRNO, addr, 0)
```

<a id="sym-1152943"></a>

## uba::EventUlock::WakeAll

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 313 · function

```
void uba::EventUlock::WakeAll(Atomic<u32> * addr)
```

Передаёт управление __ulock_wake с аргументами UL_COMPARE_AND_WAIT_SHARED | ULF_WAKE_ALL | ULF_NO_ERRNO, addr, 0. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает __ulock_wake(UL_COMPARE_AND_WAIT_SHARED | ULF_WAKE_ALL | ULF_NO_ERRNO, addr, 0)
```

<a id="sym-1152944"></a>

## uba::EventUlock::MonotonicNs

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventUlock.inl, строка 318 · function

```
u64 uba::EventUlock::MonotonicNs()
```

AST · строки 318–323

```
320 Объявляет — struct timespec ts;
321 Вызывает clock_gettime(CLOCK_MONOTONIC, &ts)
322 Возвращает u64(ts.tv_sec) * 1'000'000'000ull + u64(ts.tv_nsec)
```

<a id="sym-1152945"></a>

## uba::EventWin32::Create

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventWin32.inl, строка 11 · function

```
bool uba::EventWin32::Create(EventResetType rt,bool=true)
```

AST · строки 11–16

```
13 Записывает в m_resetType.value значение rt
14 Записывает в m_handle значение CreateEvent(nullptr, rt == EventResetType_Manual, false, NULL)
15 Возвращает m_handle != 0
```

<a id="sym-1152946"></a>

## uba::EventWin32::Destroy

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventWin32.inl, строка 18 · function

```
void uba::EventWin32::Destroy()
```

AST · строки 18–22

```
20 Вызывает CloseHandle(m_handle)
21 Записывает в m_handle значение 0
```

<a id="sym-1152947"></a>

## uba::EventWin32::Set

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventWin32.inl, строка 24 · function

```
void uba::EventWin32::Set()
```

Передаёт управление SetEvent с аргументами m_handle. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает SetEvent(m_handle)
```

<a id="sym-1152948"></a>

## uba::EventWin32::Reset

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventWin32.inl, строка 29 · function

```
void uba::EventWin32::Reset()
```

Передаёт управление ResetEvent с аргументами m_handle. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает ResetEvent(m_handle)
```

<a id="sym-1152949"></a>

## uba::EventWin32::IsSet

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventWin32.inl, строка 34 · function

```
bool uba::EventWin32::IsSet(u32 timeOutMs)
```

AST · строки 34–37

```
36 Возвращает WaitForSingleObject(m_handle, timeOutMs) == 0
```

<a id="sym-1152950"></a>

## uba::EventWin32::Create

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventWin32.inl, строка 39 · function

```
bool uba::EventWin32::Create(StringView name,bool isOwner)
```

AST · строки 39–43

```
41 Вызывает UBA_ASSERT(false)
42 Возвращает false
```

<a id="sym-1152951"></a>

## uba::EventWin32::ToString

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventWin32.inl, строка 45 · function

```
void uba::EventWin32::ToString(StringBufferBase & out)
```

Передаёт управление UBA_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает UBA_ASSERT(false)
```

<a id="sym-1152952"></a>

## uba::EventWin32::GetHandle

Source/Programs/UnrealBuildAccelerator/Core/Private/UbaEventWin32.inl, строка 50 · function

```
void * uba::EventWin32::GetHandle()
```

AST · строки 50–53

```
52 Возвращает m_handle
```

<a id="sym-1152953"></a>

## uba::LowerBound

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 13 · function

```
It uba::LowerBound(It first,It last,const T & value,Cmp cmp)
```

AST · строки 13–24

```
15 Цикл с условием — while (first < last)
17   Объявляет — It mid = first + (last - first) / 2;
18   Если (cmp(*mid, value))
19     Записывает в first значение mid + 1
20   Иначе
21     Записывает в last значение mid
23 Возвращает first
```

<a id="sym-1152954"></a>

## uba::LowerBound

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 27 · function

```
It uba::LowerBound(It first,It last,const T & value)
```

AST · строки 27–30

```
29 Возвращает LowerBound(first, last, value, [](const auto& a, const auto& b) { return a < b; })
```

<a id="sym-1152955"></a>

## uba::LowerBound::__anonfed02a250102

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 29 · function

```
uba::LowerBound::__anonfed02a250102(const auto& a, const auto& b)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает a < b
```

<a id="sym-1152956"></a>

## uba::BinarySearch

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 34 · function

```
bool uba::BinarySearch(It first,It last,const T & value,Cmp cmp)
```

AST · строки 34–38

```
36 Объявляет — It it = LowerBound(first, last, value, cmp);
37 Возвращает it != last && !cmp(value, *it)
```

<a id="sym-1152957"></a>

## uba::BinarySearch

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 41 · function

```
bool uba::BinarySearch(It first,It last,const T & value)
```

AST · строки 41–44

```
43 Возвращает BinarySearch(first, last, value, [](const auto& a, const auto& b) { return a < b; })
```

<a id="sym-1152958"></a>

## uba::BinarySearch::__anonfed02a250202

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 43 · function

```
uba::BinarySearch::__anonfed02a250202(const auto& a, const auto& b)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает a < b
```

<a id="sym-1152959"></a>

## uba::detail::InsertionSort

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 51 · function

```
void uba::detail::InsertionSort(It first,It last,Cmp cmp)
```

AST · строки 51–64

```
53 Цикл — for (It it = first + 1; it < last; ++it)
55   Объявляет — auto tmp = std::move(*it);
56   Объявляет — It hole = it;
57   Цикл с условием — while (hole > first && cmp(tmp, *(hole - 1)))
59     Записывает в *hole значение std::move(*(hole - 1))
60     Операция — --hole
62   Записывает в *hole значение std::move(tmp)
```

<a id="sym-1152960"></a>

## uba::detail::QuickSort

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 67 · function

```
void uba::detail::QuickSort(It first,It last,Cmp cmp)
```

AST · строки 67–102

```
69 Цикл с условием — while (last - first > 16)
72   Объявляет — It mid = first + (last - first) / 2;
73   Объявляет — It hi = last - 1;
74   Если (cmp(*mid, *first))
74     Объявляет — auto t = std::move(*mid);
74     Записывает в *mid значение std::move(*first)
74     Записывает в *first значение std::move(t)
75   Если (cmp(*hi, *first))
75     Объявляет — auto t = std::move(*hi);
75     Записывает в *hi значение std::move(*first)
75     Записывает в *first значение std::move(t)
76   Если (cmp(*hi, *mid))
76     Объявляет — auto t = std::move(*hi);
76     Записывает в *hi значение std::move(*mid)
76     Записывает в *mid значение std::move(t)
78   Объявляет — auto t = std::move(*mid);
78   Записывает в *mid значение std::move(*(hi - 1))
78   Записывает в *(hi - 1) значение std::move(t)
79   Объявляет — auto pivot = std::move(*(hi - 1));
80   Объявляет — It i = first, j = hi - 1;
81   Цикл — for (;;)
83     Цикл с условием — while (cmp(*(++i), pivot))
84     Цикл с условием — while (cmp(pivot, *(--j)))
85     Если (i >= j)
85       Выходит из ближайшего цикла или switch — break;
86     Объявляет — auto t = std::move(*i);
86     Записывает в *i значение std::move(*j)
86     Записывает в *j значение std::move(t)
88   Записывает в *(hi - 1) значение std::move(*i)
88   Записывает в *i значение std::move(pivot)
90   Если (i - first < last - (i + 1))
92     Вызывает QuickSort(first, i, cmp)
93     Записывает в first значение i + 1
95   Иначе
97     Вызывает QuickSort(i + 1, last, cmp)
98     Записывает в last значение i
101 Вызывает InsertionSort(first, last, cmp)
```

<a id="sym-1152961"></a>

## uba::Sort

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 106 · function

```
void uba::Sort(It first,It last,Cmp cmp)
```

Передаёт управление detail::QuickSort с аргументами first, last, cmp. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает detail::QuickSort(first, last, cmp)
```

<a id="sym-1152962"></a>

## uba::Sort

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 112 · function

```
void uba::Sort(It first,It last)
```

AST · строки 112–115

```
114 Вызывает Sort(first, last, [](const auto& a, const auto& b) { return a < b; })
```

<a id="sym-1152963"></a>

## uba::Sort::__anonfed02a250302

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaAlgorithm.h, строка 114 · function

```
uba::Sort::__anonfed02a250302(const auto& a, const auto& b)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — []
114 Возвращает a < b
```

<a id="sym-1152964"></a>

## uba::GlobalRules::FileCanBeCompressed

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 12 · prototype

```
bool uba::GlobalRules::FileCanBeCompressed(const StringView & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152965"></a>

## uba::GlobalRules::GetUsedCountBeforeFree

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 13 · prototype

```
u8 uba::GlobalRules::GetUsedCountBeforeFree(const StringView & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152966"></a>

## uba::ApplicationRules::AllowDetach

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 34 · function

```
bool uba::ApplicationRules::AllowDetach() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-1152967"></a>

## uba::ApplicationRules::CanDetour

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 40 · function

```
bool uba::ApplicationRules::CanDetour(StringView file,bool isRunningRemote) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-1152968"></a>

## uba::ApplicationRules::IsThrowAway

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 46 · function

```
bool uba::ApplicationRules::IsThrowAway(StringView fileName,bool isRunningRemote) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-1152969"></a>

## uba::ApplicationRules::KeepInMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 53 · function

```
bool uba::ApplicationRules::KeepInMemory(StringView fileName,StringView systemTemp,bool isRunningRemote,bool isWrite) const
```

Возвращает результат IsThrowAway с аргументами fileName, isRunningRemote. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает IsThrowAway(fileName, isRunningRemote)
```

<a id="sym-1152970"></a>

## uba::ApplicationRules::FileTypeMaxSize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 61 · function

```
u64 uba::ApplicationRules::FileTypeMaxSize(const StringView & file,bool isSystemOrTempFile) const
```

AST · строки 61–64

```
63 Возвращает 8ull * 1024 * 1024 * 1024
```

<a id="sym-1152971"></a>

## uba::ApplicationRules::FileTypeCommitSize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 67 · function

```
u32 uba::ApplicationRules::FileTypeCommitSize(StringView file) const
```

AST · строки 67–70

```
69 Возвращает 1 * 1024 * 1024
```

<a id="sym-1152972"></a>

## uba::ApplicationRules::IsOutputFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 73 · function

```
bool uba::ApplicationRules::IsOutputFile(StringView fileName,StringView systemTemp) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-1152973"></a>

## uba::ApplicationRules::KeepTempOutputFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 79 · function

```
bool uba::ApplicationRules::KeepTempOutputFile(const StringView & fileName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–82

```
81 Возвращает false
```

<a id="sym-1152974"></a>

## uba::ApplicationRules::IsInvisible

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 85 · function

```
bool uba::ApplicationRules::IsInvisible(const StringView & fileName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-1152975"></a>

## uba::ApplicationRules::CanExist

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 91 · function

```
bool uba::ApplicationRules::CanExist(StringView file) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-1152976"></a>

## uba::ApplicationRules::IsRarelyRead

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 98 · function

```
bool uba::ApplicationRules::IsRarelyRead(const StringView & file) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-1152977"></a>

## uba::ApplicationRules::IsMaybeReadAfterWritten

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 105 · function

```
bool uba::ApplicationRules::IsMaybeReadAfterWritten(const StringView & fileName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-1152978"></a>

## uba::ApplicationRules::AllowStorageProxy

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 110 · function

```
bool uba::ApplicationRules::AllowStorageProxy(const StringView & file) const
```

AST · строки 110–113

```
112 Возвращает !IsRarelyRead(file)
```

<a id="sym-1152979"></a>

## uba::ApplicationRules::AllowMiMalloc

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 116 · function

```
bool uba::ApplicationRules::AllowMiMalloc() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-1152980"></a>

## uba::ApplicationRules::AllowLoadLibrary

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 122 · function

```
bool uba::ApplicationRules::AllowLoadLibrary(const tchar * libraryName) const
```

AST · строки 122–127

```
124 Если (Contains(libraryName, TC("nvinject.dll")) || Contains(libraryName, TC("nviewH64.dll")))
125   Возвращает false
126 Возвращает true
```

<a id="sym-1152981"></a>

## uba::ApplicationRules::SuppressLogLine

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 131 · function

```
bool uba::ApplicationRules::SuppressLogLine(const tchar * logLine,u32 logLineLen) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–134

```
133 Возвращает false
```

<a id="sym-1152982"></a>

## uba::ApplicationRules::IsExitCodeSuccess

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 137 · function

```
bool uba::ApplicationRules::IsExitCodeSuccess(u32 exitCode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 137–140

```
139 Возвращает true
```

<a id="sym-1152983"></a>

## uba::ApplicationRules::RepairMalformedLibPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 143 · function

```
void uba::ApplicationRules::RepairMalformedLibPath(const tchar * path) const
```

AST · строки 143–146

```
144 Пустое тело функции.
```

<a id="sym-1152984"></a>

## uba::ApplicationRules::IsCacheable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 149 · function

```
bool uba::ApplicationRules::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–152

```
151 Возвращает true
```

<a id="sym-1152985"></a>

## uba::ApplicationRules::CanDependOnCompressedFiles

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 154 · function

```
bool uba::ApplicationRules::CanDependOnCompressedFiles()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 154–157

```
156 Возвращает false
```

<a id="sym-1152986"></a>

## uba::ApplicationRules::SendFileCompressedFromClient

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 160 · function

```
bool uba::ApplicationRules::SendFileCompressedFromClient(const StringView & fileName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–163

```
162 Возвращает true
```

<a id="sym-1152987"></a>

## uba::ApplicationRules::ShouldExtractSymbols

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 167 · function

```
bool uba::ApplicationRules::ShouldExtractSymbols(const StringView & fileName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–170

```
169 Возвращает false
```

<a id="sym-1152988"></a>

## uba::ApplicationRules::LibrariesToPreload

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 173 · function

```
const tchar * const * uba::ApplicationRules::LibrariesToPreload() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 173–176

```
175 Возвращает nullptr
```

<a id="sym-1152989"></a>

## uba::ApplicationRules::ShouldDevirtualizeFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 179 · function

```
bool uba::ApplicationRules::ShouldDevirtualizeFile(const StringView & fileName,bool & outEscapeSpaces) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–182

```
181 Возвращает false
```

<a id="sym-1152990"></a>

## uba::ApplicationRules::GetDependencyCrawlerType

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 184 · function

```
DependencyCrawlerType uba::ApplicationRules::GetDependencyCrawlerType() const
```

AST · строки 184–187

```
186 Возвращает DependencyCrawlerType_None
```

<a id="sym-1152991"></a>

## uba::ApplicationRules::ReportAllExceptions

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 189 · function

```
bool uba::ApplicationRules::ReportAllExceptions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–192

```
191 Возвращает false
```

<a id="sym-1152992"></a>

## uba::ApplicationRules::CloseFileMappingAfterUse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 197 · function

```
bool uba::ApplicationRules::CloseFileMappingAfterUse(StringView fileName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–200

```
199 Возвращает false
```

<a id="sym-1152993"></a>

## uba::ApplicationRules::SupportsPlaceholder

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 203 · function

```
bool uba::ApplicationRules::SupportsPlaceholder(StringView fileName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 203–206

```
205 Возвращает false
```

<a id="sym-1152994"></a>

## uba::ApplicationRules::SupportsRacing

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 208 · function

```
bool uba::ApplicationRules::SupportsRacing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–211

```
210 Возвращает false
```

<a id="sym-1152995"></a>

## uba::ApplicationRules::ShouldWriteFilesBeforeWaitOnExit

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 215 · function

```
bool uba::ApplicationRules::ShouldWriteFilesBeforeWaitOnExit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–218

```
217 Возвращает false
```

<a id="sym-1152996"></a>

## uba::ApplicationRules::Time64AlwaysReturnZero

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 220 · function

```
bool uba::ApplicationRules::Time64AlwaysReturnZero() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–223

```
222 Возвращает false
```

<a id="sym-1152997"></a>

## uba::GetApplicationRules

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 231 · prototype

```
const RulesRec * uba::GetApplicationRules()
```

Реализация для этой записи пока не установлена.

<a id="sym-1152998"></a>

## uba::GetApplicationHash

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaApplicationRules.h, строка 232 · prototype

```
u32 uba::GetApplicationHash(const StringView & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1152999"></a>

## uba::Guid::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBase.h, строка 30 · function

```
bool uba::Guid::operator ==(const Guid & o) const
```

AST · строки 30–30

```
30 Возвращает *(u64*)&data1 == *(u64*)&o.data1 && *(u64*)data4 == *(u64*)o.data4
```

<a id="sym-1153000"></a>

## uba::Min

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBase.h, строка 33 · function

```
const T & uba::Min(const T & a,const T & b)
```

Границы Ctags · строки 33–33

```
33 Возвращает (b < a) ? b : a
```

