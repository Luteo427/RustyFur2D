# Записи 1500001–1501000

[По модулям](README.md) · [Предыдущий том](symbols-1500.md) · [Следующий том](symbols-1502.md)

<a id="sym-1500001"></a>

## BuildPatchServices::FBuildInstallerThread::FMsg::FMsg

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 29 · function

```
BuildPatchServices::FBuildInstallerThread::FMsg::FMsg(TUniqueFunction<void ()> InTask,EMsg InMsg)
```

AST · строки 29–32

```
30 Инициализирует — : Task(MoveTemp(InTask)) , Msg(InMsg)
32 Пустое тело функции.
```

<a id="sym-1500002"></a>

## BuildPatchServices::FBuildInstallerThread::~FBuildInstallerThread

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 39 · prototype

```
BuildPatchServices::FBuildInstallerThread::~FBuildInstallerThread()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499987)

<a id="sym-1500003"></a>

## BuildPatchServices::FBuildInstallerThread::StartThread

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 41 · prototype

```
bool BuildPatchServices::FBuildInstallerThread::StartThread(const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499988)

<a id="sym-1500004"></a>

## BuildPatchServices::FBuildInstallerThread::RunTask

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 44 · prototype

```
void BuildPatchServices::FBuildInstallerThread::RunTask(TUniqueFunction<void ()> Task)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499989)

Комментарий исходника

```
IBuildInstallerThread interface begin
```

<a id="sym-1500005"></a>

## BuildPatchServices::FBuildInstallerThread::Run

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 48 · prototype

```
uint32 BuildPatchServices::FBuildInstallerThread::Run()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499990)

Комментарий исходника

```
FRunnable interface begin
```

<a id="sym-1500006"></a>

## BuildPatchServices::FBuildInstallerThread::Stop

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 49 · prototype

```
void BuildPatchServices::FBuildInstallerThread::Stop()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499991)

<a id="sym-1500007"></a>

## BuildPatchServices::FBuildInstallerSharedContext::FBuildInstallerSharedContext

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 64 · function

```
BuildPatchServices::FBuildInstallerSharedContext::FBuildInstallerSharedContext(const TCHAR * InDebugName)
```

AST · строки 64–64

```
64 Инициализирует — : DebugName(InDebugName)
64 Пустое тело функции.
```

<a id="sym-1500008"></a>

## BuildPatchServices::FBuildInstallerSharedContext::~FBuildInstallerSharedContext

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 65 · prototype

```
BuildPatchServices::FBuildInstallerSharedContext::~FBuildInstallerSharedContext()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499995)

<a id="sym-1500009"></a>

## BuildPatchServices::FBuildInstallerSharedContext::CreateThread

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 68 · prototype

```
IBuildInstallerThread * BuildPatchServices::FBuildInstallerSharedContext::CreateThread()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499996)

Комментарий исходника

```
IBuildInstallerSharedContext interface begin
```

<a id="sym-1500010"></a>

## BuildPatchServices::FBuildInstallerSharedContext::ReleaseThread

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 69 · prototype

```
void BuildPatchServices::FBuildInstallerSharedContext::ReleaseThread(IBuildInstallerThread * Thread)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499997)

<a id="sym-1500011"></a>

## BuildPatchServices::FBuildInstallerSharedContext::PreallocateThreads

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 70 · prototype

```
void BuildPatchServices::FBuildInstallerSharedContext::PreallocateThreads(uint32 NumThreads)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499993)

<a id="sym-1500012"></a>

## BuildPatchServices::FBuildInstallerSharedContext::NumThreadsPerInstaller

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 71 · prototype

```
uint32 BuildPatchServices::FBuildInstallerSharedContext::NumThreadsPerInstaller(bool bUseChunkDBs,bool bHasInstallSource) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499994)

<a id="sym-1500013"></a>

## BuildPatchServices::FBuildInstallerSharedContext::CreateThreadInternal

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 75 · prototype

```
IBuildInstallerThread * BuildPatchServices::FBuildInstallerSharedContext::CreateThreadInternal()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499992)

<a id="sym-1500014"></a>

## BuildPatchServices::FBuildInstallerSharedContextFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 95 · prototype

```
IBuildInstallerSharedContextRef BuildPatchServices::FBuildInstallerSharedContextFactory::Create(const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499998)

Комментарий исходника

```
@param DebugName          Used to tag resources allocated with the shared context.
@return an instance of an IBuildInstallerSharedContex implementation.
```

<a id="sym-1500015"></a>

## MachineConfigHelpers::LoadInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 9 · function

```
TSet<FString> MachineConfigHelpers::LoadInstalledPrereqIds(const FString & LocalMachineConfigFile)
```

AST · строки 9–15

```
11 Вызывает check(IsInGameThread())
12 Объявляет — TArray<FString> ConfigStrings;
13 Вызывает GConfig->GetArray(TEXT("Portal.BuildPatch"), TEXT("InstalledPrereqs"), ConfigStrings, LocalMachineConfigFile)
14 Возвращает TSet<FString>(ConfigStrings)
```

<a id="sym-1500016"></a>

## MachineConfigHelpers::SaveInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 17 · function

```
void MachineConfigHelpers::SaveInstalledPrereqIds(const FString & LocalMachineConfigFile,const TSet<FString> & InstalledPrereqIds,bool bFlush)
```

AST · строки 17–25

```
19 Вызывает check(IsInGameThread())
20 Вызывает GConfig->SetArray(TEXT("Portal.BuildPatch"), TEXT("InstalledPrereqs"), InstalledPrereqIds.Array(), LocalMachineConfigFile)
21 Если (bFlush)
23   Вызывает GConfig->Flush(false, LocalMachineConfigFile)
```

<a id="sym-1500017"></a>

## BuildPatchServices::FMachineConfig::FMachineConfig

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 39 · prototype

```
BuildPatchServices::FMachineConfig::FMachineConfig(const FString & InLocalMachineConfigFile,bool bAlwaysFlushChanges)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500020)

Комментарий исходника

```
Constructor
@param InLocalMachineConfigFile      The name of the configuration file which will hold the per machine config data.
@param bAlwaysFlushChanges           If true, then we'll always flush changes straight to disk after saving values.
```

<a id="sym-1500018"></a>

## BuildPatchServices::FMachineConfig::LoadInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 42 · prototype

```
TSet<FString> BuildPatchServices::FMachineConfig::LoadInstalledPrereqIds()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500021)

Комментарий исходника

```
~ Begin IMachineConfig Interface
```

<a id="sym-1500019"></a>

## BuildPatchServices::FMachineConfig::SaveInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 43 · prototype

```
void BuildPatchServices::FMachineConfig::SaveInstalledPrereqIds(const TSet<FString> & InstalledPrereqIds)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500023)

<a id="sym-1500020"></a>

## BuildPatchServices::FMachineConfig::FMachineConfig

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 53 · function

```
BuildPatchServices::FMachineConfig::FMachineConfig(const FString & InLocalMachineConfigFile,bool bInAlwaysFlushChanges)
```

AST · строки 53–60

```
54 Инициализирует — : LocalMachineConfigFile(InLocalMachineConfigFile) , bAlwaysFlushChanges(bInAlwaysFlushChanges)
59 Вызывает GConfig->Add(LocalMachineConfigFile, FConfigFile())
```

<a id="sym-1500021"></a>

## BuildPatchServices::FMachineConfig::LoadInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 62 · function

```
TSet<FString> BuildPatchServices::FMachineConfig::LoadInstalledPrereqIds()
```

AST · строки 62–68

```
64 Возвращает AsyncHelpers::ExecuteOnGameThread<TSet<FString>>([this]() { return MachineConfigHelpers::LoadInstalledPrereqIds(LocalMachineConfigFile); }).Get()
```

<a id="sym-1500022"></a>

## BuildPatchServices::FMachineConfig::LoadInstalledPrereqIds::__anon1b2c3f420102

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 65 · function

```
BuildPatchServices::FMachineConfig::LoadInstalledPrereqIds::__anon1b2c3f420102()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [this]
66 Возвращает MachineConfigHelpers::LoadInstalledPrereqIds(LocalMachineConfigFile)
```

<a id="sym-1500023"></a>

## BuildPatchServices::FMachineConfig::SaveInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 70 · function

```
void BuildPatchServices::FMachineConfig::SaveInstalledPrereqIds(const TSet<FString> & InstalledPrereqIds)
```

AST · строки 70–76

```
72 Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this, &InstalledPrereqIds]() { MachineConfigHelpers::SaveInstalledPrereqIds(LocalMachineConfigFile, InstalledPrereqIds, bAlwaysFlushChanges); }).Wait()
```

<a id="sym-1500024"></a>

## BuildPatchServices::FMachineConfig::SaveInstalledPrereqIds::__anon1b2c3f420202

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 73 · function

```
BuildPatchServices::FMachineConfig::SaveInstalledPrereqIds::__anon1b2c3f420202()
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [this, &InstalledPrereqIds]
74 Вызывает MachineConfigHelpers::SaveInstalledPrereqIds(LocalMachineConfigFile, InstalledPrereqIds, bAlwaysFlushChanges)
```

<a id="sym-1500025"></a>

## BuildPatchServices::FMachineConfigFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.cpp, строка 78 · function

```
IMachineConfig * BuildPatchServices::FMachineConfigFactory::Create(const FString & LocalMachineConfigFile,bool bAlwaysFlushChanges)
```

AST · строки 78–81

```
80 Возвращает new FMachineConfig(LocalMachineConfigFile, bAlwaysFlushChanges)
```

<a id="sym-1500026"></a>

## BuildPatchServices::IMachineConfig::~IMachineConfig

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.h, строка 14 · prototype

```
BuildPatchServices::IMachineConfig::~IMachineConfig()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500027"></a>

## BuildPatchServices::IMachineConfig::LoadInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.h, строка 20 · prototype

```
TSet<FString> BuildPatchServices::IMachineConfig::LoadInstalledPrereqIds()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500028"></a>

## BuildPatchServices::IMachineConfig::SaveInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.h, строка 26 · prototype

```
void BuildPatchServices::IMachineConfig::SaveInstalledPrereqIds(const TSet<FString> & InstalledPrereqIds)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500029"></a>

## BuildPatchServices::FMachineConfigFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/MachineConfig.h, строка 41 · prototype

```
IMachineConfig * BuildPatchServices::FMachineConfigFactory::Create(const FString & LocalMachineConfigFile,bool bAlwaysFlushChanges)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500025)

Комментарий исходника

```
Creates an instance of IMachineConfig.
@param LocalMachineConfigFile   The path to an ini file which should contain the per machine configuration data.
@param bAlwaysFlushChanges      If true, then we'll always flush changes straight to disk after saving values.
@return a pointer to the new IMachineConfig instance created.
```

<a id="sym-1500030"></a>

## BuildPatchServices::FMemoryChunkStore::FMemoryChunkStore

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 14 · prototype

```
BuildPatchServices::FMemoryChunkStore::FMemoryChunkStore(int32 InStoreSize,IChunkEvictionPolicy * InEvictionPolicy,IChunkStore * InOverflowStore,IMemoryChunkStoreStat * InMemoryChunkStoreStat,IChunkReferenceTracker * InChunkReferenceTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500041)

<a id="sym-1500031"></a>

## BuildPatchServices::FMemoryChunkStore::~FMemoryChunkStore

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 15 · prototype

```
BuildPatchServices::FMemoryChunkStore::~FMemoryChunkStore()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500042)

<a id="sym-1500032"></a>

## BuildPatchServices::FMemoryChunkStore::Put

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 18 · prototype

```
void BuildPatchServices::FMemoryChunkStore::Put(const FGuid & DataId,TUniquePtr<IChunkDataAccess> ChunkData)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500043)

Комментарий исходника

```
IChunkStore interface begin.
```

<a id="sym-1500033"></a>

## BuildPatchServices::FMemoryChunkStore::Get

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 19 · prototype

```
IChunkDataAccess * BuildPatchServices::FMemoryChunkStore::Get(const FGuid & DataId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500044)

<a id="sym-1500034"></a>

## BuildPatchServices::FMemoryChunkStore::Remove

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 20 · prototype

```
TUniquePtr<IChunkDataAccess> BuildPatchServices::FMemoryChunkStore::Remove(const FGuid & DataId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500045)

<a id="sym-1500035"></a>

## BuildPatchServices::FMemoryChunkStore::GetSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 21 · prototype

```
int32 BuildPatchServices::FMemoryChunkStore::GetSize() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500046)

<a id="sym-1500036"></a>

## BuildPatchServices::FMemoryChunkStore::SetLostChunkCallback

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 22 · prototype

```
void BuildPatchServices::FMemoryChunkStore::SetLostChunkCallback(TFunction<void (const FGuid &)> Callback)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500047)

<a id="sym-1500037"></a>

## BuildPatchServices::FMemoryChunkStore::DumpToOverflow

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 26 · prototype

```
void BuildPatchServices::FMemoryChunkStore::DumpToOverflow()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500048)

Комментарий исходника

```
IMemoryChunkStore interface begin.
```

<a id="sym-1500038"></a>

## BuildPatchServices::FMemoryChunkStore::PutInternal

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 30 · prototype

```
void BuildPatchServices::FMemoryChunkStore::PutInternal(const FGuid & DataId,TUniquePtr<IChunkDataAccess> ChunkData,bool bIsNewChunk)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500049)

<a id="sym-1500039"></a>

## BuildPatchServices::FMemoryChunkStore::UpdateStoreUsage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 31 · prototype

```
void BuildPatchServices::FMemoryChunkStore::UpdateStoreUsage() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500050)

<a id="sym-1500040"></a>

## BuildPatchServices::FMemoryChunkStore::ExecLostChunkCallback

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 32 · prototype

```
void BuildPatchServices::FMemoryChunkStore::ExecLostChunkCallback(const FGuid & LostChunk)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500051)

<a id="sym-1500041"></a>

## BuildPatchServices::FMemoryChunkStore::FMemoryChunkStore

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 48 · function

```
BuildPatchServices::FMemoryChunkStore::FMemoryChunkStore(int32 InStoreSize,IChunkEvictionPolicy * InEvictionPolicy,IChunkStore * InOverflowStore,IMemoryChunkStoreStat * InMemoryChunkStoreStat,IChunkReferenceTracker * InOptionalChunkReferenceTracker)
```

AST · строки 48–62

```
49 Инициализирует — : StoreSize(InStoreSize) , Store() , EvictionPolicy(InEvictionPolicy) , OverflowStore(InOverflowStore) , MemoryChunkStoreStat(InMemoryChunkStoreStat) , OptionalChunkReferenceTracker(InOptionalChunkReferenceTracker) , LostChunkCallbackCs() , LostChunkCallback(nullptr) , LastGetId() , LastGetData(nullptr) , ThreadLockCs()
61 Вызывает MemoryChunkStoreStat->OnStoreSizeUpdated(StoreSize)
```

<a id="sym-1500042"></a>

## BuildPatchServices::FMemoryChunkStore::~FMemoryChunkStore

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 64 · function

```
BuildPatchServices::FMemoryChunkStore::~FMemoryChunkStore()
```

AST · строки 64–75

```
66 Перебор — for (const TPair<FGuid, TUniquePtr<IChunkDataAccess>>& Entry : Store)
68   Вызывает MemoryChunkStoreStat->OnChunkReleased(Entry.Key)
70 Если (LastGetData.IsValid())
72   Вызывает MemoryChunkStoreStat->OnChunkReleased(LastGetId)
74 Вызывает MemoryChunkStoreStat->OnStoreUseUpdated(0)
```

<a id="sym-1500043"></a>

## BuildPatchServices::FMemoryChunkStore::Put

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 77 · function

```
void BuildPatchServices::FMemoryChunkStore::Put(const FGuid & DataId,TUniquePtr<IChunkDataAccess> ChunkData)
```

AST · строки 77–80

```
79 Вызывает PutInternal(DataId, MoveTemp(ChunkData), true)
```

<a id="sym-1500044"></a>

## BuildPatchServices::FMemoryChunkStore::Get

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 82 · function

```
IChunkDataAccess * BuildPatchServices::FMemoryChunkStore::Get(const FGuid & DataId)
```

AST · строки 82–134

```
85 Объявляет — FScopeLock ThreadLock(&ThreadLockCs);
86 Если (LastGetId != DataId)
88   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MemoryStore_Get)
90   Если (LastGetData.IsValid() && LastGetId.IsValid())
92     Если (Store.Contains(LastGetId) == false)
97       Если (OptionalChunkReferenceTracker && OptionalChunkReferenceTracker->GetReferenceCount(LastGetId) == 0)
101         Вызывает MemoryChunkStoreStat->OnChunkReleased(LastGetId)
103       Иначе
105         Вызывает PutInternal(LastGetId, MoveTemp(LastGetData), false)
110   Вызывает LastGetId.Invalidate()
111   Вызывает LastGetData.Reset()
113   Если (Store.Contains(DataId))
115     Записывает в LastGetData значение MoveTemp(Store[DataId])
116     Вызывает Store.Remove(DataId)
118   Иначе
118     Если (OverflowStore != nullptr)
120       Записывает в LastGetData значение OverflowStore->Remove(DataId)
121       Если (LastGetData.IsValid())
123         Вызывает MemoryChunkStoreStat->OnChunkStored(DataId)
124         Вызывает UpdateStoreUsage()
128   Если (LastGetData.IsValid())
130     Записывает в LastGetId значение DataId
133 Возвращает LastGetData.Get()
```

<a id="sym-1500045"></a>

## BuildPatchServices::FMemoryChunkStore::Remove

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 136 · function

```
TUniquePtr<IChunkDataAccess> BuildPatchServices::FMemoryChunkStore::Remove(const FGuid & DataId)
```

AST · строки 136–153

```
139 Объявляет — FScopeLock ThreadLock(&ThreadLockCs);
140 Объявляет — TUniquePtr<IChunkDataAccess> Rtn = nullptr;
141 Если (LastGetId == DataId)
143   Вызывает LastGetId.Invalidate()
144   Записывает в Rtn значение MoveTemp(LastGetData)
146 Если (Store.Contains(DataId))
148   Записывает в Rtn значение MoveTemp(Store[DataId])
149   Вызывает Store.Remove(DataId)
151 Вызывает UpdateStoreUsage()
152 Возвращает MoveTemp(Rtn)
```

<a id="sym-1500046"></a>

## BuildPatchServices::FMemoryChunkStore::GetSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 155 · function

```
int32 BuildPatchServices::FMemoryChunkStore::GetSize() const
```

AST · строки 155–158

```
157 Возвращает StoreSize
```

<a id="sym-1500047"></a>

## BuildPatchServices::FMemoryChunkStore::SetLostChunkCallback

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 160 · function

```
void BuildPatchServices::FMemoryChunkStore::SetLostChunkCallback(TFunction<void (const FGuid &)> Callback)
```

AST · строки 160–165

```
163 Объявляет — FScopeLock ThreadLock(&LostChunkCallbackCs);
164 Записывает в LostChunkCallback значение MoveTemp(Callback)
```

<a id="sym-1500048"></a>

## BuildPatchServices::FMemoryChunkStore::DumpToOverflow

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 167 · function

```
void BuildPatchServices::FMemoryChunkStore::DumpToOverflow()
```

AST · строки 167–186

```
170 Объявляет — FScopeLock ThreadLock(&ThreadLockCs);
171 Если (OverflowStore != nullptr)
173   Перебор — for (TPair<FGuid, TUniquePtr<IChunkDataAccess>>& Entry : Store)
175     Вызывает OverflowStore->Put(Entry.Key, MoveTemp(Entry.Value))
177   Если (LastGetData.IsValid())
179     Вызывает OverflowStore->Put(LastGetId, MoveTemp(LastGetData))
182 Вызывает Store.Empty()
183 Вызывает LastGetData.Reset()
184 Вызывает LastGetId.Invalidate()
185 Вызывает UpdateStoreUsage()
```

<a id="sym-1500049"></a>

## BuildPatchServices::FMemoryChunkStore::PutInternal

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 188 · function

```
void BuildPatchServices::FMemoryChunkStore::PutInternal(const FGuid & DataId,TUniquePtr<IChunkDataAccess> ChunkData,bool bIsNewChunk)
```

AST · строки 188–232

```
191 Объявляет — FScopeLock ThreadLock(&ThreadLockCs);
193 Вызывает Store.Add(DataId, MoveTemp(ChunkData))
194 Если (bIsNewChunk)
196   Вызывает MemoryChunkStoreStat->OnChunkStored(DataId)
197   Вызывает UpdateStoreUsage()
200 Если (!bIsNewChunk)
205   Завершает вызов без значения
209 Объявляет — TSet<FGuid> Cleanable;
210 Объявляет — TSet<FGuid> Bootable;
211 Вызывает EvictionPolicy->Query(Store, StoreSize, Cleanable, Bootable)
213 Перебор — for (const FGuid& CleanId : Cleanable)
215   Вызывает Store.Remove(CleanId)
216   Вызывает MemoryChunkStoreStat->OnChunkReleased(CleanId)
219 Перебор — for (const FGuid& BootId : Bootable)
221   Если (OverflowStore != nullptr)
223     Вызывает OverflowStore->Put(BootId, MoveTemp(Store[BootId]))
225   Иначе
227     Вызывает ExecLostChunkCallback(BootId)
229   Вызывает Store.Remove(BootId)
230   Вызывает MemoryChunkStoreStat->OnChunkBooted(BootId)
```

<a id="sym-1500050"></a>

## BuildPatchServices::FMemoryChunkStore::UpdateStoreUsage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 234 · function

```
void BuildPatchServices::FMemoryChunkStore::UpdateStoreUsage() const
```

AST · строки 234–239

```
236 Объявляет — const int32 LastGetCount = LastGetId.IsValid() && !Store.Contains(LastGetId);
237 Объявляет — const int32 StoreNum = Store.Num();
238 Вызывает MemoryChunkStoreStat->OnStoreUseUpdated(StoreNum + LastGetCount)
```

<a id="sym-1500051"></a>

## BuildPatchServices::FMemoryChunkStore::ExecLostChunkCallback

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 241 · function

```
void BuildPatchServices::FMemoryChunkStore::ExecLostChunkCallback(const FGuid & LostChunk)
```

AST · строки 241–249

```
244 Объявляет — FScopeLock ThreadLock(&LostChunkCallbackCs);
245 Если (LostChunkCallback)
247   Вызывает LostChunkCallback(LostChunk)
```

<a id="sym-1500052"></a>

## BuildPatchServices::FMemoryChunkStoreFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.cpp, строка 251 · function

```
IMemoryChunkStore * BuildPatchServices::FMemoryChunkStoreFactory::Create(int32 StoreSize,IChunkEvictionPolicy * EvictionPolicy,IChunkStore * OverflowStore,IMemoryChunkStoreStat * MemoryChunkStoreStat,IChunkReferenceTracker * InOptionalChunkReferenceTracker)
```

AST · строки 251–256

```
253 Вызывает check(EvictionPolicy != nullptr)
254 Вызывает check(MemoryChunkStoreStat != nullptr)
255 Возвращает new FMemoryChunkStore(StoreSize, EvictionPolicy, OverflowStore, MemoryChunkStoreStat, InOptionalChunkReferenceTracker)
```

<a id="sym-1500053"></a>

## BuildPatchServices::IMemoryChunkStore::~IMemoryChunkStore

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.h, строка 18 · prototype

```
BuildPatchServices::IMemoryChunkStore::~IMemoryChunkStore()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500054"></a>

## BuildPatchServices::IMemoryChunkStore::DumpToOverflow

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.h, строка 25 · prototype

```
void BuildPatchServices::IMemoryChunkStore::DumpToOverflow()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500055"></a>

## BuildPatchServices::FMemoryChunkStoreFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.h, строка 47 · prototype

```
IMemoryChunkStore * BuildPatchServices::FMemoryChunkStoreFactory::Create(int32 ChunkCount,IChunkEvictionPolicy * EvictionPolicy,IChunkStore * OverflowStore,IMemoryChunkStoreStat * MemoryChunkStoreStat,IChunkReferenceTracker * InOptionalChunkReferenceTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500052)

Комментарий исходника

```
Creates an instance of a chunk store class that stores chunks in memory.
When Put() is called and the store has >= ChunkCount entries, the EvictionPolicy will be used to select chunks which should
be Put() into the OverflowStore instance, and removed from this store.
If the EvictionPolicy allows it, the store will grow larger than ChunkCount.
When Get() is called on a chunk that is not in this store, Remove() will be attempted on the OverflowStore instance, and the
chunk will enter the memory store if it was successful.
@param ChunkCount                The size of the store, at which point chunks will start being evicted based on the policy provided.
@param EvictionPolicy            Required ptr to an eviction policy that will be used to clean out the store, and evict data when full.
@param OverflowStore             Required ptr to an IChunkStore which will be used as an overflow for evicted chunks.
@param MemoryChunkStoreStat      Required ptr to the statistics class.
@return the new IMemoryChunkStore instance created.
```

<a id="sym-1500056"></a>

## BuildPatchServices::IMemoryChunkStoreStat::~IMemoryChunkStoreStat

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.h, строка 57 · prototype

```
BuildPatchServices::IMemoryChunkStoreStat::~IMemoryChunkStoreStat()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500057"></a>

## BuildPatchServices::IMemoryChunkStoreStat::OnChunkStored

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.h, строка 63 · prototype

```
void BuildPatchServices::IMemoryChunkStoreStat::OnChunkStored(const FGuid & ChunkId)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500058"></a>

## BuildPatchServices::IMemoryChunkStoreStat::OnChunkReleased

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.h, строка 69 · prototype

```
void BuildPatchServices::IMemoryChunkStoreStat::OnChunkReleased(const FGuid & ChunkId)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500059"></a>

## BuildPatchServices::IMemoryChunkStoreStat::OnChunkBooted

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.h, строка 75 · prototype

```
void BuildPatchServices::IMemoryChunkStoreStat::OnChunkBooted(const FGuid & ChunkId)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500060"></a>

## BuildPatchServices::IMemoryChunkStoreStat::OnStoreUseUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.h, строка 81 · prototype

```
void BuildPatchServices::IMemoryChunkStoreStat::OnStoreUseUpdated(int32 ChunkCount)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500061"></a>

## BuildPatchServices::IMemoryChunkStoreStat::OnStoreSizeUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/MemoryChunkStore.h, строка 87 · prototype

```
void BuildPatchServices::IMemoryChunkStoreStat::OnStoreSizeUpdated(int32 Size)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500062"></a>

## MessagePumpHelpers::TryPump

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 33 · function

```
bool MessagePumpHelpers::TryPump(const TArray<BuildPatchServices::FMessageHandler * > & Handlers,const BuildPatchServices::FMessageUnion & MessageUnion)
```

AST · строки 33–44

```
35 Если (MessageUnion.HasSubtype<Type>())
37   Перебор — for (BuildPatchServices::FMessageHandler* Handler : Handlers)
39     Вызывает Handler->HandleMessage(MessageUnion.GetSubtype<Type>())
41   Возвращает true
43 Возвращает false
```

<a id="sym-1500063"></a>

## BuildPatchServices::FMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 54 · prototype

```
void BuildPatchServices::FMessagePump::SendMessage(FChunkSourceEvent Message)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500074)

Комментарий исходника

```
IMessagePump interface begin.
```

<a id="sym-1500064"></a>

## BuildPatchServices::FMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 55 · prototype

```
void BuildPatchServices::FMessagePump::SendMessage(FInstallationFileAction Message)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500075)

<a id="sym-1500065"></a>

## BuildPatchServices::FMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 56 · prototype

```
void BuildPatchServices::FMessagePump::SendMessage(FGenericMessage Message)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500073)

<a id="sym-1500066"></a>

## BuildPatchServices::FMessagePump::SendRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 57 · prototype

```
bool BuildPatchServices::FMessagePump::SendRequest(FChunkUriRequest Request,TFunction<void (FChunkUriResponse)> OnResponse)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500076)

<a id="sym-1500067"></a>

## BuildPatchServices::FMessagePump::SendRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 58 · prototype

```
void BuildPatchServices::FMessagePump::SendRequest(FDeltaUriRequest Request,TFunction<void (FExpiratedUrisResponse)> OnResponse)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500080)

<a id="sym-1500068"></a>

## BuildPatchServices::FMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 59 · prototype

```
void BuildPatchServices::FMessagePump::PumpMessages(const TArray<FMessageHandler * > & Handlers)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500079)

<a id="sym-1500069"></a>

## BuildPatchServices::FMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 60 · prototype

```
void BuildPatchServices::FMessagePump::PumpMessages()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500078)

<a id="sym-1500070"></a>

## BuildPatchServices::FMessagePump::RegisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 61 · prototype

```
void BuildPatchServices::FMessagePump::RegisterMessageHandler(FMessageHandler * MessageHandler)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500081)

<a id="sym-1500071"></a>

## BuildPatchServices::FMessagePump::UnregisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 62 · prototype

```
void BuildPatchServices::FMessagePump::UnregisterMessageHandler(FMessageHandler * MessageHandler)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500082)

<a id="sym-1500072"></a>

## BuildPatchServices::FMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 67 · prototype

```
void BuildPatchServices::FMessagePump::PumpMessages(const TArray<FMessageHandler * > & InHandlers,FRequest & RequestQueue)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500077)

<a id="sym-1500073"></a>

## BuildPatchServices::FMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 78 · function

```
void BuildPatchServices::FMessagePump::SendMessage(FGenericMessage Message)
```

AST · строки 78–81

```
80 Вызывает MessageQueue.Enqueue(FMessageUnion(MoveTemp(Message)))
```

<a id="sym-1500074"></a>

## BuildPatchServices::FMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 83 · function

```
void BuildPatchServices::FMessagePump::SendMessage(FChunkSourceEvent Message)
```

AST · строки 83–86

```
85 Вызывает MessageQueue.Enqueue(FMessageUnion(MoveTemp(Message)))
```

<a id="sym-1500075"></a>

## BuildPatchServices::FMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 88 · function

```
void BuildPatchServices::FMessagePump::SendMessage(FInstallationFileAction Message)
```

AST · строки 88–91

```
90 Вызывает MessageQueue.Enqueue(FMessageUnion(MoveTemp(Message)))
```

<a id="sym-1500076"></a>

## BuildPatchServices::FMessagePump::SendRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 93 · function

```
bool BuildPatchServices::FMessagePump::SendRequest(FChunkUriRequest Request,TFunction<void (FChunkUriResponse)> OnResponse)
```

AST · строки 93–101

```
95 Если (EnumHasAllFlags(static_cast<EMessageRequests>(MessageRequests.load()), EMessageRequests::ChunkUriRequest))
97   Вызывает ChunkUriRequestQueue.Enqueue(FChunkUriRequestResponse(MoveTemp(Request), MoveTemp(OnResponse)))
98   Возвращает true
100 Возвращает false
```

<a id="sym-1500077"></a>

## BuildPatchServices::FMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 104 · function

```
void BuildPatchServices::FMessagePump::PumpMessages(const TArray<FMessageHandler * > & InHandlers,FRequest & RequestQueue)
```

AST · строки 104–123

```
106 Объявляет — FResponse ChunkUriRequestResponse;
107 Цикл с условием — while (RequestQueue.Dequeue(ChunkUriRequestResponse))
109   Объявляет — bool bHandled = false;
110   Перебор — for (BuildPatchServices::FMessageHandler* Handler : InHandlers)
112     Если (Handler->HandleRequest(ChunkUriRequestResponse.template Get<0>(), ChunkUriRequestResponse.template Get<1>()))
114       Записывает в bHandled значение true
115       Выходит из ближайшего цикла или switch — break;
118   Если (!bHandled)
120     Вызывает DefaultMessageHandler.HandleRequest(ChunkUriRequestResponse.template Get<0>(), ChunkUriRequestResponse.template Get<1>())
```

<a id="sym-1500078"></a>

## BuildPatchServices::FMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 125 · function

```
void BuildPatchServices::FMessagePump::PumpMessages()
```

Передаёт управление PumpMessages с аргументами Handlers. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает PumpMessages(Handlers)
```

<a id="sym-1500079"></a>

## BuildPatchServices::FMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 130 · function

```
void BuildPatchServices::FMessagePump::PumpMessages(const TArray<FMessageHandler * > & ExtHandlers)
```

AST · строки 130–154

```
132 Объявляет — FMessageUnion MessageUnion;
133 Цикл с условием — while (MessageQueue.Dequeue(MessageUnion))
135   Если (MessagePumpHelpers::TryPump<FChunkSourceEvent>(ExtHandlers, MessageUnion))
137     Переходит к следующей итерации — continue;
139   Иначе
139     Если (MessagePumpHelpers::TryPump<FInstallationFileAction>(ExtHandlers, MessageUnion))
141       Переходит к следующей итерации — continue;
143     Иначе
143       Если (MessagePumpHelpers::TryPump<FGenericMessage>(ExtHandlers, MessageUnion))
145         Переходит к следующей итерации — continue;
150 Вызывает PumpMessages<FChunkUriRequestResponse>(ExtHandlers, ChunkUriRequestQueue)
153 Вызывает PumpMessages<FDeltaUriRequestResponse>(ExtHandlers, DeltaUriRequestQueue)
```

<a id="sym-1500080"></a>

## BuildPatchServices::FMessagePump::SendRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 156 · function

```
void BuildPatchServices::FMessagePump::SendRequest(FDeltaUriRequest Request,TFunction<void (FExpiratedUrisResponse)> OnResponse)
```

AST · строки 156–159

```
158 Вызывает DeltaUriRequestQueue.Enqueue(FDeltaUriRequestResponse(MoveTemp(Request), MoveTemp(OnResponse)))
```

<a id="sym-1500081"></a>

## BuildPatchServices::FMessagePump::RegisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 161 · function

```
void BuildPatchServices::FMessagePump::RegisterMessageHandler(FMessageHandler * InHandler)
```

AST · строки 161–165

```
163 Обновляет MessageRequests операцией |= с static_cast<uint32>(InHandler->GetMessageRequests())
164 Вызывает Handlers.Add(InHandler)
```

<a id="sym-1500082"></a>

## BuildPatchServices::FMessagePump::UnregisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 167 · function

```
void BuildPatchServices::FMessagePump::UnregisterMessageHandler(FMessageHandler * InHandler)
```

AST · строки 167–175

```
169 Записывает в MessageRequests значение 0
170 Вызывает Handlers.Remove(InHandler)
171 Перебор — for (FMessageHandler* Handler : Handlers)
173   Обновляет MessageRequests операцией |= с static_cast<uint32>(Handler->GetMessageRequests())
```

<a id="sym-1500083"></a>

## BuildPatchServices::FMessagePumpFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.cpp, строка 177 · function

```
IMessagePump * BuildPatchServices::FMessagePumpFactory::Create()
```

AST · строки 177–180

```
179 Возвращает new FMessagePump()
```

<a id="sym-1500084"></a>

## BuildPatchServices::IMessagePump::~IMessagePump

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 18 · prototype

```
BuildPatchServices::IMessagePump::~IMessagePump()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500085"></a>

## BuildPatchServices::IMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 24 · prototype

```
void BuildPatchServices::IMessagePump::SendMessage(FChunkSourceEvent Message)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500086"></a>

## BuildPatchServices::IMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 27 · prototype

```
void BuildPatchServices::IMessagePump::SendMessage(FGenericMessage Message)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500087"></a>

## BuildPatchServices::IMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 33 · prototype

```
void BuildPatchServices::IMessagePump::SendMessage(FInstallationFileAction Message)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500088"></a>

## BuildPatchServices::IMessagePump::SendRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 54 · prototype

```
bool BuildPatchServices::IMessagePump::SendRequest(FChunkUriRequest Request,TFunction<void (FChunkUriResponse)> OnResponse)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500089"></a>

## BuildPatchServices::IMessagePump::SendRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 61 · prototype

```
void BuildPatchServices::IMessagePump::SendRequest(FDeltaUriRequest Request,TFunction<void (FExpiratedUrisResponse)> OnResponse)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500090"></a>

## BuildPatchServices::IMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 68 · prototype

```
void BuildPatchServices::IMessagePump::PumpMessages(const TArray<FMessageHandler * > & Handlers)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500091"></a>

## BuildPatchServices::IMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 69 · prototype

```
void BuildPatchServices::IMessagePump::PumpMessages()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500092"></a>

## BuildPatchServices::IMessagePump::RegisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 76 · prototype

```
void BuildPatchServices::IMessagePump::RegisterMessageHandler(FMessageHandler * MessageHandler)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500093"></a>

## BuildPatchServices::IMessagePump::UnregisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 83 · prototype

```
void BuildPatchServices::IMessagePump::UnregisterMessageHandler(FMessageHandler * MessageHandler)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500094"></a>

## BuildPatchServices::FMessagePumpFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/MessagePump.h, строка 96 · prototype

```
IMessagePump * BuildPatchServices::FMessagePumpFactory::Create()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500083)

Комментарий исходника

```
Creates an instance of IMessagePump.
@return a pointer to the new IMessagePump instance created.
```

<a id="sym-1500095"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOptimisedDelta,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1500096"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogOptimisedDelta)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1500097"></a>

## ConfigHelpers::LoadRetries

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 21 · function

```
int32 ConfigHelpers::LoadRetries(const int32 Min,const FString & PreferenceName)
```

AST · строки 21–27

```
23 Объявляет — int32 DeltaRetries = 5;
24 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), *PreferenceName, DeltaRetries, GEngineIni)
25 Записывает в DeltaRetries значение FMath::Clamp<int32>(DeltaRetries, Min, 1000)
26 Возвращает DeltaRetries
```

<a id="sym-1500098"></a>

## ConfigHelpers::LoadDeltaRetries

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 29 · function

```
int32 ConfigHelpers::LoadDeltaRetries(const int32 Min)
```

AST · строки 29–32

```
31 Возвращает LoadRetries(Min, TEXT("DeltaRetries"))
```

<a id="sym-1500099"></a>

## ConfigHelpers::LoadDeltaUriRetries

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 34 · function

```
int32 ConfigHelpers::LoadDeltaUriRetries(const int32 Min)
```

AST · строки 34–37

```
36 Возвращает LoadRetries(Min, TEXT("DeltaUriRetries"))
```

<a id="sym-1500100"></a>

## BuildPatchServices::TAbortablePromise::TAbortablePromise

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 46 · prototype

```
BuildPatchServices::TAbortablePromise::TAbortablePromise()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500101"></a>

## BuildPatchServices::TAbortablePromise::~TAbortablePromise

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 47 · function

```
BuildPatchServices::TAbortablePromise::~TAbortablePromise()
```

Передаёт управление Abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Abort()
```

<a id="sym-1500102"></a>

## BuildPatchServices::TAbortablePromise::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 52 · function

```
void BuildPatchServices::TAbortablePromise::Abort()
```

AST · строки 52–58

```
54 Если (!bSetValue)
56   Вызывает SetValue(MakeShared<ResultType, ESPMode::ThreadSafe>(MakeError(UserCancelErrorCodes::UserRequested)))
```

<a id="sym-1500103"></a>

## BuildPatchServices::TAbortablePromise::GetFuture

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 60 · function

```
TFuture<TSharedPtr<ResultType,ESPMode::ThreadSafe>> BuildPatchServices::TAbortablePromise::GetFuture()
```

Возвращает результат Promise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Promise.GetFuture()
```

<a id="sym-1500104"></a>

## BuildPatchServices::TAbortablePromise::SetValue

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 65 · function

```
void BuildPatchServices::TAbortablePromise::SetValue(TSharedPtr<ResultType,ESPMode::ThreadSafe> Result)
```

AST · строки 65–69

```
67 Записывает в bSetValue значение true
68 Вызывает Promise.SetValue(MoveTemp(Result))
```

<a id="sym-1500105"></a>

## BuildPatchServices::FOptimisedDelta::FOptimisedDelta

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 81 · prototype

```
BuildPatchServices::FOptimisedDelta::FOptimisedDelta(const FOptimisedDeltaConfiguration & Configuration,FOptimisedDeltaDependencies Dependencies)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500118)

<a id="sym-1500106"></a>

## BuildPatchServices::FOptimisedDelta::GetResult

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 84 · prototype

```
const IOptimisedDelta::FResultValueOrError & BuildPatchServices::FOptimisedDelta::GetResult() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500120)

Комментарий исходника

```
IOptimisedDelta interface begin.
```

<a id="sym-1500107"></a>

## BuildPatchServices::FOptimisedDelta::GetMetaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 85 · prototype

```
int32 BuildPatchServices::FOptimisedDelta::GetMetaDownloadSize() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500121)

<a id="sym-1500108"></a>

## BuildPatchServices::FOptimisedDelta::IsReady

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 86 · prototype

```
bool BuildPatchServices::FOptimisedDelta::IsReady() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500122)

<a id="sym-1500109"></a>

## BuildPatchServices::FOptimisedDelta::GetDownloadResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 87 · prototype

```
int32 BuildPatchServices::FOptimisedDelta::GetDownloadResponseCode() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500130)

<a id="sym-1500110"></a>

## BuildPatchServices::FOptimisedDelta::Initialize

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 90 · prototype

```
void BuildPatchServices::FOptimisedDelta::Initialize()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500119)

<a id="sym-1500111"></a>

## BuildPatchServices::FOptimisedDelta::RequiresChunkDownload

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 93 · prototype

```
bool BuildPatchServices::FOptimisedDelta::RequiresChunkDownload()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500123)

<a id="sym-1500112"></a>

## BuildPatchServices::FOptimisedDelta::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 94 · prototype

```
void BuildPatchServices::FOptimisedDelta::OnDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500124)

<a id="sym-1500113"></a>

## BuildPatchServices::FOptimisedDelta::ShouldRetry

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 95 · prototype

```
bool BuildPatchServices::FOptimisedDelta::ShouldRetry(const FDownloadRef & Download)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500127)

<a id="sym-1500114"></a>

## BuildPatchServices::FOptimisedDelta::RequestDeltaFileUri

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 96 · prototype

```
void BuildPatchServices::FOptimisedDelta::RequestDeltaFileUri()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500125)

<a id="sym-1500115"></a>

## BuildPatchServices::FOptimisedDelta::DeltaUriCompletionDelegate

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 97 · prototype

```
void BuildPatchServices::FOptimisedDelta::DeltaUriCompletionDelegate(bool bSuccessful,const FString & DeltaUri,bool bNeedRetry)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500126)

<a id="sym-1500116"></a>

## BuildPatchServices::FOptimisedDelta::SetResult

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 98 · prototype

```
void BuildPatchServices::FOptimisedDelta::SetResult(const FBuildPatchAppManifestPtr & ResultManifest)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500128)

<a id="sym-1500117"></a>

## BuildPatchServices::FOptimisedDelta::SetFailedDownload

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 99 · prototype

```
void BuildPatchServices::FOptimisedDelta::SetFailedDownload()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500129)

<a id="sym-1500118"></a>

## BuildPatchServices::FOptimisedDelta::FOptimisedDelta

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 122 · function

```
BuildPatchServices::FOptimisedDelta::FOptimisedDelta(const FOptimisedDeltaConfiguration & InConfiguration,FOptimisedDeltaDependencies InDependencies)
```

AST · строки 122–128

```
123 Инициализирует — : Configuration(InConfiguration) , Dependencies(MoveTemp(InDependencies)) , RelativeDeltaFilePath(Configuration.SourceManifest.IsValid() ? FBuildPatchUtils::GetChunkDeltaFilename(*Configuration.SourceManifest.Get(), Configuration.DestinationManifest.Get(), Configuration.DeltaFilenameTrailer) : TEXT("")) , DeltaRetries(ConfigHelpers::LoadDeltaRetries(Configuration.RetriesNumber)) , DeltaUriRetries(ConfigHelpers::LoadDeltaUriRetries(Configuration.RetriesNumber))
128 Пустое тело функции.
```

<a id="sym-1500119"></a>

## BuildPatchServices::FOptimisedDelta::Initialize

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 130 · function

```
void BuildPatchServices::FOptimisedDelta::Initialize()
```

AST · строки 130–154

```
132 Записывает в ChunkDeltaComplete значение FDownloadCompleteDelegate::CreateSP(this, &FOptimisedDelta::OnDownloadComplete)
135 Объявляет — const bool bNoSourceManifest = Configuration.SourceManifest.IsValid() == false;
136 Объявляет — const bool bNotPatching = Configuration.InstallMode == EInstallMode::PrereqOnly;
137 Объявляет — const bool bSameBuild = bNoSourceManifest ? false : Configuration.SourceManifest->GetBuildId() == Configuration.DestinationManifest->GetBuildId();
138 Объявляет — const bool bNoDownload = RequiresChunkDownload() == false;
139 Если (bNoSourceManifest || bNotPatching || bSameBuild || bNoDownload)
141   Записывает в DeltaPolicy значение EDeltaPolicy::Skip
144 Если (DeltaPolicy != EDeltaPolicy::Skip)
146   Вызывает UE_LOGF(LogOptimisedDelta, Log, "Requesting optimised delta file %ls", *RelativeDeltaFilePath)
147   Вызывает RequestDeltaFileUri()
150 Иначе
152   Вызывает SetResult(Configuration.DestinationManifest)
```

<a id="sym-1500120"></a>

## BuildPatchServices::FOptimisedDelta::GetResult

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 156 · function

```
const IOptimisedDelta::FResultValueOrError & BuildPatchServices::FOptimisedDelta::GetResult() const
```

Границы Ctags · строки 156–162

```
158 Объявляет — TSharedPtr<FResultValueOrError, ESPMode::ThreadSafe> Result = ChunkDeltaFuture.Get();
160 Вызывает check(Result.IsValid())
161 Возвращает *Result
```

<a id="sym-1500121"></a>

## BuildPatchServices::FOptimisedDelta::GetMetaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 164 · function

```
int32 BuildPatchServices::FOptimisedDelta::GetMetaDownloadSize() const
```

AST · строки 164–168

```
166 Вызывает ChunkDeltaFuture.Wait()
167 Возвращает DownloadedBytes.GetValue()
```

<a id="sym-1500122"></a>

## BuildPatchServices::FOptimisedDelta::IsReady

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 170 · function

```
bool BuildPatchServices::FOptimisedDelta::IsReady() const
```

Возвращает результат ChunkDeltaFuture.IsReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает ChunkDeltaFuture.IsReady()
```

<a id="sym-1500123"></a>

## BuildPatchServices::FOptimisedDelta::RequiresChunkDownload

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 175 · function

```
bool BuildPatchServices::FOptimisedDelta::RequiresChunkDownload()
```

AST · строки 175–195

```
177 Если (Configuration.SourceManifest.IsValid())
179   Перебор — for (const FString& DestinationFile : Configuration.DestinationManifest->GetBuildFileList())
182     Объявляет — const FFileManifest* OldFile = Configuration.SourceManifest->GetFileManifest(DestinationFile);
183     Объявляет — const FFileManifest* NewFile = Configuration.DestinationManifest->GetFileManifest(DestinationFile);
185     Если (!OldFile || OldFile->SHA1Hash != NewFile->SHA1Hash)
187       Возвращает true
191   Возвращает false
194 Возвращает true
```

<a id="sym-1500124"></a>

## BuildPatchServices::FOptimisedDelta::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 197 · function

```
void BuildPatchServices::FOptimisedDelta::OnDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

AST · строки 197–284

```
199 Записывает в DownloadResponseCode значение Download->GetResponseCode()
200 Если (Download->ResponseSuccessful())
203   Объявляет — FBuildPatchAppManifestPtr NewManifest;
204   Объявляет — FBuildPatchAppManifestRef DeltaManifest = MakeShareable(new FBuildPatchAppManifest());
205   Если (DeltaManifest->DeserializeFromData(Download->GetData()))
208     Объявляет — TSet<FString> DeltaFilenameList;
209     Вызывает DeltaManifest->GetFileList(DeltaFilenameList)
210     Объявляет — bool bDeltaAccepted = true;
211     Перебор — for (const FString& DeltaFilename : DeltaFilenameList)
213       Объявляет — const FFileManifest* OriginalFileManifest = Configuration.DestinationManifest->GetFileManifest(DeltaFilename);
214       Объявляет — const FFileManifest* DeltaFileManifest = DeltaManifest->GetFileManifest(DeltaFilename);
215       Если (OriginalFileManifest != nullptr && DeltaFileManifest != nullptr)
217         Объявляет — FSHAHash OriginalFileHash;
218         Объявляет — FSHAHash DeltaFileHash;
219         Вызывает Configuration.DestinationManifest->GetFileHash(DeltaFilename, OriginalFileHash)
220         Вызывает DeltaManifest->GetFileHash(DeltaFilename, DeltaFileHash)
221         Если (OriginalFileHash != DeltaFileHash)
223           Вызывает UE_LOGF(LogOptimisedDelta, Log, "Rejected optimised delta due to file SHA1 mismatch.")
224           Записывает в ErrorCode значение DownloadErrorCodes::RejectedDeltaFile
225           Записывает в bDeltaAccepted значение false
226           Выходит из ближайшего цикла или switch — break;
229       Иначе
231         Вызывает UE_LOGF(LogOptimisedDelta, Log, "Rejected optimised delta due to file list mismatch.")
232         Записывает в ErrorCode значение DownloadErrorCodes::RejectedDeltaFile
233         Записывает в bDeltaAccepted значение false
234         Выходит из ближайшего цикла или switch — break;
238     Если (bDeltaAccepted)
240       Записывает в NewManifest значение FBuildMergeManifests::MergeDeltaManifest(Configuration.DestinationManifest.Get(), DeltaManifest.Get())
241       Если (!NewManifest.IsValid())
243         Вызывает UE_LOGF(LogOptimisedDelta, Log, "Rejected optimised delta due to merge failure.")
244         Записывает в ErrorCode значение DownloadErrorCodes::RejectedDeltaFile
245         Записывает в bDeltaAccepted значение false
249   Иначе
251     Записывает в ErrorCode значение DownloadErrorCodes::UnserialisableDeltaFile
254   Если (NewManifest.IsValid())
256     Вызывает UE_LOGF(LogOptimisedDelta, Log, "Received optimised delta file successfully %ls", *RelativeDeltaFilePath)
257     Вызывает DownloadedBytes.Set(Download->GetData().Num())
258     Вызывает SetResult(NewManifest)
260   Иначе
260     Если (ShouldRetry(Download))
262       Операция — ++RetryCount
263       Вызывает UE_LOGF(LogOptimisedDelta, Log, "Invalid manifest (response code=%d) %ls, retrying %i/%i", Download->GetResponseCode(), *RelativeDeltaFilePath, RetryCount, DeltaRetries)
264       Вызывает RequestDeltaFileUri()
266     Иначе
268       Вызывает UE_LOGF(LogOptimisedDelta, Log, "Invalid manifest (response code=%d) %ls, ShouldRetry = false", Download->GetResponseCode(), *RelativeDeltaFilePath)
269       Вызывает SetFailedDownload()
272 Иначе
272   Если (ShouldRetry(Download))
274     Операция — ++RetryCount
275     Вызывает UE_LOGF(LogOptimisedDelta, Log, "Failed to download (response code=%d) %ls, retrying %i/%i", Download->GetResponseCode(), *RelativeDeltaFilePath, RetryCount, DeltaRetries)
276     Вызывает RequestDeltaFileUri()
278   Иначе
280     Вызывает UE_LOGF(LogOptimisedDelta, Log, "Failed to download (response code=%d) %ls, ShouldRetry = false", Download->GetResponseCode(), *RelativeDeltaFilePath)
281     Записывает в ErrorCode значение DownloadErrorCodes::MissingDeltaFile
282     Вызывает SetFailedDownload()
```

<a id="sym-1500125"></a>

## BuildPatchServices::FOptimisedDelta::RequestDeltaFileUri

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 286 · function

```
void BuildPatchServices::FOptimisedDelta::RequestDeltaFileUri()
```

AST · строки 286–290

```
288 Объявляет — FUriProviderCompleteDelegate DeltaUriCompletionDelegate = FUriProviderCompleteDelegate::CreateRaw(this, &FOptimisedDelta::DeltaUriCompletionDelegate);
289 Вызывает Dependencies.UriProvider->RequestUri(RelativeDeltaFilePath, Configuration.DestinationManifest->GetBuildId(), DeltaUriCompletionDelegate)
```

<a id="sym-1500126"></a>

## BuildPatchServices::FOptimisedDelta::DeltaUriCompletionDelegate

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 292 · function

```
void BuildPatchServices::FOptimisedDelta::DeltaUriCompletionDelegate(bool bSuccessful,const FString & DeltaUri,bool bNeedRetry)
```

AST · строки 292–311

```
294 Если (bSuccessful)
296   Вызывает UE_LOGF(LogOptimisedDelta, Log, "Delta file URI response received: %ls", *DeltaUri)
297   Вызывает Dependencies.DownloadService->RequestFile(DeltaUri, ChunkDeltaComplete, ChunkDeltaProgress)
299 Иначе
299   Если (bNeedRetry && DeltaUriRetryCount < DeltaUriRetries)
301     Операция — ++DeltaUriRetryCount
302     Вызывает UE_LOGF(LogOptimisedDelta, Log, "Retrying while trying to get delta URI: %d", DeltaUriRetryCount)
303     Вызывает RequestDeltaFileUri()
305   Иначе
307     Вызывает UE_LOGF(LogOptimisedDelta, Log, "No delta file available")
308     Записывает в ErrorCode значение DownloadErrorCodes::MissingDeltaFile
309     Вызывает SetFailedDownload()
```

<a id="sym-1500127"></a>

## BuildPatchServices::FOptimisedDelta::ShouldRetry

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 313 · function

```
bool BuildPatchServices::FOptimisedDelta::ShouldRetry(const FDownloadRef & Download)
```

AST · строки 313–325

```
317 Объявляет — const int32 ResponseCode = Download->GetResponseCode();
318 Объявляет — const bool bCanRetry = ResponseCode < 400 || ResponseCode >= 500;
320 Объявляет — const bool bPermissionError = (ResponseCode == 403);
322 Объявляет — const bool bNotFound = (ResponseCode == 404);
323 Объявляет — const bool bMayRetry = RetryCount < DeltaRetries;
324 Возвращает (bCanRetry || bPermissionError || bNotFound) && bMayRetry
```

<a id="sym-1500128"></a>

## BuildPatchServices::FOptimisedDelta::SetResult

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 327 · function

```
void BuildPatchServices::FOptimisedDelta::SetResult(const FBuildPatchAppManifestPtr & ResultManifest)
```

AST · строки 327–335

```
329 Объявляет — TSharedPtr<FResultValueOrError> Result = MakeShared<FResultValueOrError, ESPMode::ThreadSafe>(MakeValue(ResultManifest));
330 Вызывает ChunkDeltaPromise.SetValue(Result)
331 Если (Dependencies.OnComplete)
333   Вызывает Dependencies.OnComplete(*Result)
```

<a id="sym-1500129"></a>

## BuildPatchServices::FOptimisedDelta::SetFailedDownload

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 337 · function

```
void BuildPatchServices::FOptimisedDelta::SetFailedDownload()
```

AST · строки 337–355

```
339 Если (DeltaPolicy == EDeltaPolicy::TryFetchContinueWithout)
341   Вызывает UE_LOGF(LogOptimisedDelta, Log, "Skipping optimised delta file.")
342   Вызывает SetResult(Configuration.DestinationManifest)
344 Иначе
346   Вызывает UE_LOGF(LogOptimisedDelta, Log, "Failed optimised delta file fetch %ls", *RelativeDeltaFilePath)
348   Объявляет — TSharedPtr<FResultValueOrError> Result = MakeShared<FResultValueOrError, ESPMode::ThreadSafe>(MakeError(ErrorCode));
349   Вызывает ChunkDeltaPromise.SetValue(Result)
350   Если (Dependencies.OnComplete)
352     Вызывает Dependencies.OnComplete(*Result)
```

<a id="sym-1500130"></a>

## BuildPatchServices::FOptimisedDelta::GetDownloadResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 357 · function

```
int32 BuildPatchServices::FOptimisedDelta::GetDownloadResponseCode() const
```

AST · строки 357–360

```
359 Возвращает DownloadResponseCode
```

<a id="sym-1500131"></a>

## BuildPatchServices::FOptimisedDeltaConfiguration::FOptimisedDeltaConfiguration

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 362 · function

```
BuildPatchServices::FOptimisedDeltaConfiguration::FOptimisedDeltaConfiguration(FBuildPatchAppManifestRef InDestinationManifest)
```

AST · строки 362–367

```
363 Инициализирует — : DestinationManifest(MoveTemp(InDestinationManifest)) , DeltaPolicy(EDeltaPolicy::TryFetchContinueWithout) , InstallMode(EInstallMode::NonDestructiveInstall)
366 Пустое тело функции.
```

<a id="sym-1500132"></a>

## BuildPatchServices::__anon01d7462f0102

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 372 · function

```
BuildPatchServices::__anon01d7462f0102(const IOptimisedDelta::FResultValueOrError&)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — []
372 Пустое тело функции.
```

<a id="sym-1500133"></a>

## BuildPatchServices::FOptimisedDeltaDependencies::FOptimisedDeltaDependencies

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 369 · function

```
BuildPatchServices::FOptimisedDeltaDependencies::FOptimisedDeltaDependencies(TSharedRef<IUriProvider,ESPMode::ThreadSafe> InUriProvider)
```

AST · строки 369–374

```
370 Инициализирует — : UriProvider(MoveTemp(InUriProvider)) , DownloadService(nullptr) , OnComplete([](const IOptimisedDelta::FResultValueOrError&) {})
373 Пустое тело функции.
```

<a id="sym-1500134"></a>

## BuildPatchServices::FOptimisedDeltaFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.cpp, строка 376 · function

```
TSharedRef<IOptimisedDelta> BuildPatchServices::FOptimisedDeltaFactory::Create(const FOptimisedDeltaConfiguration & Configuration,FOptimisedDeltaDependencies Dependencies)
```

AST · строки 376–382

```
378 Вызывает check(Dependencies.DownloadService != nullptr)
379 Объявляет — TSharedRef<FOptimisedDelta> Obj = MakeShared<FOptimisedDelta>(Configuration, MoveTemp(Dependencies));
380 Вызывает Obj->Initialize()
381 Возвращает Obj
```

<a id="sym-1500135"></a>

## BuildPatchServices::IOptimisedDelta::~IOptimisedDelta

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.h, строка 19 · prototype

```
BuildPatchServices::IOptimisedDelta::~IOptimisedDelta()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500136"></a>

## BuildPatchServices::IOptimisedDelta::GetResult

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.h, строка 28 · prototype

```
const IOptimisedDelta::FResultValueOrError & BuildPatchServices::IOptimisedDelta::GetResult() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500137"></a>

## BuildPatchServices::IOptimisedDelta::GetMetaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.h, строка 34 · prototype

```
int32 BuildPatchServices::IOptimisedDelta::GetMetaDownloadSize() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500138"></a>

## BuildPatchServices::IOptimisedDelta::IsReady

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.h, строка 40 · prototype

```
bool BuildPatchServices::IOptimisedDelta::IsReady() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500139"></a>

## BuildPatchServices::IOptimisedDelta::GetDownloadResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.h, строка 46 · prototype

```
int32 BuildPatchServices::IOptimisedDelta::GetDownloadResponseCode() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500140"></a>

## BuildPatchServices::FOptimisedDeltaConfiguration::FOptimisedDeltaConfiguration

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.h, строка 58 · prototype

```
BuildPatchServices::FOptimisedDeltaConfiguration::FOptimisedDeltaConfiguration(FBuildPatchAppManifestRef DestinationManifest)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500131)

Комментарий исходника

```
Construct with destination manifest, this is a required param.
```

<a id="sym-1500141"></a>

## BuildPatchServices::FOptimisedDeltaDependencies::FOptimisedDeltaDependencies

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.h, строка 86 · prototype

```
BuildPatchServices::FOptimisedDeltaDependencies::FOptimisedDeltaDependencies(TSharedRef<IUriProvider,ESPMode::ThreadSafe> InUriProvider)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500133)

Комментарий исходника

```
Constructor setting up default values.
```

<a id="sym-1500142"></a>

## BuildPatchServices::FOptimisedDeltaDependencies::__anon08b317940102

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.h, строка 94 · function

```
BuildPatchServices::FOptimisedDeltaDependencies::__anon08b317940102(const IOptimisedDelta::FResultValueOrError&)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Пустое тело функции.
```

<a id="sym-1500143"></a>

## BuildPatchServices::FOptimisedDeltaFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/OptimisedDelta.h, строка 100 · prototype

```
TSharedRef<IOptimisedDelta> BuildPatchServices::FOptimisedDeltaFactory::Create(const FOptimisedDeltaConfiguration & Configuration,FOptimisedDeltaDependencies Dependencies)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500134)

<a id="sym-1500144"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.cpp, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPrerequisites,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1500145"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogPrerequisites)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1500146"></a>

## BuildPatchServices::FPrerequisites::FPrerequisites

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.cpp, строка 35 · prototype

```
BuildPatchServices::FPrerequisites::FPrerequisites(IMachineConfig * MachineConfig,IInstallerAnalytics * InstallerAnalytics,IInstallerError * InstallerError,IFileSystem * FileSystem,IPlatform * Platform)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500148)

Комментарий исходника

```
Constructor with configuration values.
@param MachineConfig          A class responsible for loading and saving per machine configuration data.
@param InstallerAnalytics     A pointer to the analytics object used to record analytics events about the installation.
@param InstallerError         A pointer to the class used to record errors during installation.
@param FileSystem             A pointer to a filesystem abstraction used to interact with the filesystem.
@param Platform               A pointer to a platform abstraction used to perform platform operations.
```

<a id="sym-1500147"></a>

## BuildPatchServices::FPrerequisites::RunPrereqs

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.cpp, строка 38 · prototype

```
bool BuildPatchServices::FPrerequisites::RunPrereqs(const IBuildManifestSet * ManifestSet,const FBuildInstallerConfiguration & Configuration,const FString & InstallStagingDir,FBuildPatchProgress & BuildProgress)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500149)

Комментарий исходника

```
IPrerequisites interface begin.
```

<a id="sym-1500148"></a>

## BuildPatchServices::FPrerequisites::FPrerequisites

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.cpp, строка 58 · function

```
BuildPatchServices::FPrerequisites::FPrerequisites(IMachineConfig * InMachineConfig,IInstallerAnalytics * InInstallerAnalytics,IInstallerError * InInstallerError,IFileSystem * InFileSystem,IPlatform * InPlatform)
```

AST · строки 58–65

```
59 Инициализирует — : MachineConfig(InMachineConfig) , InstallerAnalytics(InInstallerAnalytics) , InstallerError(InInstallerError) , FileSystem(InFileSystem) , Platform(InPlatform)
64 Пустое тело функции.
```

<a id="sym-1500149"></a>

## BuildPatchServices::FPrerequisites::RunPrereqs

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.cpp, строка 67 · function

```
bool BuildPatchServices::FPrerequisites::RunPrereqs(const IBuildManifestSet * ManifestSet,const FBuildInstallerConfiguration & Configuration,const FString & InstallStagingDir,FBuildPatchProgress & BuildProgress)
```

AST · строки 67–203

```
69 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::PrerequisitesInstall, 0.0f)
70 Объявляет — bool bInstallSuccessful = true;
71 Объявляет — TArray<FPreReqInfo> PreReqInfo;
72 Вызывает ManifestSet->GetPreReqInfo(PreReqInfo)
73 Перебор — for (const FPreReqInfo& PreReq : PreReqInfo)
75   Если (PreReq.Path.IsEmpty())
77     Вызывает UE_LOGF(LogPrerequisites, Log, "Skipping prerequisites as manifest does not have prerequisites specified.")
78     Переходит к следующей итерации — continue;
81   Объявляет — FString PrereqPath = PreReq.Path;
84   Объявляет — static const TCHAR* RootDirectoryVariable = TEXT("$[RootDirectory]");
85   Объявляет — static const TCHAR* LogDirectoryVariable = TEXT("$[LogDirectory]");
86   Объявляет — static const TCHAR* QuoteVariable = TEXT("$[Quote]");
87   Объявляет — static const TCHAR* Quote = TEXT("\"");
88   Объявляет — const FString InstallDirWithSlash = Configuration.InstallDirectory / TEXT("");
89   Объявляет — const FString StageDirWithSlash = InstallStagingDir / TEXT("");
90   Объявляет — const FString LogDirWithSlash = FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir() / TEXT(""));
93   Объявляет — TSet<FString> InstalledPrereqs = MachineConfig->LoadInstalledPrereqIds();
97   Если (Configuration.bSkipPrereqIfAlreadyRan && !PreReq.bIsRepair && PreReq.IdSet.Num() > 0)
99     Объявляет — const TSet<FString> MissingPrereqs = PreReq.IdSet.Difference(InstalledPrereqs);
100     Если (MissingPrereqs.Num() == 0)
102       Вызывает UE_LOGF(LogPrerequisites, Log, "Skipping already installed prerequisites installer")
103       Переходит к следующей итерации — continue;
107   Объявляет — bool bUsingInstallRoot = false;
108   Объявляет — bool bUsingStageRoot = false;
109   Если (Configuration.InstallMode == EInstallMode::StageFiles)
111     Записывает в PrereqPath значение StageDirWithSlash + PreReq.Path
112     Объявляет — int64 FileSize;
113     Если (FileSystem->GetFileSize(*PrereqPath, FileSize))
115       Записывает в bUsingStageRoot значение true
118   Если (!bUsingStageRoot)
120     Записывает в PrereqPath значение InstallDirWithSlash + PreReq.Path
121     Объявляет — int64 FileSize;
122     Если (FileSystem->GetFileSize(*PrereqPath, FileSize))
124       Записывает в bUsingInstallRoot значение true
128   Если (!bUsingInstallRoot && !bUsingStageRoot)
130     Вызывает UE_LOGF(LogPrerequisites, Error, "Could not find prerequisites file %ls on disk.", *PrereqPath)
131     Вызывает InstallerError->SetError(EBuildPatchInstallError::PrerequisiteError, PrerequisiteErrorPrefixes::NotFoundCode)
132     Записывает в bInstallSuccessful значение false
133     Переходит к следующей итерации — continue;
136   Объявляет — const FString PrereqCommandline = PreReq.Args .Replace(RootDirectoryVariable, *InstallDirWithSlash) .Replace(LogDirectoryVariable, *LogDirWithSlash) .Replace(QuoteVariable, Quote);
141   Вызывает UE_LOGF(LogPrerequisites, Log, "Running prerequisites installer %ls %ls", *PrereqPath, *PrereqCommandline)
145   Объявляет — int32 ReturnCode = INDEX_NONE;
146   Объявляет — bool bPrereqInstallSuccessful = Platform->ExecElevatedProcess(*PrereqPath, *PrereqCommandline, &ReturnCode);
147   Если (!bPrereqInstallSuccessful)
149     Записывает в ReturnCode значение Platform->GetLastError()
150     Вызывает UE_LOGF(LogPrerequisites, Error, "Failed to start the prerequisites install process %u", ReturnCode)
151     Вызывает InstallerAnalytics->RecordPrereqInstallationError(PreReq.AppName, PreReq.VersionString, PrereqPath, PrereqCommandline, ReturnCode, TEXT("Failed to start installer"))
152     Вызывает InstallerError->SetError(EBuildPatchInstallError::PrerequisiteError, *FString::Printf(TEXT("%s%u"), PrerequisiteErrorPrefixes::ExecuteCode, ReturnCode))
154   Иначе
156     Если (ReturnCode != 0)
158       Объявляет — bool bSuspectedSuccess = false;
159       Если (!PreReq.bIsRepair)
166         Если (ReturnCode == 1638)
168           Записывает в bSuspectedSuccess значение true
170         Иначе
170           Если (ReturnCode == 3010 && PrereqCommandline.Contains(TEXT("/norestart")))
172             Записывает в bSuspectedSuccess значение true
176       Если (bSuspectedSuccess)
178         Вызывает UE_LOGF(LogPrerequisites, Log, "Prerequisites executable returned with code %u. This was interpreted as a successful run.", ReturnCode)
180       Иначе
182         Вызывает UE_LOGF(LogPrerequisites, Error, "Prerequisites executable failed with code %u", ReturnCode)
183         Вызывает InstallerAnalytics->RecordPrereqInstallationError(PreReq.AppName, PreReq.VersionString, PrereqPath, PrereqCommandline, ReturnCode, TEXT("Failed to install"))
184         Записывает в bPrereqInstallSuccessful значение false
185         Вызывает InstallerError->SetError(EBuildPatchInstallError::PrerequisiteError, *FString::Printf(TEXT("%s%u"), PrerequisiteErrorPrefixes::ReturnCode, ReturnCode))
190   Если (bPrereqInstallSuccessful)
192     Вызывает UE_LOGF(LogPrerequisites, Log, "Prerequisite installation successful")
193     Вызывает InstalledPrereqs.Append(PreReq.IdSet)
194     Вызывает MachineConfig->SaveInstalledPrereqIds(InstalledPrereqs)
196   Записывает в bInstallSuccessful значение bInstallSuccessful && bPrereqInstallSuccessful
198 Если (bInstallSuccessful)
200   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::PrerequisitesInstall, 1.0f)
202 Возвращает bInstallSuccessful
```

<a id="sym-1500150"></a>

## BuildPatchServices::FPrerequisitesFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.cpp, строка 205 · function

```
IPrerequisites * BuildPatchServices::FPrerequisitesFactory::Create(IMachineConfig * MachineConfig,IInstallerAnalytics * InstallerAnalytics,IInstallerError * InstallerError,IFileSystem * FileSystem,IPlatform * Platform)
```

AST · строки 205–208

```
207 Возвращает new FPrerequisites(MachineConfig, InstallerAnalytics, InstallerError, FileSystem, Platform)
```

<a id="sym-1500151"></a>

## BuildPatchServices::IPrerequisites::~IPrerequisites

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.h, строка 25 · prototype

```
BuildPatchServices::IPrerequisites::~IPrerequisites()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500152"></a>

## BuildPatchServices::IPrerequisites::RunPrereqs

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.h, строка 35 · prototype

```
bool BuildPatchServices::IPrerequisites::RunPrereqs(const IBuildManifestSet * ManifestSet,const FBuildInstallerConfiguration & Configuration,const FString & InstallStagingDir,FBuildPatchProgress & BuildProgress)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500153"></a>

## BuildPatchServices::FPrerequisitesFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Prerequisites.h, строка 53 · prototype

```
IPrerequisites * BuildPatchServices::FPrerequisitesFactory::Create(IMachineConfig * MachineConfig,IInstallerAnalytics * InstallerAnalytics,IInstallerError * InstallerError,IFileSystem * FileSystem,IPlatform * Platform)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500150)

Комментарий исходника

```
Creates an instance of IPrerequisites.
@param MachineConfig           A class responsible for loading and saving per machine configuration data.
@param InstallerAnalytics      The analytics implementation for reporting the installer events.
@param InstallerError          The error handling implementation which any installation errors will be reported to.
@param FileSystem              An abstraction representing the filesystem.
@param Platform                An abstraction providing access to platform operations.
@return the new IPrerequisites instance created.
```

<a id="sym-1500154"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::FChunkDbChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 15 · prototype

```
BuildPatchServices::FChunkDbChunkSourceStatistics::FChunkDbChunkSourceStatistics(ISpeedRecorder * SpeedRecorder,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500162)

<a id="sym-1500155"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::~FChunkDbChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 16 · prototype

```
BuildPatchServices::FChunkDbChunkSourceStatistics::~FChunkDbChunkSourceStatistics()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500163)

<a id="sym-1500156"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::OnLoadStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 20 · prototype

```
void BuildPatchServices::FChunkDbChunkSourceStatistics::OnLoadStarted(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500164)

Комментарий исходника

```
IChunkDbChunkSourceStat interface begin.
```

<a id="sym-1500157"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::OnLoadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 21 · prototype

```
void BuildPatchServices::FChunkDbChunkSourceStatistics::OnLoadComplete(const FGuid & ChunkId,ELoadResult Result)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500166)

<a id="sym-1500158"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::OnReadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 22 · prototype

```
void BuildPatchServices::FChunkDbChunkSourceStatistics::OnReadComplete(const ISpeedRecorder::FRecord & Record)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500165)

<a id="sym-1500159"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::GetNumSuccessfulLoads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 26 · prototype

```
int32 BuildPatchServices::FChunkDbChunkSourceStatistics::GetNumSuccessfulLoads() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500167)

Комментарий исходника

```
IChunkDbChunkSourceStatistics interface begin.
```

<a id="sym-1500160"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::GetNumFailedLoads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 27 · prototype

```
int32 BuildPatchServices::FChunkDbChunkSourceStatistics::GetNumFailedLoads() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500168)

<a id="sym-1500161"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 28 · function

```
bool BuildPatchServices::FChunkDbChunkSourceStatistics::IsCurrentlyReading() const
```

Возвращает результат bIsReading.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает bIsReading.load(std::memory_order_relaxed)
```

<a id="sym-1500162"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::FChunkDbChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 39 · function

```
BuildPatchServices::FChunkDbChunkSourceStatistics::FChunkDbChunkSourceStatistics(ISpeedRecorder * InSpeedRecorder,IFileOperationTracker * InFileOperationTracker)
```

AST · строки 39–46

```
40 Инициализирует — : SpeedRecorder(InSpeedRecorder) , FileOperationTracker(InFileOperationTracker) , NumSuccessfulLoads(0) , NumFailedLoads(0) , bIsReading(false)
45 Пустое тело функции.
```

<a id="sym-1500163"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::~FChunkDbChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 48 · function

```
BuildPatchServices::FChunkDbChunkSourceStatistics::~FChunkDbChunkSourceStatistics()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1500164"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::OnLoadStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 52 · function

```
void BuildPatchServices::FChunkDbChunkSourceStatistics::OnLoadStarted(const FGuid & ChunkId)
```

AST · строки 52–56

```
54 Вызывает FileOperationTracker->OnDataStateUpdate(ChunkId, EFileOperationState::RetrievingLocalChunkDbData)
55 Вызывает bIsReading.store(true, std::memory_order_relaxed)
```

<a id="sym-1500165"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::OnReadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 58 · function

```
void BuildPatchServices::FChunkDbChunkSourceStatistics::OnReadComplete(const ISpeedRecorder::FRecord & Record)
```

AST · строки 58–62

```
60 Вызывает SpeedRecorder->AddRecord(Record)
61 Вызывает bIsReading.store(false, std::memory_order_relaxed)
```

<a id="sym-1500166"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::OnLoadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 64 · function

```
void BuildPatchServices::FChunkDbChunkSourceStatistics::OnLoadComplete(const FGuid & ChunkId,ELoadResult Result)
```

AST · строки 64–75

```
66 Если (Result == ELoadResult::Success)
68   Вызывает NumSuccessfulLoads.Increment()
70 Иначе
72   Вызывает NumFailedLoads.Increment()
```

<a id="sym-1500167"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::GetNumSuccessfulLoads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 77 · function

```
int32 BuildPatchServices::FChunkDbChunkSourceStatistics::GetNumSuccessfulLoads() const
```

Возвращает результат NumSuccessfulLoads.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает NumSuccessfulLoads.GetValue()
```

<a id="sym-1500168"></a>

## BuildPatchServices::FChunkDbChunkSourceStatistics::GetNumFailedLoads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 82 · function

```
int32 BuildPatchServices::FChunkDbChunkSourceStatistics::GetNumFailedLoads() const
```

Возвращает результат NumFailedLoads.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает NumFailedLoads.GetValue()
```

<a id="sym-1500169"></a>

## BuildPatchServices::FChunkDbChunkSourceStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.cpp, строка 87 · function

```
IChunkDbChunkSourceStatistics * BuildPatchServices::FChunkDbChunkSourceStatisticsFactory::Create(ISpeedRecorder * SpeedRecorder,IFileOperationTracker * FileOperationTracker)
```

AST · строки 87–92

```
89 Вызывает check(SpeedRecorder != nullptr)
90 Вызывает check(FileOperationTracker != nullptr)
91 Возвращает new FChunkDbChunkSourceStatistics(SpeedRecorder, FileOperationTracker)
```

<a id="sym-1500170"></a>

## BuildPatchServices::IChunkDbChunkSourceStatistics::GetNumSuccessfulLoads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.h, строка 21 · prototype

```
int32 BuildPatchServices::IChunkDbChunkSourceStatistics::GetNumSuccessfulLoads() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500171"></a>

## BuildPatchServices::IChunkDbChunkSourceStatistics::GetNumFailedLoads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.h, строка 26 · prototype

```
int32 BuildPatchServices::IChunkDbChunkSourceStatistics::GetNumFailedLoads() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500172"></a>

## BuildPatchServices::IChunkDbChunkSourceStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.h, строка 28 · prototype

```
bool BuildPatchServices::IChunkDbChunkSourceStatistics::IsCurrentlyReading() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500173"></a>

## BuildPatchServices::FChunkDbChunkSourceStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/ChunkDbChunkSourceStatistics.h, строка 43 · prototype

```
IChunkDbChunkSourceStatistics * BuildPatchServices::FChunkDbChunkSourceStatisticsFactory::Create(ISpeedRecorder * SpeedRecorder,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500169)

Комментарий исходника

```
Creates the chunkdb chunk source's dependency interface and exposes additional information.
@param SpeedRecorder         The speed recorder instance that we send activity records to.
@param FileOperationTracker  The file operation tracker which will be used to update data states.
@return the new IChunkDbChunkSourceStatistics instance created.
```

<a id="sym-1500174"></a>

## BuildPatchServices::FCloudChunkSourceStat::FCloudChunkSourceStat

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 13 · function

```
BuildPatchServices::FCloudChunkSourceStat::FCloudChunkSourceStat(FStatsCollector * InStatsCollector)
```

AST · строки 13–25

```
14 Инициализирует — : StatDownloadHealth(InStatsCollector->CreateStat(TEXT("CloudSource: Download Health"), EStatFormat::Value)) , StatDownloadSuccessRate(InStatsCollector->CreateStat(TEXT("CloudSource: Success rate"), EStatFormat::Percentage)) , StatActiveRequestCount(InStatsCollector->CreateStat(TEXT("CloudSource: Active requests"), EStatFormat::Value)) , StatActiveRequestCountAvg(InStatsCollector->CreateStat(TEXT("CloudSource: Active requests average"), EStatFormat::Value)) , StatDownloadRequestCount(InStatsCollector->CreateStat(TEXT("CloudSource: Total requests"), EStatFormat::Value)) , StatDownloadSuccessCount(InStatsCollector->CreateStat(TEXT("CloudSource: Success count"), EStatFormat::Value)) , StatDownloadFailedCount(InStatsCollector->CreateStat(TEXT("CloudSource: Fail count"), EStatFormat::Value)) , StatDownloadCorruptCount(InStatsCollector->CreateStat(TEXT("CloudSource: Corrupt count"), EStatFormat::Value)) , StatDownloadAbortedCount(InStatsCollector->CreateStat(TEXT("CloudSource: Abort count"), EStatFormat::Value)) , StatTotalDecryptCycles(InStatsCollector->CreateStat(TEXT("CloudSource: Total Decrypt Time"), EStatFormat::Timer))
24 Пустое тело функции.
```

<a id="sym-1500175"></a>

## BuildPatchServices::FCloudChunkSourceStat::~FCloudChunkSourceStat

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 27 · function

```
BuildPatchServices::FCloudChunkSourceStat::~FCloudChunkSourceStat()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1500176"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnDownloadRequested

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 30 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnDownloadRequested(const FGuid & ChunkId)
```

Передаёт управление FStatsCollector::Accumulate с аргументами StatDownloadRequestCount, 1. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FStatsCollector::Accumulate(StatDownloadRequestCount, 1)
```

<a id="sym-1500177"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnDownloadSuccess

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 35 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnDownloadSuccess(const FGuid & ChunkId)
```

Передаёт управление FStatsCollector::Accumulate с аргументами StatDownloadSuccessCount, 1. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FStatsCollector::Accumulate(StatDownloadSuccessCount, 1)
```

<a id="sym-1500178"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnDownloadFailed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 40 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnDownloadFailed(const FGuid & ChunkId,const FString & Url)
```

Передаёт управление FStatsCollector::Accumulate с аргументами StatDownloadFailedCount, 1. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FStatsCollector::Accumulate(StatDownloadFailedCount, 1)
```

<a id="sym-1500179"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnDownloadCorrupt

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 45 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnDownloadCorrupt(const FGuid & ChunkId,const FString & Url,EChunkLoadResult LoadResult)
```

Передаёт управление FStatsCollector::Accumulate с аргументами StatDownloadCorruptCount, 1. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FStatsCollector::Accumulate(StatDownloadCorruptCount, 1)
```

<a id="sym-1500180"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 50 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnDownloadAborted(const FGuid & ChunkId,const FString & Url,double DownloadTimeMean,double DownloadTimeStd,double DownloadTime,double BreakingPoint)
```

Передаёт управление FStatsCollector::Accumulate с аргументами StatDownloadAbortedCount, 1. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает FStatsCollector::Accumulate(StatDownloadAbortedCount, 1)
```

<a id="sym-1500181"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnReceivedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 55 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnReceivedDataUpdated(int64 TotalBytes)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1500182"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnRequiredDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 57 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnRequiredDataUpdated(int64 TotalBytes)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1500183"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnDownloadHealthUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 59 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnDownloadHealthUpdated(EBuildPatchDownloadHealth DownloadHealth)
```

AST · строки 59–62

```
61 Вызывает FStatsCollector::Set(StatDownloadHealth, static_cast<int64>(DownloadHealth))
```

<a id="sym-1500184"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnSuccessRateUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 64 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnSuccessRateUpdated(float SuccessRate)
```

Передаёт управление FStatsCollector::SetAsPercentage с аргументами StatDownloadSuccessRate, SuccessRate. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает FStatsCollector::SetAsPercentage(StatDownloadSuccessRate, SuccessRate)
```

<a id="sym-1500185"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnActiveRequestCountUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 69 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnActiveRequestCountUpdated(uint32 RequestCount)
```

Передаёт управление FStatsCollector::Set с аргументами StatActiveRequestCount, RequestCount. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает FStatsCollector::Set(StatActiveRequestCount, RequestCount)
```

<a id="sym-1500186"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnActiveRequestCountAvgUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 74 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnActiveRequestCountAvgUpdated(int32 RequestCountAvg)
```

Передаёт управление FStatsCollector::Set с аргументами StatActiveRequestCountAvg, RequestCountAvg. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FStatsCollector::Set(StatActiveRequestCountAvg, RequestCountAvg)
```

<a id="sym-1500187"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnAcceptedNewRequirements

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 79 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnAcceptedNewRequirements(const TSet<FGuid> & ChunkIds)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1500188"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnChunkDecrypted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 81 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnChunkDecrypted(uint64 DecryptionCycles)
```

Передаёт управление FStatsCollector::Accumulate с аргументами StatTotalDecryptCycles, DecryptionCycles. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает FStatsCollector::Accumulate(StatTotalDecryptCycles, DecryptionCycles)
```

<a id="sym-1500189"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnCloudDirectoryDataReceived

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 86 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnCloudDirectoryDataReceived(const FString & CloudDirectory,uint64 ReceivedData)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1500190"></a>

## BuildPatchServices::FCloudChunkSourceStat::OnCloudDirectoryError

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 88 · function

```
void BuildPatchServices::FCloudChunkSourceStat::OnCloudDirectoryError(const FString & CloudDirectory)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1500191"></a>

## BuildPatchServices::FCloudChunkSourceStatFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.cpp, строка 104 · function

```
ICloudChunkSourceStat * BuildPatchServices::FCloudChunkSourceStatFactory::Create(FStatsCollector * InStatsCollector)
```

AST · строки 104–108

```
106 Вызывает check(InStatsCollector != nullptr)
107 Возвращает new FCloudChunkSourceStat(InStatsCollector)
```

<a id="sym-1500192"></a>

## BuildPatchServices::FCloudChunkSourceStatFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStat.h, строка 20 · prototype

```
ICloudChunkSourceStat * BuildPatchServices::FCloudChunkSourceStatFactory::Create(FStatsCollector * InStatsCollector)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500191)

Комментарий исходника

```
Creates the cloud source stat dependency interface and exposes wraps stats collector.
@param InStatsCollector    The stats collector which will be used to collect statistics on cloud source events.
@return the new ICloudChunkSourceStat instance created.
```

<a id="sym-1500193"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::FCloudChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 19 · prototype

```
BuildPatchServices::FCloudChunkSourceStatistics::FCloudChunkSourceStatistics(IInstallerAnalytics * InstallerAnalytics,FBuildPatchProgress * BuildProgress,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500223)

<a id="sym-1500194"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::~FCloudChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 20 · prototype

```
BuildPatchServices::FCloudChunkSourceStatistics::~FCloudChunkSourceStatistics()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500224)

<a id="sym-1500195"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadRequested

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 23 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadRequested(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500225)

Комментарий исходника

```
ICloudChunkSourceStat interface begin.
```

<a id="sym-1500196"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadSuccess

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 24 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadSuccess(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500226)

<a id="sym-1500197"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadFailed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 25 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadFailed(const FGuid & ChunkId,const FString & Url)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500227)

<a id="sym-1500198"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadCorrupt

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 26 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadCorrupt(const FGuid & ChunkId,const FString & Url,EChunkLoadResult LoadResult)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500228)

<a id="sym-1500199"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 27 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadAborted(const FGuid & ChunkId,const FString & Url,double DownloadTimeMean,double DownloadTimeStd,double DownloadTime,double BreakingPoint)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500229)

<a id="sym-1500200"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnReceivedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 28 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnReceivedDataUpdated(int64 TotalBytes)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500230)

<a id="sym-1500201"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnRequiredDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 29 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnRequiredDataUpdated(int64 TotalBytes)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500231)

<a id="sym-1500202"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadHealthUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 30 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadHealthUpdated(EBuildPatchDownloadHealth DownloadHealth)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500232)

<a id="sym-1500203"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnSuccessRateUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 31 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnSuccessRateUpdated(float SuccessRate)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500233)

<a id="sym-1500204"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnActiveRequestCountUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 32 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnActiveRequestCountUpdated(uint32 RequestCount)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500234)

<a id="sym-1500205"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnActiveRequestCountAvgUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 33 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnActiveRequestCountAvgUpdated(int32 AverageRequestCount)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500235)

<a id="sym-1500206"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnAcceptedNewRequirements

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 34 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnAcceptedNewRequirements(const TSet<FGuid> & ChunkIds)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500236)

<a id="sym-1500207"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnChunkDecrypted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 35 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnChunkDecrypted(uint64 DecryptionCycles)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500237)

<a id="sym-1500208"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnCloudDirectoryDataReceived

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 36 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnCloudDirectoryDataReceived(const FString & CloudDirectory,uint64 BytesDownloaded)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500238)

<a id="sym-1500209"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnCloudDirectoryError

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 37 · prototype

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnCloudDirectoryError(const FString & CloudDirectory)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500239)

<a id="sym-1500210"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetRequiredDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 41 · prototype

```
uint64 BuildPatchServices::FCloudChunkSourceStatistics::GetRequiredDownloadSize() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500240)

Комментарий исходника

```
ICloudChunkSourceStatistics interface begin.
```

<a id="sym-1500211"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadedBytes

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 42 · prototype

```
uint64 BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadedBytes() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500241)

<a id="sym-1500212"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetNumCorruptChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 43 · prototype

```
uint64 BuildPatchServices::FCloudChunkSourceStatistics::GetNumCorruptChunkDownloads() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500242)

<a id="sym-1500213"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetNumAbortedChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 44 · prototype

```
uint64 BuildPatchServices::FCloudChunkSourceStatistics::GetNumAbortedChunkDownloads() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500243)

<a id="sym-1500214"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadSuccessRate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 45 · prototype

```
float BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadSuccessRate() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500244)

<a id="sym-1500215"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadHealth

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 46 · prototype

```
EBuildPatchDownloadHealth BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadHealth() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500245)

<a id="sym-1500216"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadHealthTimers

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 47 · prototype

```
TArray<float> BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadHealthTimers() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500246)

<a id="sym-1500217"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetCurrentRequestCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 48 · prototype

```
uint32 BuildPatchServices::FCloudChunkSourceStatistics::GetCurrentRequestCount() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500247)

<a id="sym-1500218"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetPeakRequestCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 49 · prototype

```
uint32 BuildPatchServices::FCloudChunkSourceStatistics::GetPeakRequestCount() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500248)

<a id="sym-1500219"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetAvgRequestCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 50 · prototype

```
uint32 BuildPatchServices::FCloudChunkSourceStatistics::GetAvgRequestCount() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500249)

<a id="sym-1500220"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetExperimentVariant

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 51 · prototype

```
const TCHAR * BuildPatchServices::FCloudChunkSourceStatistics::GetExperimentVariant() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500250)

<a id="sym-1500221"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetTotalDecryptTime

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 52 · prototype

```
double BuildPatchServices::FCloudChunkSourceStatistics::GetTotalDecryptTime() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500251)

<a id="sym-1500222"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetCloudDirectoryStats

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 53 · prototype

```
const TArray<FCloudDirectoryStats> & BuildPatchServices::FCloudChunkSourceStatistics::GetCloudDirectoryStats() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500252)

<a id="sym-1500223"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::FCloudChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 76 · function

```
BuildPatchServices::FCloudChunkSourceStatistics::FCloudChunkSourceStatistics(IInstallerAnalytics * InInstallerAnalytics,FBuildPatchProgress * InBuildProgress,IFileOperationTracker * InFileOperationTracker)
```

AST · строки 76–96

```
77 Инициализирует — : InstallerAnalytics(InInstallerAnalytics) , BuildProgress(InBuildProgress) , FileOperationTracker(InFileOperationTracker) , TotalBytesReceived(0) , TotalBytesRequired(0) , NumDownloadsCorrupt(0) , NumDownloadsAborted(0) , ChunkSuccessRate(0) , CurrentRequestCount(0) , PeakRequestCount(0) , AvgRequestCount(0) , ThreadLockCs() , CurrentHealth(EBuildPatchDownloadHealth::Excellent) , CyclesAtLastHealthState(0) , TotalDecryptCycles(0) , CloudDirectoryStats()
95 Вызывает HealthStateTimes.AddZeroed((int32)EBuildPatchDownloadHealth::NUM_Values)
```

<a id="sym-1500224"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::~FCloudChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 98 · function

```
BuildPatchServices::FCloudChunkSourceStatistics::~FCloudChunkSourceStatistics()
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-1500225"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadRequested

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 102 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadRequested(const FGuid & ChunkId)
```

Передаёт управление FileOperationTracker->OnDataStateUpdate с аргументами ChunkId, EFileOperationState::RetrievingRemoteCloudData. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает FileOperationTracker->OnDataStateUpdate(ChunkId, EFileOperationState::RetrievingRemoteCloudData)
```

<a id="sym-1500226"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadSuccess

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 107 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadSuccess(const FGuid & ChunkId)
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1500227"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadFailed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 111 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadFailed(const FGuid & ChunkId,const FString & Url)
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1500228"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadCorrupt

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 115 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadCorrupt(const FGuid & ChunkId,const FString & Url,EChunkLoadResult LoadResult)
```

AST · строки 115–119

```
117 Вызывает InstallerAnalytics->RecordChunkDownloadError(Url, INDEX_NONE, ToString(LoadResult))
118 Вызывает NumDownloadsCorrupt.Increment()
```

<a id="sym-1500229"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 121 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadAborted(const FGuid & ChunkId,const FString & Url,double DownloadTimeMean,double DownloadTimeStd,double DownloadTime,double BreakingPoint)
```

AST · строки 121–125

```
123 Вызывает InstallerAnalytics->RecordChunkDownloadAborted(Url, DownloadTime, DownloadTimeMean, DownloadTimeStd, BreakingPoint)
124 Вызывает NumDownloadsAborted.Increment()
```

<a id="sym-1500230"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnReceivedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 127 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnReceivedDataUpdated(int64 TotalBytes)
```

AST · строки 127–135

```
129 Вызывает TotalBytesReceived.Set(TotalBytes)
130 Объявляет — int64 Required = TotalBytesRequired.GetValue();
131 Если (Required > 0)
133   Вызывает BuildProgress->SetStateProgress(EBuildPatchState::Downloading, (double)TotalBytes / (double)Required)
```

<a id="sym-1500231"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnRequiredDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 137 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnRequiredDataUpdated(int64 TotalBytes)
```

AST · строки 137–145

```
139 Вызывает TotalBytesRequired.Set(TotalBytes)
140 Объявляет — int64 Received = TotalBytesReceived.GetValue();
141 Если (TotalBytes > 0)
143   Вызывает BuildProgress->SetStateProgress(EBuildPatchState::Downloading, (double)Received / (double)TotalBytes)
```

<a id="sym-1500232"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadHealthUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 147 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnDownloadHealthUpdated(EBuildPatchDownloadHealth DownloadHealth)
```

AST · строки 147–158

```
149 Объявляет — FScopeLock Lock(&ThreadLockCs);
151 Объявляет — uint64 CyclesNow = FStatsCollector::GetCycles();
152 Если (CyclesAtLastHealthState > 0)
154   Обновляет HealthStateTimes[(int32)CurrentHealth] операцией += с FStatsCollector::CyclesToSeconds(CyclesNow - CyclesAtLastHealthState)
156 Записывает в CurrentHealth значение DownloadHealth
157 Вызывает FPlatformAtomics::InterlockedExchange(&CyclesAtLastHealthState, CyclesNow)
```

<a id="sym-1500233"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnSuccessRateUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 160 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnSuccessRateUpdated(float SuccessRate)
```

Передаёт управление ChunkSuccessRate.Set с аргументами SuccessRate * SuccessRateMultiplier. Сам вызов записан как отдельная инструкция.

AST · строки 160–164

```
163 Вызывает ChunkSuccessRate.Set(SuccessRate * SuccessRateMultiplier)
```

<a id="sym-1500234"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnActiveRequestCountUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 166 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnActiveRequestCountUpdated(uint32 RequestCount)
```

AST · строки 166–172

```
168 Вызывает BuildProgress->SetIsDownloading(RequestCount > 0)
169 Вызывает CurrentRequestCount.Set(RequestCount)
171 Вызывает AsyncHelpers::LockFreePeak<int32>((volatile int32*)&PeakRequestCount, (int32)RequestCount)
```

<a id="sym-1500235"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnActiveRequestCountAvgUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 174 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnActiveRequestCountAvgUpdated(int32 InAverageRequestCount)
```

Передаёт управление AvgRequestCount.Set с аргументами InAverageRequestCount. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает AvgRequestCount.Set(InAverageRequestCount)
```

<a id="sym-1500236"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnAcceptedNewRequirements

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 179 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnAcceptedNewRequirements(const TSet<FGuid> & ChunkIds)
```

Передаёт управление FileOperationTracker->OnDataStateUpdate с аргументами ChunkIds, EFileOperationState::PendingRemoteCloudData. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает FileOperationTracker->OnDataStateUpdate(ChunkIds, EFileOperationState::PendingRemoteCloudData)
```

<a id="sym-1500237"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnChunkDecrypted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 184 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnChunkDecrypted(uint64 DecryptionCycles)
```

Передаёт управление TotalDecryptCycles.Add с аргументами DecryptionCycles. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает TotalDecryptCycles.Add(DecryptionCycles)
```

<a id="sym-1500238"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnCloudDirectoryDataReceived

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 189 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnCloudDirectoryDataReceived(const FString & CloudDirectory,uint64 ReceivedData)
```

AST · строки 189–203

```
191 Объявляет — FCloudDirectoryStats* Stats = Algo::FindBy(CloudDirectoryStats, CloudDirectory, &FCloudDirectoryStats::CloudDirectory);
192 Если (Stats != nullptr)
194   Обновляет Stats->TotalReceivedData операцией += с ReceivedData
196 Иначе
198   Объявляет — FCloudDirectoryStats NewStats;
199   Записывает в NewStats.CloudDirectory значение CloudDirectory
200   Записывает в NewStats.TotalReceivedData значение ReceivedData
201   Вызывает CloudDirectoryStats.Add(NewStats)
```

<a id="sym-1500239"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::OnCloudDirectoryError

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 205 · function

```
void BuildPatchServices::FCloudChunkSourceStatistics::OnCloudDirectoryError(const FString & CloudDirectory)
```

AST · строки 205–219

```
207 Объявляет — FCloudDirectoryStats* Stats = Algo::FindBy(CloudDirectoryStats, CloudDirectory, &FCloudDirectoryStats::CloudDirectory);
208 Если (Stats != nullptr)
210   Обновляет Stats->ErrorCount операцией += с 1
212 Иначе
214   Объявляет — FCloudDirectoryStats NewStats;
215   Записывает в NewStats.CloudDirectory значение CloudDirectory
216   Записывает в NewStats.ErrorCount значение 1
217   Вызывает CloudDirectoryStats.Add(NewStats)
```

<a id="sym-1500240"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetRequiredDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 221 · function

```
uint64 BuildPatchServices::FCloudChunkSourceStatistics::GetRequiredDownloadSize() const
```

Возвращает результат TotalBytesRequired.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает TotalBytesRequired.GetValue()
```

<a id="sym-1500241"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadedBytes

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 226 · function

```
uint64 BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadedBytes() const
```

Возвращает результат TotalBytesReceived.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает TotalBytesReceived.GetValue()
```

<a id="sym-1500242"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetNumCorruptChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 231 · function

```
uint64 BuildPatchServices::FCloudChunkSourceStatistics::GetNumCorruptChunkDownloads() const
```

Возвращает результат NumDownloadsCorrupt.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает NumDownloadsCorrupt.GetValue()
```

<a id="sym-1500243"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetNumAbortedChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 236 · function

```
uint64 BuildPatchServices::FCloudChunkSourceStatistics::GetNumAbortedChunkDownloads() const
```

Возвращает результат NumDownloadsAborted.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает NumDownloadsAborted.GetValue()
```

<a id="sym-1500244"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadSuccessRate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 241 · function

```
float BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadSuccessRate() const
```

AST · строки 241–244

```
243 Возвращает (float)ChunkSuccessRate.GetValue() / (float)SuccessRateMultiplier
```

<a id="sym-1500245"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadHealth

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 246 · function

```
EBuildPatchDownloadHealth BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadHealth() const
```

AST · строки 246–250

```
248 Объявляет — FScopeLock Lock(&ThreadLockCs);
249 Возвращает CurrentHealth
```

<a id="sym-1500246"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadHealthTimers

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 252 · function

```
TArray<float> BuildPatchServices::FCloudChunkSourceStatistics::GetDownloadHealthTimers() const
```

AST · строки 252–256

```
254 Объявляет — FScopeLock Lock(&ThreadLockCs);
255 Возвращает HealthStateTimes
```

<a id="sym-1500247"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetCurrentRequestCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 258 · function

```
uint32 BuildPatchServices::FCloudChunkSourceStatistics::GetCurrentRequestCount() const
```

AST · строки 258–261

```
260 Возвращает (uint32)CurrentRequestCount.GetValue()
```

<a id="sym-1500248"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetPeakRequestCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 263 · function

```
uint32 BuildPatchServices::FCloudChunkSourceStatistics::GetPeakRequestCount() const
```

AST · строки 263–266

```
265 Возвращает PeakRequestCount
```

<a id="sym-1500249"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetAvgRequestCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 268 · function

```
uint32 BuildPatchServices::FCloudChunkSourceStatistics::GetAvgRequestCount() const
```

Возвращает результат AvgRequestCount.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает AvgRequestCount.GetValue()
```

<a id="sym-1500250"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetExperimentVariant

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 273 · function

```
const TCHAR * BuildPatchServices::FCloudChunkSourceStatistics::GetExperimentVariant() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 273–276

```
275 Возвращает nullptr
```

<a id="sym-1500251"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetTotalDecryptTime

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 278 · function

```
double BuildPatchServices::FCloudChunkSourceStatistics::GetTotalDecryptTime() const
```

AST · строки 278–281

```
280 Возвращает FStatsCollector::CyclesToSeconds(TotalDecryptCycles.GetValue())
```

<a id="sym-1500252"></a>

## BuildPatchServices::FCloudChunkSourceStatistics::GetCloudDirectoryStats

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 283 · function

```
const TArray<FCloudDirectoryStats> & BuildPatchServices::FCloudChunkSourceStatistics::GetCloudDirectoryStats() const
```

Границы Ctags · строки 283–286

```
285 Возвращает CloudDirectoryStats
```

<a id="sym-1500253"></a>

## BuildPatchServices::FCloudChunkSourceStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.cpp, строка 288 · function

```
ICloudChunkSourceStatistics * BuildPatchServices::FCloudChunkSourceStatisticsFactory::Create(IInstallerAnalytics * InstallerAnalytics,FBuildPatchProgress * BuildProgress,IFileOperationTracker * FileOperationTracker)
```

AST · строки 288–294

```
290 Вызывает check(InstallerAnalytics != nullptr)
291 Вызывает check(BuildProgress != nullptr)
292 Вызывает check(FileOperationTracker != nullptr)
293 Возвращает new FCloudChunkSourceStatistics(InstallerAnalytics, BuildProgress, FileOperationTracker)
```

<a id="sym-1500254"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetRequiredDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 22 · prototype

```
uint64 BuildPatchServices::ICloudChunkSourceStatistics::GetRequiredDownloadSize() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500255"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetDownloadedBytes

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 27 · prototype

```
uint64 BuildPatchServices::ICloudChunkSourceStatistics::GetDownloadedBytes() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500256"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetNumCorruptChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 32 · prototype

```
uint64 BuildPatchServices::ICloudChunkSourceStatistics::GetNumCorruptChunkDownloads() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500257"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetNumAbortedChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 37 · prototype

```
uint64 BuildPatchServices::ICloudChunkSourceStatistics::GetNumAbortedChunkDownloads() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500258"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetDownloadSuccessRate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 42 · prototype

```
float BuildPatchServices::ICloudChunkSourceStatistics::GetDownloadSuccessRate() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500259"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetDownloadHealth

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 47 · prototype

```
EBuildPatchDownloadHealth BuildPatchServices::ICloudChunkSourceStatistics::GetDownloadHealth() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500260"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetDownloadHealthTimers

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 52 · prototype

```
TArray<float> BuildPatchServices::ICloudChunkSourceStatistics::GetDownloadHealthTimers() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500261"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetCurrentRequestCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 57 · prototype

```
uint32 BuildPatchServices::ICloudChunkSourceStatistics::GetCurrentRequestCount() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500262"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetPeakRequestCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 62 · prototype

```
uint32 BuildPatchServices::ICloudChunkSourceStatistics::GetPeakRequestCount() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500263"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetAvgRequestCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 67 · prototype

```
uint32 BuildPatchServices::ICloudChunkSourceStatistics::GetAvgRequestCount() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500264"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetExperimentVariant

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 72 · prototype

```
const TCHAR * BuildPatchServices::ICloudChunkSourceStatistics::GetExperimentVariant() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500265"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetTotalDecryptTime

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 77 · prototype

```
double BuildPatchServices::ICloudChunkSourceStatistics::GetTotalDecryptTime() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500266"></a>

## BuildPatchServices::ICloudChunkSourceStatistics::GetCloudDirectoryStats

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 82 · prototype

```
const TArray<FCloudDirectoryStats> & BuildPatchServices::ICloudChunkSourceStatistics::GetCloudDirectoryStats() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500267"></a>

## BuildPatchServices::FCloudChunkSourceStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/CloudChunkSourceStatistics.h, строка 98 · prototype

```
ICloudChunkSourceStatistics * BuildPatchServices::FCloudChunkSourceStatisticsFactory::Create(IInstallerAnalytics * InstallerAnalytics,FBuildPatchProgress * BuildProgress,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500253)

Комментарий исходника

```
Creates the cloud chunk source's dependency interface and exposes additional information.
@param InstallerAnalytics    The analytics implementation for reporting the cloud source events.
@param BuildProgress         The legacy progress implementation to bridge the system stats to.
@param FileOperationTracker  The file operation tracker which will be used to update data states.
@return the new ICloudChunkSourceStatistics instance created.
```

<a id="sym-1500268"></a>

## BuildPatchServices::FDownloadServiceStatistics::FDownloadServiceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 22 · prototype

```
BuildPatchServices::FDownloadServiceStatistics::FDownloadServiceStatistics(const TSharedPtr<ISpeedRecorder> & SpeedRecorder,const TSharedPtr<IDataSizeProvider> & DataSizeProvider,const TSharedPtr<IInstallerAnalytics> & InstallerAnalytics)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500279)

<a id="sym-1500269"></a>

## BuildPatchServices::FDownloadServiceStatistics::OnDownloadStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 25 · prototype

```
void BuildPatchServices::FDownloadServiceStatistics::OnDownloadStarted(int32 RequestId,const FString & Uri)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500280)

Комментарий исходника

```
IDownloadServiceStat interface begin.
```

<a id="sym-1500270"></a>

## BuildPatchServices::FDownloadServiceStatistics::OnDownloadProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 26 · prototype

```
void BuildPatchServices::FDownloadServiceStatistics::OnDownloadProgress(int32 RequestId,uint64 BytesReceived)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500281)

<a id="sym-1500271"></a>

## BuildPatchServices::FDownloadServiceStatistics::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 27 · prototype

```
void BuildPatchServices::FDownloadServiceStatistics::OnDownloadComplete(const FDownloadRecord & DownloadRecord)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500282)

<a id="sym-1500272"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetBytesDownloaded

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 31 · prototype

```
uint64 BuildPatchServices::FDownloadServiceStatistics::GetBytesDownloaded() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500283)

Комментарий исходника

```
IDownloadServiceStatistics interface begin.
```

<a id="sym-1500273"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetNumSuccessfulChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 32 · prototype

```
int32 BuildPatchServices::FDownloadServiceStatistics::GetNumSuccessfulChunkDownloads() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500284)

<a id="sym-1500274"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetNumFailedChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 33 · prototype

```
int32 BuildPatchServices::FDownloadServiceStatistics::GetNumFailedChunkDownloads() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500285)

<a id="sym-1500275"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetNumCurrentDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 34 · prototype

```
int32 BuildPatchServices::FDownloadServiceStatistics::GetNumCurrentDownloads() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500286)

<a id="sym-1500276"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetCurrentDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 35 · prototype

```
TArray<FDownload> BuildPatchServices::FDownloadServiceStatistics::GetCurrentDownloads() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500287)

<a id="sym-1500277"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetImmediateAverageSpeedPerRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 36 · prototype

```
TPair<double,uint32> BuildPatchServices::FDownloadServiceStatistics::GetImmediateAverageSpeedPerRequest(uint32 MinCount)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500288)

<a id="sym-1500278"></a>

## BuildPatchServices::FDownloadServiceStatistics::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 37 · prototype

```
void BuildPatchServices::FDownloadServiceStatistics::Reset()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500289)

<a id="sym-1500279"></a>

## BuildPatchServices::FDownloadServiceStatistics::FDownloadServiceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 58 · function

```
BuildPatchServices::FDownloadServiceStatistics::FDownloadServiceStatistics(const TSharedPtr<ISpeedRecorder> & InSpeedRecorder,const TSharedPtr<IDataSizeProvider> & InDataSizeProvider,const TSharedPtr<IInstallerAnalytics> & InInstallerAnalytics)
```

AST · строки 58–68

```
59 Инициализирует — : SpeedRecorder(InSpeedRecorder) , DataSizeProvider(InDataSizeProvider) , InstallerAnalytics(InInstallerAnalytics) , TotalBytesReceived(0) , NumSuccessfulDownloads(0) , NumFailedDownloads(0) , AccumulatedRequestSpeed(0.0) , AverageSpeedSampleCount(0U)
67 Пустое тело функции.
```

<a id="sym-1500280"></a>

## BuildPatchServices::FDownloadServiceStatistics::OnDownloadStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 70 · function

```
void BuildPatchServices::FDownloadServiceStatistics::OnDownloadStarted(int32 RequestId,const FString & Uri)
```

AST · строки 70–76

```
72 Объявляет — FScopeLock Lock(&DownloadsCriticalSection);
73 Объявляет — FDownloadTuple& DownloadTuple = Downloads.FindOrAdd(RequestId);
74 Записывает в DownloadTuple.Get<0>() значение Uri
75 Записывает в DownloadTuple.Get<1>() значение 0
```

<a id="sym-1500281"></a>

## BuildPatchServices::FDownloadServiceStatistics::OnDownloadProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 78 · function

```
void BuildPatchServices::FDownloadServiceStatistics::OnDownloadProgress(int32 RequestId,uint64 BytesReceived)
```

AST · строки 78–83

```
80 Объявляет — FScopeLock Lock(&DownloadsCriticalSection);
81 Объявляет — FDownloadTuple& DownloadTuple = Downloads.FindOrAdd(RequestId);
82 Записывает в DownloadTuple.Get<1>() значение BytesReceived
```

<a id="sym-1500282"></a>

## BuildPatchServices::FDownloadServiceStatistics::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 85 · function

```
void BuildPatchServices::FDownloadServiceStatistics::OnDownloadComplete(const FDownloadRecord & DownloadRecord)
```

AST · строки 85–131

```
88 Объявляет — FScopeLock Lock(&DownloadsCriticalSection);
89 Вызывает Downloads.Remove(DownloadRecord.RequestId)
92 Если (DownloadRecord.bSuccess && EHttpResponseCodes::IsOk(DownloadRecord.ResponseCode))
94   Обновляет TotalBytesReceived операцией += с DownloadRecord.SpeedRecord.Size
95   Операция — NumSuccessfulDownloads++
96   Если (const TSharedPtr<ISpeedRecorder> SpeedRecorderPtr = SpeedRecorder.Pin())
98     Вызывает SpeedRecorderPtr->AddRecord(DownloadRecord.SpeedRecord)
102   Объявляет — const uint64 Cycles = DownloadRecord.SpeedRecord.CyclesEnd - DownloadRecord.SpeedRecord.CyclesStart;
103   Объявляет — double Speed = Cycles > 0U ? DownloadRecord.SpeedRecord.Size / FStatsCollector::CyclesToSeconds(Cycles) : 0.0;
104   Объявляет — FScopeLock Lock(&AverageSpeedCriticalSection);
105   Обновляет AccumulatedRequestSpeed операцией += с Speed
106   Обновляет AverageSpeedSampleCount операцией += с 1
108 Иначе
108   Если (DownloadRecord.FailureReason != EHttpFailureReason::Cancelled)
111     Объявляет — FString UriFileExtension = FPaths::GetExtension(DownloadRecord.Uri);
112     Если (UriFileExtension.Equals(TEXT("delta"), ESearchCase::IgnoreCase) && (DownloadRecord.ResponseCode == EHttpResponseCodes::Forbidden || DownloadRecord.ResponseCode == EHttpResponseCodes::NotFound))
115       Объявляет — FString PatchVersion = FPaths::GetBaseFilename(DownloadRecord.Uri);
116       Объявляет — FString BaseVersion = FPaths::GetCleanFilename(FPaths::GetPath(DownloadRecord.Uri));
118       Если (const TSharedPtr<IInstallerAnalytics> InstallerAnalyticsPtr = InstallerAnalytics.Pin())
120         Вызывает InstallerAnalyticsPtr->RecordMissingDelta(DownloadRecord.Uri, BaseVersion, PatchVersion)
122       Завершает вызов без значения
125     Операция — NumFailedDownloads++
126     Если (const TSharedPtr<IInstallerAnalytics> InstallerAnalyticsPtr = InstallerAnalytics.Pin())
128       Вызывает InstallerAnalyticsPtr->RecordChunkDownloadError(DownloadRecord.Uri, DownloadRecord.ResponseCode, TEXT("DownloadFail"))
```

<a id="sym-1500283"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetBytesDownloaded

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 133 · function

```
uint64 BuildPatchServices::FDownloadServiceStatistics::GetBytesDownloaded() const
```

AST · строки 133–136

```
135 Возвращает TotalBytesReceived
```

<a id="sym-1500284"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetNumSuccessfulChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 138 · function

```
int32 BuildPatchServices::FDownloadServiceStatistics::GetNumSuccessfulChunkDownloads() const
```

AST · строки 138–141

```
140 Возвращает NumSuccessfulDownloads
```

<a id="sym-1500285"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetNumFailedChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 143 · function

```
int32 BuildPatchServices::FDownloadServiceStatistics::GetNumFailedChunkDownloads() const
```

AST · строки 143–146

```
145 Возвращает NumFailedDownloads
```

<a id="sym-1500286"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetNumCurrentDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 148 · function

```
int32 BuildPatchServices::FDownloadServiceStatistics::GetNumCurrentDownloads() const
```

AST · строки 148–152

```
150 Объявляет — FScopeLock Lock(&DownloadsCriticalSection);
151 Возвращает Downloads.Num()
```

<a id="sym-1500287"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetCurrentDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 154 · function

```
TArray<FDownload> BuildPatchServices::FDownloadServiceStatistics::GetCurrentDownloads() const
```

AST · строки 154–188

```
156 Объявляет — TArray<FString> DownloadData;
157 Объявляет — TArray<uint64> DownloadSizes;
158 Объявляет — TArray<FDownload> Result;
161 Объявляет — FScopeLock Lock(&DownloadsCriticalSection);
162 Вызывает DownloadData.Empty(Downloads.Num())
163 Вызывает Result.Empty(Downloads.Num())
164 Перебор — for (const TPair<int32, FDownloadTuple>& Download : Downloads)
166   Вызывает DownloadData.Emplace(Download.Value.Get<0>())
168   Вызывает Result.AddDefaulted()
169   Объявляет — FDownload& Element = Result.Last();
170   Записывает в Element.Received значение Download.Value.Get<1>()
174 Если (const TSharedPtr<IDataSizeProvider> DataSizeProviderPtr = DataSizeProvider.Pin())
176   Вызывает DataSizeProviderPtr->GetDownloadSize(DownloadData, DownloadSizes)
177   Вызывает check(DownloadSizes.Num() == Result.Num())
180 Перебор — for (int32 Index = 0; FDownload& Element : Result)
182   Записывает в Element.Data значение MoveTemp(DownloadData[Index])
183   Записывает в Element.Size значение DownloadSizes[Index]
185   Операция — ++Index
187 Возвращает Result
```

<a id="sym-1500288"></a>

## BuildPatchServices::FDownloadServiceStatistics::GetImmediateAverageSpeedPerRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 190 · function

```
TPair<double,uint32> BuildPatchServices::FDownloadServiceStatistics::GetImmediateAverageSpeedPerRequest(uint32 MinCount)
```

AST · строки 190–203

```
192 Объявляет — uint32 Count = 0U;
193 Объявляет — double Result = 0.0L;
194 Объявляет — FScopeLock Lock(&AverageSpeedCriticalSection);
195 Если (AverageSpeedSampleCount >= MinCount)
197   Записывает в Result значение AccumulatedRequestSpeed / AverageSpeedSampleCount
198   Записывает в Count значение AverageSpeedSampleCount
199   Записывает в AccumulatedRequestSpeed значение 0.0L
200   Записывает в AverageSpeedSampleCount значение 0
202 Возвращает TPair<double, uint32>(Result, Count)
```

<a id="sym-1500289"></a>

## BuildPatchServices::FDownloadServiceStatistics::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 205 · function

```
void BuildPatchServices::FDownloadServiceStatistics::Reset()
```

AST · строки 205–223

```
207 Вызывает checkSlow(IsInGameThread())
209 Записывает в TotalBytesReceived значение 0
210 Записывает в NumSuccessfulDownloads значение 0
211 Записывает в NumFailedDownloads значение 0
214 Объявляет — FScopeLock Lock(&DownloadsCriticalSection);
215 Вызывает Downloads.Empty()
219 Объявляет — FScopeLock Lock(&AverageSpeedCriticalSection);
220 Записывает в AccumulatedRequestSpeed значение 0
221 Записывает в AverageSpeedSampleCount значение 0
```

<a id="sym-1500290"></a>

## BuildPatchServices::FDownloadServiceStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.cpp, строка 225 · function

```
IDownloadServiceStatistics * BuildPatchServices::FDownloadServiceStatisticsFactory::Create(const TSharedPtr<ISpeedRecorder> & SpeedRecorder,const TSharedPtr<IDataSizeProvider> & DataSizeProvider,const TSharedPtr<IInstallerAnalytics> & InstallerAnalytics)
```

AST · строки 225–231

```
227 Вызывает check(SpeedRecorder != nullptr)
228 Вызывает check(DataSizeProvider != nullptr)
229 Вызывает check(InstallerAnalytics != nullptr)
230 Возвращает new FDownloadServiceStatistics(SpeedRecorder, DataSizeProvider, InstallerAnalytics)
```

<a id="sym-1500291"></a>

## BuildPatchServices::IDownloadServiceStatistics::GetBytesDownloaded

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.h, строка 26 · prototype

```
uint64 BuildPatchServices::IDownloadServiceStatistics::GetBytesDownloaded() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500292"></a>

## BuildPatchServices::IDownloadServiceStatistics::GetNumSuccessfulChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.h, строка 31 · prototype

```
int32 BuildPatchServices::IDownloadServiceStatistics::GetNumSuccessfulChunkDownloads() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500293"></a>

## BuildPatchServices::IDownloadServiceStatistics::GetNumFailedChunkDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.h, строка 36 · prototype

```
int32 BuildPatchServices::IDownloadServiceStatistics::GetNumFailedChunkDownloads() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500294"></a>

## BuildPatchServices::IDownloadServiceStatistics::GetNumCurrentDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.h, строка 41 · prototype

```
int32 BuildPatchServices::IDownloadServiceStatistics::GetNumCurrentDownloads() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500295"></a>

## BuildPatchServices::IDownloadServiceStatistics::GetCurrentDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.h, строка 46 · prototype

```
TArray<FDownload> BuildPatchServices::IDownloadServiceStatistics::GetCurrentDownloads() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500296"></a>

## BuildPatchServices::IDownloadServiceStatistics::GetImmediateAverageSpeedPerRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.h, строка 55 · prototype

```
TPair<double,uint32> BuildPatchServices::IDownloadServiceStatistics::GetImmediateAverageSpeedPerRequest(uint32 MinCount)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500297"></a>

## BuildPatchServices::IDownloadServiceStatistics::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.h, строка 60 · prototype

```
void BuildPatchServices::IDownloadServiceStatistics::Reset()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500298"></a>

## BuildPatchServices::FDownloadServiceStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/DownloadServiceStatistics.h, строка 76 · prototype

```
IDownloadServiceStatistics * BuildPatchServices::FDownloadServiceStatisticsFactory::Create(const TSharedPtr<ISpeedRecorder> & SpeedRecorder,const TSharedPtr<IDataSizeProvider> & DataSizeProvider,const TSharedPtr<IInstallerAnalytics> & InstallerAnalytics)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500290)

Комментарий исходника

```
Creates the download service's dependency interface and exposes additional information.
@param SpeedRecorder         The speed recorder instance that we send activity records to.
@param DataSizeProvider      The data size provider for looking up the file size of each downloadable chunk.
@param InstallerAnalytics    The analytics implementation for reporting the download service events.
@return the new IDownloadServiceStatistics instance created.
```

<a id="sym-1500299"></a>

## BuildPatchServices::Experiments::DownloadSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.cpp, строка 15 · function

```
const Experiments::Experiment & BuildPatchServices::Experiments::DownloadSpeed()
```

Границы Ctags · строки 15–42

```
18 Объявляет — static Experiment CachedExperiment = []() { Experiment DownloadExperimentDefinition; DownloadExperimentDefinition.Id = EExperiment::DownloadSpeed; DownloadExperimentDefinition.ExperimentName = LexToString(EExperiment::DownloadSpeed); unsigned ConnectionFloorRollout = 1u; if (GConfig->IsReadyForUse()) { GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ExperimentConnectionFloor16Rollout"), (int32&)ConnectionFloorRollout, GEngineIni); ConnectionFloorRollout = FMath::Clamp<uint32>(ConnectionFloorRollout, 0.0f, 100.0f); } const unsigned ControlPercent = 100u - ConnectionFloorRollout; DownloadExperimentDefinition.Variants.Reserve(2); DownloadExperimentDefinition.Variants.Emplace(TEXT("Connection_Floor_16"), ConnectionFloorRollout); DownloadExperimentDefinition.Variants.Emplace(TEXT("Control"), ControlPercent); return DownloadExperimentDefinition; }();
41 Возвращает CachedExperiment
```

<a id="sym-1500300"></a>

## BuildPatchServices::Experiments::DownloadSpeed::__anon518c72450102

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.cpp, строка 19 · function

```
BuildPatchServices::Experiments::DownloadSpeed::__anon518c72450102()
```

Лямбда AST · строки 19–39

```
18 Захват лямбды — []
20 Объявляет — Experiment DownloadExperimentDefinition;
21 Записывает в DownloadExperimentDefinition.Id значение EExperiment::DownloadSpeed
22 Записывает в DownloadExperimentDefinition.ExperimentName значение LexToString(EExperiment::DownloadSpeed)
24 Объявляет — unsigned ConnectionFloorRollout = 1u;
26 Если (GConfig->IsReadyForUse())
28   Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ExperimentConnectionFloor16Rollout"), (int32&)ConnectionFloorRollout, GEngineIni)
29   Записывает в ConnectionFloorRollout значение FMath::Clamp<uint32>(ConnectionFloorRollout, 0.0f, 100.0f)
32 Объявляет — const unsigned ControlPercent = 100u - ConnectionFloorRollout;
34 Вызывает DownloadExperimentDefinition.Variants.Reserve(2)
35 Вызывает DownloadExperimentDefinition.Variants.Emplace(TEXT("Connection_Floor_16"), ConnectionFloorRollout)
36 Вызывает DownloadExperimentDefinition.Variants.Emplace(TEXT("Control"), ControlPercent)
38 Возвращает DownloadExperimentDefinition
```

<a id="sym-1500301"></a>

## BuildPatchServices::Experiments::Experiments

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.cpp, строка 44 · function

```
BuildPatchServices::Experiments::Experiments()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1500302"></a>

## BuildPatchServices::Experiments::GetVariant

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.cpp, строка 46 · function

```
const FString BuildPatchServices::Experiments::GetVariant(const Experiment & Experiment,const FString & UserId)
```

AST · строки 46–70

```
48 Объявляет — FString ExperimentUser = UserId + Experiment.ExperimentName;
49 Объявляет — uint32 Hash = CityHash32(TCHAR_TO_ANSI(*ExperimentUser), sizeof(ExperimentUser));
52 Объявляет — const uint64_t Bucket = Hash % 100ull;
53 Объявляет — unsigned Total = 0u;
54 Перебор — for (const Variant& Entry : Experiment.Variants)
56   Объявляет — float RolloutPercent = (float)Entry.RolloutPercent;
57   Записывает в RolloutPercent значение FMath::Clamp(RolloutPercent, 0.0f, 100.0f)
58   Если (Total >= 100u)
58     Выходит из ближайшего цикла или switch — break;
59   Объявляет — const unsigned Next = (Total + RolloutPercent > 100u) ? 100u : Total + RolloutPercent;
61   Если (Bucket < static_cast<std::uint64_t>(Next))
62     Если (Bucket >= static_cast<std::uint64_t>(Total))
63       Возвращает Entry.VariantId
66   Записывает в Total значение Next
69 Возвращает FString()
```

<a id="sym-1500303"></a>

## BuildPatchServices::Experiments::Variant::Variant

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.h, строка 20 · function

```
BuildPatchServices::Experiments::Variant::Variant()
```

AST · строки 20–20

```
20 Инициализирует — : VariantId(), RolloutPercent(0u)
20 Пустое тело функции.
```

<a id="sym-1500304"></a>

## BuildPatchServices::Experiments::Variant::Variant

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.h, строка 21 · function

```
BuildPatchServices::Experiments::Variant::Variant(const FString & Id,unsigned Percent)
```

AST · строки 21–21

```
21 Инициализирует — : VariantId(Id), RolloutPercent(Percent)
21 Пустое тело функции.
```

<a id="sym-1500305"></a>

## BuildPatchServices::Experiments::GetVariant

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.h, строка 33 · prototype

```
const FString BuildPatchServices::Experiments::GetVariant(const Experiment & Experiment,const FString & UserId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500302)

Комментарий исходника

```
If a user is in an experiment, choose the variant of the experiment they are in.
returns the variant, or if they are not in the experiment returns nullptr
```

<a id="sym-1500306"></a>

## BuildPatchServices::Experiments::DownloadSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.h, строка 37 · prototype

```
const Experiment & BuildPatchServices::Experiments::DownloadSpeed()
```

Комментарий исходника

```
Download Speed Experiment
This experiment will be used to test various methods for improving the download speed for users in the launcher
```

<a id="sym-1500307"></a>

## BuildPatchServices::Experiments::Experiments

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.h, строка 40 · prototype

```
BuildPatchServices::Experiments::Experiments()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500301)

<a id="sym-1500308"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/Experiments.h, строка 44 · function

```
const TCHAR * LexToString(BuildPatchServices::Experiments::EExperiment Value)
```

AST · строки 44–53

```
46 Выбор ветви — switch (Value)
48   Ветка BuildPatchServices::Experiments::EExperiment::DownloadSpeed
49     Возвращает TEXT("DownloadSpeed_20250827")
50   Ветка default
51     Возвращает TEXT("")
```

<a id="sym-1500309"></a>

## BuildPatchServices::FFileConstructorStatistics::FFileConstructorStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 16 · prototype

```
BuildPatchServices::FFileConstructorStatistics::FFileConstructorStatistics(ISpeedRecorder * ReadSpeedRecorder,ISpeedRecorder * WriteSpeedRecorder,FBuildPatchProgress * BuildProgress,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500335)

<a id="sym-1500310"></a>

## BuildPatchServices::FFileConstructorStatistics::~FFileConstructorStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 17 · prototype

```
BuildPatchServices::FFileConstructorStatistics::~FFileConstructorStatistics()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500336)

<a id="sym-1500311"></a>

## BuildPatchServices::FFileConstructorStatistics::OnResumeStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 20 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnResumeStarted()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500337)

Комментарий исходника

```
IFileConstructorStat interface begin.
```

<a id="sym-1500312"></a>

## BuildPatchServices::FFileConstructorStatistics::OnResumeCompleted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 21 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnResumeCompleted()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500338)

<a id="sym-1500313"></a>

## BuildPatchServices::FFileConstructorStatistics::OnChunkGet

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 22 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnChunkGet(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500339)

<a id="sym-1500314"></a>

## BuildPatchServices::FFileConstructorStatistics::OnFileStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 23 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnFileStarted(const FString & Filename,int64 FileSize)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500340)

<a id="sym-1500315"></a>

## BuildPatchServices::FFileConstructorStatistics::OnFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 24 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnFileProgress(const FString & Filename,int64 TotalBytes)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500341)

<a id="sym-1500316"></a>

## BuildPatchServices::FFileConstructorStatistics::OnFileCompleted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 25 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnFileCompleted(const FString & Filename,bool bSuccess)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500342)

<a id="sym-1500317"></a>

## BuildPatchServices::FFileConstructorStatistics::OnConstructionCompleted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 26 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnConstructionCompleted()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500343)

<a id="sym-1500318"></a>

## BuildPatchServices::FFileConstructorStatistics::OnProcessedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 27 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnProcessedDataUpdated(int64 TotalBytes)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500344)

<a id="sym-1500319"></a>

## BuildPatchServices::FFileConstructorStatistics::OnTotalRequiredUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 28 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnTotalRequiredUpdated(int64 TotalBytes)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500345)

<a id="sym-1500320"></a>

## BuildPatchServices::FFileConstructorStatistics::OnBeforeAdminister

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 29 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnBeforeAdminister()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500346)

<a id="sym-1500321"></a>

## BuildPatchServices::FFileConstructorStatistics::OnAfterAdminister

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 30 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnAfterAdminister(const ISpeedRecorder::FRecord & Record)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500347)

<a id="sym-1500322"></a>

## BuildPatchServices::FFileConstructorStatistics::OnBeforeRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 31 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnBeforeRead()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500348)

<a id="sym-1500323"></a>

## BuildPatchServices::FFileConstructorStatistics::OnAfterRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 32 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnAfterRead(const ISpeedRecorder::FRecord & Record)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500349)

<a id="sym-1500324"></a>

## BuildPatchServices::FFileConstructorStatistics::OnBeforeWrite

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 33 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnBeforeWrite()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500350)

<a id="sym-1500325"></a>

## BuildPatchServices::FFileConstructorStatistics::OnAfterWrite

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 34 · prototype

```
void BuildPatchServices::FFileConstructorStatistics::OnAfterWrite(const ISpeedRecorder::FRecord & Record)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500351)

<a id="sym-1500326"></a>

## BuildPatchServices::FFileConstructorStatistics::GetRequiredConstructSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 38 · prototype

```
int64 BuildPatchServices::FFileConstructorStatistics::GetRequiredConstructSize() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500352)

Комментарий исходника

```
IFileConstructorStatistics interface begin.
```

<a id="sym-1500327"></a>

## BuildPatchServices::FFileConstructorStatistics::GetBytesConstructed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 39 · prototype

```
uint64 BuildPatchServices::FFileConstructorStatistics::GetBytesConstructed() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500353)

<a id="sym-1500328"></a>

## BuildPatchServices::FFileConstructorStatistics::GetFilesConstructed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 40 · prototype

```
uint64 BuildPatchServices::FFileConstructorStatistics::GetFilesConstructed() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500354)

<a id="sym-1500329"></a>

## BuildPatchServices::FFileConstructorStatistics::GetCurrentChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 41 · prototype

```
FGuid BuildPatchServices::FFileConstructorStatistics::GetCurrentChunk() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500355)

<a id="sym-1500330"></a>

## BuildPatchServices::FFileConstructorStatistics::GetCurrentFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 42 · prototype

```
FString BuildPatchServices::FFileConstructorStatistics::GetCurrentFile() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500356)

<a id="sym-1500331"></a>

## BuildPatchServices::FFileConstructorStatistics::GetCurrentFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 43 · prototype

```
float BuildPatchServices::FFileConstructorStatistics::GetCurrentFileProgress() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500357)

<a id="sym-1500332"></a>

## BuildPatchServices::FFileConstructorStatistics::IsCurrentlyWriting

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 44 · prototype

```
bool BuildPatchServices::FFileConstructorStatistics::IsCurrentlyWriting() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500358)

<a id="sym-1500333"></a>

## BuildPatchServices::FFileConstructorStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 45 · prototype

```
bool BuildPatchServices::FFileConstructorStatistics::IsCurrentlyReading() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500359)

<a id="sym-1500334"></a>

## BuildPatchServices::FFileConstructorStatistics::IsCurrentlyAdministering

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 46 · prototype

```
bool BuildPatchServices::FFileConstructorStatistics::IsCurrentlyAdministering() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500360)

<a id="sym-1500335"></a>

## BuildPatchServices::FFileConstructorStatistics::FFileConstructorStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 74 · function

```
BuildPatchServices::FFileConstructorStatistics::FFileConstructorStatistics(ISpeedRecorder * InReadSpeedRecorder,ISpeedRecorder * InWriteSpeedRecorder,FBuildPatchProgress * InBuildProgress,IFileOperationTracker * InFileOperationTracker)
```

AST · строки 74–93

```
75 Инициализирует — : ReadSpeedRecorder(InReadSpeedRecorder) , WriteSpeedRecorder(InWriteSpeedRecorder) , BuildProgress(InBuildProgress) , FileOperationTracker(InFileOperationTracker) , TotalBytesProcessed(0) , TotalBytesRequired(0) , bResumeCompleted(false) , TotalFilesConstructed(0) , bIsAdministering(false) , LastAdministerCycles(0) , bIsReading(false) , LastReadCycles(0) , bIsWriting(false) , LastWriteCycles(0) , CurrentFileSize(0) , CurrentFileProgress(0) , LastByteRangeStateUpdate(0)
92 Пустое тело функции.
```

<a id="sym-1500336"></a>

## BuildPatchServices::FFileConstructorStatistics::~FFileConstructorStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 95 · function

```
BuildPatchServices::FFileConstructorStatistics::~FFileConstructorStatistics()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1500337"></a>

## BuildPatchServices::FFileConstructorStatistics::OnResumeStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 99 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnResumeStarted()
```

AST · строки 99–103

```
101 Вызывает BuildProgress->SetStateProgress(EBuildPatchState::Resuming, 0.0f)
102 Записывает в bResumeCompleted значение false
```

<a id="sym-1500338"></a>

## BuildPatchServices::FFileConstructorStatistics::OnResumeCompleted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 105 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnResumeCompleted()
```

AST · строки 105–109

```
107 Вызывает BuildProgress->SetStateProgress(EBuildPatchState::Resuming, 1.0f)
108 Записывает в bResumeCompleted значение true
```

<a id="sym-1500339"></a>

## BuildPatchServices::FFileConstructorStatistics::OnChunkGet

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 111 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnChunkGet(const FGuid & ChunkId)
```

AST · строки 111–115

```
113 Объявляет — FScopeLock Lock(&ThreadLockCs);
114 Записывает в CurrentChunk значение ChunkId
```

<a id="sym-1500340"></a>

## BuildPatchServices::FFileConstructorStatistics::OnFileStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 117 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnFileStarted(const FString & Filename,int64 FileSize)
```

AST · строки 117–124

```
119 Записывает в LastByteRangeStateUpdate значение 0
121 Объявляет — FScopeLock Lock(&ThreadLockCs);
122 Записывает в CurrentFile значение Filename
123 Записывает в CurrentFileSize значение FileSize
```

<a id="sym-1500341"></a>

## BuildPatchServices::FFileConstructorStatistics::OnFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 126 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnFileProgress(const FString & Filename,int64 TotalBytes)
```

AST · строки 126–136

```
128 Вызывает checkSlow(TotalBytes >= 0)
130 Вызывает FileOperationTracker->OnFileByteRangeStateUpdate(Filename, FByteRange(LastByteRangeStateUpdate, TotalBytes), EFileOperationState::Staged)
131 Записывает в LastByteRangeStateUpdate значение TotalBytes
133 Объявляет — FScopeLock Lock(&ThreadLockCs);
134 Записывает в CurrentFile значение Filename
135 Записывает в CurrentFileProgress значение TotalBytes
```

<a id="sym-1500342"></a>

## BuildPatchServices::FFileConstructorStatistics::OnFileCompleted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 138 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnFileCompleted(const FString & Filename,bool bSuccess)
```

AST · строки 138–151

```
140 Если (bResumeCompleted)
142   Вызывает TotalFilesConstructed.Increment()
146 Вызывает FileOperationTracker->OnFileStateUpdate(Filename, EFileOperationState::Staged)
148 Объявляет — FScopeLock Lock(&ThreadLockCs);
149 Вызывает CurrentFile.Empty()
150 Записывает в CurrentFileSize значение 0
```

<a id="sym-1500343"></a>

## BuildPatchServices::FFileConstructorStatistics::OnConstructionCompleted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 153 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnConstructionCompleted()
```

AST · строки 153–157

```
155 Объявляет — FScopeLock Lock(&ThreadLockCs);
156 Вызывает CurrentChunk.Invalidate()
```

<a id="sym-1500344"></a>

## BuildPatchServices::FFileConstructorStatistics::OnProcessedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 159 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnProcessedDataUpdated(int64 TotalBytes)
```

AST · строки 159–167

```
161 Вызывает TotalBytesProcessed.Set(TotalBytes)
162 Объявляет — int64 Required = TotalBytesRequired.GetValue();
163 Если (Required > 0)
165   Вызывает BuildProgress->SetStateProgress(EBuildPatchState::Installing, (double)TotalBytes / (double)Required)
```

<a id="sym-1500345"></a>

## BuildPatchServices::FFileConstructorStatistics::OnTotalRequiredUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 169 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnTotalRequiredUpdated(int64 TotalBytes)
```

AST · строки 169–177

```
171 Вызывает TotalBytesRequired.Set(TotalBytes)
172 Объявляет — int64 Processed = TotalBytesProcessed.GetValue();
173 Если (TotalBytes > 0)
175   Вызывает BuildProgress->SetStateProgress(EBuildPatchState::Installing, (double)Processed / (double)TotalBytes)
```

<a id="sym-1500346"></a>

## BuildPatchServices::FFileConstructorStatistics::OnBeforeAdminister

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 179 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnBeforeAdminister()
```

Выполняет присваивание bIsAdministering из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в bIsAdministering значение true
```

<a id="sym-1500347"></a>

## BuildPatchServices::FFileConstructorStatistics::OnAfterAdminister

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 184 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnAfterAdminister(const ISpeedRecorder::FRecord & Record)
```

AST · строки 184–189

```
186 Записывает в LastAdministerCycles значение FStatsCollector::GetCycles()
187 Записывает в bIsAdministering значение false
188 Вызывает WriteSpeedRecorder->AddRecord(Record)
```

<a id="sym-1500348"></a>

## BuildPatchServices::FFileConstructorStatistics::OnBeforeRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 191 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnBeforeRead()
```

Выполняет присваивание bIsReading из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в bIsReading значение true
```

<a id="sym-1500349"></a>

## BuildPatchServices::FFileConstructorStatistics::OnAfterRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 196 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnAfterRead(const ISpeedRecorder::FRecord & Record)
```

AST · строки 196–201

```
198 Записывает в LastReadCycles значение FStatsCollector::GetCycles()
199 Записывает в bIsReading значение false
200 Вызывает ReadSpeedRecorder->AddRecord(Record)
```

<a id="sym-1500350"></a>

## BuildPatchServices::FFileConstructorStatistics::OnBeforeWrite

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 203 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnBeforeWrite()
```

Выполняет присваивание bIsWriting из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в bIsWriting значение true
```

<a id="sym-1500351"></a>

## BuildPatchServices::FFileConstructorStatistics::OnAfterWrite

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 208 · function

```
void BuildPatchServices::FFileConstructorStatistics::OnAfterWrite(const ISpeedRecorder::FRecord & Record)
```

AST · строки 208–214

```
210 Записывает в LastWriteCycles значение FStatsCollector::GetCycles()
211 Записывает в bIsWriting значение false
212 Вызывает WriteSpeedRecorder->AddRecord(Record)
213 Вызывает TotalBytesConstructed.Add(Record.Size)
```

<a id="sym-1500352"></a>

## BuildPatchServices::FFileConstructorStatistics::GetRequiredConstructSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 216 · function

```
int64 BuildPatchServices::FFileConstructorStatistics::GetRequiredConstructSize() const
```

Возвращает результат TotalBytesRequired.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает TotalBytesRequired.GetValue()
```

<a id="sym-1500353"></a>

## BuildPatchServices::FFileConstructorStatistics::GetBytesConstructed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 221 · function

```
uint64 BuildPatchServices::FFileConstructorStatistics::GetBytesConstructed() const
```

Возвращает результат TotalBytesConstructed.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает TotalBytesConstructed.GetValue()
```

<a id="sym-1500354"></a>

## BuildPatchServices::FFileConstructorStatistics::GetFilesConstructed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 226 · function

```
uint64 BuildPatchServices::FFileConstructorStatistics::GetFilesConstructed() const
```

Возвращает результат TotalFilesConstructed.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает TotalFilesConstructed.GetValue()
```

<a id="sym-1500355"></a>

## BuildPatchServices::FFileConstructorStatistics::GetCurrentChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 231 · function

```
FGuid BuildPatchServices::FFileConstructorStatistics::GetCurrentChunk() const
```

AST · строки 231–235

```
233 Объявляет — FScopeLock Lock(&ThreadLockCs);
234 Возвращает CurrentChunk
```

<a id="sym-1500356"></a>

## BuildPatchServices::FFileConstructorStatistics::GetCurrentFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 237 · function

```
FString BuildPatchServices::FFileConstructorStatistics::GetCurrentFile() const
```

AST · строки 237–241

```
239 Объявляет — FScopeLock Lock(&ThreadLockCs);
240 Возвращает CurrentFile
```

<a id="sym-1500357"></a>

## BuildPatchServices::FFileConstructorStatistics::GetCurrentFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 243 · function

```
float BuildPatchServices::FFileConstructorStatistics::GetCurrentFileProgress() const
```

AST · строки 243–247

```
245 Объявляет — FScopeLock Lock(&ThreadLockCs);
246 Возвращает CurrentFileSize > 0 ? (float)CurrentFileProgress / (float)CurrentFileSize : 0.0f
```

<a id="sym-1500358"></a>

## BuildPatchServices::FFileConstructorStatistics::IsCurrentlyWriting

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 249 · function

```
bool BuildPatchServices::FFileConstructorStatistics::IsCurrentlyWriting() const
```

AST · строки 249–253

```
251 Объявляет — const int64 CyclesSinceWrite = FStatsCollector::GetCycles() - LastWriteCycles.GetValue();
252 Возвращает bIsWriting || FStatsCollector::CyclesToSeconds(CyclesSinceWrite) < 0.05
```

<a id="sym-1500359"></a>

## BuildPatchServices::FFileConstructorStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 255 · function

```
bool BuildPatchServices::FFileConstructorStatistics::IsCurrentlyReading() const
```

AST · строки 255–259

```
257 Объявляет — const int64 CyclesSinceRead = FStatsCollector::GetCycles() - LastReadCycles.GetValue();
258 Возвращает bIsReading || FStatsCollector::CyclesToSeconds(CyclesSinceRead) < 0.05
```

<a id="sym-1500360"></a>

## BuildPatchServices::FFileConstructorStatistics::IsCurrentlyAdministering

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 261 · function

```
bool BuildPatchServices::FFileConstructorStatistics::IsCurrentlyAdministering() const
```

AST · строки 261–265

```
263 Объявляет — const int64 CyclesSinceAdminister = FStatsCollector::GetCycles() - LastAdministerCycles.GetValue();
264 Возвращает bIsAdministering || FStatsCollector::CyclesToSeconds(CyclesSinceAdminister) < 0.05
```

<a id="sym-1500361"></a>

## BuildPatchServices::FFileConstructorStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.cpp, строка 267 · function

```
IFileConstructorStatistics * BuildPatchServices::FFileConstructorStatisticsFactory::Create(ISpeedRecorder * ReadSpeedRecorder,ISpeedRecorder * WriteSpeedRecorder,FBuildPatchProgress * BuildProgress,IFileOperationTracker * FileOperationTracker)
```

AST · строки 267–274

```
269 Вызывает check(ReadSpeedRecorder != nullptr)
270 Вызывает check(WriteSpeedRecorder != nullptr)
271 Вызывает check(BuildProgress != nullptr)
272 Вызывает check(FileOperationTracker != nullptr)
273 Возвращает new FFileConstructorStatistics(ReadSpeedRecorder, WriteSpeedRecorder, BuildProgress, FileOperationTracker)
```

<a id="sym-1500362"></a>

## BuildPatchServices::IFileConstructorStatistics::GetRequiredConstructSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 22 · prototype

```
int64 BuildPatchServices::IFileConstructorStatistics::GetRequiredConstructSize() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500363"></a>

## BuildPatchServices::IFileConstructorStatistics::GetBytesConstructed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 27 · prototype

```
uint64 BuildPatchServices::IFileConstructorStatistics::GetBytesConstructed() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500364"></a>

## BuildPatchServices::IFileConstructorStatistics::GetFilesConstructed

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 32 · prototype

```
uint64 BuildPatchServices::IFileConstructorStatistics::GetFilesConstructed() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500365"></a>

## BuildPatchServices::IFileConstructorStatistics::GetCurrentChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 37 · prototype

```
FGuid BuildPatchServices::IFileConstructorStatistics::GetCurrentChunk() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500366"></a>

## BuildPatchServices::IFileConstructorStatistics::GetCurrentFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 42 · prototype

```
FString BuildPatchServices::IFileConstructorStatistics::GetCurrentFile() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500367"></a>

## BuildPatchServices::IFileConstructorStatistics::GetCurrentFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 47 · prototype

```
float BuildPatchServices::IFileConstructorStatistics::GetCurrentFileProgress() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500368"></a>

## BuildPatchServices::IFileConstructorStatistics::IsCurrentlyWriting

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 52 · prototype

```
bool BuildPatchServices::IFileConstructorStatistics::IsCurrentlyWriting() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500369"></a>

## BuildPatchServices::IFileConstructorStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 57 · prototype

```
bool BuildPatchServices::IFileConstructorStatistics::IsCurrentlyReading() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500370"></a>

## BuildPatchServices::IFileConstructorStatistics::IsCurrentlyAdministering

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 62 · prototype

```
bool BuildPatchServices::IFileConstructorStatistics::IsCurrentlyAdministering() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500371"></a>

## BuildPatchServices::FFileConstructorStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileConstructorStatistics.h, строка 79 · prototype

```
IFileConstructorStatistics * BuildPatchServices::FFileConstructorStatisticsFactory::Create(ISpeedRecorder * ReadSpeedRecorder,ISpeedRecorder * WriteSpeedRecorder,FBuildPatchProgress * BuildProgress,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500361)

Комментарий исходника

```
Creates the file constructor's dependency interface and exposes additional information.
@param ReadSpeedRecorder     The read speed recorder instance that we send activity records to.
@param WriteSpeedRecorder    The write speed recorder instance that we send activity records to.
@param BuildProgress         The legacy progress implementation to bridge the system stats to.
@param FileOperationTracker  The file operation tracker which will be used to update data states.
@return the new IFileConstructorStatistics instance created.
```

<a id="sym-1500372"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFileOperationTracker,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1500373"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogFileOperationTracker)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1500374"></a>

## BuildPatchServices::FNullFileOperationTracker::GetStates

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 31 · function

```
const TArray<FFileOperation> & BuildPatchServices::FNullFileOperationTracker::GetStates() const
```

Границы Ctags · строки 31–31

```
31 Возвращает FileOperationStates
```

<a id="sym-1500375"></a>

## BuildPatchServices::FNullFileOperationTracker::OnManifestSelection

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 32 · function

```
void BuildPatchServices::FNullFileOperationTracker::OnManifestSelection(IBuildManifestSet * ManifestSet)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1500376"></a>

## BuildPatchServices::FNullFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 33 · function

```
void BuildPatchServices::FNullFileOperationTracker::OnDataStateUpdate(const FGuid & DataId,EFileOperationState State)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1500377"></a>

## BuildPatchServices::FNullFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 34 · function

```
void BuildPatchServices::FNullFileOperationTracker::OnDataStateUpdate(const TSet<FGuid> & DataIds,EFileOperationState State)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1500378"></a>

## BuildPatchServices::FNullFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 35 · function

```
void BuildPatchServices::FNullFileOperationTracker::OnDataStateUpdate(const TArray<FGuid> & DataIds,EFileOperationState State)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1500379"></a>

## BuildPatchServices::FNullFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 36 · function

```
void BuildPatchServices::FNullFileOperationTracker::OnFileStateUpdate(const FString & Filename,EFileOperationState State)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1500380"></a>

## BuildPatchServices::FNullFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 37 · function

```
void BuildPatchServices::FNullFileOperationTracker::OnFileStateUpdate(const TSet<FString> & Filenames,EFileOperationState State)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1500381"></a>

## BuildPatchServices::FNullFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 38 · function

```
void BuildPatchServices::FNullFileOperationTracker::OnFileStateUpdate(const TArray<FString> & Filenames,EFileOperationState State)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1500382"></a>

## BuildPatchServices::FNullFileOperationTracker::OnFileByteRangeStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 39 · function

```
void BuildPatchServices::FNullFileOperationTracker::OnFileByteRangeStateUpdate(const FString & Filename,FByteRange ByteRange,EFileOperationState State)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1500383"></a>

## BuildPatchServices::FFileOperationTracker::FFileOperationTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 50 · prototype

```
BuildPatchServices::FFileOperationTracker::FFileOperationTracker(FTSTicker & Ticker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500402)

<a id="sym-1500384"></a>

## BuildPatchServices::FFileOperationTracker::~FFileOperationTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 51 · prototype

```
BuildPatchServices::FFileOperationTracker::~FFileOperationTracker()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500403)

<a id="sym-1500385"></a>

## BuildPatchServices::FFileOperationTracker::GetStates

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 55 · prototype

```
const TArray<FFileOperation> & BuildPatchServices::FFileOperationTracker::GetStates() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500404)

Комментарий исходника

```
IFileOperationTracker interface begin.
```

<a id="sym-1500386"></a>

## BuildPatchServices::FFileOperationTracker::OnManifestSelection

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 56 · prototype

```
void BuildPatchServices::FFileOperationTracker::OnManifestSelection(IBuildManifestSet * ManifestSet)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500405)

<a id="sym-1500387"></a>

## BuildPatchServices::FFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 57 · prototype

```
void BuildPatchServices::FFileOperationTracker::OnDataStateUpdate(const FGuid & DataId,EFileOperationState State)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500406)

<a id="sym-1500388"></a>

## BuildPatchServices::FFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 58 · prototype

```
void BuildPatchServices::FFileOperationTracker::OnDataStateUpdate(const TSet<FGuid> & DataIds,EFileOperationState State)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500407)

<a id="sym-1500389"></a>

## BuildPatchServices::FFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 59 · prototype

```
void BuildPatchServices::FFileOperationTracker::OnDataStateUpdate(const TArray<FGuid> & DataIds,EFileOperationState State)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500408)

<a id="sym-1500390"></a>

## BuildPatchServices::FFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 60 · prototype

```
void BuildPatchServices::FFileOperationTracker::OnFileStateUpdate(const FString & Filename,EFileOperationState State)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500409)

<a id="sym-1500391"></a>

## BuildPatchServices::FFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 61 · prototype

```
void BuildPatchServices::FFileOperationTracker::OnFileStateUpdate(const TSet<FString> & Filenames,EFileOperationState State)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500410)

<a id="sym-1500392"></a>

## BuildPatchServices::FFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 62 · prototype

```
void BuildPatchServices::FFileOperationTracker::OnFileStateUpdate(const TArray<FString> & Filenames,EFileOperationState State)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500411)

<a id="sym-1500393"></a>

## BuildPatchServices::FFileOperationTracker::OnFileByteRangeStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 63 · prototype

```
void BuildPatchServices::FFileOperationTracker::OnFileByteRangeStateUpdate(const FString & Filename,FByteRange ByteRange,EFileOperationState State)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500412)

<a id="sym-1500394"></a>

## BuildPatchServices::FFileOperationTracker::Tick

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 67 · prototype

```
bool BuildPatchServices::FFileOperationTracker::Tick(float Delta)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500413)

<a id="sym-1500395"></a>

## BuildPatchServices::FFileOperationTracker::ProcessMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 68 · prototype

```
void BuildPatchServices::FFileOperationTracker::ProcessMessage(FOperationInitialiser & Message)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500416)

<a id="sym-1500396"></a>

## BuildPatchServices::FFileOperationTracker::ProcessMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 69 · prototype

```
void BuildPatchServices::FFileOperationTracker::ProcessMessage(FDataState & Message)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500417)

<a id="sym-1500397"></a>

## BuildPatchServices::FFileOperationTracker::ProcessMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 70 · prototype

```
void BuildPatchServices::FFileOperationTracker::ProcessMessage(FFileState & Message)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500418)

<a id="sym-1500398"></a>

## BuildPatchServices::FFileOperationTracker::ProcessMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 71 · prototype

```
void BuildPatchServices::FFileOperationTracker::ProcessMessage(FFileByteRangeState & Message)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500419)

<a id="sym-1500399"></a>

## BuildPatchServices::FFileOperationTracker::LogOperationState

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 72 · prototype

```
void BuildPatchServices::FFileOperationTracker::LogOperationState(const FFileOperation * FileOperation)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500414)

<a id="sym-1500400"></a>

## BuildPatchServices::FFileOperationTracker::LogOperationState

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 73 · prototype

```
void BuildPatchServices::FFileOperationTracker::LogOperationState(const FFileOperation * FileOperation,const FByteRange & ByteRange)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500415)

<a id="sym-1500401"></a>

## BuildPatchServices::FFileOperationTracker::BuildOperationInitialiser

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 76 · prototype

```
FOperationInitialiser BuildPatchServices::FFileOperationTracker::BuildOperationInitialiser(IBuildManifestSet * ManifestSet)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500420)

<a id="sym-1500402"></a>

## BuildPatchServices::FFileOperationTracker::FFileOperationTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 89 · function

```
BuildPatchServices::FFileOperationTracker::FFileOperationTracker(FTSTicker & InTicker)
```

AST · строки 89–97

```
90 Инициализирует — : Ticker(InTicker) , LastUsedManifestSet(nullptr)
93 Вызывает check(IsInGameThread())
96 Записывает в TickerHandle значение Ticker.AddTicker(FTickerDelegate::CreateRaw(this, &FFileOperationTracker::Tick))
```

<a id="sym-1500403"></a>

## BuildPatchServices::FFileOperationTracker::~FFileOperationTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 99 · function

```
BuildPatchServices::FFileOperationTracker::~FFileOperationTracker()
```

AST · строки 99–104

```
101 Вызывает check(IsInGameThread())
103 Вызывает Ticker.RemoveTicker(TickerHandle)
```

<a id="sym-1500404"></a>

## BuildPatchServices::FFileOperationTracker::GetStates

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 106 · function

```
const TArray<FFileOperation> & BuildPatchServices::FFileOperationTracker::GetStates() const
```

Границы Ctags · строки 106–110

```
108 Вызывает check(IsInGameThread())
109 Возвращает FileOperationStates
```

<a id="sym-1500405"></a>

## BuildPatchServices::FFileOperationTracker::OnManifestSelection

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 112 · function

```
void BuildPatchServices::FFileOperationTracker::OnManifestSelection(IBuildManifestSet * ManifestSet)
```

AST · строки 112–119

```
114 Если (LastUsedManifestSet != ManifestSet)
116   Записывает в LastUsedManifestSet значение ManifestSet
117   Вызывает UpdateMessages.Enqueue(FUpdateMessage(BuildOperationInitialiser(ManifestSet)))
```

<a id="sym-1500406"></a>

## BuildPatchServices::FFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 121 · function

```
void BuildPatchServices::FFileOperationTracker::OnDataStateUpdate(const FGuid & DataId,EFileOperationState State)
```

AST · строки 121–124

```
123 Вызывает UpdateMessages.Enqueue(FUpdateMessage(FDataState(DataId, State)))
```

<a id="sym-1500407"></a>

## BuildPatchServices::FFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 126 · function

```
void BuildPatchServices::FFileOperationTracker::OnDataStateUpdate(const TSet<FGuid> & DataIds,EFileOperationState State)
```

AST · строки 126–132

```
128 Перебор — for (const FGuid& DataId : DataIds)
130   Вызывает UpdateMessages.Enqueue(FUpdateMessage(FDataState(DataId, State)))
```

<a id="sym-1500408"></a>

## BuildPatchServices::FFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 134 · function

```
void BuildPatchServices::FFileOperationTracker::OnDataStateUpdate(const TArray<FGuid> & DataIds,EFileOperationState State)
```

AST · строки 134–140

```
136 Перебор — for (const FGuid& DataId : DataIds)
138   Вызывает UpdateMessages.Enqueue(FUpdateMessage(FDataState(DataId, State)))
```

<a id="sym-1500409"></a>

## BuildPatchServices::FFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 142 · function

```
void BuildPatchServices::FFileOperationTracker::OnFileStateUpdate(const FString & Filename,EFileOperationState State)
```

AST · строки 142–145

```
144 Вызывает UpdateMessages.Enqueue(FUpdateMessage(FFileState(Filename, State)))
```

<a id="sym-1500410"></a>

## BuildPatchServices::FFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 147 · function

```
void BuildPatchServices::FFileOperationTracker::OnFileStateUpdate(const TSet<FString> & Filenames,EFileOperationState State)
```

AST · строки 147–153

```
149 Перебор — for (const FString& Filename : Filenames)
151   Вызывает UpdateMessages.Enqueue(FUpdateMessage(FFileState(Filename, State)))
```

<a id="sym-1500411"></a>

## BuildPatchServices::FFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 155 · function

```
void BuildPatchServices::FFileOperationTracker::OnFileStateUpdate(const TArray<FString> & Filenames,EFileOperationState State)
```

AST · строки 155–161

```
157 Перебор — for (const FString& Filename : Filenames)
159   Вызывает UpdateMessages.Enqueue(FUpdateMessage(FFileState(Filename, State)))
```

<a id="sym-1500412"></a>

## BuildPatchServices::FFileOperationTracker::OnFileByteRangeStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 163 · function

```
void BuildPatchServices::FFileOperationTracker::OnFileByteRangeStateUpdate(const FString & Filename,FByteRange ByteRange,EFileOperationState State)
```

AST · строки 163–166

```
165 Вызывает UpdateMessages.Enqueue(FUpdateMessage(FFileByteRangeState(Filename, ByteRange, State)))
```

<a id="sym-1500413"></a>

## BuildPatchServices::FFileOperationTracker::Tick

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 168 · function

```
bool BuildPatchServices::FFileOperationTracker::Tick(float Delta)
```

AST · строки 168–196

```
170 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FFileOperationTracker_Tick)
172 Объявляет — const double TimeLimitSeconds = 1.0 / 120.0;
174 Объявляет — uint64 TimeLimitCycles = FStatsCollector::GetCycles() + FStatsCollector::SecondsToCycles(TimeLimitSeconds);
175 Объявляет — FUpdateMessage UpdateMessage;
176 Цикл с условием — while (FStatsCollector::GetCycles() < TimeLimitCycles && UpdateMessages.Dequeue(UpdateMessage))
178   Если (UpdateMessage.HasSubtype<FOperationInitialiser>())
180     Вызывает ProcessMessage(UpdateMessage.GetSubtype<FOperationInitialiser>())
182   Иначе
182     Если (UpdateMessage.HasSubtype<FDataState>())
184       Вызывает ProcessMessage(UpdateMessage.GetSubtype<FDataState>())
186     Иначе
186       Если (UpdateMessage.HasSubtype<FFileState>())
188         Вызывает ProcessMessage(UpdateMessage.GetSubtype<FFileState>())
190       Иначе
190         Если (UpdateMessage.HasSubtype<FFileByteRangeState>())
192           Вызывает ProcessMessage(UpdateMessage.GetSubtype<FFileByteRangeState>())
195 Возвращает true
```

<a id="sym-1500414"></a>

## BuildPatchServices::FFileOperationTracker::LogOperationState

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 198 · function

```
void BuildPatchServices::FFileOperationTracker::LogOperationState(const FFileOperation * FileOperation)
```

AST · строки 198–201

```
200 Вызывает UE_LOGF(LogFileOperationTracker, Log, "LogFileOperationTracker: file %ls state %ls.", *FileOperation->Filename, LexToString(FileOperation->CurrentState))
```

<a id="sym-1500415"></a>

## BuildPatchServices::FFileOperationTracker::LogOperationState

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 203 · function

```
void BuildPatchServices::FFileOperationTracker::LogOperationState(const FFileOperation * FileOperation,const FByteRange & ByteRange)
```

AST · строки 203–206

```
205 Вызывает UE_LOGF(LogFileOperationTracker, Log, "LogFileOperationTracker: file %ls state %ls start %llu end %llu offset + size %llu.", *FileOperation->Filename, LexToString(FileOperation->CurrentState), ByteRange.Key, ByteRange.Value, FileOperation->Offest + FileOperation->Size)
```

<a id="sym-1500416"></a>

## BuildPatchServices::FFileOperationTracker::ProcessMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 208 · function

```
void BuildPatchServices::FFileOperationTracker::ProcessMessage(FOperationInitialiser & Message)
```

AST · строки 208–223

```
210 Записывает в FileOperationStates значение MoveTemp(Message.Get<0>())
211 Записывает в DummyOperationStates значение MoveTemp(Message.Get<1>())
212 Вызывает FileOperationStatesDataIdLookup.Reset()
213 Вызывает FileOperationStatesFilenameLookup.Reset()
214 Перебор — for (FFileOperation& FileOperationState : FileOperationStates)
216   Вызывает FileOperationStatesDataIdLookup.FindOrAdd(FileOperationState.DataId).Add(&FileOperationState)
217   Вызывает FileOperationStatesFilenameLookup.FindOrAdd(FileOperationState.Filename).Add(&FileOperationState)
219 Перебор — for (FFileOperation& DummyOperationState : DummyOperationStates)
221   Вызывает FileOperationStatesFilenameLookup.FindOrAdd(DummyOperationState.Filename).Add(&DummyOperationState)
```

<a id="sym-1500417"></a>

## BuildPatchServices::FFileOperationTracker::ProcessMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 225 · function

```
void BuildPatchServices::FFileOperationTracker::ProcessMessage(FDataState & Message)
```

AST · строки 225–238

```
227 Если (FileOperationStatesDataIdLookup.Contains(Message.Get<0>()))
229   Перебор — for (FFileOperation* FileOp : FileOperationStatesDataIdLookup[Message.Get<0>()])
231     Если (FileOp->CurrentState <= EFileOperationState::DataInMemoryStore)
233       Записывает в FileOp->CurrentState значение Message.Get<1>()
234       Вызывает LogOperationState(FileOp)
```

<a id="sym-1500418"></a>

## BuildPatchServices::FFileOperationTracker::ProcessMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 240 · function

```
void BuildPatchServices::FFileOperationTracker::ProcessMessage(FFileState & Message)
```

AST · строки 240–250

```
242 Если (FileOperationStatesFilenameLookup.Contains(Message.Get<0>()))
244   Перебор — for (FFileOperation* FileOp : FileOperationStatesFilenameLookup[Message.Get<0>()])
246     Записывает в FileOp->CurrentState значение Message.Get<1>()
247     Вызывает LogOperationState(FileOp)
```

<a id="sym-1500419"></a>

## BuildPatchServices::FFileOperationTracker::ProcessMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 252 · function

```
void BuildPatchServices::FFileOperationTracker::ProcessMessage(FFileByteRangeState & Message)
```

AST · строки 252–273

```
254 Если (FileOperationStatesFilenameLookup.Contains(Message.Get<0>()))
256   Объявляет — const uint64 FileByteStart = Message.Get<1>().Get<0>();
257   Объявляет — const uint64 FileByteEnd = Message.Get<1>().Get<1>();
258   Перебор — for (FFileOperation* FileOp : FileOperationStatesFilenameLookup[Message.Get<0>()])
260     Объявляет — const uint64 FileByteFirst = FileOp->Offest;
261     Объявляет — const uint64 FileByteLast = FileByteFirst + FileOp->Size;
262     Если (FileByteFirst < FileByteEnd && FileByteLast > FileByteStart)
264       Записывает в FileOp->CurrentState значение Message.Get<2>()
265       Вызывает LogOperationState(FileOp, Message.Get<1>())
267     Если (FileByteFirst >= FileByteEnd)
269       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1500420"></a>

## BuildPatchServices::FFileOperationTracker::BuildOperationInitialiser

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 275 · function

```
FOperationInitialiser BuildPatchServices::FFileOperationTracker::BuildOperationInitialiser(IBuildManifestSet * ManifestSet)
```

AST · строки 275–307

```
277 Объявляет — FOperationInitialiser Result;
278 Объявляет — TArray<FFileOperation>& FileOperationStates = Result.Get<0>();
279 Объявляет — TArray<FFileOperation>& DummyOperationStates = Result.Get<1>();
281 Объявляет — TSet<FString> Filenames;
282 Вызывает ManifestSet->GetExpectedFiles(Filenames)
285 Перебор — for (const FString& Filename : Filenames)
287   Если (const FFileManifest* FileManifest = ManifestSet->GetNewFileManifest(Filename))
289     Объявляет — uint64 FileOffset = 0;
290     Перебор — for (const FChunkPart& FileChunkPart : FileManifest->ChunkParts)
292       Вызывает FileOperationStates.Emplace(Filename, FileChunkPart.Guid, FileOffset, FileChunkPart.Size, EFileOperationState::Unknown)
293       Обновляет FileOffset операцией += с FileChunkPart.Size
295     Если (FileManifest->ChunkParts.Num() == 0)
297       Вызывает DummyOperationStates.Emplace(Filename, FGuid(), 0, 0, EFileOperationState::Unknown)
300   Иначе
302     Вызывает UE_LOGF(LogFileOperationTracker, Error, "LogFileOperationTracker: Failed to get manifest for file %ls", *Filename)
303     Вызывает DummyOperationStates.Emplace(Filename, FGuid(), 0, 0, EFileOperationState::Unknown)
306 Возвращает Result
```

<a id="sym-1500421"></a>

## BuildPatchServices::FFileOperationTrackerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 309 · function

```
IFileOperationTracker * BuildPatchServices::FFileOperationTrackerFactory::Create(FTSTicker & Ticker)
```

AST · строки 309–312

```
311 Возвращает new FFileOperationTracker(Ticker)
```

<a id="sym-1500422"></a>

## BuildPatchServices::FFileOperationTrackerFactory::CreateNull

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.cpp, строка 314 · function

```
IFileOperationTracker * BuildPatchServices::FFileOperationTrackerFactory::CreateNull()
```

AST · строки 314–317

```
316 Возвращает new FNullFileOperationTracker()
```

<a id="sym-1500423"></a>

## BuildPatchServices::IFileOperationTracker::~IFileOperationTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 21 · prototype

```
BuildPatchServices::IFileOperationTracker::~IFileOperationTracker()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500424"></a>

## BuildPatchServices::IFileOperationTracker::GetStates

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 26 · prototype

```
const TArray<FFileOperation> & BuildPatchServices::IFileOperationTracker::GetStates() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500425"></a>

## BuildPatchServices::IFileOperationTracker::OnManifestSelection

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 33 · prototype

```
void BuildPatchServices::IFileOperationTracker::OnManifestSelection(IBuildManifestSet * ManifestSet)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500426"></a>

## BuildPatchServices::IFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 40 · prototype

```
void BuildPatchServices::IFileOperationTracker::OnDataStateUpdate(const FGuid & DataId,EFileOperationState State)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500427"></a>

## BuildPatchServices::IFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 47 · prototype

```
void BuildPatchServices::IFileOperationTracker::OnDataStateUpdate(const TSet<FGuid> & DataIds,EFileOperationState State)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500428"></a>

## BuildPatchServices::IFileOperationTracker::OnDataStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 54 · prototype

```
void BuildPatchServices::IFileOperationTracker::OnDataStateUpdate(const TArray<FGuid> & DataIds,EFileOperationState State)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500429"></a>

## BuildPatchServices::IFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 61 · prototype

```
void BuildPatchServices::IFileOperationTracker::OnFileStateUpdate(const FString & Filename,EFileOperationState State)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500430"></a>

## BuildPatchServices::IFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 68 · prototype

```
void BuildPatchServices::IFileOperationTracker::OnFileStateUpdate(const TSet<FString> & Filenames,EFileOperationState State)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500431"></a>

## BuildPatchServices::IFileOperationTracker::OnFileStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 75 · prototype

```
void BuildPatchServices::IFileOperationTracker::OnFileStateUpdate(const TArray<FString> & Filenames,EFileOperationState State)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500432"></a>

## BuildPatchServices::IFileOperationTracker::OnFileByteRangeStateUpdate

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 83 · prototype

```
void BuildPatchServices::IFileOperationTracker::OnFileByteRangeStateUpdate(const FString & Filename,FByteRange ByteRange,EFileOperationState State)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500433"></a>

## BuildPatchServices::FFileOperationTrackerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 98 · prototype

```
IFileOperationTracker * BuildPatchServices::FFileOperationTrackerFactory::Create(FTSTicker & Ticker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500421)

Комментарий исходника

```
Creates the implementation of a file operation tracker which serves as the dependency for for systems providing these updates.
@param   Ticker      The ticker to register for main thread ticks with.
@param   Manifest    The manifest for the build being installed.
@return the new IFileOperationTracker instance created.
```

<a id="sym-1500434"></a>

## BuildPatchServices::FFileOperationTrackerFactory::CreateNull

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/FileOperationTracker.h, строка 106 · prototype

```
IFileOperationTracker * BuildPatchServices::FFileOperationTrackerFactory::CreateNull()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500422)

Комментарий исходника

```
Creates a null implementation of a file operation tracker which serves as the dependency for for systems providing these updates.
@param   Ticker      The ticker to register for main thread ticks with.
@param   Manifest    The manifest for the build being installed.
@return the new IFileOperationTracker instance created.
```

<a id="sym-1500435"></a>

## BuildPatchServices::FInstallActionStatistics::FInstallActionStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 16 · function

```
BuildPatchServices::FInstallActionStatistics::FInstallActionStatistics(const TArray<FBuildPatchInstallerAction> & InInstallerActions)
```

AST · строки 16–20

```
17 Инициализирует — : InstallerActions(InInstallerActions)
19 Вызывает InitCachedData()
```

<a id="sym-1500436"></a>

## BuildPatchServices::FInstallActionStatistics::GetAllStats

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 22 · function

```
TArray<FInstallActionStats> BuildPatchServices::FInstallActionStatistics::GetAllStats() const
```

AST · строки 22–32

```
24 Объявляет — TArray<FInstallActionStats> Stats;
25 Вызывает Stats.Reserve(InstallerActions.Num())
27 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
29   Вызывает Stats.Add(GetActionStats(InstallerAction))
31 Возвращает Stats
```

<a id="sym-1500437"></a>

## BuildPatchServices::FInstallActionStatistics::GetActionStats

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 34 · function

```
FInstallActionStats BuildPatchServices::FInstallActionStatistics::GetActionStats(const FBuildPatchInstallerAction & InstallerAction) const
```

AST · строки 34–42

```
36 Объявляет — const FInstallActionStats* Stats = ActionStatsMap.Find(&InstallerAction);
37 Если (Stats != nullptr)
39   Возвращает *Stats
41 Возвращает {}
```

<a id="sym-1500438"></a>

## BuildPatchServices::FInstallActionStatistics::OnUsedOptimizedDelta

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 44 · function

```
void BuildPatchServices::FInstallActionStatistics::OnUsedOptimizedDelta(const FBuildPatchInstallerAction & InstallerAction,bool bInUsedOptimizedDelta,uint64 InHTTPResponseCode)
```

AST · строки 44–50

```
46 Объявляет — FInstallActionStats& Stats = ActionStatsMap.FindOrAdd(&InstallerAction);
48 Записывает в Stats.UsedOptimizedDelta значение bInUsedOptimizedDelta
49 Записывает в Stats.OptimizedDeltaHTTPResponseCode значение InHTTPResponseCode
```

<a id="sym-1500439"></a>

## BuildPatchServices::FInstallActionStatistics::OnChunkRecycleFailure

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 52 · function

```
void BuildPatchServices::FInstallActionStatistics::OnChunkRecycleFailure(const FGuid & ChunkId)
```

AST · строки 52–63

```
55 Объявляет — TActionsArray* Actions = GuidActionMap.Find(ChunkId);
56 Если (Actions != nullptr)
58   Перебор — for (const FBuildPatchInstallerAction* InstallerAction: *Actions)
60     Операция — ActionStatsMap.FindOrAdd(InstallerAction).NumChunksRecycleFailures++
```

<a id="sym-1500440"></a>

## BuildPatchServices::FInstallActionStatistics::OnNumLocalChunksExpected

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 65 · function

```
void BuildPatchServices::FInstallActionStatistics::OnNumLocalChunksExpected(const FBuildPatchInstallerAction & InstallerAction,uint64 InNumLocalChunksExpected)
```

AST · строки 65–68

```
67 Записывает в ActionStatsMap.FindOrAdd(&InstallerAction).NumLocalChunksExpected значение InNumLocalChunksExpected
```

<a id="sym-1500441"></a>

## BuildPatchServices::FInstallActionStatistics::OnNumLocalChunksAvailable

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 70 · function

```
void BuildPatchServices::FInstallActionStatistics::OnNumLocalChunksAvailable(const FBuildPatchInstallerAction & InstallerAction,uint64 InNumLocalChunksAvailable)
```

AST · строки 70–73

```
72 Записывает в ActionStatsMap.FindOrAdd(&InstallerAction).NumLocalChunksAvailable значение InNumLocalChunksAvailable
```

<a id="sym-1500442"></a>

## BuildPatchServices::FInstallActionStatistics::CalculateChunkStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 75 · function

```
void BuildPatchServices::FInstallActionStatistics::CalculateChunkStatistics(const TSet<FGuid> & InstallChunksAvailable)
```

AST · строки 75–102

```
77 Перебор — for (const FBuildPatchInstallerAction& Action : InstallerActions)
81   Если (Action.IsUpdate() || Action.IsRepair())
83     Объявляет — const FBuildPatchAppManifest& CurrentManifest = Action.GetCurrentManifest();
84     Объявляет — const FBuildPatchAppManifest& DestinationManifest = Action.GetInstallManifest();
86     Объявляет — TSet<FGuid> CurrentChunks;
88     Объявляет — TSet<FString> CurrentFilesSet(CurrentManifest.GetBuildFileList(Action.GetInstallTags()));
90     Вызывает CurrentManifest.GetChunksRequiredForFiles(CurrentFilesSet, CurrentChunks)
93     Объявляет — TSet<FGuid>& DestinationChunks = ChunkCacheMap.FindOrAdd(&Action);
96     Вызывает OnNumLocalChunksExpected(Action, DestinationChunks.Intersect(CurrentChunks).Num())
99     Вызывает OnNumLocalChunksAvailable(Action, DestinationChunks.Intersect(InstallChunksAvailable).Num())
```

<a id="sym-1500443"></a>

## BuildPatchServices::FInstallActionStatistics::InitCachedData

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 110 · function

```
void BuildPatchServices::FInstallActionStatistics::InitCachedData()
```

AST · строки 110–136

```
112 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
114   Объявляет — const FBuildPatchAppManifestPtr InstallManifest = InstallerAction.TryGetSharedInstallManifest();
115   Если (!InstallManifest.IsValid())
117     Переходит к следующей итерации — continue;
120   Объявляет — TSet<FGuid> Chunks;
121   Объявляет — TSet<FString> CurrentFilesSet(InstallManifest->GetBuildFileList(InstallerAction.GetInstallTags()));
123   Вызывает InstallManifest->GetChunksRequiredForFiles(CurrentFilesSet, Chunks)
126   Вызывает ChunkCacheMap.Add(&InstallerAction, Chunks)
130   Перебор — for (const FGuid& ChunkId : Chunks)
132     Объявляет — TActionsArray& Actions = GuidActionMap.FindOrAdd(ChunkId);
133     Вызывает Actions.AddUnique(&InstallerAction)
```

<a id="sym-1500444"></a>

## BuildPatchServices::FInstallActionStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.cpp, строка 139 · function

```
IInstallActionStatistics * BuildPatchServices::FInstallActionStatisticsFactory::Create(const TArray<FBuildPatchInstallerAction> & InstallerActions)
```

AST · строки 139–142

```
141 Возвращает new FInstallActionStatistics(InstallerActions)
```

<a id="sym-1500445"></a>

## BuildPatchServices::IInstallActionStatistics::~IInstallActionStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.h, строка 14 · prototype

```
BuildPatchServices::IInstallActionStatistics::~IInstallActionStatistics()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500446"></a>

## BuildPatchServices::IInstallActionStatistics::GetAllStats

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.h, строка 20 · prototype

```
TArray<FInstallActionStats> BuildPatchServices::IInstallActionStatistics::GetAllStats() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500447"></a>

## BuildPatchServices::IInstallActionStatistics::GetActionStats

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.h, строка 27 · prototype

```
FInstallActionStats BuildPatchServices::IInstallActionStatistics::GetActionStats(const FBuildPatchInstallerAction & InstallerAction) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500448"></a>

## BuildPatchServices::IInstallActionStatistics::CalculateChunkStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.h, строка 34 · prototype

```
void BuildPatchServices::IInstallActionStatistics::CalculateChunkStatistics(const TSet<FGuid> & InstallChunksAvailable)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500449"></a>

## BuildPatchServices::IInstallActionStatistics::OnUsedOptimizedDelta

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.h, строка 41 · prototype

```
void BuildPatchServices::IInstallActionStatistics::OnUsedOptimizedDelta(const FBuildPatchInstallerAction & InstallerAction,bool bInUsedOptimizedDelta,uint64 InHTTPResponseCode)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500450"></a>

## BuildPatchServices::IInstallActionStatistics::OnNumLocalChunksExpected

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.h, строка 48 · prototype

```
void BuildPatchServices::IInstallActionStatistics::OnNumLocalChunksExpected(const FBuildPatchInstallerAction & InstallerAction,uint64 InNumLocalChunksExpected)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500451"></a>

## BuildPatchServices::IInstallActionStatistics::OnNumLocalChunksAvailable

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.h, строка 55 · prototype

```
void BuildPatchServices::IInstallActionStatistics::OnNumLocalChunksAvailable(const FBuildPatchInstallerAction & InstallerAction,uint64 InNumLocalChunksAvailable)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500452"></a>

## BuildPatchServices::IInstallActionStatistics::OnChunkRecycleFailure

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.h, строка 61 · prototype

```
void BuildPatchServices::IInstallActionStatistics::OnChunkRecycleFailure(const FGuid & ChunkId)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500453"></a>

## BuildPatchServices::FInstallActionStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallActionStatistics.h, строка 71 · prototype

```
IInstallActionStatistics * BuildPatchServices::FInstallActionStatisticsFactory::Create(const TArray<FBuildPatchInstallerAction> & InstallerActions)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500444)

Комментарий исходника

```
Create an install action statistics instance.
@return The created instance.
```

<a id="sym-1500454"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::FInstallChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 18 · prototype

```
BuildPatchServices::FInstallChunkSourceStatistics::FInstallChunkSourceStatistics(ISpeedRecorder * SpeedRecorder,IInstallerAnalytics * InstallerAnalytics,IInstallActionStatistics * InInstallerActionStatistics,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500462)

<a id="sym-1500455"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::~FInstallChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 19 · prototype

```
BuildPatchServices::FInstallChunkSourceStatistics::~FInstallChunkSourceStatistics()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500463)

<a id="sym-1500456"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::OnLoadStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 22 · prototype

```
void BuildPatchServices::FInstallChunkSourceStatistics::OnLoadStarted(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500464)

Комментарий исходника

```
IInstallChunkSourceStat interface begin.
```

<a id="sym-1500457"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::OnLoadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 23 · prototype

```
void BuildPatchServices::FInstallChunkSourceStatistics::OnLoadComplete(const FGuid & ChunkId,const ELoadResult & Result,const ISpeedRecorder::FRecord & Record)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500465)

<a id="sym-1500458"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::GetBytesRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 27 · prototype

```
uint64 BuildPatchServices::FInstallChunkSourceStatistics::GetBytesRead() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500466)

Комментарий исходника

```
IInstallChunkSourceStatistics interface begin.
```

<a id="sym-1500459"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::GetNumSuccessfulChunkRecycles

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 28 · prototype

```
int32 BuildPatchServices::FInstallChunkSourceStatistics::GetNumSuccessfulChunkRecycles() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500467)

<a id="sym-1500460"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::GetNumFailedChunkRecycles

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 29 · prototype

```
int32 BuildPatchServices::FInstallChunkSourceStatistics::GetNumFailedChunkRecycles() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500468)

<a id="sym-1500461"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 30 · prototype

```
bool BuildPatchServices::FInstallChunkSourceStatistics::IsCurrentlyReading() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500469)

<a id="sym-1500462"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::FInstallChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 45 · function

```
BuildPatchServices::FInstallChunkSourceStatistics::FInstallChunkSourceStatistics(ISpeedRecorder * InSpeedRecorder,IInstallerAnalytics * InInstallerAnalytics,IInstallActionStatistics * InInstallerActionStatistics,IFileOperationTracker * InFileOperationTracker)
```

AST · строки 45–56

```
46 Инициализирует — : SpeedRecorder(InSpeedRecorder) , InstallerAnalytics(InInstallerAnalytics) , InstallerActionStatistics(InInstallerActionStatistics) , FileOperationTracker(InFileOperationTracker) , NumSuccessfulLoads(0) , NumFailedLoads(0) , TotalBytesRead(0) , bIsReading(false) , LastReadCycles(0)
55 Пустое тело функции.
```

<a id="sym-1500463"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::~FInstallChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 58 · function

```
BuildPatchServices::FInstallChunkSourceStatistics::~FInstallChunkSourceStatistics()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1500464"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::OnLoadStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 62 · function

```
void BuildPatchServices::FInstallChunkSourceStatistics::OnLoadStarted(const FGuid & ChunkId)
```

AST · строки 62–66

```
64 Записывает в bIsReading значение true
65 Вызывает FileOperationTracker->OnDataStateUpdate(ChunkId, EFileOperationState::RetrievingLocalInstallData)
```

<a id="sym-1500465"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::OnLoadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 68 · function

```
void BuildPatchServices::FInstallChunkSourceStatistics::OnLoadComplete(const FGuid & ChunkId,const ELoadResult & Result,const ISpeedRecorder::FRecord & Record)
```

AST · строки 68–85

```
70 Если (Result == ELoadResult::Success)
72   Вызывает NumSuccessfulLoads.Increment()
74 Иначе
76   Вызывает FileOperationTracker->OnDataStateUpdate(ChunkId, EFileOperationState::PendingRemoteCloudData)
77   Вызывает InstallerAnalytics->RecordChunkCacheError(ChunkId, TEXT(""), FPlatformMisc::GetLastError(), TEXT("InstallChunkSourceLoad"), ToString(Result))
78   Вызывает InstallerActionStatistics->OnChunkRecycleFailure(ChunkId)
79   Вызывает NumFailedLoads.Increment()
81 Вызывает SpeedRecorder->AddRecord(Record)
82 Вызывает TotalBytesRead.Add(Record.Size)
83 Записывает в bIsReading значение false
84 Записывает в LastReadCycles значение Record.CyclesEnd
```

<a id="sym-1500466"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::GetBytesRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 87 · function

```
uint64 BuildPatchServices::FInstallChunkSourceStatistics::GetBytesRead() const
```

Возвращает результат TotalBytesRead.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает TotalBytesRead.GetValue()
```

<a id="sym-1500467"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::GetNumSuccessfulChunkRecycles

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 92 · function

```
int32 BuildPatchServices::FInstallChunkSourceStatistics::GetNumSuccessfulChunkRecycles() const
```

Возвращает результат NumSuccessfulLoads.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает NumSuccessfulLoads.GetValue()
```

<a id="sym-1500468"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::GetNumFailedChunkRecycles

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 97 · function

```
int32 BuildPatchServices::FInstallChunkSourceStatistics::GetNumFailedChunkRecycles() const
```

Возвращает результат NumFailedLoads.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает NumFailedLoads.GetValue()
```

<a id="sym-1500469"></a>

## BuildPatchServices::FInstallChunkSourceStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 102 · function

```
bool BuildPatchServices::FInstallChunkSourceStatistics::IsCurrentlyReading() const
```

AST · строки 102–106

```
104 Объявляет — const int64 CyclesSinceRead = FStatsCollector::GetCycles() - LastReadCycles.GetValue();
105 Возвращает bIsReading || FStatsCollector::CyclesToSeconds(CyclesSinceRead) < 0.05
```

<a id="sym-1500470"></a>

## BuildPatchServices::FInstallChunkSourceStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.cpp, строка 108 · function

```
IInstallChunkSourceStatistics * BuildPatchServices::FInstallChunkSourceStatisticsFactory::Create(ISpeedRecorder * SpeedRecorder,IInstallerAnalytics * InstallerAnalytics,IInstallActionStatistics * InInstallerActionStatistics,IFileOperationTracker * FileOperationTracker)
```

AST · строки 108–114

```
110 Вызывает check(SpeedRecorder != nullptr)
111 Вызывает check(InstallerAnalytics != nullptr)
112 Вызывает check(FileOperationTracker != nullptr)
113 Возвращает new FInstallChunkSourceStatistics(SpeedRecorder, InstallerAnalytics, InInstallerActionStatistics, FileOperationTracker)
```

<a id="sym-1500471"></a>

## BuildPatchServices::IInstallChunkSourceStatistics::GetBytesRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.h, строка 23 · prototype

```
uint64 BuildPatchServices::IInstallChunkSourceStatistics::GetBytesRead() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500472"></a>

## BuildPatchServices::IInstallChunkSourceStatistics::GetNumSuccessfulChunkRecycles

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.h, строка 28 · prototype

```
int32 BuildPatchServices::IInstallChunkSourceStatistics::GetNumSuccessfulChunkRecycles() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500473"></a>

## BuildPatchServices::IInstallChunkSourceStatistics::GetNumFailedChunkRecycles

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.h, строка 33 · prototype

```
int32 BuildPatchServices::IInstallChunkSourceStatistics::GetNumFailedChunkRecycles() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500474"></a>

## BuildPatchServices::IInstallChunkSourceStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.h, строка 38 · prototype

```
bool BuildPatchServices::IInstallChunkSourceStatistics::IsCurrentlyReading() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500475"></a>

## BuildPatchServices::FInstallChunkSourceStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/InstallChunkSourceStatistics.h, строка 54 · prototype

```
IInstallChunkSourceStatistics * BuildPatchServices::FInstallChunkSourceStatisticsFactory::Create(ISpeedRecorder * SpeedRecorder,IInstallerAnalytics * InstallerAnalytics,IInstallActionStatistics * InInstallerActionStatistics,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500470)

Комментарий исходника

```
Creates the install chunk source's dependency interface and exposes additional information.
@param SpeedRecorder         The speed recorder instance that we send activity records to.
@param InstallerAnalytics    The analytics implementation for reporting the cloud source events.
@param FileOperationTracker  The file operation tracker which will be used to update data states.
@return the new IInstallChunkSourceStatistics instance created.
```

<a id="sym-1500476"></a>

## BuildPatchServices::FMeanUseTracker::FMeanUseTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 16 · prototype

```
BuildPatchServices::FMeanUseTracker::FMeanUseTracker()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500483)

<a id="sym-1500477"></a>

## BuildPatchServices::FMeanUseTracker::Increment

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 18 · prototype

```
void BuildPatchServices::FMeanUseTracker::Increment()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500484)

<a id="sym-1500478"></a>

## BuildPatchServices::FMeanUseTracker::Decrement

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 19 · prototype

```
void BuildPatchServices::FMeanUseTracker::Decrement()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500485)

<a id="sym-1500479"></a>

## BuildPatchServices::FMeanUseTracker::CountSame

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 20 · prototype

```
void BuildPatchServices::FMeanUseTracker::CountSame()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500486)

<a id="sym-1500480"></a>

## BuildPatchServices::FMeanUseTracker::GetMean

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 21 · prototype

```
float BuildPatchServices::FMeanUseTracker::GetMean() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500487)

<a id="sym-1500481"></a>

## BuildPatchServices::FMeanUseTracker::GetPeak

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 22 · prototype

```
int32 BuildPatchServices::FMeanUseTracker::GetPeak() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500488)

<a id="sym-1500482"></a>

## BuildPatchServices::FMeanUseTracker::GetCurrent

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 23 · prototype

```
int32 BuildPatchServices::FMeanUseTracker::GetCurrent() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500489)

<a id="sym-1500483"></a>

## BuildPatchServices::FMeanUseTracker::FMeanUseTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 32 · function

```
BuildPatchServices::FMeanUseTracker::FMeanUseTracker()
```

AST · строки 32–38

```
33 Инициализирует — : UsesCount(0) , SumCurrentUses(0) , CurrentUse(0) , PeakUse(0)
37 Пустое тело функции.
```

<a id="sym-1500484"></a>

## BuildPatchServices::FMeanUseTracker::Increment

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 40 · function

```
void BuildPatchServices::FMeanUseTracker::Increment()
```

AST · строки 40–46

```
42 Объявляет — int32 NewValue = CurrentUse.Increment();
43 Вызывает SumCurrentUses.Add(NewValue)
44 Вызывает UsesCount.Increment()
45 Вызывает AsyncHelpers::LockFreePeak(&PeakUse, NewValue)
```

<a id="sym-1500485"></a>

## BuildPatchServices::FMeanUseTracker::Decrement

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 48 · function

```
void BuildPatchServices::FMeanUseTracker::Decrement()
```

AST · строки 48–53

```
50 Объявляет — int32 NewValue = CurrentUse.Decrement();
51 Вызывает SumCurrentUses.Add(NewValue)
52 Вызывает UsesCount.Increment()
```

<a id="sym-1500486"></a>

## BuildPatchServices::FMeanUseTracker::CountSame

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 55 · function

```
void BuildPatchServices::FMeanUseTracker::CountSame()
```

AST · строки 55–59

```
57 Вызывает SumCurrentUses.Add(CurrentUse.GetValue())
58 Вызывает UsesCount.Increment()
```

<a id="sym-1500487"></a>

## BuildPatchServices::FMeanUseTracker::GetMean

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 61 · function

```
float BuildPatchServices::FMeanUseTracker::GetMean() const
```

AST · строки 61–66

```
63 Объявляет — const double SumCurrentUsesFloat = SumCurrentUses.GetValue();
64 Объявляет — const double UseChangeCountFloat = UsesCount.GetValue();
65 Возвращает UseChangeCountFloat > 0.f ? SumCurrentUsesFloat / UseChangeCountFloat : 0.f
```

<a id="sym-1500488"></a>

## BuildPatchServices::FMeanUseTracker::GetPeak

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 68 · function

```
int32 BuildPatchServices::FMeanUseTracker::GetPeak() const
```

AST · строки 68–71

```
70 Возвращает PeakUse
```

<a id="sym-1500489"></a>

## BuildPatchServices::FMeanUseTracker::GetCurrent

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 73 · function

```
int32 BuildPatchServices::FMeanUseTracker::GetCurrent() const
```

Возвращает результат CurrentUse.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает CurrentUse.GetValue()
```

<a id="sym-1500490"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::FMemoryChunkStoreStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 82 · prototype

```
BuildPatchServices::FMemoryChunkStoreStatistics::FMemoryChunkStoreStatistics(IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500507)

<a id="sym-1500491"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::~FMemoryChunkStoreStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 83 · prototype

```
BuildPatchServices::FMemoryChunkStoreStatistics::~FMemoryChunkStoreStatistics()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500508)

<a id="sym-1500492"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkStored

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 86 · prototype

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkStored(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500509)

Комментарий исходника

```
IMemoryChunkStoreStat interface begin.
```

<a id="sym-1500493"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkReleased

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 87 · prototype

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkReleased(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500510)

<a id="sym-1500494"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkBooted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 88 · prototype

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkBooted(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500511)

<a id="sym-1500495"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnStoreUseUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 89 · prototype

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnStoreUseUpdated(int32 ChunkCount)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500512)

<a id="sym-1500496"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnStoreSizeUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 90 · prototype

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnStoreSizeUpdated(int32 Size)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500513)

<a id="sym-1500497"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreUse

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 94 · prototype

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreUse() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500514)

Комментарий исходника

```
IMemoryChunkStoreStatistics interface begin.
```

<a id="sym-1500498"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreRetained

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 95 · prototype

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreRetained() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500515)

<a id="sym-1500499"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetNumBooted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 96 · prototype

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetNumBooted() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500516)

<a id="sym-1500500"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 97 · prototype

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreSize() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500517)

<a id="sym-1500501"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetAverageStoreUse

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 98 · prototype

```
float BuildPatchServices::FMemoryChunkStoreStatistics::GetAverageStoreUse() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500518)

<a id="sym-1500502"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetPeakStoreUse

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 99 · prototype

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetPeakStoreUse() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500519)

<a id="sym-1500503"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetAverageStoreRetained

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 100 · prototype

```
float BuildPatchServices::FMemoryChunkStoreStatistics::GetAverageStoreRetained() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500520)

<a id="sym-1500504"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetPeakStoreRetained

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 101 · prototype

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetPeakStoreRetained() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500521)

<a id="sym-1500505"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::SetMultipleReferencedChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 102 · prototype

```
void BuildPatchServices::FMemoryChunkStoreStatistics::SetMultipleReferencedChunk(TSet<FGuid> MultipleReferencedChunks)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500522)

<a id="sym-1500506"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::IsMultipleReferenced

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 106 · prototype

```
bool BuildPatchServices::FMemoryChunkStoreStatistics::IsMultipleReferenced(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500523)

<a id="sym-1500507"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::FMemoryChunkStoreStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 118 · function

```
BuildPatchServices::FMemoryChunkStoreStatistics::FMemoryChunkStoreStatistics(IFileOperationTracker * InFileOperationTracker)
```

AST · строки 118–121

```
119 Инициализирует — : FileOperationTracker(InFileOperationTracker)
120 Пустое тело функции.
```

<a id="sym-1500508"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::~FMemoryChunkStoreStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 123 · function

```
BuildPatchServices::FMemoryChunkStoreStatistics::~FMemoryChunkStoreStatistics()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-1500509"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkStored

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 127 · function

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkStored(const FGuid & ChunkId)
```

AST · строки 127–139

```
129 Вызывает StoreUseTracker.Increment()
130 Вызывает FileOperationTracker->OnDataStateUpdate(ChunkId, EFileOperationState::DataInMemoryStore)
131 Если (IsMultipleReferenced(ChunkId))
133   Вызывает StoreRetainTracker.Increment()
135 Иначе
137   Вызывает StoreRetainTracker.CountSame()
```

<a id="sym-1500510"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkReleased

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 141 · function

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkReleased(const FGuid & ChunkId)
```

AST · строки 141–152

```
143 Вызывает StoreUseTracker.Decrement()
144 Если (IsMultipleReferenced(ChunkId))
146   Вызывает StoreRetainTracker.Decrement()
148 Иначе
150   Вызывает StoreRetainTracker.CountSame()
```

<a id="sym-1500511"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkBooted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 154 · function

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnChunkBooted(const FGuid & ChunkId)
```

AST · строки 154–159

```
156 Вызывает NumChunksBooted.Increment()
158 Вызывает OnChunkReleased(ChunkId)
```

<a id="sym-1500512"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnStoreUseUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 161 · function

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnStoreUseUpdated(int32 ChunkCount)
```

AST · строки 161–163

```
162 Пустое тело функции.
```

<a id="sym-1500513"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::OnStoreSizeUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 165 · function

```
void BuildPatchServices::FMemoryChunkStoreStatistics::OnStoreSizeUpdated(int32 Size)
```

Передаёт управление StoreSize.Set с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает StoreSize.Set(Size)
```

<a id="sym-1500514"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreUse

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 170 · function

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreUse() const
```

Возвращает результат StoreUseTracker.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает StoreUseTracker.GetCurrent()
```

<a id="sym-1500515"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreRetained

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 175 · function

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreRetained() const
```

Возвращает результат StoreRetainTracker.GetCurrent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает StoreRetainTracker.GetCurrent()
```

<a id="sym-1500516"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetNumBooted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 180 · function

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetNumBooted() const
```

Возвращает результат NumChunksBooted.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает NumChunksBooted.GetValue()
```

<a id="sym-1500517"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 185 · function

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetStoreSize() const
```

Возвращает результат StoreSize.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает StoreSize.GetValue()
```

<a id="sym-1500518"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetAverageStoreUse

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 190 · function

```
float BuildPatchServices::FMemoryChunkStoreStatistics::GetAverageStoreUse() const
```

Возвращает результат StoreUseTracker.GetMean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает StoreUseTracker.GetMean()
```

<a id="sym-1500519"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetPeakStoreUse

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 195 · function

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetPeakStoreUse() const
```

Возвращает результат StoreUseTracker.GetPeak без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает StoreUseTracker.GetPeak()
```

<a id="sym-1500520"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetAverageStoreRetained

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 200 · function

```
float BuildPatchServices::FMemoryChunkStoreStatistics::GetAverageStoreRetained() const
```

Возвращает результат StoreRetainTracker.GetMean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает StoreRetainTracker.GetMean()
```

<a id="sym-1500521"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::GetPeakStoreRetained

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 205 · function

```
int32 BuildPatchServices::FMemoryChunkStoreStatistics::GetPeakStoreRetained() const
```

Возвращает результат StoreRetainTracker.GetPeak без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает StoreRetainTracker.GetPeak()
```

<a id="sym-1500522"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::SetMultipleReferencedChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 210 · function

```
void BuildPatchServices::FMemoryChunkStoreStatistics::SetMultipleReferencedChunk(TSet<FGuid> InMultipleReferencedChunks)
```

AST · строки 210–214

```
212 Объявляет — FScopeLock ScopeLock(&MultipleReferencedChunksCS);
213 Записывает в MultipleReferencedChunks значение MoveTemp(InMultipleReferencedChunks)
```

<a id="sym-1500523"></a>

## BuildPatchServices::FMemoryChunkStoreStatistics::IsMultipleReferenced

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 216 · function

```
bool BuildPatchServices::FMemoryChunkStoreStatistics::IsMultipleReferenced(const FGuid & ChunkId)
```

AST · строки 216–220

```
218 Объявляет — FScopeLock ScopeLock(&MultipleReferencedChunksCS);
219 Возвращает MultipleReferencedChunks.Contains(ChunkId)
```

<a id="sym-1500524"></a>

## BuildPatchServices::FMemoryChunkStoreStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.cpp, строка 222 · function

```
IMemoryChunkStoreStatistics * BuildPatchServices::FMemoryChunkStoreStatisticsFactory::Create(IFileOperationTracker * FileOperationTracker)
```

AST · строки 222–226

```
224 Вызывает check(FileOperationTracker != nullptr)
225 Возвращает new FMemoryChunkStoreStatistics(FileOperationTracker)
```

<a id="sym-1500525"></a>

## BuildPatchServices::IMemoryChunkStoreStatistics::GetStoreUse

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 21 · prototype

```
int32 BuildPatchServices::IMemoryChunkStoreStatistics::GetStoreUse() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500526"></a>

## BuildPatchServices::IMemoryChunkStoreStatistics::GetStoreRetained

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 26 · prototype

```
int32 BuildPatchServices::IMemoryChunkStoreStatistics::GetStoreRetained() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500527"></a>

## BuildPatchServices::IMemoryChunkStoreStatistics::GetNumBooted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 31 · prototype

```
int32 BuildPatchServices::IMemoryChunkStoreStatistics::GetNumBooted() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500528"></a>

## BuildPatchServices::IMemoryChunkStoreStatistics::GetStoreSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 36 · prototype

```
int32 BuildPatchServices::IMemoryChunkStoreStatistics::GetStoreSize() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500529"></a>

## BuildPatchServices::IMemoryChunkStoreStatistics::GetAverageStoreUse

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 41 · prototype

```
float BuildPatchServices::IMemoryChunkStoreStatistics::GetAverageStoreUse() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500530"></a>

## BuildPatchServices::IMemoryChunkStoreStatistics::GetPeakStoreUse

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 46 · prototype

```
int32 BuildPatchServices::IMemoryChunkStoreStatistics::GetPeakStoreUse() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500531"></a>

## BuildPatchServices::IMemoryChunkStoreStatistics::GetAverageStoreRetained

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 51 · prototype

```
float BuildPatchServices::IMemoryChunkStoreStatistics::GetAverageStoreRetained() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500532"></a>

## BuildPatchServices::IMemoryChunkStoreStatistics::GetPeakStoreRetained

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 56 · prototype

```
int32 BuildPatchServices::IMemoryChunkStoreStatistics::GetPeakStoreRetained() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500533"></a>

## BuildPatchServices::IMemoryChunkStoreStatistics::SetMultipleReferencedChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 62 · prototype

```
void BuildPatchServices::IMemoryChunkStoreStatistics::SetMultipleReferencedChunk(TSet<FGuid> MultipleReferencedChunks)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500534"></a>

## BuildPatchServices::FMemoryChunkStoreStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/MemoryChunkStoreStatistics.h, строка 76 · prototype

```
IMemoryChunkStoreStatistics * BuildPatchServices::FMemoryChunkStoreStatisticsFactory::Create(IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500524)

Комментарий исходника

```
Creates a statistics interface for getting access to store usage stats, and also forwards information to update the file operation tracker.
@param FileOperationTracker          The file operation tracker which will be used to update data states.
@return the new IMemoryChunkStoreStatistics instance created.
```

<a id="sym-1500535"></a>

## VerifierStatisticsHelpers::TryConvert

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 16 · function

```
bool VerifierStatisticsHelpers::TryConvert(BuildPatchServices::EVerifyResult InResult,BuildPatchServices::EVerifyError & OutError)
```

AST · строки 16–28

```
18 Объявляет — using namespace BuildPatchServices;
19 Выбор ветви — switch (InResult)
21   Ветка EVerifyResult::FileMissing
21     Записывает в OutError значение EVerifyError::FileMissing
21     Возвращает true
22   Ветка EVerifyResult::OpenFileFailed
22     Записывает в OutError значение EVerifyError::OpenFileFailed
22     Возвращает true
23   Ветка EVerifyResult::HashCheckFailed
23     Записывает в OutError значение EVerifyError::HashCheckFailed
23     Возвращает true
24   Ветка EVerifyResult::FileSizeFailed
24     Записывает в OutError значение EVerifyError::FileSizeFailed
24     Возвращает true
27 Возвращает false
```

<a id="sym-1500536"></a>

## BuildPatchServices::FVerifierStatistics::FVerifierStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 37 · prototype

```
BuildPatchServices::FVerifierStatistics::FVerifierStatistics(ISpeedRecorder * SpeedRecorder,FBuildPatchProgress * BuildProgress,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500549)

<a id="sym-1500537"></a>

## BuildPatchServices::FVerifierStatistics::~FVerifierStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 38 · prototype

```
BuildPatchServices::FVerifierStatistics::~FVerifierStatistics()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500550)

<a id="sym-1500538"></a>

## BuildPatchServices::FVerifierStatistics::OnFileStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 41 · prototype

```
void BuildPatchServices::FVerifierStatistics::OnFileStarted(const FString & Filename,int64 FileSize)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500551)

Комментарий исходника

```
IVerifierStat interface start.
```

<a id="sym-1500539"></a>

## BuildPatchServices::FVerifierStatistics::OnFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 42 · prototype

```
void BuildPatchServices::FVerifierStatistics::OnFileProgress(const FString & Filename,int64 TotalBytes)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500552)

<a id="sym-1500540"></a>

## BuildPatchServices::FVerifierStatistics::OnFileCompleted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 43 · prototype

```
void BuildPatchServices::FVerifierStatistics::OnFileCompleted(const FString & Filename,EVerifyResult VerifyResult)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500553)

<a id="sym-1500541"></a>

## BuildPatchServices::FVerifierStatistics::OnFileRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 44 · prototype

```
void BuildPatchServices::FVerifierStatistics::OnFileRead(const ISpeedRecorder::FRecord & Record)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500554)

<a id="sym-1500542"></a>

## BuildPatchServices::FVerifierStatistics::OnProcessedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 45 · prototype

```
void BuildPatchServices::FVerifierStatistics::OnProcessedDataUpdated(int64 TotalBytes)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500555)

<a id="sym-1500543"></a>

## BuildPatchServices::FVerifierStatistics::OnTotalRequiredUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 46 · prototype

```
void BuildPatchServices::FVerifierStatistics::OnTotalRequiredUpdated(int64 TotalBytes)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500556)

<a id="sym-1500544"></a>

## BuildPatchServices::FVerifierStatistics::GetBytesVerified

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 50 · prototype

```
uint64 BuildPatchServices::FVerifierStatistics::GetBytesVerified() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500557)

Комментарий исходника

```
IVerifierStatistics interface start.
```

<a id="sym-1500545"></a>

## BuildPatchServices::FVerifierStatistics::GetNumSuccessfulFilesVerified

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 51 · prototype

```
int32 BuildPatchServices::FVerifierStatistics::GetNumSuccessfulFilesVerified() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500558)

<a id="sym-1500546"></a>

## BuildPatchServices::FVerifierStatistics::GetNumFailedFilesVerified

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 52 · prototype

```
int32 BuildPatchServices::FVerifierStatistics::GetNumFailedFilesVerified() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500559)

<a id="sym-1500547"></a>

## BuildPatchServices::FVerifierStatistics::GetVerifyErrorCounts

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 53 · prototype

```
TMap<EVerifyError,int32> BuildPatchServices::FVerifierStatistics::GetVerifyErrorCounts() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500560)

<a id="sym-1500548"></a>

## BuildPatchServices::FVerifierStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 54 · prototype

```
bool BuildPatchServices::FVerifierStatistics::IsCurrentlyReading() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500561)

<a id="sym-1500549"></a>

## BuildPatchServices::FVerifierStatistics::FVerifierStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 72 · function

```
BuildPatchServices::FVerifierStatistics::FVerifierStatistics(ISpeedRecorder * InSpeedRecorder,FBuildPatchProgress * InBuildProgress,IFileOperationTracker * InFileOperationTracker)
```

AST · строки 72–89

```
73 Инициализирует — : SpeedRecorder(InSpeedRecorder) , BuildProgress(InBuildProgress) , FileOperationTracker(InFileOperationTracker) , TotalBytesProcessed(0) , TotalBytesRequired(0) , TotalBytesRead(0) , NumSuccessfulFilesVerified(0) , NumFailedFilesVerified(0) , bIsReading(false) , LastReadCycles(0) , LastByteRangeStateUpdate(0)
85 Перебор — for (EVerifyError Error : TEnumRange<EVerifyError>())
87   Вызывает NumFileVerifyErrors.Add(Error, 0)
```

<a id="sym-1500550"></a>

## BuildPatchServices::FVerifierStatistics::~FVerifierStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 91 · function

```
BuildPatchServices::FVerifierStatistics::~FVerifierStatistics()
```

AST · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-1500551"></a>

## BuildPatchServices::FVerifierStatistics::OnFileStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 95 · function

```
void BuildPatchServices::FVerifierStatistics::OnFileStarted(const FString & Filename,int64 FileSize)
```

AST · строки 95–100

```
97 Записывает в bIsReading значение true
98 Записывает в LastByteRangeStateUpdate значение 0
99 Вызывает FileOperationTracker->OnFileByteRangeStateUpdate(Filename, FByteRange(LastByteRangeStateUpdate, LastByteRangeStateUpdate), EFileOperationState::Verifying)
```

<a id="sym-1500552"></a>

## BuildPatchServices::FVerifierStatistics::OnFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 102 · function

```
void BuildPatchServices::FVerifierStatistics::OnFileProgress(const FString & Filename,int64 TotalBytes)
```

AST · строки 102–106

```
104 Вызывает FileOperationTracker->OnFileByteRangeStateUpdate(Filename, FByteRange(LastByteRangeStateUpdate, TotalBytes), EFileOperationState::Verifying)
105 Записывает в LastByteRangeStateUpdate значение TotalBytes
```

<a id="sym-1500553"></a>

## BuildPatchServices::FVerifierStatistics::OnFileCompleted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 108 · function

```
void BuildPatchServices::FVerifierStatistics::OnFileCompleted(const FString & Filename,EVerifyResult VerifyResult)
```

AST · строки 108–127

```
110 Объявляет — const bool bSuccess = VerifyResult == EVerifyResult::Success;
111 Если (bSuccess)
113   Операция — NumSuccessfulFilesVerified++
115 Иначе
117   Объявляет — EVerifyError Error;
118   Если (VerifierStatisticsHelpers::TryConvert(VerifyResult, Error))
120     Операция — NumFailedFilesVerified++
121     Вызывает NumFileVerifyErrors[Error].Increment()
124 Вызывает FileOperationTracker->OnFileStateUpdate(Filename, bSuccess ? EFileOperationState::VerifiedSuccess : EFileOperationState::VerifiedFail)
125 Записывает в bIsReading значение false
126 Записывает в LastReadCycles значение FStatsCollector::GetCycles()
```

<a id="sym-1500554"></a>

## BuildPatchServices::FVerifierStatistics::OnFileRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 129 · function

```
void BuildPatchServices::FVerifierStatistics::OnFileRead(const ISpeedRecorder::FRecord & Record)
```

AST · строки 129–133

```
131 Вызывает SpeedRecorder->AddRecord(Record)
132 Вызывает TotalBytesRead.fetch_add(Record.Size)
```

<a id="sym-1500555"></a>

## BuildPatchServices::FVerifierStatistics::OnProcessedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 135 · function

```
void BuildPatchServices::FVerifierStatistics::OnProcessedDataUpdated(int64 TotalBytes)
```

AST · строки 135–143

```
137 Вызывает TotalBytesProcessed.store(TotalBytes)
138 Объявляет — int64 Required = TotalBytesRequired.load();
139 Если (Required > 0)
141   Вызывает BuildProgress->SetStateProgress(EBuildPatchState::BuildVerification, (double)TotalBytes / (double)Required)
```

<a id="sym-1500556"></a>

## BuildPatchServices::FVerifierStatistics::OnTotalRequiredUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 145 · function

```
void BuildPatchServices::FVerifierStatistics::OnTotalRequiredUpdated(int64 TotalBytes)
```

AST · строки 145–153

```
147 Вызывает TotalBytesRequired.store(TotalBytes)
148 Объявляет — int64 Processed = TotalBytesProcessed.load();
149 Если (TotalBytes > 0)
151   Вызывает BuildProgress->SetStateProgress(EBuildPatchState::BuildVerification, (double)Processed / (double)TotalBytes)
```

<a id="sym-1500557"></a>

## BuildPatchServices::FVerifierStatistics::GetBytesVerified

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 155 · function

```
uint64 BuildPatchServices::FVerifierStatistics::GetBytesVerified() const
```

Возвращает результат TotalBytesRead.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает TotalBytesRead.load()
```

<a id="sym-1500558"></a>

## BuildPatchServices::FVerifierStatistics::GetNumSuccessfulFilesVerified

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 160 · function

```
int32 BuildPatchServices::FVerifierStatistics::GetNumSuccessfulFilesVerified() const
```

Возвращает результат NumSuccessfulFilesVerified.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает NumSuccessfulFilesVerified.load()
```

<a id="sym-1500559"></a>

## BuildPatchServices::FVerifierStatistics::GetNumFailedFilesVerified

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 165 · function

```
int32 BuildPatchServices::FVerifierStatistics::GetNumFailedFilesVerified() const
```

Возвращает результат NumFailedFilesVerified.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает NumFailedFilesVerified.load()
```

<a id="sym-1500560"></a>

## BuildPatchServices::FVerifierStatistics::GetVerifyErrorCounts

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 170 · function

```
TMap<EVerifyError,int32> BuildPatchServices::FVerifierStatistics::GetVerifyErrorCounts() const
```

AST · строки 170–181

```
172 Объявляет — TMap<EVerifyError, int32> ErrorResults;
173 Перебор — for (const TPair<EVerifyError, FThreadSafeInt64>& ResultPair : NumFileVerifyErrors)
175   Если (ResultPair.Value.GetValue() > 0)
177     Вызывает ErrorResults.Add(ResultPair.Key, ResultPair.Value.GetValue())
180 Возвращает ErrorResults
```

<a id="sym-1500561"></a>

## BuildPatchServices::FVerifierStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 183 · function

```
bool BuildPatchServices::FVerifierStatistics::IsCurrentlyReading() const
```

AST · строки 183–187

```
185 Объявляет — const int64 CyclesSinceRead = FStatsCollector::GetCycles() - LastReadCycles.load();
186 Возвращает bIsReading || FStatsCollector::CyclesToSeconds(CyclesSinceRead) < 0.05
```

<a id="sym-1500562"></a>

## BuildPatchServices::FVerifierStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.cpp, строка 189 · function

```
IVerifierStatistics * BuildPatchServices::FVerifierStatisticsFactory::Create(ISpeedRecorder * SpeedRecorder,FBuildPatchProgress * BuildProgress,IFileOperationTracker * FileOperationTracker)
```

AST · строки 189–195

```
191 Вызывает check(SpeedRecorder != nullptr)
192 Вызывает check(BuildProgress != nullptr)
193 Вызывает check(FileOperationTracker != nullptr)
194 Возвращает new FVerifierStatistics(SpeedRecorder, BuildProgress, FileOperationTracker)
```

<a id="sym-1500563"></a>

## BuildPatchServices::IVerifierStatistics::GetBytesVerified

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.h, строка 23 · prototype

```
uint64 BuildPatchServices::IVerifierStatistics::GetBytesVerified() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500564"></a>

## BuildPatchServices::IVerifierStatistics::GetNumSuccessfulFilesVerified

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.h, строка 28 · prototype

```
int32 BuildPatchServices::IVerifierStatistics::GetNumSuccessfulFilesVerified() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500565"></a>

## BuildPatchServices::IVerifierStatistics::GetNumFailedFilesVerified

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.h, строка 33 · prototype

```
int32 BuildPatchServices::IVerifierStatistics::GetNumFailedFilesVerified() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500566"></a>

## BuildPatchServices::IVerifierStatistics::GetVerifyErrorCounts

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.h, строка 38 · prototype

```
TMap<EVerifyError,int32> BuildPatchServices::IVerifierStatistics::GetVerifyErrorCounts() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500567"></a>

## BuildPatchServices::IVerifierStatistics::IsCurrentlyReading

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.h, строка 43 · prototype

```
bool BuildPatchServices::IVerifierStatistics::IsCurrentlyReading() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500568"></a>

## BuildPatchServices::FVerifierStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Statistics/VerifierStatistics.h, строка 59 · prototype

```
IVerifierStatistics * BuildPatchServices::FVerifierStatisticsFactory::Create(ISpeedRecorder * SpeedRecorder,FBuildPatchProgress * BuildProgress,IFileOperationTracker * FileOperationTracker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500562)

Комментарий исходника

```
Creates the verifier's dependency interface and exposes additional information.
@param SpeedRecorder         The speed recorder instance that we send activity records to.
@param BuildProgress         The legacy progress implementation to bridge the system stats to.
@param FileOperationTracker  The file operation tracker which will be used to update data states.
@return the new IVerifierStatistics instance created.
```

<a id="sym-1500569"></a>

## DECLARE_LOG_CATEGORY_CLASS

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.cpp, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogUriProvider,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-1500570"></a>

## UriProvider::UriProvider

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.cpp, строка 19 · function

```
UriProvider::UriProvider(TArray<FString> InCloudDirectories,IMessagePump * InMessagePump)
```

AST · строки 19–23

```
20 Инициализирует — : CloudDirectories(MoveTemp(InCloudDirectories)) , MessagePump(InMessagePump)
22 Пустое тело функции.
```

<a id="sym-1500571"></a>

## UriProvider::RequestUri

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.cpp, строка 25 · function

```
void UriProvider::RequestUri(const FString & DeltaId,const FString & BuildId,FUriProviderCompleteDelegate & OnCompleteDelegate)
```

AST · строки 25–83

```
27 Если (bRequestInProgress)
29   Вызывает OnCompleteDelegate.ExecuteIfBound(false, FString(), true)
30   Завершает вызов без значения
34 Если (ReceivedUris.ExpiratedUri.Num() > 0)
36   Записывает в EndpointIndex значение (EndpointIndex + 1) % ReceivedUris.ExpiratedUri.Num()
37   Объявляет — const FExpiratedUriResponse& CurrentEndpoint = ReceivedUris.ExpiratedUri[EndpointIndex];
38   Если (!CurrentEndpoint.SignatureExpiration.IsEmpty())
40     Если (!IsDeltaUriExpired(CurrentEndpoint.SignatureExpiration))
42       Вызывает OnCompleteDelegate.ExecuteIfBound(true, CurrentEndpoint.Uri, true)
43       Завершает вызов без значения
45     Иначе
47       Вызывает UE_LOGF(LogUriProvider, Warning, "Delta file URI signature was expired or missed")
54 Объявляет — FDeltaUriRequest DeltaUriRequest;
55 Записывает в DeltaUriRequest.DeltaPath значение DeltaId
56 Записывает в DeltaUriRequest.UniqueBuildId значение BuildId
57 Записывает в DeltaUriRequest.CloudDirectory значение CloudDirectories[CloudDirectoryIndex]
58 Записывает в CloudDirectoryIndex значение (CloudDirectoryIndex + 1) % CloudDirectories.Num()
59 Записывает в EndpointIndex значение 0
61 Вызывает MessagePump->SendRequest(DeltaUriRequest, [WeakThisPtr = TWeakPtr<UriProvider, ESPMode::ThreadSafe>(SharedThis(this)), OnCompleteDelegate = MoveTemp(OnCompleteDelegate)](FExpiratedUrisResponse InReceivedUris) { if (TSharedPtr<UriProvider, ESPMode::ThreadSafe> PinnedSharedPtr = WeakThisPtr.Pin()) { PinnedSharedPtr->bRequestInProgress = false; PinnedSharedPtr->ReceivedUris = MoveTemp(InReceivedUris); FString Uri; if (PinnedSharedPtr->ReceivedUris.ExpiratedUri.Num() > 0) { Uri = PinnedSharedPtr->ReceivedUris.ExpiratedUri[0].Uri; } OnCompleteDelegate.ExecuteIfBound(!Uri.IsEmpty(), MoveTemp(Uri), PinnedSharedPtr->ReceivedUris.bNeedRetry); } else { UE_LOGF(LogUriProvider, Warning, "Skip Delta Uri response, UriProvider already destroyed."); } })
82 Записывает в bRequestInProgress значение true
```

<a id="sym-1500572"></a>

## UriProvider::RequestUri::__anon76792db20102

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.cpp, строка 62 · function

```
UriProvider::RequestUri::__anon76792db20102(FExpiratedUrisResponse InReceivedUris)
```

Лямбда AST · строки 62–80

```
61 Захват лямбды — [WeakThisPtr = TWeakPtr<UriProvider, ESPMode::ThreadSafe>(SharedThis(this)), OnCompleteDelegate = MoveTemp(OnCompleteDelegate)]
63 Если (TSharedPtr<UriProvider, ESPMode::ThreadSafe> PinnedSharedPtr = WeakThisPtr.Pin())
65   Записывает в PinnedSharedPtr->bRequestInProgress значение false
66   Записывает в PinnedSharedPtr->ReceivedUris значение MoveTemp(InReceivedUris)
68   Объявляет — FString Uri;
69   Если (PinnedSharedPtr->ReceivedUris.ExpiratedUri.Num() > 0)
71     Записывает в Uri значение PinnedSharedPtr->ReceivedUris.ExpiratedUri[0].Uri
73   Вызывает OnCompleteDelegate.ExecuteIfBound(!Uri.IsEmpty(), MoveTemp(Uri), PinnedSharedPtr->ReceivedUris.bNeedRetry)
75 Иначе
77   Вызывает UE_LOGF(LogUriProvider, Warning, "Skip Delta Uri response, UriProvider already destroyed.")
```

<a id="sym-1500573"></a>

## UriProvider::IsDeltaUriExpired

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.cpp, строка 87 · function

```
bool UriProvider::IsDeltaUriExpired(const FString & ExpirationTime)
```

AST · строки 87–101

```
89 Объявляет — FDateTime SignedDeltaUriExpirationTime;
90 Если (!FDateTime::ParseIso8601(*ExpirationTime, SignedDeltaUriExpirationTime))
92   Вызывает UE_LOGF(LogUriProvider, Warning, "Fail to parse expiration time for signed delta URL from string '%ls' (using ParseIso8601)", *ExpirationTime)
94   Возвращает true
97 Объявляет — FTimespan LeftTime = SignedDeltaUriExpirationTime - FDateTime::UtcNow();
98 Объявляет — const uint32_t SecondsBeforeExpiration = 5;
99 Объявляет — FTimespan TicketExpirationTime(0, 0, SecondsBeforeExpiration);
100 Возвращает LeftTime <= TicketExpirationTime
```

<a id="sym-1500574"></a>

## FUriProviderFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.cpp, строка 115 · function

```
TSharedRef<IUriProvider,ESPMode::ThreadSafe> FUriProviderFactory::Create(IMessagePump * MessagePump,TArray<FString> CloudDirectories)
```

AST · строки 115–120

```
117 Вызывает check(MessagePump != nullptr)
118 Вызывает check(CloudDirectories.Num() > 0)
119 Возвращает MakeShared<UriProvider, ESPMode::ThreadSafe>(MoveTemp(CloudDirectories), MessagePump)
```

<a id="sym-1500575"></a>

## BuildPatchServices::DECLARE_DELEGATE_ThreeParams

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.h, строка 16 · prototype

```
BuildPatchServices::DECLARE_DELEGATE_ThreeParams(FUriProviderCompleteDelegate,bool,const FString &,bool)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FUriProviderCompleteDelegate,bool,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1500576"></a>

## BuildPatchServices::IUriProvider::~IUriProvider

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.h, строка 27 · function

```
BuildPatchServices::IUriProvider::~IUriProvider()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1500577"></a>

## BuildPatchServices::IUriProvider::RequestUri

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.h, строка 36 · prototype

```
void BuildPatchServices::IUriProvider::RequestUri(const FString & DeltaId,const FString & BuildId,FUriProviderCompleteDelegate & OnCompleteDelegate)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500578"></a>

## BuildPatchServices::FUriProviderFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/UriProvider.h, строка 51 · prototype

```
TSharedRef<IUriProvider,ESPMode::ThreadSafe> BuildPatchServices::FUriProviderFactory::Create(IMessagePump * MessagePump,TArray<FString> CloudDirectories)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500574)

Комментарий исходника

```
Instantiates an instance of an IUriProvider, using the MessagePump.
@param MessagePump      The message pump object that will be used for URIs obtaining.
@param CloudDirectores  A list of cloud directories that can be used for generating a URI.
@return the new IUriProvider instance created.
```

<a id="sym-1500579"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVerifier,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1500580"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogVerifier)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1500581"></a>

## BuildPatchServices::TryConvertToVerifyResult

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 26 · function

```
bool BuildPatchServices::TryConvertToVerifyResult(EVerifyError InVerifyError,EVerifyResult & OutVerifyResult)
```

AST · строки 26–36

```
28 Выбор ветви — switch (InVerifyError)
30   Ветка EVerifyError::FileMissing
30     Записывает в OutVerifyResult значение EVerifyResult::FileMissing
30     Возвращает true
31   Ветка EVerifyError::OpenFileFailed
31     Записывает в OutVerifyResult значение EVerifyResult::OpenFileFailed
31     Возвращает true
32   Ветка EVerifyError::HashCheckFailed
32     Записывает в OutVerifyResult значение EVerifyResult::HashCheckFailed
32     Возвращает true
33   Ветка EVerifyError::FileSizeFailed
33     Записывает в OutVerifyResult значение EVerifyResult::FileSizeFailed
33     Возвращает true
35 Возвращает false
```

<a id="sym-1500582"></a>

## BuildPatchServices::TryConvertToVerifyError

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 38 · function

```
bool BuildPatchServices::TryConvertToVerifyError(EVerifyResult InVerifyResult,EVerifyError & OutVerifyError)
```

AST · строки 38–48

```
40 Выбор ветви — switch (InVerifyResult)
42   Ветка EVerifyResult::FileMissing
42     Записывает в OutVerifyError значение EVerifyError::FileMissing
42     Возвращает true
43   Ветка EVerifyResult::OpenFileFailed
43     Записывает в OutVerifyError значение EVerifyError::OpenFileFailed
43     Возвращает true
44   Ветка EVerifyResult::HashCheckFailed
44     Записывает в OutVerifyError значение EVerifyError::HashCheckFailed
44     Возвращает true
45   Ветка EVerifyResult::FileSizeFailed
45     Записывает в OutVerifyError значение EVerifyError::FileSizeFailed
45     Возвращает true
47 Возвращает false
```

<a id="sym-1500583"></a>

## BuildPatchServices::FVerifier::FVerifier

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 53 · prototype

```
BuildPatchServices::FVerifier::FVerifier(IFileSystem * FileSystem,IVerifierStat * InVerificationStat,EVerifyMode InVerifyMode,IBuildInstallerSharedContextPtr InSharedContext,IBuildManifestSet * InManifestSet,FString InVerifyDirectory,FString InStagedFileDirectory,bool bUseSHA1StageFilenames,const TMap<FString,FString> & InPerFileSubdirectories)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500595)

<a id="sym-1500584"></a>

## BuildPatchServices::FVerifier::~FVerifier

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 57 · function

```
BuildPatchServices::FVerifier::~FVerifier()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1500585"></a>

## BuildPatchServices::FVerifier::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 60 · prototype

```
void BuildPatchServices::FVerifier::SetPaused(bool bInIsPaused)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500597)

Комментарий исходника

```
IControllable interface begin.
```

<a id="sym-1500586"></a>

## BuildPatchServices::FVerifier::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 61 · prototype

```
void BuildPatchServices::FVerifier::Abort()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500598)

<a id="sym-1500587"></a>

## BuildPatchServices::FVerifier::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 62 · prototype

```
void BuildPatchServices::FVerifier::Reset()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500599)

<a id="sym-1500588"></a>

## BuildPatchServices::FVerifier::Verify

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 66 · prototype

```
EVerifyResult BuildPatchServices::FVerifier::Verify(TArray<FString> & CorruptFiles)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500601)

Комментарий исходника

```
IVerifier interface begin.
```

<a id="sym-1500589"></a>

## BuildPatchServices::FVerifier::AddTouchedFiles

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 67 · prototype

```
void BuildPatchServices::FVerifier::AddTouchedFiles(const TSet<FString> & TouchedFiles)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500603)

<a id="sym-1500590"></a>

## BuildPatchServices::FVerifier::SelectFullFilePath

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 71 · prototype

```
FString BuildPatchServices::FVerifier::SelectFullFilePath(const FString & BuildFile)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500604)

<a id="sym-1500591"></a>

## BuildPatchServices::FVerifier::VerifyFileSha

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 72 · prototype

```
EVerifyResult BuildPatchServices::FVerifier::VerifyFileSha(TArray<uint8> & ReadBuffer,const FString & BuildFile,const FFileManifest & BuildFileManifest)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500605)

<a id="sym-1500592"></a>

## BuildPatchServices::FVerifier::VerifyFileSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 73 · prototype

```
EVerifyResult BuildPatchServices::FVerifier::VerifyFileSize(const FString & BuildFile,const FFileManifest & BuildFileManifest)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500606)

<a id="sym-1500593"></a>

## BuildPatchServices::FVerifier::VerifySymlink

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 74 · prototype

```
EVerifyResult BuildPatchServices::FVerifier::VerifySymlink(const FString & BuildFile,const FFileManifest & BuildFileManifest)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500607)

<a id="sym-1500594"></a>

## BuildPatchServices::FVerifier::ProcessVerifyJobs

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 108 · prototype

```
void BuildPatchServices::FVerifier::ProcessVerifyJobs(FSemaphore * ThreadDoneSem)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500596)

<a id="sym-1500595"></a>

## BuildPatchServices::FVerifier::FVerifier

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 111 · function

```
BuildPatchServices::FVerifier::FVerifier(IFileSystem * InFileSystem,IVerifierStat * InVerificationStat,EVerifyMode InVerifyMode,IBuildInstallerSharedContextPtr InSharedContext,IBuildManifestSet * InManifestSet,FString InVerifyDirectory,FString InStagedFileDirectory,bool bUseSHA1StageFilenames,const TMap<FString,FString> & InPerFileSubdirectories)
```

AST · строки 111–127

```
114 Инициализирует — : VerifyDirectory(MoveTemp(InVerifyDirectory)) , StagedFileDirectory(MoveTemp(InStagedFileDirectory)) , FileSystem(InFileSystem) , VerifierStat(InVerificationStat) , ManifestSet(InManifestSet) , bUseSHA1StageFilenames(bUseSHA1StageFilenames) , SharedContext(InSharedContext) , PerFileSubdirectories(InPerFileSubdirectories) , VerifyMode(InVerifyMode) , bIsPaused(false) , bShouldAbort(false)
126 Вызывает ManifestSet->GetFilesTaggedForRepair(FilesToVerify)
```

<a id="sym-1500596"></a>

## BuildPatchServices::FVerifier::ProcessVerifyJobs

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 129 · function

```
void BuildPatchServices::FVerifier::ProcessVerifyJobs(FSemaphore * ThreadDoneSem)
```

AST · строки 129–199

```
131 Объявляет — TArray<uint8> FileReadBuffer;
133 Цикл — for (;;)
135   Если (bShouldAbort)
137     Выходит из ближайшего цикла или switch — break;
141   Объявляет — int32 OurJobIndex = -1;
143   Объявляет — UE::TUniqueLock _(ThreadJobListLock);
144   Если (NextThreadJobListIndex < ThreadJobList.Num())
146     Записывает в OurJobIndex значение NextThreadJobListIndex
147     Операция — NextThreadJobListIndex++
151   Если (OurJobIndex == -1)
154     Выходит из ближайшего цикла или switch — break;
158   Вызывает FileReadBuffer.SetNumUninitialized(4 << 20)
160   Объявляет — FThreadVerifyJob& OurJob = ThreadJobList[OurJobIndex];
161   Если (OurJob.BuildFileManifest == nullptr)
163     Вызывает UE_LOGF(LogVerifier, Error, "FVerifier: Unable to find a file manifest for: %ls", *OurJob.FileName)
164     Записывает в ThreadJobResults[OurJobIndex] значение EVerifyResult::FileMissing
165     Переходит к следующей итерации — continue;
168   Объявляет — const bool bIsSymlink = !OurJob.BuildFileManifest->SymlinkTarget.IsEmpty();
169   Объявляет — const bool bVerifySha = OurJob.bVerifySha;
171   Вызывает VerifierStat->OnFileStarted(OurJob.FileName, OurJob.BuildFileManifest->FileSize)
173   Объявляет — EVerifyResult FileVerifyResult;
174   Если (bIsSymlink)
176     Записывает в FileVerifyResult значение VerifySymlink(OurJob.FileName, *OurJob.BuildFileManifest)
178   Иначе
178     Если (bVerifySha)
180       Записывает в FileVerifyResult значение VerifyFileSha(FileReadBuffer, OurJob.FileName, *OurJob.BuildFileManifest)
182     Иначе
184       Записывает в FileVerifyResult значение VerifyFileSize(OurJob.FileName, *OurJob.BuildFileManifest)
187   Вызывает VerifierStat->OnFileCompleted(OurJob.FileName, FileVerifyResult)
189   Записывает в ThreadJobResults[OurJobIndex] значение FileVerifyResult
192 Если (ThreadDoneSem)
194   Вызывает ThreadDoneSem->Release(1)
```

<a id="sym-1500597"></a>

## BuildPatchServices::FVerifier::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 201 · function

```
void BuildPatchServices::FVerifier::SetPaused(bool bInIsPaused)
```

Выполняет присваивание bIsPaused из bInIsPaused. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в bIsPaused значение bInIsPaused
```

<a id="sym-1500598"></a>

## BuildPatchServices::FVerifier::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 206 · function

```
void BuildPatchServices::FVerifier::Abort()
```

Выполняет присваивание bShouldAbort из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в bShouldAbort значение true
```

<a id="sym-1500599"></a>

## BuildPatchServices::FVerifier::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 211 · function

```
void BuildPatchServices::FVerifier::Reset()
```

Выполняет присваивание bShouldAbort из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в bShouldAbort значение false
```

<a id="sym-1500600"></a>

## BuildPatchServices::ConfigMaxFileVerifyingTasks

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 216 · function

```
int32 BuildPatchServices::ConfigMaxFileVerifyingTasks(int32 DefaultValue)
```

AST · строки 216–221

```
218 Объявляет — int32 ConfigMaxFileVerifyingTasks = DefaultValue;
219 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("MaxFileVerifyingTasks"), ConfigMaxFileVerifyingTasks, GEngineIni)
220 Возвращает FMath::Clamp(ConfigMaxFileVerifyingTasks, 1, DefaultValue)
```

<a id="sym-1500601"></a>

## BuildPatchServices::FVerifier::Verify

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 223 · function

```
EVerifyResult BuildPatchServices::FVerifier::Verify(TArray<FString> & CorruptFiles)
```

AST · строки 223–331

```
225 Записывает в bShouldAbort значение false
226 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Verify)
227 Записывает в bShouldAbort значение false
228 Объявляет — EVerifyResult VerifyResult = EVerifyResult::Success;
229 Вызывает CorruptFiles.Empty()
232 Если (VerifyMode == EVerifyMode::FileSizeCheckAllFiles || VerifyMode == EVerifyMode::ShaVerifyAllFiles)
234   Вызывает ManifestSet->GetExpectedFiles(FilesToVerify)
238 Объявляет — TSet<FString> VerifyList = FilesToVerify.Difference(FilesPassedVerify);
239 Вызывает VerifierStat->OnProcessedDataUpdated(0)
240 Вызывает VerifierStat->OnTotalRequiredUpdated(ManifestSet->GetTotalNewFileSize(VerifyList))
243 Объявляет — const bool bVerifyShaMode = VerifyMode == EVerifyMode::ShaVerifyAllFiles || VerifyMode == EVerifyMode::ShaVerifyTouchedFiles;
245 Вызывает UE_LOGF(LogVerifier, Verbose, "FVerifier: Setup progress tracking: files %d, mode %ls.", VerifyList.Num(), LexToString(VerifyMode))
247 Вызывает ThreadJobList.Reset()
248 Вызывает ThreadJobResults.Reset()
249 Записывает в ThreadProcessedBytes значение 0
250 Записывает в NextThreadJobListIndex значение 0
252 Перебор — for (const FString& BuildFile : VerifyList)
254   Объявляет — FThreadVerifyJob Job;
255   Записывает в Job.FileName значение BuildFile
256   Записывает в Job.BuildFileManifest значение ManifestSet->GetNewFileManifest(BuildFile)
257   Записывает в Job.bVerifySha значение bVerifyShaMode || ManifestSet->IsFileRepairAction(BuildFile)
259   Вызывает ThreadJobList.Add(MoveTemp(Job))
260   Вызывает ThreadJobResults.Add(EVerifyResult::Aborted)
263 Если (SharedContext)
267   Объявляет — int32 ThreadsToCreate = 1;
268   Вызывает GConfig->GetInt(TEXT("BuildPatchTool"), TEXT("VerificationThreadCount"), ThreadsToCreate, GEngineIni)
270   Объявляет — int32 ThreadsRemaining = ThreadsToCreate;
272   Объявляет — FSemaphore ThreadDoneSem(0, ThreadsToCreate);
275   Цикл — for (int i = 0; i < ThreadsToCreate; i++)
277     Вызывает SecondaryProcessThreads.Add(SharedContext->CreateThread())
278     Вызывает SecondaryProcessThreads[i]->RunTask([this, &ThreadDoneSem]() { ProcessVerifyJobs(&ThreadDoneSem); })
281   Цикл — for (;;)
283     Если (ThreadDoneSem.TryAcquire(100))
285       Операция — ThreadsRemaining--
286       Если (ThreadsRemaining == 0)
289         Выходит из ближайшего цикла или switch — break;
294     Вызывает VerifierStat->OnProcessedDataUpdated(ThreadProcessedBytes.load(std::memory_order_acquire))
297   Цикл — for (int i = 0; i < ThreadsToCreate; i++)
299     Вызывает SharedContext->ReleaseThread(SecondaryProcessThreads[i])
301   Вызывает SecondaryProcessThreads.Empty()
303 Иначе
306   Вызывает ProcessVerifyJobs(nullptr)
310 Цикл — for (int32 i=0; i<ThreadJobList.Num(); i++)
312   Объявляет — EVerifyResult FileVerifyResult = ThreadJobResults[i];
314   Если (FileVerifyResult != EVerifyResult::Success)
316     Вызывает CorruptFiles.Add(ThreadJobList[i].FileName)
317     Вызывает UE_LOGF(LogVerifier, Warning, "File verification failed on: %ls (cause = %d)", *ThreadJobList[i].FileName, EnumToUnderlyingType(FileVerifyResult))
318     Если (VerifyResult == EVerifyResult::Success)
320       Записывает в VerifyResult значение FileVerifyResult
324   Иначе
324     Если (ThreadJobList[i].bVerifySha)
326       Вызывает FilesPassedVerify.Add(ThreadJobList[i].FileName)
330 Возвращает VerifyResult
```

<a id="sym-1500602"></a>

## BuildPatchServices::FVerifier::Verify::__anon2265aa330102

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 278 · function

```
BuildPatchServices::FVerifier::Verify::__anon2265aa330102()
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [this, &ThreadDoneSem]
278 Вызывает ProcessVerifyJobs(&ThreadDoneSem)
```

<a id="sym-1500603"></a>

## BuildPatchServices::FVerifier::AddTouchedFiles

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 333 · function

```
void BuildPatchServices::FVerifier::AddTouchedFiles(const TSet<FString> & TouchedFiles)
```

AST · строки 333–337

```
335 Вызывает FilesToVerify.Append(TouchedFiles)
336 Записывает в FilesPassedVerify значение FilesPassedVerify.Difference(TouchedFiles)
```

<a id="sym-1500604"></a>

## BuildPatchServices::FVerifier::SelectFullFilePath

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 339 · function

```
FString BuildPatchServices::FVerifier::SelectFullFilePath(const FString & BuildFile)
```

AST · строки 339–366

```
341 Объявляет — FString FullFilePath;
342 Если (StagedFileDirectory.IsEmpty() == false)
344   Объявляет — FString BuildFilenameToUse = BuildFile;
345   Если (bUseSHA1StageFilenames)
347     Объявляет — const FFileManifest* FileManifest = ManifestSet->GetNewFileManifest(BuildFile);
348     Если (FileManifest != nullptr)
350       Вызывает FBuildPatchUtils::SHAToBase32(FileManifest->SHA1Hash, BuildFilenameToUse)
352     Иначе
354       Вызывает UE_LOGF(LogVerifier, Error, "FVerifier: Failed to get manifest for file %ls", *BuildFile)
357   Записывает в FullFilePath значение StagedFileDirectory / BuildFilenameToUse
358   Объявляет — int64 FileSize;
359   Если (FileSystem->GetFileSize(*FullFilePath, FileSize))
361     Возвращает FullFilePath
365 Возвращает FBuildPatchUtils::ResolveInstallationFileName(VerifyDirectory, PerFileSubdirectories, BuildFile)
```

<a id="sym-1500605"></a>

## BuildPatchServices::FVerifier::VerifyFileSha

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 368 · function

```
EVerifyResult BuildPatchServices::FVerifier::VerifyFileSha(TArray<uint8> & ReadBuffer,const FString & BuildFile,const FFileManifest & BuildFileManifest)
```

AST · строки 368–450

```
370 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VerifyFileSha)
371 Объявляет — ISpeedRecorder::FRecord ActivityRecord;
372 Объявляет — EVerifyResult VerifyResult;
373 Объявляет — const FString FileToVerify = SelectFullFilePath(BuildFile);
374 Объявляет — TUniquePtr<FArchive> FileReader = FileSystem->CreateFileReader(*FileToVerify);
375 Объявляет — int64 FileReaderPrevTell = 0;
376 Вызывает VerifierStat->OnFileProgress(BuildFile, 0)
377 Если (FileReader.IsValid())
379   Записывает в FileReaderPrevTell значение FileReader->Tell()
380   Объявляет — const int64 FileSize = FileReader->TotalSize();
381   Если (FileSize != BuildFileManifest.FileSize)
383     Записывает в VerifyResult значение EVerifyResult::FileSizeFailed
385   Иначе
387     Объявляет — FSHA1 HashState;
388     Объявляет — FSHAHash HashValue;
389     Цикл с условием — while (!FileReader->AtEnd() && !bShouldAbort)
392       Цикл с условием — while (bIsPaused && !bShouldAbort)
394         Вызывает FPlatformProcess::Sleep(0.1f)
396       Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
398       Объявляет — const int64 SizeLeft = FileSize - FileReader->Tell();
399       Записывает в ActivityRecord.Size значение FMath::Min<int64>(ReadBuffer.Num(), SizeLeft)
402       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VerifyFileSha_Serialize)
403       Вызывает FileReader->Serialize(ReadBuffer.GetData(), ActivityRecord.Size)
406       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VerifyFileSha_Hash)
408       Вызывает HashState.Update(ReadBuffer.GetData(), ActivityRecord.Size)
411       Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
412       Вызывает VerifierStat->OnFileRead(ActivityRecord)
413       Вызывает VerifierStat->OnFileProgress(BuildFile, FileReader->Tell())
415       Вызывает ThreadProcessedBytes.fetch_add(ActivityRecord.Size, std::memory_order_release)
417     Вызывает HashState.Final()
418     Вызывает HashState.GetHash(HashValue.Hash)
419     Если (HashValue == BuildFileManifest.SHA1Hash)
421       Записывает в VerifyResult значение EVerifyResult::Success
423     Иначе
423       Если (!bShouldAbort)
425         Вызывает UE_LOGF(LogVerifier, Error, "FVerifier: Hash check failed for %ls. Calculated SHA1: %ls, Manifest SHA1: %ls", *BuildFile, *HashValue.ToString(), *BuildFileManifest.SHA1Hash.ToString())
426         Записывает в VerifyResult значение EVerifyResult::HashCheckFailed
428       Иначе
430         Записывает в VerifyResult значение EVerifyResult::Aborted
433   Вызывает FileReader->Close()
435 Иначе
435   Если (FileSystem->FileExists(*FileToVerify))
437     Записывает в VerifyResult значение EVerifyResult::OpenFileFailed
439   Иначе
441     Записывает в VerifyResult значение EVerifyResult::FileMissing
444 Если (VerifyResult != EVerifyResult::Success)
446   Вызывает VerifierStat->OnFileProgress(BuildFile, BuildFileManifest.FileSize)
449 Возвращает VerifyResult
```

<a id="sym-1500606"></a>

## BuildPatchServices::FVerifier::VerifyFileSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 452 · function

```
EVerifyResult BuildPatchServices::FVerifier::VerifyFileSize(const FString & BuildFile,const FFileManifest & BuildFileManifest)
```

AST · строки 452–482

```
455 Цикл с условием — while (bIsPaused && !bShouldAbort)
457   Вызывает FPlatformProcess::Sleep(0.1f)
460 Вызывает VerifierStat->OnFileProgress(BuildFile, 0)
461 Объявляет — int64 FileSize = 0;
462 Объявляет — EVerifyResult VerifyResult = EVerifyResult::FileSizeFailed;
463 Если (FileSystem->GetFileSize(*SelectFullFilePath(BuildFile), FileSize))
465   Если (FileSize == BuildFileManifest.FileSize)
467     Записывает в VerifyResult значение EVerifyResult::Success
469   Иначе
471     Записывает в VerifyResult значение EVerifyResult::FileSizeFailed
474 Иначе
476   Записывает в VerifyResult значение EVerifyResult::FileMissing
478 Вызывает VerifierStat->OnFileProgress(BuildFile, BuildFileManifest.FileSize)
480 Вызывает ThreadProcessedBytes.fetch_add(BuildFileManifest.FileSize, std::memory_order_release)
481 Возвращает VerifyResult
```

<a id="sym-1500607"></a>

## BuildPatchServices::FVerifier::VerifySymlink

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 484 · function

```
EVerifyResult BuildPatchServices::FVerifier::VerifySymlink(const FString & BuildFile,const FFileManifest & BuildFileManifest)
```

AST · строки 484–523

```
486 Вызывает VerifierStat->OnFileProgress(BuildFile, 0)
487 Объявляет — EVerifyResult VerifyResult = EVerifyResult::HashCheckFailed;
488 Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
490   Объявляет — TArray<ANSICHAR> SymlinkTargetAnsi;
491   Вызывает SymlinkTargetAnsi.AddZeroed(FPlatformMisc::GetMaxPathLength() + 1)
492   Если (readlink(TCHAR_TO_UTF8(*SelectFullFilePath(BuildFile)), SymlinkTargetAnsi.GetData(), SymlinkTargetAnsi.Num() - 1) != -1)
495     Объявляет — const FString SymlinkTarget = UTF8_TO_TCHAR(SymlinkTargetAnsi.GetData());
496     Если (SymlinkTarget == BuildFileManifest.SymlinkTarget)
498       Записывает в VerifyResult значение EVerifyResult::Success
500     Иначе
502       Записывает в VerifyResult значение EVerifyResult::HashCheckFailed
506   Иначе
506     Если (errno == ENOENT)
508       Записывает в VerifyResult значение EVerifyResult::FileMissing
511     Иначе
513       Записывает в VerifyResult значение EVerifyResult::OpenFileFailed
515   Ветка препроцессора — #else
517     Записывает в VerifyResult значение EVerifyResult::Success
519 Вызывает VerifierStat->OnFileProgress(BuildFile, BuildFileManifest.FileSize)
521 Вызывает ThreadProcessedBytes.fetch_add(BuildFileManifest.FileSize, std::memory_order_release)
522 Возвращает VerifyResult
```

<a id="sym-1500608"></a>

## BuildPatchServices::FVerifierFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.cpp, строка 525 · function

```
IVerifier * BuildPatchServices::FVerifierFactory::Create(IFileSystem * FileSystem,IVerifierStat * VerifierStat,EVerifyMode VerifyMode,IBuildInstallerSharedContextPtr SharedContext,IBuildManifestSet * ManifestSet,FString VerifyDirectory,FString StagedFileDirectory,bool bUseSHA1StageFilenames,const TMap<FString,FString> & PerFileSubdirectories)
```

AST · строки 525–533

```
529 Вызывает check(FileSystem != nullptr)
530 Вызывает check(VerifierStat != nullptr)
531 Вызывает check(ManifestSet != nullptr)
532 Возвращает new FVerifier(FileSystem, VerifierStat, VerifyMode, SharedContext, ManifestSet, MoveTemp(VerifyDirectory), MoveTemp(StagedFileDirectory), bUseSHA1StageFilenames, PerFileSubdirectories)
```

<a id="sym-1500609"></a>

## BuildPatchServices::TryConvertToVerifyResult

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 45 · prototype

```
bool BuildPatchServices::TryConvertToVerifyResult(EVerifyError InVerifyError,EVerifyResult & OutVerifyResult)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500581)

Комментарий исходника

```
Used to convert a EVerifyError to a EVerifyResult.
@param InVerifyError   - Error to convert.
@param OutVerifyResult - Reference to completed.
@return true if successful.
```

<a id="sym-1500610"></a>

## BuildPatchServices::TryConvertToVerifyError

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 53 · prototype

```
bool BuildPatchServices::TryConvertToVerifyError(EVerifyResult InVerifyResult,EVerifyError & OutVerifyError)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500582)

Комментарий исходника

```
Used to convert a EVerifyResult to a EVerifyError.
@param InVerifyResult - Result to convert.
@param OutVerifyError - Reference to complete.
@return true if successful.
```

<a id="sym-1500611"></a>

## BuildPatchServices::IVerifier::Verify

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 69 · prototype

```
EVerifyResult BuildPatchServices::IVerifier::Verify(TArray<FString> & CorruptFiles)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500612"></a>

## BuildPatchServices::IVerifier::AddTouchedFiles

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 75 · prototype

```
void BuildPatchServices::IVerifier::AddTouchedFiles(const TSet<FString> & TouchedFiles)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500613"></a>

## BuildPatchServices::FVerifierFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 89 · prototype

```
IVerifier * BuildPatchServices::FVerifierFactory::Create(IFileSystem * FileSystem,IVerifierStat * VerifierStat,EVerifyMode VerifyMode,IBuildInstallerSharedContextPtr SharedContext,IBuildManifestSet * ManifestSet,FString VerifyDirectory,FString StagedFileDirectory,bool bUseSHA1StageFilenames,const TMap<FString,FString> & PerFileSubdirectories)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500608)

Комментарий исходника

```
Creates a verifier class that will verify a local directory structure against a given manifest, optionally
taking account of a staging directory where alternative files are used.
@param StagedFileDirectory    A stage directory for updated files, ignored if empty string. If a file exists here, it will be checked instead of the one in VerifyDirectory.
@param bUseSHA1StageFilenames A boolean value to indicate that we use hashes instead of real file names.
@param PerFileSubdirectories  A map of path adjustments to use keyed off the manifest filename, leave empty if unneeded.
@return The verifier object. Delete when complete. See IVerifier class for usage.
```

<a id="sym-1500614"></a>

## BuildPatchServices::IVerifierStat::~IVerifierStat

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 101 · prototype

```
BuildPatchServices::IVerifierStat::~IVerifierStat()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1500615"></a>

## BuildPatchServices::IVerifierStat::OnFileStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 108 · prototype

```
void BuildPatchServices::IVerifierStat::OnFileStarted(const FString & Filename,int64 FileSize)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500616"></a>

## BuildPatchServices::IVerifierStat::OnFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 115 · prototype

```
void BuildPatchServices::IVerifierStat::OnFileProgress(const FString & Filename,int64 TotalBytes)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500617"></a>

## BuildPatchServices::IVerifierStat::OnFileCompleted

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 122 · prototype

```
void BuildPatchServices::IVerifierStat::OnFileCompleted(const FString & Filename,EVerifyResult VerifyResult)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500618"></a>

## BuildPatchServices::IVerifierStat::OnFileRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 128 · prototype

```
void BuildPatchServices::IVerifierStat::OnFileRead(const ISpeedRecorder::FRecord & Record)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500619"></a>

## BuildPatchServices::IVerifierStat::OnProcessedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 134 · prototype

```
void BuildPatchServices::IVerifierStat::OnProcessedDataUpdated(int64 TotalBytes)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500620"></a>

## BuildPatchServices::IVerifierStat::OnTotalRequiredUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/Verifier.h, строка 140 · prototype

```
void BuildPatchServices::IVerifierStat::OnTotalRequiredUpdated(int64 TotalBytes)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1500621"></a>

## BuildPatchServices::FFakeChunkDataAccess::FFakeChunkDataAccess

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkDataAccess.fake.h, строка 14 · function

```
BuildPatchServices::FFakeChunkDataAccess::FFakeChunkDataAccess()
```

AST · строки 14–19

```
15 Инициализирует — :ChunkData(nullptr)
17 Записывает в ChunkHeader.DataSizeCompressed значение 0
18 Записывает в ChunkHeader.DataSizeUncompressed значение 0
```

<a id="sym-1500622"></a>

## BuildPatchServices::FFakeChunkDataAccess::~FFakeChunkDataAccess

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkDataAccess.fake.h, строка 21 · function

```
BuildPatchServices::FFakeChunkDataAccess::~FFakeChunkDataAccess()
```

AST · строки 21–27

```
23 Если (OnDeleted)
25   Вызывает OnDeleted()
```

<a id="sym-1500623"></a>

## BuildPatchServices::FFakeChunkDataAccess::GetDataLock

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkDataAccess.fake.h, строка 29 · function

```
void BuildPatchServices::FFakeChunkDataAccess::GetDataLock(const uint8 ** OutChunkData,const FChunkHeader ** OutChunkHeader) const
```

AST · строки 29–33

```
31 Записывает в (*OutChunkData) значение ChunkData
32 Записывает в (*OutChunkHeader) значение &ChunkHeader
```

<a id="sym-1500624"></a>

## BuildPatchServices::FFakeChunkDataAccess::GetDataLock

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkDataAccess.fake.h, строка 35 · function

```
void BuildPatchServices::FFakeChunkDataAccess::GetDataLock(uint8 ** OutChunkData,FChunkHeader ** OutChunkHeader)
```

AST · строки 35–39

```
37 Записывает в (*OutChunkData) значение ChunkData
38 Записывает в (*OutChunkHeader) значение &ChunkHeader
```

<a id="sym-1500625"></a>

## BuildPatchServices::FFakeChunkDataAccess::ReleaseDataLock

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkDataAccess.fake.h, строка 41 · function

```
void BuildPatchServices::FFakeChunkDataAccess::ReleaseDataLock() const
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1500626"></a>

## BuildPatchServices::FFakeChunkDataAccess::GetGuid

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkDataAccess.fake.h, строка 45 · function

```
const FGuid & BuildPatchServices::FFakeChunkDataAccess::GetGuid() const
```

Границы Ctags · строки 45–48

```
47 Возвращает ChunkHeader.Guid
```

<a id="sym-1500627"></a>

## BuildPatchServices::FFakeChunkDataSerialization::LoadFromMemory

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkDataSerialization.fake.h, строка 16 · function

```
IChunkDataAccess * BuildPatchServices::FFakeChunkDataSerialization::LoadFromMemory(const TArray<uint8> & Memory,EChunkLoadResult & OutLoadResult) const
```

AST · строки 16–29

```
18 Если (TxLoadFromMemory.Num())
20   Возвращает FMockChunkDataSerialization::LoadFromMemory(Memory, OutLoadResult)
22 Объявляет — FFakeChunkDataAccess* ChunkDataAccess = new FFakeChunkDataAccess();
23 Объявляет — FMemoryReader Ar(Memory);
24 Операция — Ar << ChunkDataAccess->ChunkHeader
25 Вызывает Ar.Close()
26 Записывает в OutLoadResult значение EChunkLoadResult::Success
27 Вызывает RxLoadFromMemory.Emplace(Memory, OutLoadResult)
28 Возвращает ChunkDataAccess
```

<a id="sym-1500628"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::GetReferencedChunks

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 16 · function

```
TSet<FGuid> BuildPatchServices::FFakeChunkReferenceTracker::GetReferencedChunks() const
```

AST · строки 16–19

```
18 Возвращает ReferencedChunks
```

<a id="sym-1500629"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::GetReferenceCount

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 21 · function

```
int32 BuildPatchServices::FFakeChunkReferenceTracker::GetReferenceCount(const FGuid & ChunkId) const
```

Возвращает результат ReferenceCounts.FindRef с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ReferenceCounts.FindRef(ChunkId)
```

<a id="sym-1500630"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::SortByUseOrder

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 26 · function

```
void BuildPatchServices::FFakeChunkReferenceTracker::SortByUseOrder(TArray<FGuid> & ChunkList,ESortDirection Direction) const
```

AST · строки 26–37

```
28 Выбор ветви — switch (Direction)
30   Ветка ESortDirection::Ascending
31     Вызывает Algo::SortBy(ChunkList, [this](const FGuid& Element) { return NextReferences.IndexOfByKey(Element); }, TLess<int32>())
32     Выходит из ближайшего цикла или switch — break;
33   Ветка ESortDirection::Descending
34     Вызывает Algo::SortBy(ChunkList, [this](const FGuid& Element) { return NextReferences.IndexOfByKey(Element); }, TGreater<int32>())
35     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1500631"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::SortByUseOrder::__anon5c5ed3200102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 31 · function

```
BuildPatchServices::FFakeChunkReferenceTracker::SortByUseOrder::__anon5c5ed3200102(const FGuid& Element)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [this]
31 Возвращает NextReferences.IndexOfByKey(Element)
```

<a id="sym-1500632"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::SortByUseOrder::__anon5c5ed3200202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 34 · function

```
BuildPatchServices::FFakeChunkReferenceTracker::SortByUseOrder::__anon5c5ed3200202(const FGuid& Element)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [this]
34 Возвращает NextReferences.IndexOfByKey(Element)
```

<a id="sym-1500633"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::GetNextReferences

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 39 · function

```
TArray<FGuid> BuildPatchServices::FFakeChunkReferenceTracker::GetNextReferences(int32 Count,const TFunction<bool (const FGuid &)> & SelectPredicate) const
```

AST · строки 39–50

```
41 Возвращает NextReferences.FilterByPredicate([&Count, &SelectPredicate](const FGuid& Element) { bool bSelected = (Count > 0) && SelectPredicate(Element); if (bSelected) { --Count; } return bSelected; })
```

<a id="sym-1500634"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::GetNextReferences::__anon5c5ed3200302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 42 · function

```
BuildPatchServices::FFakeChunkReferenceTracker::GetNextReferences::__anon5c5ed3200302(const FGuid& Element)
```

Лямбда AST · строки 42–49

```
41 Захват лямбды — [&Count, &SelectPredicate]
43 Объявляет — bool bSelected = (Count > 0) && SelectPredicate(Element);
44 Если (bSelected)
46   Операция — --Count
48 Возвращает bSelected
```

<a id="sym-1500635"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::SelectFromNextReferences

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 52 · function

```
TArray<FGuid> BuildPatchServices::FFakeChunkReferenceTracker::SelectFromNextReferences(int32 Count,const TFunction<bool (const FGuid &)> & SelectPredicate) const
```

AST · строки 52–60

```
54 Возвращает NextReferences.FilterByPredicate([&Count, &SelectPredicate](const FGuid& Element) { bool bSelected = (Count > 0) && SelectPredicate(Element); --Count; return bSelected; })
```

<a id="sym-1500636"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::SelectFromNextReferences::__anon5c5ed3200402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 55 · function

```
BuildPatchServices::FFakeChunkReferenceTracker::SelectFromNextReferences::__anon5c5ed3200402(const FGuid& Element)
```

Лямбда AST · строки 55–59

```
54 Захват лямбды — [&Count, &SelectPredicate]
56 Объявляет — bool bSelected = (Count > 0) && SelectPredicate(Element);
57 Операция — --Count
58 Возвращает bSelected
```

<a id="sym-1500637"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::PopReference

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 62 · function

```
bool BuildPatchServices::FFakeChunkReferenceTracker::PopReference(const FGuid & ChunkId)
```

AST · строки 62–71

```
64 Если (NextReferences.Num() && NextReferences[0] == ChunkId)
66   Операция — PoppedCount++
67   Вызывает NextReferences.RemoveAt(0)
68   Возвращает true
70 Возвращает false
```

<a id="sym-1500638"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::GetRemainingChunkCount

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 72 · function

```
int32 BuildPatchServices::FFakeChunkReferenceTracker::GetRemainingChunkCount() const
```

Возвращает результат NextReferences.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает NextReferences.Num()
```

<a id="sym-1500639"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::CopyOutOrderedUseList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 74 · function

```
void BuildPatchServices::FFakeChunkReferenceTracker::CopyOutOrderedUseList(TArray<FGuid> & OutUseList) const
```

Выполняет присваивание OutUseList из NextReferences. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в OutUseList значение NextReferences
```

<a id="sym-1500640"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::GetNextUsageForChunk

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 79 · function

```
int32 BuildPatchServices::FFakeChunkReferenceTracker::GetNextUsageForChunk(const FGuid & ChunkId,int32 & OutLastUsageIndex) const
```

AST · строки 79–89

```
81 Цикл — for (int32 i=0; i < NextReferences.Num(); i++)
83   Если (NextReferences[i] == ChunkId)
85     Возвращает i + PoppedCount
88 Возвращает -1
```

<a id="sym-1500641"></a>

## BuildPatchServices::FFakeChunkReferenceTracker::GetCurrentUsageIndex

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkReferenceTracker.fake.h, строка 91 · function

```
int32 BuildPatchServices::FFakeChunkReferenceTracker::GetCurrentUsageIndex() const
```

AST · строки 91–94

```
93 Возвращает PoppedCount
```

<a id="sym-1500642"></a>

## BuildPatchServices::FFakeChunkSource::Get

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkSource.fake.h, строка 16 · function

```
IChunkDataAccess * BuildPatchServices::FFakeChunkSource::Get(const FGuid & DataId)
```

AST · строки 16–20

```
18 Объявляет — TUniquePtr<IChunkDataAccess>* FindResult = ChunkDatas.Find(DataId);
19 Возвращает FindResult ? FindResult->Get() : nullptr
```

<a id="sym-1500643"></a>

## BuildPatchServices::FFakeChunkSource::AddRuntimeRequirements

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkSource.fake.h, строка 22 · function

```
TSet<FGuid> BuildPatchServices::FFakeChunkSource::AddRuntimeRequirements(TSet<FGuid> NewRequirements)
```

Возвращает результат MoveTemp с аргументами NewRequirements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MoveTemp(NewRequirements)
```

<a id="sym-1500644"></a>

## BuildPatchServices::FFakeChunkSource::AddRepeatRequirement

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkSource.fake.h, строка 27 · function

```
bool BuildPatchServices::FFakeChunkSource::AddRepeatRequirement(const FGuid & RepeatRequirement)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-1500645"></a>

## BuildPatchServices::FFakeChunkSource::SetUnavailableChunksCallback

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkSource.fake.h, строка 32 · function

```
void BuildPatchServices::FFakeChunkSource::SetUnavailableChunksCallback(TFunction<void (TSet<FGuid>)> Callback)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1500646"></a>

## BuildPatchServices::FFakeChunkStore::Put

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkStore.fake.h, строка 14 · function

```
void BuildPatchServices::FFakeChunkStore::Put(const FGuid & DataId,TUniquePtr<IChunkDataAccess> ChunkData)
```

AST · строки 14–19

```
16 Объявляет — FScopeLock ScopeLock(&ThreadLock);
17 Вызывает Store.Add(DataId, MoveTemp(ChunkData))
18 Вызывает RxPut.Emplace(FStatsCollector::GetSeconds(), DataId)
```

<a id="sym-1500647"></a>

## BuildPatchServices::FFakeChunkStore::Get

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkStore.fake.h, строка 21 · function

```
IChunkDataAccess * BuildPatchServices::FFakeChunkStore::Get(const FGuid & DataId)
```

AST · строки 21–31

```
23 Объявляет — FScopeLock ScopeLock(&ThreadLock);
24 Объявляет — IChunkDataAccess* Result = nullptr;
25 Если (Store.Contains(DataId))
27   Записывает в Result значение Store[DataId].Get()
29 Вызывает RxGet.Emplace(FStatsCollector::GetSeconds(), Result, DataId)
30 Возвращает Result
```

<a id="sym-1500648"></a>

## BuildPatchServices::FFakeChunkStore::Remove

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkStore.fake.h, строка 33 · function

```
TUniquePtr<IChunkDataAccess> BuildPatchServices::FFakeChunkStore::Remove(const FGuid & DataId)
```

AST · строки 33–44

```
35 Объявляет — FScopeLock ScopeLock(&ThreadLock);
36 Объявляет — TUniquePtr<IChunkDataAccess> ReturnValue;
37 Если (Store.Contains(DataId))
39   Записывает в ReturnValue значение MoveTemp(Store[DataId])
40   Вызывает Store.Remove(DataId)
42 Вызывает RxRemove.Emplace(FStatsCollector::GetSeconds(), DataId)
43 Возвращает ReturnValue
```

<a id="sym-1500649"></a>

## BuildPatchServices::FFakeChunkStore::GetSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/ChunkStore.fake.h, строка 46 · function

```
int32 BuildPatchServices::FFakeChunkStore::GetSize() const
```

AST · строки 46–52

```
48 Объявляет — FScopeLock ScopeLock(&ThreadLock);
49 Объявляет — int32 Result = StoreMax - Store.Num();
50 Вызывает RxGetSize.Emplace(FStatsCollector::GetSeconds(), Result)
51 Возвращает Result
```

<a id="sym-1500650"></a>

## BuildPatchServices::FFakeDownloadService::FFakeDownloadService

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/DownloadService.fake.h, строка 24 · function

```
BuildPatchServices::FFakeDownloadService::FFakeDownloadService()
```

AST · строки 24–27

```
25 Инициализирует — : bRunDownloadThread(false)
26 Пустое тело функции.
```

<a id="sym-1500651"></a>

## BuildPatchServices::FFakeDownloadService::~FFakeDownloadService

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/DownloadService.fake.h, строка 29 · function

```
BuildPatchServices::FFakeDownloadService::~FFakeDownloadService()
```

Передаёт управление StopService без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает StopService()
```

<a id="sym-1500652"></a>

## BuildPatchServices::FFakeDownloadService::StartService

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/DownloadService.fake.h, строка 35 · function

```
void BuildPatchServices::FFakeDownloadService::StartService()
```

AST · строки 35–104

```
37 Вызывает ThreadLock.Lock()
38 Записывает в bRunDownloadThread значение true
39 Вызывает ThreadLock.Unlock()
40 Объявляет — TFunction<void()> Task = [this]() { bool bKeepRunning = true; TArray<FRequestFile> RxToBeProcessed; int32 IndicesTaken = 0; while (bKeepRunning) { ThreadLock.Lock(); for (int32 Idx = IndicesTaken; Idx < RxRequestFile.Num(); ++Idx) { RxToBeProcessed.Push(RxRequestFile[Idx]); if (TxRequestFile.Num() > 0) { Responses.Add(RxToBeProcessed.Last().Get<1>(), TxRequestFile[0]); TxRequestFile.RemoveAt(0); } else { Responses.Add(RxToBeProcessed.Last().Get<1>(), FTxRequestFile(0.0f, true, EHttpResponseCodes::Ok, DefaultChunkHeader)); } IndicesTaken = Idx + 1; } ThreadLock.Unlock(); TArray<FRequestFile> RxToConsider = MoveTemp(RxToBeProcessed); const double TimeNow = FStatsCollector::GetSeconds(); for (int32 Idx = 0; Idx < RxToConsider.Num(); ++Idx) { FRequestFile& RequestFile = RxToConsider[Idx]; FTxRequestFile& ResponseFile = Responses[RequestFile.Get<1>()]; const double Elapsed = TimeNow - RequestFile.Get<0>(); const double Desired = ResponseFile.Get<0>(); if (Elapsed >= Desired) { FMockDownload* MockDownload = new FMockDownload(); MockDownload->bSuccess = ResponseFile.Get<1>(); if (MockDownload->bSuccess) { MockDownload->ResponseCode = ResponseFile.Get<2>(); FMemoryWriter Ar(MockDownload->Data); Ar << ResponseFile.Get<3>(); Ar.Close(); MockDownload->Data.AddUninitialized(ResponseFile.Get<3>().DataSizeCompressed); RequestFile.Get<4>().ExecuteIfBound(RequestFile.Get<1>(), MockDownload->Data.Num() / 3); RequestFile.Get<4>().ExecuteIfBound(RequestFile.Get<1>(), MockDownload->Data.Num() / 2); RequestFile.Get<4>().ExecuteIfBound(RequestFile.Get<1>(), MockDownload->Data.Num()); } else { MockDownload->ResponseCode = EHttpResponseCodes::Unknown; } RequestFile.Get<3>().ExecuteIfBound(RequestFile.Get<1>(), MakeShareable(MockDownload)); } else { RxToBeProcessed.Push(MoveTemp(RequestFile)); } } FPlatformProcess::Sleep(0.0f); ThreadLock.Lock(); bKeepRunning = bRunDownloadThread; ThreadLock.Unlock(); } };
103 Записывает в Future значение Async(EAsyncExecution::Thread, MoveTemp(Task))
```

<a id="sym-1500653"></a>

## BuildPatchServices::FFakeDownloadService::StartService::__anon9161c6950102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/DownloadService.fake.h, строка 41 · function

```
BuildPatchServices::FFakeDownloadService::StartService::__anon9161c6950102()
```

Лямбда AST · строки 41–102

```
40 Захват лямбды — [this]
42 Объявляет — bool bKeepRunning = true;
43 Объявляет — TArray<FRequestFile> RxToBeProcessed;
44 Объявляет — int32 IndicesTaken = 0;
45 Цикл с условием — while (bKeepRunning)
47   Вызывает ThreadLock.Lock()
48   Цикл — for (int32 Idx = IndicesTaken; Idx < RxRequestFile.Num(); ++Idx)
50     Вызывает RxToBeProcessed.Push(RxRequestFile[Idx])
51     Если (TxRequestFile.Num() > 0)
53       Вызывает Responses.Add(RxToBeProcessed.Last().Get<1>(), TxRequestFile[0])
54       Вызывает TxRequestFile.RemoveAt(0)
56     Иначе
58       Вызывает Responses.Add(RxToBeProcessed.Last().Get<1>(), FTxRequestFile(0.0f, true, EHttpResponseCodes::Ok, DefaultChunkHeader))
60     Записывает в IndicesTaken значение Idx + 1
62   Вызывает ThreadLock.Unlock()
63   Объявляет — TArray<FRequestFile> RxToConsider = MoveTemp(RxToBeProcessed);
64   Объявляет — const double TimeNow = FStatsCollector::GetSeconds();
65   Цикл — for (int32 Idx = 0; Idx < RxToConsider.Num(); ++Idx)
67     Объявляет — FRequestFile& RequestFile = RxToConsider[Idx];
68     Объявляет — FTxRequestFile& ResponseFile = Responses[RequestFile.Get<1>()];
69     Объявляет — const double Elapsed = TimeNow - RequestFile.Get<0>();
70     Объявляет — const double Desired = ResponseFile.Get<0>();
71     Если (Elapsed >= Desired)
73       Объявляет — FMockDownload* MockDownload = new FMockDownload();
74       Записывает в MockDownload->bSuccess значение ResponseFile.Get<1>()
75       Если (MockDownload->bSuccess)
77         Записывает в MockDownload->ResponseCode значение ResponseFile.Get<2>()
78         Объявляет — FMemoryWriter Ar(MockDownload->Data);
79         Операция — Ar << ResponseFile.Get<3>()
80         Вызывает Ar.Close()
81         Вызывает MockDownload->Data.AddUninitialized(ResponseFile.Get<3>().DataSizeCompressed)
82         Вызывает RequestFile.Get<4>().ExecuteIfBound(RequestFile.Get<1>(), MockDownload->Data.Num() / 3)
83         Вызывает RequestFile.Get<4>().ExecuteIfBound(RequestFile.Get<1>(), MockDownload->Data.Num() / 2)
84         Вызывает RequestFile.Get<4>().ExecuteIfBound(RequestFile.Get<1>(), MockDownload->Data.Num())
86       Иначе
88         Записывает в MockDownload->ResponseCode значение EHttpResponseCodes::Unknown
90       Вызывает RequestFile.Get<3>().ExecuteIfBound(RequestFile.Get<1>(), MakeShareable(MockDownload))
92     Иначе
94       Вызывает RxToBeProcessed.Push(MoveTemp(RequestFile))
97   Вызывает FPlatformProcess::Sleep(0.0f)
98   Вызывает ThreadLock.Lock()
99   Записывает в bKeepRunning значение bRunDownloadThread
100   Вызывает ThreadLock.Unlock()
```

<a id="sym-1500654"></a>

## BuildPatchServices::FFakeDownloadService::StopService

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/DownloadService.fake.h, строка 106 · function

```
void BuildPatchServices::FFakeDownloadService::StopService()
```

AST · строки 106–115

```
108 Вызывает ThreadLock.Lock()
109 Записывает в bRunDownloadThread значение false
110 Вызывает ThreadLock.Unlock()
111 Если (Future.IsValid())
113   Вызывает Future.Wait()
```

<a id="sym-1500655"></a>

## BuildPatchServices::FFakeFileReader::FFakeFileReader

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 20 · function

```
BuildPatchServices::FFakeFileReader::FFakeFileReader(const TArray<uint8> & InBytes)
```

AST · строки 20–25

```
21 Инициализирует — : Bytes(InBytes) , FakeTotalSize(Bytes.Num())
24 Вызывает this->SetIsLoading(true)
```

<a id="sym-1500656"></a>

## BuildPatchServices::FFakeFileReader::GetArchiveName

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 27 · function

```
FString BuildPatchServices::FFakeFileReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FFakeFileReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TEXT("FFakeFileReader")
```

<a id="sym-1500657"></a>

## BuildPatchServices::FFakeFileReader::TotalSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 32 · function

```
int64 BuildPatchServices::FFakeFileReader::TotalSize()
```

AST · строки 32–35

```
34 Возвращает FakeTotalSize
```

<a id="sym-1500658"></a>

## BuildPatchServices::FFakeFileReader::Serialize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 37 · function

```
void BuildPatchServices::FFakeFileReader::Serialize(void * Data,int64 Num)
```

AST · строки 37–51

```
39 Если (Num && !IsError())
41   Если (Offset + Num <= TotalSize())
43     Вызывает FMemory::Memcpy(Data, &Bytes[Offset], Num)
44     Обновляет Offset операцией += с Num
46   Иначе
48     Вызывает SetError()
```

<a id="sym-1500659"></a>

## BuildPatchServices::FFakeFileSystem::CreateFileReader

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 62 · function

```
TUniquePtr<FArchive> BuildPatchServices::FFakeFileSystem::CreateFileReader(const TCHAR * Filename,EReadFlags ReadFlags=EReadFlags::None) const
```

AST · строки 62–82

```
64 Объявляет — TUniquePtr<FArchive> Reader;
65 Если (CreateFileReaderFunc)
67   Записывает в Reader значение CreateFileReaderFunc(Filename, ReadFlags)
69 Иначе
71   Объявляет — FString NormalizedFilename = Filename;
72   Вызывает FPaths::NormalizeFilename(NormalizedFilename)
73   Записывает в NormalizedFilename значение FPaths::ConvertRelativePathToFull(TEXT(""), MoveTemp(NormalizedFilename))
74   Объявляет — FScopeLock ScopeLock(&ThreadLock);
75   Если (DiskData.Contains(NormalizedFilename) && !DiskDataOpenFailure.Contains(NormalizedFilename))
77     Вызывает Reader.Reset(new FFakeFileReader(DiskData[NormalizedFilename]))
80 Вызывает RxCreateFileReader.Emplace(FStatsCollector::GetSeconds(), Reader.Get(), Filename, ReadFlags)
81 Возвращает Reader
```

<a id="sym-1500660"></a>

## BuildPatchServices::FFakeFileSystem::CreateFileReaderEx

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 84 · function

```
TUniquePtr<FArchive> BuildPatchServices::FFakeFileSystem::CreateFileReaderEx(const TCHAR * Filename,EReadFlags ReadFlags,IFileHandle ** OutHandle) const
```

AST · строки 84–88

```
86 Вызывает check(OutHandle == nullptr)
87 Возвращает CreateFileReader(Filename, ReadFlags)
```

<a id="sym-1500661"></a>

## BuildPatchServices::FFakeFileSystem::CreateFileWriter

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 90 · function

```
TUniquePtr<FArchive> BuildPatchServices::FFakeFileSystem::CreateFileWriter(const TCHAR * Filename,EWriteFlags WriteFlags=EWriteFlags::None) const
```

AST · строки 90–107

```
92 Объявляет — TUniquePtr<FArchive> Writer;
93 Если (CreateFileWriterFunc)
95   Записывает в Writer значение CreateFileWriterFunc(Filename, WriteFlags)
97 Иначе
99   Объявляет — FString NormalizedFilename = Filename;
100   Вызывает FPaths::NormalizeFilename(NormalizedFilename)
101   Записывает в NormalizedFilename значение FPaths::ConvertRelativePathToFull(TEXT(""), MoveTemp(NormalizedFilename))
102   Объявляет — FScopeLock ScopeLock(&ThreadLock);
103   Вызывает Writer.Reset(new FMemoryWriter(DiskData.FindOrAdd(NormalizedFilename)))
105 Вызывает RxCreateFileWriter.Emplace(FStatsCollector::GetSeconds(), Writer.Get(), Filename, WriteFlags)
106 Возвращает Writer
```

<a id="sym-1500662"></a>

## BuildPatchServices::FFakeFileSystem::DeleteFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 109 · function

```
bool BuildPatchServices::FFakeFileSystem::DeleteFile(const TCHAR * Filename) const
```

AST · строки 109–117

```
111 Объявляет — FString NormalizedFilename = Filename;
112 Вызывает FPaths::NormalizeFilename(NormalizedFilename)
113 Записывает в NormalizedFilename значение FPaths::ConvertRelativePathToFull(TEXT(""), MoveTemp(NormalizedFilename))
114 Объявляет — FScopeLock ScopeLock(&ThreadLock);
115 Вызывает DiskData.Remove(NormalizedFilename)
116 Возвращает true
```

<a id="sym-1500663"></a>

## BuildPatchServices::FFakeFileSystem::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 119 · function

```
bool BuildPatchServices::FFakeFileSystem::GetFileSize(const TCHAR * Filename,int64 & OutFileSize) const
```

AST · строки 119–129

```
121 Объявляет — FScopeLock ScopeLock(&ThreadLock);
122 Записывает в OutFileSize значение -1
123 Если (DiskData.Contains(Filename))
125   Записывает в OutFileSize значение DiskData[Filename].Num()
127 Вызывает RxGetFileSize.Emplace(FStatsCollector::GetSeconds(), Filename, OutFileSize)
128 Возвращает OutFileSize >= 0
```

<a id="sym-1500664"></a>

## BuildPatchServices::FFakeFileSystem::FileExists

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/FileSystem.fake.h, строка 131 · function

```
bool BuildPatchServices::FFakeFileSystem::FileExists(const TCHAR * Filename) const
```

AST · строки 131–134

```
133 Возвращает DiskData.Contains(Filename) || DiskDataOpenFailure.Contains(Filename)
```

<a id="sym-1500665"></a>

## BuildPatchServices::FFakeHttpRequest::ProcessRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 17 · prototype

```
bool BuildPatchServices::FFakeHttpRequest::ProcessRequest()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500674)

<a id="sym-1500666"></a>

## BuildPatchServices::FFakeHttpResponse::GetResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 27 · prototype

```
int32 BuildPatchServices::FFakeHttpResponse::GetResponseCode() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500675)

<a id="sym-1500667"></a>

## BuildPatchServices::FFakeHttpResponse::GetContent

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 28 · prototype

```
const TArray<uint8> & BuildPatchServices::FFakeHttpResponse::GetContent() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500676)

<a id="sym-1500668"></a>

## BuildPatchServices::FFakeHttpResponse::GetContentAsString

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 29 · prototype

```
FString BuildPatchServices::FFakeHttpResponse::GetContentAsString() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500677)

<a id="sym-1500669"></a>

## BuildPatchServices::FFakeHttpResponse::GetContentLength

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 30 · prototype

```
uint64 BuildPatchServices::FFakeHttpResponse::GetContentLength() const
```

[Разбор связанной реализации](symbols-1501.md#sym-1500678)

<a id="sym-1500670"></a>

## BuildPatchServices::FFakeHttpManager::FFakeHttpManager

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 41 · prototype

```
BuildPatchServices::FFakeHttpManager::FFakeHttpManager(FTSTicker & Ticker)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500679)

<a id="sym-1500671"></a>

## BuildPatchServices::FFakeHttpManager::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 42 · prototype

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> BuildPatchServices::FFakeHttpManager::CreateRequest()
```

[Разбор связанной реализации](symbols-1501.md#sym-1500680)

<a id="sym-1500672"></a>

## BuildPatchServices::FFakeHttpManager::Tick

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 43 · prototype

```
bool BuildPatchServices::FFakeHttpManager::Tick(float Delta)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500681)

<a id="sym-1500673"></a>

## BuildPatchServices::FFakeHttpManager::OnProcessRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 44 · prototype

```
bool BuildPatchServices::FFakeHttpManager::OnProcessRequest(FFakeHttpRequest * FakeHttpRequest)
```

[Разбор связанной реализации](symbols-1501.md#sym-1500682)

<a id="sym-1500674"></a>

## BuildPatchServices::FFakeHttpRequest::ProcessRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 53 · function

```
bool BuildPatchServices::FFakeHttpRequest::ProcessRequest()
```

AST · строки 53–57

```
55 Операция — ++RxProcessRequest
56 Возвращает FakeHttpModule->OnProcessRequest(this)
```

<a id="sym-1500675"></a>

## BuildPatchServices::FFakeHttpResponse::GetResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 59 · function

```
int32 BuildPatchServices::FFakeHttpResponse::GetResponseCode() const
```

AST · строки 59–62

```
61 Возвращает static_cast<int32>(Code)
```

<a id="sym-1500676"></a>

## BuildPatchServices::FFakeHttpResponse::GetContent

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 64 · function

```
const TArray<uint8> & BuildPatchServices::FFakeHttpResponse::GetContent() const
```

Границы Ctags · строки 64–67

```
66 Возвращает Data
```

<a id="sym-1500677"></a>

## BuildPatchServices::FFakeHttpResponse::GetContentAsString

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 69 · function

```
FString BuildPatchServices::FFakeHttpResponse::GetContentAsString() const
```

AST · строки 69–74

```
71 Объявляет — TArray<uint8> ZeroTerminatedPayload(GetContent());
72 Вызывает ZeroTerminatedPayload.Add(0)
73 Возвращает UTF8_TO_TCHAR(ZeroTerminatedPayload.GetData())
```

<a id="sym-1500678"></a>

## BuildPatchServices::FFakeHttpResponse::GetContentLength

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 76 · function

```
uint64 BuildPatchServices::FFakeHttpResponse::GetContentLength() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает Data.Num()
```

<a id="sym-1500679"></a>

## BuildPatchServices::FFakeHttpManager::FFakeHttpManager

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 81 · function

```
BuildPatchServices::FFakeHttpManager::FFakeHttpManager(FTSTicker & Ticker)
```

AST · строки 81–84

```
83 Вызывает Ticker.AddTicker(FTickerDelegate::CreateRaw(this, &FFakeHttpManager::Tick))
```

<a id="sym-1500680"></a>

## BuildPatchServices::FFakeHttpManager::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 86 · function

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> BuildPatchServices::FFakeHttpManager::CreateRequest()
```

AST · строки 86–92

```
88 Операция — ++RxCreateRequest
89 Вызывает NewRequests.Emplace(new FFakeHttpRequest())
90 Записывает в NewRequests.Last()->FakeHttpModule значение this
91 Возвращает NewRequests.Last()
```

<a id="sym-1500681"></a>

## BuildPatchServices::FFakeHttpManager::Tick

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 94 · function

```
bool BuildPatchServices::FFakeHttpManager::Tick(float Delta)
```

AST · строки 94–129

```
97 Перебор — for (const TSharedRef<FFakeHttpRequest, ESPMode::ThreadSafe>& ProgressedRequest : ProgressedRequests)
99   Объявляет — FFakeHttpResponse* FakeHttpResponse = new FFakeHttpResponse();
100   Записывает в FakeHttpResponse->Code значение EHttpResponseCodes::Ok
101   Объявляет — const FString& Url = ProgressedRequest->RxSetURL.Last().Get<0>();
102   Если (DataServed.Contains(Url))
104     Записывает в FakeHttpResponse->Data значение DataServed[Url]
106   Вызывает ProgressedRequest->HttpRequestCompleteDelegate.ExecuteIfBound( ProgressedRequest, MakeShareable(FakeHttpResponse), true)
113 Записывает в ProgressedRequests значение MoveTemp(RunningRequests)
114 Перебор — for (const TSharedRef<FFakeHttpRequest, ESPMode::ThreadSafe>& ProgressedRequest : ProgressedRequests)
116   Объявляет — const FString& Url = ProgressedRequest->RxSetURL.Last().Get<0>();
117   Объявляет — int32 Progress = 0;
118   Если (DataServed.Contains(Url))
120     Записывает в Progress значение DataServed[Url].Num() / 2
122   Вызывает ProgressedRequest->HttpRequestProgressDelegate.ExecuteIfBound( ProgressedRequest, 0, Progress)
128 Возвращает true
```

<a id="sym-1500682"></a>

## BuildPatchServices::FFakeHttpManager::OnProcessRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 131 · function

```
bool BuildPatchServices::FFakeHttpManager::OnProcessRequest(FFakeHttpRequest * FakeHttpRequest)
```

AST · строки 131–149

```
133 Объявляет — int32 Index = NewRequests.IndexOfByPredicate([FakeHttpRequest](const TSharedRef<FFakeHttpRequest, ESPMode::ThreadSafe>& Element) { return &Element.Get() == FakeHttpRequest; });
137 Объявляет — bool bValidRequest = Index >= 0;
138 Если (bValidRequest)
140   Объявляет — const TSharedRef<FFakeHttpRequest, ESPMode::ThreadSafe>& Request = NewRequests[Index];
141   Записывает в bValidRequest значение Request->RxSetURL.Num() > 0
142   Если (bValidRequest)
144     Вызывает RunningRequests.Add(Request)
145     Вызывает NewRequests.RemoveAtSwap(Index)
148 Возвращает bValidRequest
```

<a id="sym-1500683"></a>

## BuildPatchServices::FFakeHttpManager::OnProcessRequest::__anon4ec6f4070102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/HttpManager.fake.h, строка 134 · function

```
BuildPatchServices::FFakeHttpManager::OnProcessRequest::__anon4ec6f4070102(const TSharedRef<FFakeHttpRequest, ESPMode::ThreadSafe>& Element)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [FakeHttpRequest]
135 Возвращает &Element.Get() == FakeHttpRequest
```

<a id="sym-1500684"></a>

## BuildPatchServices::FFakeInstallerError::HasError

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 15 · function

```
bool BuildPatchServices::FFakeInstallerError::HasError() const
```

AST · строки 15–18

```
17 Возвращает bHasError
```

<a id="sym-1500685"></a>

## BuildPatchServices::FFakeInstallerError::IsCancelled

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 20 · function

```
bool BuildPatchServices::FFakeInstallerError::IsCancelled() const
```

AST · строки 20–23

```
22 Возвращает bIsCancelled
```

<a id="sym-1500686"></a>

## BuildPatchServices::FFakeInstallerError::CanRetry

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 25 · function

```
bool BuildPatchServices::FFakeInstallerError::CanRetry() const
```

AST · строки 25–28

```
27 Возвращает bCanRetry
```

<a id="sym-1500687"></a>

## BuildPatchServices::FFakeInstallerError::GetErrorType

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 30 · function

```
EBuildPatchInstallError BuildPatchServices::FFakeInstallerError::GetErrorType() const
```

AST · строки 30–33

```
32 Возвращает ErrorType
```

<a id="sym-1500688"></a>

## BuildPatchServices::FFakeInstallerError::GetErrorCode

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 35 · function

```
FString BuildPatchServices::FFakeInstallerError::GetErrorCode() const
```

AST · строки 35–38

```
37 Возвращает ErrorCode
```

<a id="sym-1500689"></a>

## BuildPatchServices::FFakeInstallerError::GetErrorText

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 40 · function

```
FText BuildPatchServices::FFakeInstallerError::GetErrorText() const
```

AST · строки 40–43

```
42 Возвращает ErrorText
```

<a id="sym-1500690"></a>

## BuildPatchServices::FFakeInstallerError::SetError

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 45 · function

```
void BuildPatchServices::FFakeInstallerError::SetError(EBuildPatchInstallError InErrorType,const TCHAR * InErrorSubType,uint32 InErrorCode,FText InErrorText)
```

AST · строки 45–50

```
47 Записывает в ErrorType значение InErrorType
48 Записывает в ErrorCode значение InErrorSubType + ((InErrorCode > 0) ? FString::Printf(TEXT("-%u"), InErrorCode) : TEXT(""))
49 Записывает в ErrorText значение MoveTemp(InErrorText)
```

<a id="sym-1500691"></a>

## BuildPatchServices::FFakeInstallerError::RegisterForErrors

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 52 · function

```
int32 BuildPatchServices::FFakeInstallerError::RegisterForErrors(FOnErrorDelegate Delegate)
```

AST · строки 52–57

```
54 Объявляет — int32 Handle = HandleCount++;
55 Вызывает Delegates.Add(Handle, Delegate)
56 Возвращает Handle
```

<a id="sym-1500692"></a>

## BuildPatchServices::FFakeInstallerError::UnregisterForErrors

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 59 · function

```
void BuildPatchServices::FFakeInstallerError::UnregisterForErrors(int32 Handle)
```

Передаёт управление Delegates.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Delegates.Remove(Handle)
```

<a id="sym-1500693"></a>

## BuildPatchServices::FFakeInstallerError::ResetError

Source/Runtime/Online/BuildPatchServices/Private/Tests/Fake/InstallerError.fake.h, строка 64 · function

```
void BuildPatchServices::FFakeInstallerError::ResetError(bool bPreserveCancelled)
```

AST · строки 64–77

```
66 Если (bPreserveCancelled && bCanRetry)
68   Завершает вызов без значения
70 Записывает в bHasError значение false
71 Записывает в bIsCancelled значение false
72 Записывает в bCanRetry значение true
73 Записывает в ErrorType значение EBuildPatchInstallError::NoError
74 Записывает в ErrorCode значение TEXT("")
75 Записывает в ErrorText значение FText::GetEmpty()
```

<a id="sym-1500694"></a>

## BuildPatchServices::FMockBuildPatchProgress::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 20 · function

```
void BuildPatchServices::FMockBuildPatchProgress::SetPaused(bool bIsPaused)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockBuildPatchProgress::SetPaused". Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::SetPaused")
```

<a id="sym-1500695"></a>

## BuildPatchServices::FMockBuildPatchProgress::Abort

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 25 · function

```
void BuildPatchServices::FMockBuildPatchProgress::Abort()
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockBuildPatchProgress::Abort". Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::Abort")
```

<a id="sym-1500696"></a>

## BuildPatchServices::FMockBuildPatchProgress::SetStateProgress

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 30 · function

```
void BuildPatchServices::FMockBuildPatchProgress::SetStateProgress(const EBuildPatchState & State,const float & Value)
```

AST · строки 30–37

```
32 Если (SetStateProgressFunc)
34   Вызывает SetStateProgressFunc(State, Value)
36 Вызывает RxSetStateProgress.Emplace(FStatsCollector::GetSeconds(), State, Value)
```

<a id="sym-1500697"></a>

## BuildPatchServices::FMockBuildPatchProgress::SetStateWeight

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 39 · function

```
void BuildPatchServices::FMockBuildPatchProgress::SetStateWeight(const EBuildPatchState & State,const float & Value)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockBuildPatchProgress::SetStateWeight". Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::SetStateWeight")
```

<a id="sym-1500698"></a>

## BuildPatchServices::FMockBuildPatchProgress::GetState

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 44 · function

```
EBuildPatchState BuildPatchServices::FMockBuildPatchProgress::GetState() const
```

AST · строки 44–48

```
46 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::GetState")
47 Возвращает EBuildPatchState()
```

<a id="sym-1500699"></a>

## BuildPatchServices::FMockBuildPatchProgress::GetProgress

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 50 · function

```
float BuildPatchServices::FMockBuildPatchProgress::GetProgress() const
```

AST · строки 50–54

```
52 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::GetProgress")
53 Возвращает float()
```

<a id="sym-1500700"></a>

## BuildPatchServices::FMockBuildPatchProgress::GetProgressNoMarquee

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 56 · function

```
float BuildPatchServices::FMockBuildPatchProgress::GetProgressNoMarquee() const
```

AST · строки 56–60

```
58 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::GetProgressNoMarquee")
59 Возвращает float()
```

<a id="sym-1500701"></a>

## BuildPatchServices::FMockBuildPatchProgress::GetStateProgress

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 62 · function

```
float BuildPatchServices::FMockBuildPatchProgress::GetStateProgress(const EBuildPatchState & State) const
```

AST · строки 62–66

```
64 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::GetStateProgress")
65 Возвращает float()
```

<a id="sym-1500702"></a>

## BuildPatchServices::FMockBuildPatchProgress::GetStateWeight

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 68 · function

```
float BuildPatchServices::FMockBuildPatchProgress::GetStateWeight(const EBuildPatchState & State) const
```

AST · строки 68–72

```
70 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::GetStateWeight")
71 Возвращает float()
```

<a id="sym-1500703"></a>

## BuildPatchServices::FMockBuildPatchProgress::TogglePauseState

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 74 · function

```
bool BuildPatchServices::FMockBuildPatchProgress::TogglePauseState()
```

AST · строки 74–78

```
76 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::TogglePauseState")
77 Возвращает bool()
```

<a id="sym-1500704"></a>

## BuildPatchServices::FMockBuildPatchProgress::WaitWhilePaused

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 80 · function

```
double BuildPatchServices::FMockBuildPatchProgress::WaitWhilePaused() const
```

AST · строки 80–84

```
82 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::WaitWhilePaused")
83 Возвращает double()
```

<a id="sym-1500705"></a>

## BuildPatchServices::FMockBuildPatchProgress::GetPauseState

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 86 · function

```
bool BuildPatchServices::FMockBuildPatchProgress::GetPauseState() const
```

AST · строки 86–90

```
88 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::GetPauseState")
89 Возвращает bool()
```

<a id="sym-1500706"></a>

## BuildPatchServices::FMockBuildPatchProgress::SetIsDownloading

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/BuildPatchProgress.mock.h, строка 92 · function

```
void BuildPatchServices::FMockBuildPatchProgress::SetIsDownloading(bool bInIsDownloading)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockBuildPatchProgress::SetIsDownloading". Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockBuildPatchProgress::SetIsDownloading")
```

<a id="sym-1500707"></a>

## BuildPatchServices::FMockChunkDataSerialization::LoadFromFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkDataSerialization.mock.h, строка 29 · function

```
IChunkDataAccess * BuildPatchServices::FMockChunkDataSerialization::LoadFromFile(const FString & Filename,EChunkLoadResult & OutLoadResult) const
```

AST · строки 29–40

```
31 Объявляет — IChunkDataAccess* Result = nullptr;
32 Если (TxLoadFromFile.Num())
34   Объявляет — FTxLoadFromFile LoadFromFileResult = TxLoadFromFile.Pop();
35   Записывает в Result значение LoadFromFileResult.Get<0>()
36   Записывает в OutLoadResult значение LoadFromFileResult.Get<1>()
38 Вызывает RxLoadFromFile.Emplace(Filename, OutLoadResult)
39 Возвращает Result
```

<a id="sym-1500708"></a>

## BuildPatchServices::FMockChunkDataSerialization::SaveToFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkDataSerialization.mock.h, строка 42 · function

```
EChunkSaveResult BuildPatchServices::FMockChunkDataSerialization::SaveToFile(const FString & Filename,IChunkDataAccess * ChunkDataAccess) const
```

AST · строки 42–46

```
44 Вызывает RxSaveToFile.Emplace(Filename, ChunkDataAccess)
45 Возвращает EChunkSaveResult::Success
```

<a id="sym-1500709"></a>

## BuildPatchServices::FMockChunkDataSerialization::LoadFromMemory

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkDataSerialization.mock.h, строка 48 · function

```
IChunkDataAccess * BuildPatchServices::FMockChunkDataSerialization::LoadFromMemory(const TArray<uint8> & Memory,EChunkLoadResult & OutLoadResult) const
```

AST · строки 48–59

```
50 Объявляет — IChunkDataAccess* Result = nullptr;
51 Если (TxLoadFromMemory.Num())
53   Объявляет — FTxLoadFromMemory LoadFromMemoryResult = TxLoadFromMemory.Pop();
54   Записывает в Result значение LoadFromMemoryResult.Get<0>()
55   Записывает в OutLoadResult значение LoadFromMemoryResult.Get<1>()
57 Вызывает RxLoadFromMemory.Emplace(Memory, OutLoadResult)
58 Возвращает Result
```

<a id="sym-1500710"></a>

## BuildPatchServices::FMockChunkDataSerialization::SaveToMemory

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkDataSerialization.mock.h, строка 61 · function

```
EChunkSaveResult BuildPatchServices::FMockChunkDataSerialization::SaveToMemory(TArray<uint8> & Memory,IChunkDataAccess * ChunkDataAccess) const
```

AST · строки 61–65

```
63 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockChunkDataSerialization::SaveToMemory")
64 Возвращает EChunkSaveResult::SerializationError
```

<a id="sym-1500711"></a>

## BuildPatchServices::FMockChunkDataSerialization::LoadFromArchive

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkDataSerialization.mock.h, строка 67 · function

```
IChunkDataAccess * BuildPatchServices::FMockChunkDataSerialization::LoadFromArchive(FArchive & Archive,EChunkLoadResult & OutLoadResult) const
```

AST · строки 67–78

```
69 Объявляет — IChunkDataAccess* Result = nullptr;
70 Если (TxLoadFromArchive.Num())
72   Объявляет — FTxLoadFromFile LoadFromArchiveResult = TxLoadFromArchive.Pop();
73   Записывает в Result значение LoadFromArchiveResult.Get<0>()
74   Записывает в OutLoadResult значение LoadFromArchiveResult.Get<1>()
76 Вызывает RxLoadFromArchive.Emplace(OutLoadResult)
77 Возвращает Result
```

<a id="sym-1500712"></a>

## BuildPatchServices::FMockChunkDataSerialization::SaveToArchive

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkDataSerialization.mock.h, строка 80 · function

```
EChunkSaveResult BuildPatchServices::FMockChunkDataSerialization::SaveToArchive(FArchive & Archive,IChunkDataAccess * ChunkDataAccess) const
```

AST · строки 80–89

```
82 Объявляет — EChunkSaveResult Result = EChunkSaveResult::Success;
83 Если (SaveToArchiveFunc)
85   Записывает в Result значение SaveToArchiveFunc(Archive, ChunkDataAccess)
87 Вызывает RxSaveToArchive.Emplace(ChunkDataAccess)
88 Возвращает Result
```

<a id="sym-1500713"></a>

## BuildPatchServices::FMockChunkDataSerialization::InjectShaToChunkData

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkDataSerialization.mock.h, строка 91 · function

```
bool BuildPatchServices::FMockChunkDataSerialization::InjectShaToChunkData(TArray<uint8> & Memory,const FSHAHash & ShaHashData) const
```

AST · строки 91–95

```
93 Вызывает RxInjectShaToChunkData.Emplace(Memory, ShaHashData)
94 Возвращает true
```

<a id="sym-1500714"></a>

## BuildPatchServices::FMockChunkDataSerialization::ValidateAndRead

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkDataSerialization.mock.h, строка 97 · function

```
bool BuildPatchServices::FMockChunkDataSerialization::ValidateAndRead(FArchive & InArchive,FMutableMemoryView InDestinationBuffer,FChunkHeader & OutHeader,FUniqueBuffer & OutCompressedBuffer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–100

```
99 Возвращает false
```

<a id="sym-1500715"></a>

## BuildPatchServices::FMockChunkDataSerialization::DecompressAndDecryptValidatedRead

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkDataSerialization.mock.h, строка 101 · function

```
bool BuildPatchServices::FMockChunkDataSerialization::DecompressAndDecryptValidatedRead(const FChunkHeader & InHeader,FMutableMemoryView InDestionationBuffer,const FUniqueBuffer & InCompressedBuffer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–104

```
103 Возвращает false
```

<a id="sym-1500716"></a>

## BuildPatchServices::FMockChunkEvictionPolicy::Query

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkEvictionPolicy.mock.h, строка 18 · function

```
void BuildPatchServices::FMockChunkEvictionPolicy::Query(const TMap<FGuid,TUniquePtr<IChunkDataAccess>> & CurrentMap,int32 DesiredMax,TSet<FGuid> & OutCleanable,TSet<FGuid> & OutBootable) const
```

AST · строки 18–23

```
20 Записывает в OutCleanable значение Cleanable
21 Записывает в OutBootable значение Bootable
22 Вызывает RxQuery.Emplace(FStatsCollector::GetSeconds(), CurrentMapToKeySet(CurrentMap), DesiredMax, OutCleanable, OutBootable)
```

<a id="sym-1500717"></a>

## BuildPatchServices::FMockChunkEvictionPolicy::CurrentMapToKeySet

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkEvictionPolicy.mock.h, строка 26 · function

```
TSet<FGuid> BuildPatchServices::FMockChunkEvictionPolicy::CurrentMapToKeySet(const TMap<FGuid,TUniquePtr<IChunkDataAccess>> & CurrentMap) const
```

AST · строки 26–31

```
28 Объявляет — TArray<FGuid> Result;
29 Вызывает CurrentMap.GetKeys(Result)
30 Возвращает TSet<FGuid>(MoveTemp(Result))
```

<a id="sym-1500718"></a>

## BuildPatchServices::FMockChunkStore::Put

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkStore.mock.h, строка 23 · function

```
void BuildPatchServices::FMockChunkStore::Put(const FGuid & DataId,TUniquePtr<IChunkDataAccess> ChunkData)
```

AST · строки 23–26

```
25 Вызывает RxPut.Emplace(FStatsCollector::GetSeconds(), DataId)
```

<a id="sym-1500719"></a>

## BuildPatchServices::FMockChunkStore::Get

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkStore.mock.h, строка 28 · function

```
IChunkDataAccess * BuildPatchServices::FMockChunkStore::Get(const FGuid & DataId)
```

AST · строки 28–32

```
30 Вызывает RxGet.Emplace(FStatsCollector::GetSeconds(), nullptr, DataId)
31 Возвращает nullptr
```

<a id="sym-1500720"></a>

## BuildPatchServices::FMockChunkStore::Remove

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkStore.mock.h, строка 34 · function

```
TUniquePtr<IChunkDataAccess> BuildPatchServices::FMockChunkStore::Remove(const FGuid & DataId)
```

AST · строки 34–38

```
36 Вызывает RxRemove.Emplace(FStatsCollector::GetSeconds(), DataId)
37 Возвращает TUniquePtr<IChunkDataAccess>()
```

<a id="sym-1500721"></a>

## BuildPatchServices::FMockChunkStore::GetSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkStore.mock.h, строка 40 · function

```
int32 BuildPatchServices::FMockChunkStore::GetSize() const
```

AST · строки 40–44

```
42 Вызывает RxGetSize.Emplace(FStatsCollector::GetSeconds(), INDEX_NONE)
43 Возвращает INDEX_NONE
```

<a id="sym-1500722"></a>

## BuildPatchServices::FMockChunkStore::SetLostChunkCallback

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ChunkStore.mock.h, строка 46 · function

```
void BuildPatchServices::FMockChunkStore::SetLostChunkCallback(TFunction<void (const FGuid &)> Callback)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockChunkStore::SetLostChunkCallback". Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockChunkStore::SetLostChunkCallback")
```

<a id="sym-1500723"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadRequested

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 30 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadRequested(const FGuid & ChunkId)
```

AST · строки 30–33

```
32 Вызывает RxDownloadRequested.Emplace(FStatsCollector::GetSeconds(), ChunkId)
```

<a id="sym-1500724"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadSuccess

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 35 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadSuccess(const FGuid & ChunkId)
```

AST · строки 35–38

```
37 Вызывает RxDownloadSuccess.Emplace(FStatsCollector::GetSeconds(), ChunkId)
```

<a id="sym-1500725"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadFailed

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 40 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadFailed(const FGuid & ChunkId,const FString & Url)
```

AST · строки 40–43

```
42 Вызывает RxDownloadFailed.Emplace(FStatsCollector::GetSeconds(), ChunkId, Url)
```

<a id="sym-1500726"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadCorrupt

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 45 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadCorrupt(const FGuid & ChunkId,const FString & Url,EChunkLoadResult LoadResult)
```

AST · строки 45–48

```
47 Вызывает RxDownloadCorrupt.Emplace(FStatsCollector::GetSeconds(), ChunkId, Url, LoadResult)
```

<a id="sym-1500727"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 50 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadAborted(const FGuid & ChunkId,const FString & Url,double DownloadTimeMean,double DownloadTimeStd,double DownloadTime,double BreakingPoint)
```

AST · строки 50–53

```
52 Вызывает RxDownloadAborted.Emplace(FStatsCollector::GetSeconds(), ChunkId, Url, DownloadTimeMean, DownloadTimeStd, DownloadTime, BreakingPoint)
```

<a id="sym-1500728"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnReceivedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 55 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnReceivedDataUpdated(int64 TotalBytes)
```

AST · строки 55–58

```
57 Вызывает RxReceivedDataUpdated.Emplace(FStatsCollector::GetSeconds(), TotalBytes)
```

<a id="sym-1500729"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnRequiredDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 60 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnRequiredDataUpdated(int64 TotalBytes)
```

AST · строки 60–63

```
62 Вызывает RxRequiredDataUpdated.Emplace(FStatsCollector::GetSeconds(), TotalBytes)
```

<a id="sym-1500730"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadHealthUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 65 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnDownloadHealthUpdated(EBuildPatchDownloadHealth DownloadHealth)
```

AST · строки 65–68

```
67 Вызывает RxDownloadHealthUpdated.Emplace(FStatsCollector::GetSeconds(), DownloadHealth)
```

<a id="sym-1500731"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnSuccessRateUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 70 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnSuccessRateUpdated(float SuccessRate)
```

AST · строки 70–73

```
72 Вызывает RxSuccessRateUpdated.Emplace(FStatsCollector::GetSeconds(), SuccessRate)
```

<a id="sym-1500732"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnActiveRequestCountUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 75 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnActiveRequestCountUpdated(uint32 RequestCount)
```

AST · строки 75–78

```
77 Вызывает RxActiveRequestCountUpdated.Emplace(FStatsCollector::GetSeconds(), RequestCount)
```

<a id="sym-1500733"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnActiveRequestCountAvgUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 80 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnActiveRequestCountAvgUpdated(int32 AverageRequestCount)
```

AST · строки 80–83

```
82 Вызывает RxActiveRequestCountAverageUpdated.Emplace(FStatsCollector::GetSeconds(), AverageRequestCount)
```

<a id="sym-1500734"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnAcceptedNewRequirements

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 85 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnAcceptedNewRequirements(const TSet<FGuid> & ChunkIds)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-1500735"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnChunkDecrypted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 89 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnChunkDecrypted(uint64 DecryptionCycles)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1500736"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnCloudDirectoryDataReceived

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 93 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnCloudDirectoryDataReceived(const FString & CloudDirectory,uint64 ReceivedData)
```

AST · строки 93–96

```
95 Вызывает RxCloudDirectoryDataReceived.Emplace(FStatsCollector::GetSeconds(), CloudDirectory, ReceivedData)
```

<a id="sym-1500737"></a>

## BuildPatchServices::FMockCloudChunkSourceStat::OnCloudDirectoryError

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CloudChunkSourceStat.mock.h, строка 98 · function

```
void BuildPatchServices::FMockCloudChunkSourceStat::OnCloudDirectoryError(const FString & CloudDirectory)
```

AST · строки 98–101

```
100 Вызывает RxCloudDirectoryError.Emplace(FStatsCollector::GetSeconds(), CloudDirectory)
```

<a id="sym-1500738"></a>

## BuildPatchServices::FMockCrypto::IsAvailable

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Crypto.mock.h, строка 15 · function

```
bool BuildPatchServices::FMockCrypto::IsAvailable() const
```

AST · строки 15–19

```
17 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockCrypto::IsAvailable")
18 Возвращает false
```

<a id="sym-1500739"></a>

## BuildPatchServices::FMockCrypto::IsValidKey_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Crypto.mock.h, строка 21 · function

```
bool BuildPatchServices::FMockCrypto::IsValidKey_AES_256_GCM(const TArrayView<const uint8> Key) const
```

AST · строки 21–25

```
23 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockCrypto::IsValidKey_AES_256_GCM")
24 Возвращает false
```

<a id="sym-1500740"></a>

## BuildPatchServices::FMockCrypto::Encrypt_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Crypto.mock.h, строка 27 · function

```
TArray<uint8> BuildPatchServices::FMockCrypto::Encrypt_AES_256_GCM(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,TArray<uint8> & OutAuthTag,bool & OutResult) const
```

AST · строки 27–31

```
29 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockCrypto::Encrypt_AES_256_GCM")
30 Возвращает {}
```

<a id="sym-1500741"></a>

## BuildPatchServices::FMockCrypto::Decrypt_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Crypto.mock.h, строка 33 · function

```
TArray<uint8> BuildPatchServices::FMockCrypto::Decrypt_AES_256_GCM(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,const TArrayView<const uint8> AuthTag,bool & OutResult) const
```

AST · строки 33–37

```
35 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockCrypto::Decrypt_AES_256_GCM")
36 Возвращает {}
```

<a id="sym-1500742"></a>

## BuildPatchServices::FMockCrypto::CreateRandomBytes

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Crypto.mock.h, строка 39 · function

```
bool BuildPatchServices::FMockCrypto::CreateRandomBytes(const TArrayView<uint8> OutData) const
```

AST · строки 39–43

```
41 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockCrypto::CreateRandomBytes")
42 Возвращает false
```

<a id="sym-1500743"></a>

## BuildPatchServices::FMockCyclesProvider::GetCycles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CyclesProvider.mock.inl, строка 17 · function

```
uint64 BuildPatchServices::FMockCyclesProvider::GetCycles()
```

AST · строки 17–21

```
19 Вызывает RxGetCycles.Emplace(FStatsCollector::GetSeconds(), CurrentCycles)
20 Возвращает CurrentCycles
```

<a id="sym-1500744"></a>

## BuildPatchServices::FMockCyclesProvider::CyclesToSeconds

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CyclesProvider.mock.inl, строка 23 · function

```
double BuildPatchServices::FMockCyclesProvider::CyclesToSeconds(uint64 Cycles)
```

AST · строки 23–28

```
25 Объявляет — double Seconds = double(Cycles) * SecondsPerCycle;
26 Вызывает RxCyclesToSeconds.Emplace(FStatsCollector::GetSeconds(), Seconds, Cycles)
27 Возвращает Seconds
```

<a id="sym-1500745"></a>

## BuildPatchServices::FMockCyclesProvider::Reset

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/CyclesProvider.mock.inl, строка 30 · function

```
void BuildPatchServices::FMockCyclesProvider::Reset()
```

AST · строки 30–36

```
32 Вызывает RxGetCycles.Reset()
33 Вызывает RxCyclesToSeconds.Reset()
34 Записывает в CurrentCycles значение 0
35 Записывает в SecondsPerCycle значение 1.0 / 100.0
```

<a id="sym-1500746"></a>

## BuildPatchServices::FMockDownload::RequestSuccessful

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Download.mock.h, строка 15 · function

```
bool BuildPatchServices::FMockDownload::RequestSuccessful() const
```

AST · строки 15–18

```
17 Возвращает bSuccess
```

<a id="sym-1500747"></a>

## BuildPatchServices::FMockDownload::ResponseSuccessful

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Download.mock.h, строка 20 · function

```
bool BuildPatchServices::FMockDownload::ResponseSuccessful() const
```

AST · строки 20–23

```
22 Возвращает bSuccess && EHttpResponseCodes::IsOk(ResponseCode)
```

<a id="sym-1500748"></a>

## BuildPatchServices::FMockDownload::GetResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Download.mock.h, строка 25 · function

```
int32 BuildPatchServices::FMockDownload::GetResponseCode() const
```

AST · строки 25–28

```
27 Возвращает ResponseCode
```

<a id="sym-1500749"></a>

## BuildPatchServices::FMockDownload::GetData

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Download.mock.h, строка 30 · function

```
const TArray<uint8> & BuildPatchServices::FMockDownload::GetData() const
```

Границы Ctags · строки 30–33

```
32 Возвращает Data
```

<a id="sym-1500750"></a>

## BuildPatchServices::FMockDownloadConnectionCount::FMockDownloadConnectionCount

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadConnectionCount.mock.h, строка 15 · function

```
BuildPatchServices::FMockDownloadConnectionCount::FMockDownloadConnectionCount(uint32 InCount)
```

AST · строки 15–19

```
16 Инициализирует — : Count(InCount)
17 Пустое тело функции.
```

<a id="sym-1500751"></a>

## BuildPatchServices::FMockDownloadConnectionCount::FMockDownloadConnectionCount

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadConnectionCount.mock.h, строка 20 · function

```
BuildPatchServices::FMockDownloadConnectionCount::FMockDownloadConnectionCount()
```

AST · строки 20–24

```
21 Инициализирует — :Count(8)
22 Пустое тело функции.
```

<a id="sym-1500752"></a>

## BuildPatchServices::FMockDownloadConnectionCount::GetAdjustedCount

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadConnectionCount.mock.h, строка 25 · function

```
uint32 BuildPatchServices::FMockDownloadConnectionCount::GetAdjustedCount(uint32 NumProcessing,EBuildPatchDownloadHealth CurrentHealth)
```

AST · строки 25–25

```
25 Возвращает Count
```

<a id="sym-1500753"></a>

## BuildPatchServices::FMockDownloadConnectionCount::SetConnectionScaling

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadConnectionCount.mock.h, строка 26 · function

```
void BuildPatchServices::FMockDownloadConnectionCount::SetConnectionScaling(bool bInEnableScaling)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1500754"></a>

## BuildPatchServices::FMockDownloadService::FMockDownloadService

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadService.mock.h, строка 19 · function

```
BuildPatchServices::FMockDownloadService::FMockDownloadService()
```

AST · строки 19–22

```
20 Инициализирует — : Count(0)
21 Пустое тело функции.
```

<a id="sym-1500755"></a>

## BuildPatchServices::FMockDownloadService::RequestFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadService.mock.h, строка 24 · function

```
bool BuildPatchServices::FMockDownloadService::RequestFile(const FString & FileUri,const FDownloadCompleteDelegate & OnCompleteDelegate,const FDownloadProgressDelegate & OnProgressDelegate,int32 * OutRequestId=nullptr)
```

AST · строки 24–34

```
26 Объявляет — FScopeLock ScopeLock(&ThreadLock);
27 Объявляет — bool bSuccess = false;
28 Если (RequestFileFunc)
30   Записывает в bSuccess значение RequestFileFunc(FileUri, OnCompleteDelegate, OnProgressDelegate, OutRequestId)
32 Вызывает RxRequestFile.Emplace(FStatsCollector::GetSeconds(), OutRequestId ? *OutRequestId : -1, FileUri, OnCompleteDelegate, OnProgressDelegate)
33 Возвращает bSuccess
```

<a id="sym-1500756"></a>

## BuildPatchServices::FMockDownloadService::RequestFileWithHeaders

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadService.mock.h, строка 36 · function

```
bool BuildPatchServices::FMockDownloadService::RequestFileWithHeaders(const FString & FileUri,const TMap<FString,FString> & Headers,const FDownloadCompleteDelegate & OnCompleteDelegate,const FDownloadProgressDelegate & OnProgressDelegate,int32 * OutRequestId=nullptr)
```

Возвращает результат RequestFile с аргументами FileUri, OnCompleteDelegate, OnProgressDelegate, OutRequestId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает RequestFile(FileUri, OnCompleteDelegate, OnProgressDelegate, OutRequestId)
```

<a id="sym-1500757"></a>

## BuildPatchServices::FMockDownloadService::RequestCancel

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadService.mock.h, строка 41 · function

```
void BuildPatchServices::FMockDownloadService::RequestCancel(int32 RequestId)
```

AST · строки 41–49

```
43 Объявляет — FScopeLock ScopeLock(&ThreadLock);
44 Если (RequestCancelFunc)
46   Вызывает RequestCancelFunc(RequestId)
48 Вызывает RxRequestCancel.Emplace(FStatsCollector::GetSeconds(), RequestId)
```

<a id="sym-1500758"></a>

## BuildPatchServices::FMockDownloadService::RequestAbandon

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadService.mock.h, строка 51 · function

```
void BuildPatchServices::FMockDownloadService::RequestAbandon(int32 RequestId)
```

AST · строки 51–59

```
53 Объявляет — FScopeLock ScopeLock(&ThreadLock);
54 Если (RequestCancelFunc)
56   Вызывает RequestCancelFunc(RequestId)
58 Вызывает RxRequestCancel.Emplace(FStatsCollector::GetSeconds(), RequestId)
```

<a id="sym-1500759"></a>

## BuildPatchServices::FMockDownloadServiceStat::OnDownloadStarted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadServiceStat.mock.h, строка 20 · function

```
void BuildPatchServices::FMockDownloadServiceStat::OnDownloadStarted(int32 RequestId,const FString & Uri)
```

AST · строки 20–23

```
22 Вызывает RxDownloadStarted.Emplace(FStatsCollector::GetSeconds(), RequestId, Uri)
```

<a id="sym-1500760"></a>

## BuildPatchServices::FMockDownloadServiceStat::OnDownloadProgress

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadServiceStat.mock.h, строка 25 · function

```
void BuildPatchServices::FMockDownloadServiceStat::OnDownloadProgress(int32 RequestId,uint64 BytesReceived)
```

AST · строки 25–28

```
27 Вызывает RxDownloadProgress.Emplace(FStatsCollector::GetSeconds(), RequestId, BytesReceived)
```

<a id="sym-1500761"></a>

## BuildPatchServices::FMockDownloadServiceStat::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/DownloadServiceStat.mock.h, строка 30 · function

```
void BuildPatchServices::FMockDownloadServiceStat::OnDownloadComplete(const FDownloadRecord & DownloadRecord)
```

AST · строки 30–33

```
32 Вызывает RxDownloadComplete.Emplace(FStatsCollector::GetSeconds(), DownloadRecord)
```

<a id="sym-1500762"></a>

## BuildPatchServices::FMockFileConstructorStat::OnResumeStarted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileConstructorStat.mock.h, строка 24 · function

```
void BuildPatchServices::FMockFileConstructorStat::OnResumeStarted()
```

AST · строки 24–27

```
26 Вызывает RxResumeStarted.Emplace(FStatsCollector::GetSeconds())
```

<a id="sym-1500763"></a>

## BuildPatchServices::FMockFileConstructorStat::OnResumeCompleted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileConstructorStat.mock.h, строка 29 · function

```
void BuildPatchServices::FMockFileConstructorStat::OnResumeCompleted()
```

AST · строки 29–32

```
31 Вызывает RxResumeCompleted.Emplace(FStatsCollector::GetSeconds())
```

<a id="sym-1500764"></a>

## BuildPatchServices::FMockFileConstructorStat::OnFileStarted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileConstructorStat.mock.h, строка 34 · function

```
void BuildPatchServices::FMockFileConstructorStat::OnFileStarted(const FString & Filename,int64 FileSize)
```

AST · строки 34–37

```
36 Вызывает RxFileStarted.Emplace(FStatsCollector::GetSeconds(), Filename, FileSize)
```

<a id="sym-1500765"></a>

## BuildPatchServices::FMockFileConstructorStat::OnFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileConstructorStat.mock.h, строка 39 · function

```
void BuildPatchServices::FMockFileConstructorStat::OnFileProgress(const FString & Filename,int64 TotalBytes)
```

AST · строки 39–42

```
41 Вызывает RxFileProgress.Emplace(FStatsCollector::GetSeconds(), Filename, TotalBytes)
```

<a id="sym-1500766"></a>

## BuildPatchServices::FMockFileConstructorStat::OnFileCompleted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileConstructorStat.mock.h, строка 44 · function

```
void BuildPatchServices::FMockFileConstructorStat::OnFileCompleted(const FString & Filename,bool bSuccess)
```

AST · строки 44–47

```
46 Вызывает RxFileCompleted.Emplace(FStatsCollector::GetSeconds(), Filename, bSuccess)
```

<a id="sym-1500767"></a>

## BuildPatchServices::FMockFileConstructorStat::OnProcessedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileConstructorStat.mock.h, строка 49 · function

```
void BuildPatchServices::FMockFileConstructorStat::OnProcessedDataUpdated(int64 TotalBytes)
```

AST · строки 49–52

```
51 Вызывает RxProcessedDataUpdated.Emplace(FStatsCollector::GetSeconds(), TotalBytes)
```

<a id="sym-1500768"></a>

## BuildPatchServices::FMockFileConstructorStat::OnTotalRequiredUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileConstructorStat.mock.h, строка 54 · function

```
void BuildPatchServices::FMockFileConstructorStat::OnTotalRequiredUpdated(int64 TotalBytes)
```

AST · строки 54–57

```
56 Вызывает RxTotalRequiredUpdated.Emplace(FStatsCollector::GetSeconds(), TotalBytes)
```

<a id="sym-1500769"></a>

## BuildPatchServices::FMockFileSystem::CreateFileReader

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 28 · function

```
TUniquePtr<FArchive> BuildPatchServices::FMockFileSystem::CreateFileReader(const TCHAR * Filename,EReadFlags ReadFlags=EReadFlags::None) const
```

AST · строки 28–34

```
30 Объявляет — FScopeLock ScopeLock(&ThreadLock);
31 Объявляет — TUniquePtr<FArchive> Reader(new FMemoryReader(ReadFile));
32 Вызывает RxCreateFileReader.Emplace(FStatsCollector::GetSeconds(), Reader.Get(), Filename, ReadFlags)
33 Возвращает Reader
```

<a id="sym-1500770"></a>

## BuildPatchServices::FMockFileSystem::CreateFileReaderEx

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 36 · function

```
TUniquePtr<FArchive> BuildPatchServices::FMockFileSystem::CreateFileReaderEx(const TCHAR * Filename,EReadFlags ReadFlags,IFileHandle ** OutHandle) const
```

AST · строки 36–40

```
38 Вызывает check(OutHandle == nullptr)
39 Возвращает CreateFileReader(Filename, ReadFlags)
```

<a id="sym-1500771"></a>

## BuildPatchServices::FMockFileSystem::CreateFileWriter

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 42 · function

```
TUniquePtr<FArchive> BuildPatchServices::FMockFileSystem::CreateFileWriter(const TCHAR * Filename,EWriteFlags WriteFlags=EWriteFlags::None) const
```

AST · строки 42–48

```
44 Объявляет — FScopeLock ScopeLock(&ThreadLock);
45 Объявляет — TUniquePtr<FArchive> Writer(new FMemoryWriter(WriteFile));
46 Вызывает RxCreateFileWriter.Emplace(FStatsCollector::GetSeconds(), Writer.Get(), Filename, WriteFlags)
47 Возвращает Writer
```

<a id="sym-1500772"></a>

## BuildPatchServices::FMockFileSystem::LoadFileToString

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 50 · function

```
bool BuildPatchServices::FMockFileSystem::LoadFileToString(const TCHAR * Filename,FString & Contents) const
```

AST · строки 50–54

```
52 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::LoadFileToString")
53 Возвращает false
```

<a id="sym-1500773"></a>

## BuildPatchServices::FMockFileSystem::SaveStringToFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 56 · function

```
bool BuildPatchServices::FMockFileSystem::SaveStringToFile(const TCHAR * Filename,const FString & Contents) const
```

AST · строки 56–60

```
58 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::SaveStringToFile")
59 Возвращает false
```

<a id="sym-1500774"></a>

## BuildPatchServices::FMockFileSystem::LoadFileToArray

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 62 · function

```
bool BuildPatchServices::FMockFileSystem::LoadFileToArray(const TCHAR * Filename,TArray<uint8> & Contents) const
```

AST · строки 62–66

```
64 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::LoadFileToArray")
65 Возвращает false
```

<a id="sym-1500775"></a>

## BuildPatchServices::FMockFileSystem::SaveArrayToFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 68 · function

```
bool BuildPatchServices::FMockFileSystem::SaveArrayToFile(const TCHAR * Filename,const TArray<uint8> & Contents) const
```

AST · строки 68–72

```
70 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::SaveArrayToFile")
71 Возвращает false
```

<a id="sym-1500776"></a>

## BuildPatchServices::FMockFileSystem::DirectoryExists

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 74 · function

```
bool BuildPatchServices::FMockFileSystem::DirectoryExists(const TCHAR * DirectoryPath) const
```

AST · строки 74–78

```
76 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::DirectoryExists")
77 Возвращает false
```

<a id="sym-1500777"></a>

## BuildPatchServices::FMockFileSystem::MakeDirectory

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 80 · function

```
bool BuildPatchServices::FMockFileSystem::MakeDirectory(const TCHAR * DirectoryPath) const
```

AST · строки 80–84

```
82 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::MakeDirectory")
83 Возвращает false
```

<a id="sym-1500778"></a>

## BuildPatchServices::FMockFileSystem::DeleteDirectoryRecursively

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 86 · function

```
bool BuildPatchServices::FMockFileSystem::DeleteDirectoryRecursively(const TCHAR * DirectoryPath) const
```

AST · строки 86–90

```
88 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::DeleteDirectoryRecursively")
89 Возвращает false
```

<a id="sym-1500779"></a>

## BuildPatchServices::FMockFileSystem::DeleteFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 92 · function

```
bool BuildPatchServices::FMockFileSystem::DeleteFile(const TCHAR * Filename) const
```

AST · строки 92–96

```
94 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::DeleteFile")
95 Возвращает false
```

<a id="sym-1500780"></a>

## BuildPatchServices::FMockFileSystem::MoveFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 98 · function

```
bool BuildPatchServices::FMockFileSystem::MoveFile(const TCHAR * FileDest,const TCHAR * FileSource,bool bDoNotRetryOrError) const
```

AST · строки 98–102

```
100 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::MoveFile")
101 Возвращает false
```

<a id="sym-1500781"></a>

## BuildPatchServices::FMockFileSystem::CopyFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 104 · function

```
bool BuildPatchServices::FMockFileSystem::CopyFile(const TCHAR * FileDest,const TCHAR * FileSource) const
```

AST · строки 104–108

```
106 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::CopyFile")
107 Возвращает false
```

<a id="sym-1500782"></a>

## BuildPatchServices::FMockFileSystem::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 110 · function

```
bool BuildPatchServices::FMockFileSystem::GetFileSize(const TCHAR * Filename,int64 & OutFileSize) const
```

AST · строки 110–119

```
112 Записывает в OutFileSize значение -1
113 Если (FileSizes.Contains(Filename))
115   Записывает в OutFileSize значение FileSizes[Filename]
117 Вызывает RxGetFileSize.Emplace(FStatsCollector::GetSeconds(), Filename, OutFileSize)
118 Возвращает OutFileSize >= 0
```

<a id="sym-1500783"></a>

## BuildPatchServices::FMockFileSystem::GetAttributes

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 121 · function

```
bool BuildPatchServices::FMockFileSystem::GetAttributes(const TCHAR * Filename,EAttributeFlags & OutFileAttributes) const
```

AST · строки 121–130

```
123 Записывает в OutFileAttributes значение EAttributeFlags::None
124 Если (FileAttributes.Contains(Filename))
126   Записывает в OutFileAttributes значение FileAttributes[Filename]
128 Вызывает RxGetAttributes.Emplace(FStatsCollector::GetSeconds(), Filename, OutFileAttributes)
129 Возвращает true
```

<a id="sym-1500784"></a>

## BuildPatchServices::FMockFileSystem::GetTimeStamp

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 132 · function

```
bool BuildPatchServices::FMockFileSystem::GetTimeStamp(const TCHAR * Path,FDateTime & TimeStamp) const
```

AST · строки 132–136

```
134 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::GetTimeStamp")
135 Возвращает false
```

<a id="sym-1500785"></a>

## BuildPatchServices::FMockFileSystem::SetReadOnly

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 138 · function

```
bool BuildPatchServices::FMockFileSystem::SetReadOnly(const TCHAR * Filename,bool bIsReadOnly) const
```

AST · строки 138–142

```
140 Вызывает RxSetReadOnly.Emplace(FStatsCollector::GetSeconds(), Filename, bIsReadOnly)
141 Возвращает true
```

<a id="sym-1500786"></a>

## BuildPatchServices::FMockFileSystem::SetCompressed

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 144 · function

```
bool BuildPatchServices::FMockFileSystem::SetCompressed(const TCHAR * Filename,bool bIsCompressed) const
```

AST · строки 144–148

```
146 Вызывает RxSetCompressed.Emplace(FStatsCollector::GetSeconds(), Filename, bIsCompressed)
147 Возвращает true
```

<a id="sym-1500787"></a>

## BuildPatchServices::FMockFileSystem::SetExecutable

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 150 · function

```
bool BuildPatchServices::FMockFileSystem::SetExecutable(const TCHAR * Filename,bool bIsExecutable) const
```

AST · строки 150–154

```
152 Вызывает RxSetExecutable.Emplace(FStatsCollector::GetSeconds(), Filename, bIsExecutable)
153 Возвращает true
```

<a id="sym-1500788"></a>

## BuildPatchServices::FMockFileSystem::SetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 156 · function

```
bool BuildPatchServices::FMockFileSystem::SetFileSize(const TCHAR * Filename,int64 FileSize) const
```

AST · строки 156–160

```
158 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::SetFileSize")
159 Возвращает false
```

<a id="sym-1500789"></a>

## BuildPatchServices::FMockFileSystem::FileExists

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 162 · function

```
bool BuildPatchServices::FMockFileSystem::FileExists(const TCHAR * Filename) const
```

AST · строки 162–166

```
164 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::FileExists")
165 Возвращает true
```

<a id="sym-1500790"></a>

## BuildPatchServices::FMockFileSystem::FindFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 168 · function

```
void BuildPatchServices::FMockFileSystem::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension) const
```

AST · строки 168–172

```
170 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::FindFiles")
171 Завершает вызов без значения
```

<a id="sym-1500791"></a>

## BuildPatchServices::FMockFileSystem::FindFilesRecursively

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 174 · function

```
void BuildPatchServices::FMockFileSystem::FindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension,bool bFollowSymlinks=true) const
```

AST · строки 174–178

```
176 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::FindFilesRecursively")
177 Завершает вызов без значения
```

<a id="sym-1500792"></a>

## BuildPatchServices::FMockFileSystem::ParallelFindFilesRecursively

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 180 · function

```
void BuildPatchServices::FMockFileSystem::ParallelFindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr,EAsyncExecution AsyncExecution=EAsyncExecution::ThreadPool,bool bFollowSymlinks=true) const
```

Передаёт управление FindFilesRecursively с аргументами FoundFiles, Directory, FileExtension, bFollowSymlinks. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает FindFilesRecursively(FoundFiles, Directory, FileExtension, bFollowSymlinks)
```

<a id="sym-1500793"></a>

## BuildPatchServices::FMockFileSystem::GetStatData

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 185 · function

```
FFileStatData BuildPatchServices::FMockFileSystem::GetStatData(const TCHAR * FilenameOrDirectory) const
```

AST · строки 185–204

```
187 Если (!FileExists(FilenameOrDirectory))
189   Возвращает {}
191 Объявляет — FFileStatData Result;
192 Записывает в Result.bIsDirectory значение false
193 Записывает в Result.bIsValid значение true
195 Обновляет Result.bIsValid операцией &= с GetFileSize(FilenameOrDirectory, Result.FileSize)
196 Обновляет Result.bIsValid операцией &= с GetTimeStamp(FilenameOrDirectory, Result.ModificationTime)
197 Записывает в Result.AccessTime значение Result.ModificationTime
198 Записывает в Result.CreationTime значение Result.ModificationTime
200 Объявляет — EAttributeFlags Attributes;
201 Обновляет Result.bIsValid операцией &= с GetAttributes(FilenameOrDirectory, Attributes)
202 Записывает в Result.bIsReadOnly значение EnumHasAllFlags(Attributes, EAttributeFlags::ReadOnly)
203 Возвращает Result
```

<a id="sym-1500794"></a>

## BuildPatchServices::FMockFileSystem::GetAllowedBytesToWriteThrottledStorage

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/FileSystem.mock.h, строка 206 · function

```
int64 BuildPatchServices::FMockFileSystem::GetAllowedBytesToWriteThrottledStorage(const TCHAR * DestinationPath=nullptr) const
```

AST · строки 206–210

```
208 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockFileSystem::GetAllowedBytesToWriteThrottledStorage")
209 Возвращает INT64_MAX
```

<a id="sym-1500795"></a>

## BuildPatchServices::FMockHttpManager::FMockHttpManager

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpManager.mock.h, строка 17 · function

```
BuildPatchServices::FMockHttpManager::FMockHttpManager()
```

AST · строки 17–20

```
18 Инициализирует — : RxCreateRequest(0)
19 Пустое тело функции.
```

<a id="sym-1500796"></a>

## BuildPatchServices::FMockHttpManager::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpManager.mock.h, строка 22 · function

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> BuildPatchServices::FMockHttpManager::CreateRequest()
```

AST · строки 22–26

```
24 Операция — ++RxCreateRequest
25 Возвращает TSharedRef<IHttpRequest, ESPMode::ThreadSafe>(new FMockHttpRequest())
```

<a id="sym-1500797"></a>

## BuildPatchServices::FMockHttpRequest::GetURL

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 19 · function

```
const FString & BuildPatchServices::FMockHttpRequest::GetURL() const
```

Границы Ctags · строки 19–23

```
21 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetURL")
22 Возвращает URL
```

<a id="sym-1500798"></a>

## BuildPatchServices::FMockHttpRequest::OnRequestWillRetry

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 25 · function

```
FHttpRequestWillRetryDelegate & BuildPatchServices::FMockHttpRequest::OnRequestWillRetry()
```

Границы Ctags · строки 25–29

```
27 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::OnRequestWillRetry")
28 Возвращает HttpRequestWillRetryDelegate
```

<a id="sym-1500799"></a>

## BuildPatchServices::FMockHttpRequest::GetURLParameter

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 31 · function

```
FString BuildPatchServices::FMockHttpRequest::GetURLParameter(const FString & ParameterName) const
```

AST · строки 31–35

```
33 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetURLParameter")
34 Возвращает FString()
```

<a id="sym-1500800"></a>

## BuildPatchServices::FMockHttpRequest::GetHeader

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 37 · function

```
FString BuildPatchServices::FMockHttpRequest::GetHeader(const FString & HeaderName) const
```

AST · строки 37–41

```
39 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetHeader")
40 Возвращает FString()
```

<a id="sym-1500801"></a>

## BuildPatchServices::FMockHttpRequest::GetAllHeaders

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 43 · function

```
TArray<FString> BuildPatchServices::FMockHttpRequest::GetAllHeaders() const
```

AST · строки 43–47

```
45 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetAllHeaders")
46 Возвращает TArray<FString>()
```

<a id="sym-1500802"></a>

## BuildPatchServices::FMockHttpRequest::GetContentType

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 49 · function

```
FString BuildPatchServices::FMockHttpRequest::GetContentType() const
```

AST · строки 49–53

```
51 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetContentType")
52 Возвращает FString()
```

<a id="sym-1500803"></a>

## BuildPatchServices::FMockHttpRequest::GetContentLength

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 55 · function

```
uint64 BuildPatchServices::FMockHttpRequest::GetContentLength() const
```

AST · строки 55–59

```
57 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetContentLength")
58 Возвращает uint64()
```

<a id="sym-1500804"></a>

## BuildPatchServices::FMockHttpRequest::GetContent

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 61 · function

```
const TArray<uint8> & BuildPatchServices::FMockHttpRequest::GetContent() const
```

Границы Ctags · строки 61–66

```
63 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetContent")
64 Объявляет — static TArray<uint8> None;
65 Возвращает None
```

<a id="sym-1500805"></a>

## BuildPatchServices::FMockHttpRequest::GetVerb

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 68 · function

```
FString BuildPatchServices::FMockHttpRequest::GetVerb() const
```

AST · строки 68–72

```
70 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetVerb")
71 Возвращает FString()
```

<a id="sym-1500806"></a>

## BuildPatchServices::FMockHttpRequest::GetOption

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 74 · function

```
FString BuildPatchServices::FMockHttpRequest::GetOption(const FName Option) const
```

AST · строки 74–78

```
76 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetOption")
77 Возвращает FString()
```

<a id="sym-1500807"></a>

## BuildPatchServices::FMockHttpRequest::SetVerb

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 80 · function

```
void BuildPatchServices::FMockHttpRequest::SetVerb(const FString & Verb)
```

Передаёт управление RxSetVerb.Emplace с аргументами Verb. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает RxSetVerb.Emplace(Verb)
```

<a id="sym-1500808"></a>

## BuildPatchServices::FMockHttpRequest::SetURL

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 85 · function

```
void BuildPatchServices::FMockHttpRequest::SetURL(const FString & InURL)
```

Передаёт управление RxSetURL.Emplace с аргументами InURL. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает RxSetURL.Emplace(InURL)
```

<a id="sym-1500809"></a>

## BuildPatchServices::FMockHttpRequest::SetOption

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 90 · function

```
void BuildPatchServices::FMockHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::SetOption". Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetOption")
```

<a id="sym-1500810"></a>

## BuildPatchServices::FMockHttpRequest::SetContent

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 95 · function

```
void BuildPatchServices::FMockHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::SetContent". Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetContent")
```

<a id="sym-1500811"></a>

## BuildPatchServices::FMockHttpRequest::SetContent

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 100 · function

```
void BuildPatchServices::FMockHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::SetContent". Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetContent")
```

<a id="sym-1500812"></a>

## BuildPatchServices::FMockHttpRequest::SetContentAsString

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 105 · function

```
void BuildPatchServices::FMockHttpRequest::SetContentAsString(const FString & ContentString)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::SetContentAsString". Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetContentAsString")
```

<a id="sym-1500813"></a>

## BuildPatchServices::FMockHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 110 · function

```
bool BuildPatchServices::FMockHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

AST · строки 110–114

```
112 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetContentAsStreamedFile")
113 Возвращает false
```

<a id="sym-1500814"></a>

## BuildPatchServices::FMockHttpRequest::SetContentFromStream

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 116 · function

```
bool BuildPatchServices::FMockHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

AST · строки 116–120

```
118 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetContentFromStream")
119 Возвращает false
```

<a id="sym-1500815"></a>

## BuildPatchServices::FMockHttpRequest::SetResponseBodyReceiveStream

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 122 · function

```
bool BuildPatchServices::FMockHttpRequest::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

AST · строки 122–126

```
124 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetResponseBodyReceiveStream")
125 Возвращает false
```

<a id="sym-1500816"></a>

## BuildPatchServices::FMockHttpRequest::SetHeader

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 128 · function

```
void BuildPatchServices::FMockHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::SetHeader". Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetHeader")
```

<a id="sym-1500817"></a>

## BuildPatchServices::FMockHttpRequest::AppendToHeader

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 133 · function

```
void BuildPatchServices::FMockHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::AppendToHeader". Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::AppendToHeader")
```

<a id="sym-1500818"></a>

## BuildPatchServices::FMockHttpRequest::SetTimeout

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 138 · function

```
void BuildPatchServices::FMockHttpRequest::SetTimeout(float InTimeoutSecs)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::SetTimeout". Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetTimeout")
```

<a id="sym-1500819"></a>

## BuildPatchServices::FMockHttpRequest::ClearTimeout

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 143 · function

```
void BuildPatchServices::FMockHttpRequest::ClearTimeout()
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::ClearTimeout". Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::ClearTimeout")
```

<a id="sym-1500820"></a>

## BuildPatchServices::FMockHttpRequest::ResetTimeoutStatus

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 148 · function

```
void BuildPatchServices::FMockHttpRequest::ResetTimeoutStatus()
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::ResetTimeoutStatus". Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::ResetTimeoutStatus")
```

<a id="sym-1500821"></a>

## BuildPatchServices::FMockHttpRequest::GetTimeout

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 153 · function

```
TOptional<float> BuildPatchServices::FMockHttpRequest::GetTimeout() const
```

AST · строки 153–157

```
155 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetTimeout")
156 Возвращает TOptional<float>()
```

<a id="sym-1500822"></a>

## BuildPatchServices::FMockHttpRequest::SetActivityTimeout

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 159 · function

```
void BuildPatchServices::FMockHttpRequest::SetActivityTimeout(float InTimeoutSecs)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::SetActivityTimeout". Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetActivityTimeout")
```

<a id="sym-1500823"></a>

## BuildPatchServices::FMockHttpRequest::ProcessRequestUntilComplete

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 164 · function

```
void BuildPatchServices::FMockHttpRequest::ProcessRequestUntilComplete()
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-1500824"></a>

## BuildPatchServices::FMockHttpRequest::ProcessRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 168 · function

```
bool BuildPatchServices::FMockHttpRequest::ProcessRequest()
```

AST · строки 168–172

```
170 Операция — ++RxProcessRequest
171 Возвращает true
```

<a id="sym-1500825"></a>

## BuildPatchServices::FMockHttpRequest::OnProcessRequestComplete

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 174 · function

```
FHttpRequestCompleteDelegate & BuildPatchServices::FMockHttpRequest::OnProcessRequestComplete()
```

Границы Ctags · строки 174–177

```
176 Возвращает HttpRequestCompleteDelegate
```

<a id="sym-1500826"></a>

## BuildPatchServices::FMockHttpRequest::OnRequestProgress64

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 179 · function

```
FHttpRequestProgressDelegate64 & BuildPatchServices::FMockHttpRequest::OnRequestProgress64()
```

Границы Ctags · строки 179–182

```
181 Возвращает HttpRequestProgressDelegate64
```

<a id="sym-1500827"></a>

## BuildPatchServices::FMockHttpRequest::OnStatusCodeReceived

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 184 · function

```
FHttpRequestStatusCodeReceivedDelegate & BuildPatchServices::FMockHttpRequest::OnStatusCodeReceived()
```

Границы Ctags · строки 184–187

```
186 Возвращает HttpStatusCodeReceivedDelegate
```

<a id="sym-1500828"></a>

## BuildPatchServices::FMockHttpRequest::OnHeaderReceived

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 189 · function

```
FHttpRequestHeaderReceivedDelegate & BuildPatchServices::FMockHttpRequest::OnHeaderReceived()
```

Границы Ctags · строки 189–192

```
191 Возвращает HttpHeaderReceivedDelegate
```

<a id="sym-1500829"></a>

## BuildPatchServices::FMockHttpRequest::CancelRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 194 · function

```
void BuildPatchServices::FMockHttpRequest::CancelRequest()
```

AST · строки 194–197

```
196 Операция — ++RxCancelRequest
```

<a id="sym-1500830"></a>

## BuildPatchServices::FMockHttpRequest::GetStatus

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 199 · function

```
EHttpRequestStatus::Type BuildPatchServices::FMockHttpRequest::GetStatus() const
```

AST · строки 199–203

```
201 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetStatus")
202 Возвращает EHttpRequestStatus::Type()
```

<a id="sym-1500831"></a>

## BuildPatchServices::FMockHttpRequest::GetFailureReason

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 205 · function

```
EHttpFailureReason BuildPatchServices::FMockHttpRequest::GetFailureReason() const
```

AST · строки 205–209

```
207 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetFailureReason")
208 Возвращает EHttpFailureReason::None
```

<a id="sym-1500832"></a>

## BuildPatchServices::FMockHttpRequest::GetResponse

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 211 · function

```
const FHttpResponsePtr BuildPatchServices::FMockHttpRequest::GetResponse() const
```

AST · строки 211–215

```
213 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetResponse")
214 Возвращает FHttpResponsePtr()
```

<a id="sym-1500833"></a>

## BuildPatchServices::FMockHttpRequest::Tick

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 217 · function

```
void BuildPatchServices::FMockHttpRequest::Tick(float DeltaSeconds)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::Tick". Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::Tick")
```

<a id="sym-1500834"></a>

## BuildPatchServices::FMockHttpRequest::GetElapsedTime

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 222 · function

```
float BuildPatchServices::FMockHttpRequest::GetElapsedTime() const
```

AST · строки 222–226

```
224 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetElapsedTime")
225 Возвращает float()
```

<a id="sym-1500835"></a>

## BuildPatchServices::FMockHttpRequest::SetDelegateThreadPolicy

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 228 · function

```
void BuildPatchServices::FMockHttpRequest::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::SetDelegateThreadPolicy". Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetDelegateThreadPolicy")
```

<a id="sym-1500836"></a>

## BuildPatchServices::FMockHttpRequest::GetDelegateThreadPolicy

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 233 · function

```
EHttpRequestDelegateThreadPolicy BuildPatchServices::FMockHttpRequest::GetDelegateThreadPolicy() const
```

AST · строки 233–237

```
235 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetDelegateThreadPolicy")
236 Возвращает EHttpRequestDelegateThreadPolicy::CompleteOnGameThread
```

<a id="sym-1500837"></a>

## BuildPatchServices::FMockHttpRequest::SetPriority

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 239 · function

```
void BuildPatchServices::FMockHttpRequest::SetPriority(EHttpRequestPriority InPriority)
```

Передаёт управление MOCK_FUNC_NOT_IMPLEMENTED с аргументами "FMockHttpRequest::SetPriority". Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::SetPriority")
```

<a id="sym-1500838"></a>

## BuildPatchServices::FMockHttpRequest::GetPriority

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 244 · function

```
EHttpRequestPriority BuildPatchServices::FMockHttpRequest::GetPriority() const
```

AST · строки 244–248

```
246 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetPriority")
247 Возвращает EHttpRequestPriority::Normal
```

<a id="sym-1500839"></a>

## BuildPatchServices::FMockHttpRequest::GetEffectiveURL

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpRequest.mock.h, строка 250 · function

```
const FString & BuildPatchServices::FMockHttpRequest::GetEffectiveURL() const
```

Границы Ctags · строки 250–254

```
252 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetEffectiveURL")
253 Возвращает EffectiveURL
```

<a id="sym-1500840"></a>

## BuildPatchServices::FMockHttpResponse::GetResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 19 · function

```
int32 BuildPatchServices::FMockHttpResponse::GetResponseCode() const
```

AST · строки 19–23

```
21 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetResponseCode")
22 Возвращает static_cast<int32>(EHttpResponseCodes::Ok)
```

<a id="sym-1500841"></a>

## BuildPatchServices::FMockHttpResponse::GetContentAsString

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 25 · function

```
FString BuildPatchServices::FMockHttpResponse::GetContentAsString() const
```

AST · строки 25–29

```
27 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetContentAsString")
28 Возвращает FString()
```

<a id="sym-1500842"></a>

## BuildPatchServices::FMockHttpResponse::GetContentAsUtf8StringView

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 31 · function

```
FUtf8StringView BuildPatchServices::FMockHttpResponse::GetContentAsUtf8StringView() const
```

AST · строки 31–35

```
33 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetContentAsUtf8StringView")
34 Возвращает FUtf8StringView()
```

<a id="sym-1500843"></a>

## BuildPatchServices::FMockHttpResponse::GetURL

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 37 · function

```
const FString & BuildPatchServices::FMockHttpResponse::GetURL() const
```

Границы Ctags · строки 37–41

```
39 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetURL")
40 Возвращает URL
```

<a id="sym-1500844"></a>

## BuildPatchServices::FMockHttpResponse::GetURLParameter

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 43 · function

```
FString BuildPatchServices::FMockHttpResponse::GetURLParameter(const FString & ParameterName) const
```

AST · строки 43–47

```
45 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetURLParameter")
46 Возвращает FString()
```

<a id="sym-1500845"></a>

## BuildPatchServices::FMockHttpResponse::GetHeader

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 49 · function

```
FString BuildPatchServices::FMockHttpResponse::GetHeader(const FString & HeaderName) const
```

AST · строки 49–53

```
51 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetHeader")
52 Возвращает FString()
```

<a id="sym-1500846"></a>

## BuildPatchServices::FMockHttpResponse::GetAllHeaders

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 55 · function

```
TArray<FString> BuildPatchServices::FMockHttpResponse::GetAllHeaders() const
```

AST · строки 55–59

```
57 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetAllHeaders")
58 Возвращает TArray<FString>()
```

<a id="sym-1500847"></a>

## BuildPatchServices::FMockHttpResponse::GetContentType

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 61 · function

```
FString BuildPatchServices::FMockHttpResponse::GetContentType() const
```

AST · строки 61–65

```
63 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetContentType")
64 Возвращает FString()
```

<a id="sym-1500848"></a>

## BuildPatchServices::FMockHttpResponse::GetContentLength

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 67 · function

```
uint64 BuildPatchServices::FMockHttpResponse::GetContentLength() const
```

AST · строки 67–71

```
69 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetContentLength")
70 Возвращает uint64()
```

<a id="sym-1500849"></a>

## BuildPatchServices::FMockHttpResponse::GetContent

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 73 · function

```
const TArray<uint8> & BuildPatchServices::FMockHttpResponse::GetContent() const
```

Границы Ctags · строки 73–78

```
75 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetContent")
76 Объявляет — static TArray<uint8> None;
77 Возвращает None
```

<a id="sym-1500850"></a>

## BuildPatchServices::FMockHttpResponse::TakeContent

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 80 · function

```
TArray<uint8> BuildPatchServices::FMockHttpResponse::TakeContent()
```

AST · строки 80–84

```
82 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::TakeContent")
83 Возвращает {}
```

<a id="sym-1500851"></a>

## BuildPatchServices::FMockHttpResponse::GetStatus

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 86 · function

```
EHttpRequestStatus::Type BuildPatchServices::FMockHttpResponse::GetStatus() const
```

AST · строки 86–90

```
88 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetStatus")
89 Возвращает EHttpRequestStatus::Failed
```

<a id="sym-1500852"></a>

## BuildPatchServices::FMockHttpResponse::GetFailureReason

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 92 · function

```
EHttpFailureReason BuildPatchServices::FMockHttpResponse::GetFailureReason() const
```

AST · строки 92–96

```
94 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetFailureReason")
95 Возвращает EHttpFailureReason::Other
```

<a id="sym-1500853"></a>

## BuildPatchServices::FMockHttpResponse::GetEffectiveURL

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/HttpResponse.mock.h, строка 98 · function

```
const FString & BuildPatchServices::FMockHttpResponse::GetEffectiveURL() const
```

Границы Ctags · строки 98–103

```
100 Вызывает MOCK_FUNC_NOT_IMPLEMENTED("FMockHttpRequest::GetEffectiveURL")
101 Объявляет — static FString None;
102 Возвращает None
```

<a id="sym-1500854"></a>

## BuildPatchServices::FMockInstallChunkSourceStat::OnLoadStarted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallChunkSourceStat.mock.h, строка 19 · function

```
void BuildPatchServices::FMockInstallChunkSourceStat::OnLoadStarted(const FGuid & ChunkId)
```

AST · строки 19–26

```
21 Если (OnLoadStartedFunc != nullptr)
23   Вызывает OnLoadStartedFunc(ChunkId)
25 Вызывает RxLoadStarted.Emplace(FStatsCollector::GetSeconds(), ChunkId)
```

<a id="sym-1500855"></a>

## BuildPatchServices::FMockInstallChunkSourceStat::OnLoadComplete

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallChunkSourceStat.mock.h, строка 28 · function

```
void BuildPatchServices::FMockInstallChunkSourceStat::OnLoadComplete(const FGuid & ChunkId,const ELoadResult & Result,const ISpeedRecorder::FRecord & Record)
```

AST · строки 28–35

```
30 Если (OnLoadCompleteFunc != nullptr)
32   Вызывает OnLoadCompleteFunc(ChunkId, Result, Record)
34 Вызывает RxLoadComplete.Emplace(FStatsCollector::GetSeconds(), ChunkId, Result, Record)
```

<a id="sym-1500856"></a>

## BuildPatchServices::FMockInstallerAnalytics::RecordChunkDownloadError

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallerAnalytics.mock.h, строка 25 · function

```
void BuildPatchServices::FMockInstallerAnalytics::RecordChunkDownloadError(const FString & ChunkUrl,int32 ResponseCode,const FString & ErrorString)
```

AST · строки 25–28

```
27 Вызывает RxRecordChunkDownloadError.Emplace(FStatsCollector::GetSeconds(), ChunkUrl, ResponseCode, ErrorString)
```

<a id="sym-1500857"></a>

## BuildPatchServices::FMockInstallerAnalytics::RecordMissingDelta

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallerAnalytics.mock.h, строка 30 · function

```
void BuildPatchServices::FMockInstallerAnalytics::RecordMissingDelta(const FString & DeltaUrl,const FString & BaseVersion,const FString & PatchVersion)
```

AST · строки 30–33

```
32 Вызывает RxRecordMissingDelta.Emplace(FStatsCollector::GetSeconds(), DeltaUrl, BaseVersion, PatchVersion)
```

<a id="sym-1500858"></a>

## BuildPatchServices::FMockInstallerAnalytics::RecordChunkDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallerAnalytics.mock.h, строка 35 · function

```
void BuildPatchServices::FMockInstallerAnalytics::RecordChunkDownloadAborted(const FString & ChunkUrl,double ChunkTime,double ChunkMean,double ChunkStd,double BreakingPoint)
```

AST · строки 35–38

```
37 Вызывает RxRecordChunkDownloadAborted.Emplace(FStatsCollector::GetSeconds(), ChunkUrl, ChunkTime, ChunkMean, ChunkStd, BreakingPoint)
```

<a id="sym-1500859"></a>

## BuildPatchServices::FMockInstallerAnalytics::RecordChunkCacheError

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallerAnalytics.mock.h, строка 40 · function

```
void BuildPatchServices::FMockInstallerAnalytics::RecordChunkCacheError(const FGuid & ChunkGuid,const FString & Filename,int32 LastError,const FString & SystemName,const FString & ErrorString)
```

AST · строки 40–43

```
42 Вызывает RxRecordChunkCacheError.Emplace(FStatsCollector::GetSeconds(), ChunkGuid, Filename, LastError, SystemName, ErrorString)
```

<a id="sym-1500860"></a>

## BuildPatchServices::FMockInstallerAnalytics::RecordConstructionError

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallerAnalytics.mock.h, строка 45 · function

```
void BuildPatchServices::FMockInstallerAnalytics::RecordConstructionError(const FString & Filename,int32 LastError,const FString & ErrorString)
```

AST · строки 45–48

```
47 Вызывает RxRecordConstructionError.Emplace(FStatsCollector::GetSeconds(), Filename, LastError, ErrorString)
```

<a id="sym-1500861"></a>

## BuildPatchServices::FMockInstallerAnalytics::RecordPrereqInstallationError

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallerAnalytics.mock.h, строка 50 · function

```
void BuildPatchServices::FMockInstallerAnalytics::RecordPrereqInstallationError(const FString & AppName,const FString & AppVersion,const FString & Filename,const FString & CommandLine,int32 ErrorCode,const FString & ErrorString)
```

AST · строки 50–53

```
52 Вызывает RxRecordPrereqInstallationError.Emplace(FStatsCollector::GetSeconds(), AppName, AppVersion, Filename, CommandLine, ErrorCode, ErrorString)
```

<a id="sym-1500862"></a>

## BuildPatchServices::FMockInstallerAnalytics::TrackRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallerAnalytics.mock.h, строка 55 · function

```
void BuildPatchServices::FMockInstallerAnalytics::TrackRequest(const FHttpRequestPtr & Request)
```

AST · строки 55–58

```
57 Вызывает RxTrackRequest.Emplace(FStatsCollector::GetSeconds(), Request)
```

<a id="sym-1500863"></a>

## BuildPatchServices::FMockInstallerAnalytics::Flush

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/InstallerAnalytics.mock.h, строка 60 · function

```
void BuildPatchServices::FMockInstallerAnalytics::Flush()
```

AST · строки 60–63

```
62 Операция — ++RxFlush
```

<a id="sym-1500864"></a>

## BuildPatchServices::FMockManifest::GetAppID

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 17 · function

```
uint32 BuildPatchServices::FMockManifest::GetAppID() const
```

AST · строки 17–20

```
19 Возвращает AppId
```

<a id="sym-1500865"></a>

## BuildPatchServices::FMockManifest::GetAppName

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 22 · function

```
const FString & BuildPatchServices::FMockManifest::GetAppName() const
```

Границы Ctags · строки 22–25

```
24 Возвращает AppName
```

<a id="sym-1500866"></a>

## BuildPatchServices::FMockManifest::GetVersionString

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 27 · function

```
const FString & BuildPatchServices::FMockManifest::GetVersionString() const
```

Границы Ctags · строки 27–30

```
29 Возвращает VersionString
```

<a id="sym-1500867"></a>

## BuildPatchServices::FMockManifest::GetLaunchExe

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 32 · function

```
const FString & BuildPatchServices::FMockManifest::GetLaunchExe() const
```

Границы Ctags · строки 32–35

```
34 Возвращает LaunchExe
```

<a id="sym-1500868"></a>

## BuildPatchServices::FMockManifest::GetLaunchCommand

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 37 · function

```
const FString & BuildPatchServices::FMockManifest::GetLaunchCommand() const
```

Границы Ctags · строки 37–40

```
39 Возвращает LaunchCommand
```

<a id="sym-1500869"></a>

## BuildPatchServices::FMockManifest::GetPrereqName

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 42 · function

```
const FString & BuildPatchServices::FMockManifest::GetPrereqName() const
```

Границы Ctags · строки 42–45

```
44 Возвращает PrereqName
```

<a id="sym-1500870"></a>

## BuildPatchServices::FMockManifest::GetPrereqPath

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 47 · function

```
const FString & BuildPatchServices::FMockManifest::GetPrereqPath() const
```

Границы Ctags · строки 47–50

```
49 Возвращает PrereqPath
```

<a id="sym-1500871"></a>

## BuildPatchServices::FMockManifest::GetPrereqArgs

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 52 · function

```
const FString & BuildPatchServices::FMockManifest::GetPrereqArgs() const
```

Границы Ctags · строки 52–55

```
54 Возвращает PrereqArgs
```

<a id="sym-1500872"></a>

## BuildPatchServices::FMockManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 57 · function

```
int64 BuildPatchServices::FMockManifest::GetDownloadSize() const
```

AST · строки 57–60

```
59 Возвращает DownloadSize
```

<a id="sym-1500873"></a>

## BuildPatchServices::FMockManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 62 · function

```
int64 BuildPatchServices::FMockManifest::GetDownloadSize(const TSet<FString> & Tags) const
```

AST · строки 62–65

```
64 Возвращает TagDownloadSize
```

<a id="sym-1500874"></a>

## BuildPatchServices::FMockManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 67 · function

```
int64 BuildPatchServices::FMockManifest::GetDeltaDownloadSize(const TSet<FString> & Tags,const IBuildManifestRef & PreviousVersion) const
```

AST · строки 67–70

```
69 Возвращает DeltaDownloadSize
```

<a id="sym-1500875"></a>

## BuildPatchServices::FMockManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 72 · function

```
int64 BuildPatchServices::FMockManifest::GetBuildSize() const
```

AST · строки 72–75

```
74 Возвращает BuildSize
```

<a id="sym-1500876"></a>

## BuildPatchServices::FMockManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 77 · function

```
int64 BuildPatchServices::FMockManifest::GetBuildSize(const TSet<FString> & Tags) const
```

AST · строки 77–80

```
79 Возвращает TagBuildSize
```

<a id="sym-1500877"></a>

## BuildPatchServices::FMockManifest::GetBuildFileList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 82 · function

```
TArray<FString> BuildPatchServices::FMockManifest::GetBuildFileList() const
```

AST · строки 82–87

```
84 Объявляет — TArray<FString> Filenames;
85 Вызывает GetFileList(Filenames)
86 Возвращает Filenames
```

<a id="sym-1500878"></a>

## BuildPatchServices::FMockManifest::GetBuildFileListView

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 89 · function

```
TArray<FStringView> BuildPatchServices::FMockManifest::GetBuildFileListView() const
```

AST · строки 89–94

```
91 Объявляет — TArray<FStringView> Filenames;
92 Вызывает GetFileList(Filenames)
93 Возвращает Filenames
```

<a id="sym-1500879"></a>

## BuildPatchServices::FMockManifest::GetBuildFileList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 96 · function

```
TArray<FString> BuildPatchServices::FMockManifest::GetBuildFileList(const TSet<FString> & Tags) const
```

AST · строки 96–101

```
98 Объявляет — TArray<FString> Filenames;
99 Вызывает GetTaggedFileList(Tags, Filenames)
100 Возвращает Filenames
```

<a id="sym-1500880"></a>

## BuildPatchServices::FMockManifest::GetBuildFileListView

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 103 · function

```
TArray<FStringView> BuildPatchServices::FMockManifest::GetBuildFileListView(const TSet<FString> & Tags) const
```

AST · строки 103–108

```
105 Объявляет — TArray<FStringView> Filenames;
106 Вызывает GetTaggedFileList(Tags, Filenames)
107 Возвращает Filenames
```

<a id="sym-1500881"></a>

## BuildPatchServices::FMockManifest::GetFileTagList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 110 · function

```
void BuildPatchServices::FMockManifest::GetFileTagList(TSet<FString> & Tags) const
```

Выполняет присваивание Tags из FileTagList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в Tags значение FileTagList
```

<a id="sym-1500882"></a>

## BuildPatchServices::FMockManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 115 · function

```
void BuildPatchServices::FMockManifest::GetRemovableFiles(const IBuildManifestRef & OldManifest,TArray<FString> & OutRemovableFiles) const
```

Выполняет присваивание OutRemovableFiles из RemovableFiles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в OutRemovableFiles значение RemovableFiles
```

<a id="sym-1500883"></a>

## BuildPatchServices::FMockManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 120 · function

```
void BuildPatchServices::FMockManifest::GetRemovableFiles(const TCHAR * InstallPath,TArray<FString> & OutRemovableFiles) const
```

Выполняет присваивание OutRemovableFiles из RemovableFiles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в OutRemovableFiles значение RemovableFiles
```

<a id="sym-1500884"></a>

## BuildPatchServices::FMockManifest::CopyCustomFields

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 125 · function

```
void BuildPatchServices::FMockManifest::CopyCustomFields(const IBuildManifestRef & Other,bool bClobber)
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-1500885"></a>

## BuildPatchServices::FMockManifest::NeedsResaving

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 129 · function

```
bool BuildPatchServices::FMockManifest::NeedsResaving() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-1500886"></a>

## BuildPatchServices::FMockManifest::GetCustomFieldNames

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 134 · function

```
TArray<FString> BuildPatchServices::FMockManifest::GetCustomFieldNames() const
```

AST · строки 134–139

```
136 Объявляет — TArray<FString> CustomFieldNames;
137 Вызывает CustomFields.GenerateKeyArray(CustomFieldNames)
138 Возвращает CustomFieldNames
```

<a id="sym-1500887"></a>

## BuildPatchServices::FMockManifest::GetCustomField

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 141 · function

```
const IManifestFieldPtr BuildPatchServices::FMockManifest::GetCustomField(const FString & FieldName) const
```

AST · строки 141–144

```
143 Возвращает MakeShareable(new FMockManifestField(CustomFields[FieldName]))
```

<a id="sym-1500888"></a>

## BuildPatchServices::FMockManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 146 · function

```
const IManifestFieldPtr BuildPatchServices::FMockManifest::SetCustomField(const FString & FieldName,const FString & Value)
```

AST · строки 146–149

```
148 Записывает в CustomFields.FindOrAdd(FieldName).String значение Value
148 Возвращает GetCustomField(FieldName)
```

<a id="sym-1500889"></a>

## BuildPatchServices::FMockManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 151 · function

```
const IManifestFieldPtr BuildPatchServices::FMockManifest::SetCustomField(const FString & FieldName,const double & Value)
```

AST · строки 151–154

```
153 Записывает в CustomFields.FindOrAdd(FieldName).Double значение Value
153 Возвращает GetCustomField(FieldName)
```

<a id="sym-1500890"></a>

## BuildPatchServices::FMockManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 156 · function

```
const IManifestFieldPtr BuildPatchServices::FMockManifest::SetCustomField(const FString & FieldName,const int64 & Value)
```

AST · строки 156–159

```
158 Записывает в CustomFields.FindOrAdd(FieldName).Integer значение Value
158 Возвращает GetCustomField(FieldName)
```

<a id="sym-1500891"></a>

## BuildPatchServices::FMockManifest::RemoveCustomField

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 161 · function

```
void BuildPatchServices::FMockManifest::RemoveCustomField(const FString & FieldName)
```

Передаёт управление CustomFields.Remove с аргументами FieldName. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает CustomFields.Remove(FieldName)
```

<a id="sym-1500892"></a>

## BuildPatchServices::FMockManifest::Duplicate

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 166 · function

```
IBuildManifestRef BuildPatchServices::FMockManifest::Duplicate() const
```

AST · строки 166–169

```
168 Возвращает MakeShareable(new FMockManifest(*this))
```

<a id="sym-1500893"></a>

## BuildPatchServices::FMockManifest::LoadFromFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 171 · function

```
bool BuildPatchServices::FMockManifest::LoadFromFile(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–174

```
173 Возвращает true
```

<a id="sym-1500894"></a>

## BuildPatchServices::FMockManifest::DeserializeFromData

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 176 · function

```
bool BuildPatchServices::FMockManifest::DeserializeFromData(const TArray<uint8> & DataInput)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–179

```
178 Возвращает true
```

<a id="sym-1500895"></a>

## BuildPatchServices::FMockManifest::DeserializeFromJSON

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 181 · function

```
bool BuildPatchServices::FMockManifest::DeserializeFromJSON(const FString & JSONInput)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–184

```
183 Возвращает true
```

<a id="sym-1500896"></a>

## BuildPatchServices::FMockManifest::SaveToFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 186 · function

```
bool BuildPatchServices::FMockManifest::SaveToFile(const FString & Filename,EFeatureLevel InFeatureLevel,FSHAHash * OutSHA1Hash,FMD5Hash * OutMD5Hash)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 186–189

```
188 Возвращает true
```

<a id="sym-1500897"></a>

## BuildPatchServices::FMockManifest::SerializeToJSON

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 191 · function

```
void BuildPatchServices::FMockManifest::SerializeToJSON(FString & JSONOutput)
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-1500898"></a>

## BuildPatchServices::FMockManifest::GetFeatureLevel

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 195 · function

```
EFeatureLevel BuildPatchServices::FMockManifest::GetFeatureLevel() const
```

AST · строки 195–198

```
197 Возвращает FeatureLevel
```

<a id="sym-1500899"></a>

## BuildPatchServices::FMockManifest::GetChunksRequiredForFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 200 · function

```
void BuildPatchServices::FMockManifest::GetChunksRequiredForFiles(const TSet<FString> & Filenames,TSet<FGuid> & RequiredChunks) const
```

Выполняет присваивание RequiredChunks из ChunksRequiredForFiles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в RequiredChunks значение ChunksRequiredForFiles
```

<a id="sym-1500900"></a>

## BuildPatchServices::FMockManifest::GetNumberOfChunkReferences

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 205 · function

```
uint32 BuildPatchServices::FMockManifest::GetNumberOfChunkReferences(const FGuid & ChunkGuid) const
```

AST · строки 205–208

```
207 Возвращает NumberOfChunkReferences
```

<a id="sym-1500901"></a>

## BuildPatchServices::FMockManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 210 · function

```
int64 BuildPatchServices::FMockManifest::GetDataSize(const FGuid & DataGuid) const
```

AST · строки 210–213

```
212 Возвращает DataSize
```

<a id="sym-1500902"></a>

## BuildPatchServices::FMockManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 215 · function

```
int64 BuildPatchServices::FMockManifest::GetDataSize(const TArray<FGuid> & DataGuids) const
```

AST · строки 215–218

```
217 Возвращает DataSize
```

<a id="sym-1500903"></a>

## BuildPatchServices::FMockManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 220 · function

```
int64 BuildPatchServices::FMockManifest::GetDataSize(const TSet<FGuid> & DataGuids) const
```

AST · строки 220–223

```
222 Возвращает DataSize
```

<a id="sym-1500904"></a>

## BuildPatchServices::FMockManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 225 · function

```
int64 BuildPatchServices::FMockManifest::GetFileSize(FStringView Filename) const
```

AST · строки 225–228

```
227 Возвращает FileNameToFileSize.FindRef(FString(Filename))
```

<a id="sym-1500905"></a>

## BuildPatchServices::FMockManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 230 · function

```
int64 BuildPatchServices::FMockManifest::GetFileSize(const TArray<FString> & Filenames) const
```

AST · строки 230–238

```
232 Объявляет — int64 FileSize = 0;
233 Перебор — for (const FString& Filename : Filenames)
235   Обновляет FileSize операцией += с GetFileSize(Filename)
237 Возвращает FileSize
```

<a id="sym-1500906"></a>

## BuildPatchServices::FMockManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 240 · function

```
int64 BuildPatchServices::FMockManifest::GetFileSize(const TSet<FString> & Filenames) const
```

AST · строки 240–243

```
242 Возвращает GetFileSize(Filenames.Array())
```

<a id="sym-1500907"></a>

## BuildPatchServices::FMockManifest::GetFileMetaFlags

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 245 · function

```
EFileMetaFlags BuildPatchServices::FMockManifest::GetFileMetaFlags(const FString & Filename) const
```

AST · строки 245–248

```
247 Возвращает FileManifests[Filename].FileMetaFlags
```

<a id="sym-1500908"></a>

## BuildPatchServices::FMockManifest::GetFileMD5Hash

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 250 · function

```
const FMD5Hash * BuildPatchServices::FMockManifest::GetFileMD5Hash(const FString & Filename) const
```

AST · строки 250–253

```
252 Возвращает &FileManifests[Filename].MD5Hash
```

<a id="sym-1500909"></a>

## BuildPatchServices::FMockManifest::GetFileSHA1Hash

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 255 · function

```
const FSHAHash * BuildPatchServices::FMockManifest::GetFileSHA1Hash(const FString & Filename) const
```

AST · строки 255–258

```
257 Возвращает &FileManifests[Filename].SHA1Hash
```

<a id="sym-1500910"></a>

## BuildPatchServices::FMockManifest::GetFileSHA256Hash

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 260 · function

```
const FSHA256Signature * BuildPatchServices::FMockManifest::GetFileSHA256Hash(const FString & Filename) const
```

AST · строки 260–263

```
262 Возвращает &FileManifests[Filename].SHA256Hash
```

<a id="sym-1500911"></a>

## BuildPatchServices::FMockManifest::GetFileMIMEType

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 265 · function

```
const FString * BuildPatchServices::FMockManifest::GetFileMIMEType(const FString & Filename) const
```

AST · строки 265–268

```
267 Возвращает &FileManifests[Filename].MIMEType
```

<a id="sym-1500912"></a>

## BuildPatchServices::FMockManifest::GetNumFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 270 · function

```
uint32 BuildPatchServices::FMockManifest::GetNumFiles() const
```

AST · строки 270–273

```
272 Возвращает NumFiles
```

<a id="sym-1500913"></a>

## BuildPatchServices::FMockManifest::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 275 · function

```
void BuildPatchServices::FMockManifest::GetFileList(TArray<FString> & Filenames) const
```

Выполняет присваивание Filenames из BuildFileList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 275–278

```
277 Записывает в Filenames значение BuildFileList
```

<a id="sym-1500914"></a>

## BuildPatchServices::FMockManifest::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 280 · function

```
void BuildPatchServices::FMockManifest::GetFileList(TArray<FStringView> & Filenames) const
```

Передаёт управление Algo::Copy с аргументами BuildFileList, Filenames. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает Algo::Copy(BuildFileList, Filenames)
```

<a id="sym-1500915"></a>

## BuildPatchServices::FMockManifest::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 285 · function

```
void BuildPatchServices::FMockManifest::GetFileList(TSet<FString> & Filenames) const
```

Передаёт управление Algo::Copy с аргументами BuildFileList, Filenames. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает Algo::Copy(BuildFileList, Filenames)
```

<a id="sym-1500916"></a>

## BuildPatchServices::FMockManifest::GetTaggedFileList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 290 · function

```
void BuildPatchServices::FMockManifest::GetTaggedFileList(const TSet<FString> & Tags,TSet<FString> & TaggedFiles) const
```

Выполняет присваивание TaggedFiles из TaggedFileList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–293

```
292 Записывает в TaggedFiles значение TaggedFileList
```

<a id="sym-1500917"></a>

## BuildPatchServices::FMockManifest::GetTaggedFileList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 295 · function

```
void BuildPatchServices::FMockManifest::GetTaggedFileList(const TSet<FString> & Tags,TArray<FString> & TaggedFiles) const
```

AST · строки 295–298

```
297 Записывает в TaggedFiles значение TaggedFileList.Array()
```

<a id="sym-1500918"></a>

## BuildPatchServices::FMockManifest::GetTaggedFileList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 300 · function

```
void BuildPatchServices::FMockManifest::GetTaggedFileList(const TSet<FString> & Tags,TArray<FStringView> & TaggedFiles) const
```

Передаёт управление Algo::Copy с аргументами TaggedFileList, TaggedFiles. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает Algo::Copy(TaggedFileList, TaggedFiles)
```

<a id="sym-1500919"></a>

## BuildPatchServices::FMockManifest::GetDataList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 305 · function

```
void BuildPatchServices::FMockManifest::GetDataList(TArray<FGuid> & DataGuids) const
```

Выполняет присваивание DataGuids из DataList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в DataGuids значение DataList
```

<a id="sym-1500920"></a>

## BuildPatchServices::FMockManifest::GetDataList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 310 · function

```
void BuildPatchServices::FMockManifest::GetDataList(TSet<FGuid> & DataGuids) const
```

Передаёт управление DataGuids.Append с аргументами DataList. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает DataGuids.Append(DataList)
```

<a id="sym-1500921"></a>

## BuildPatchServices::FMockManifest::GetFileManifest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 315 · function

```
const FFileManifest * BuildPatchServices::FMockManifest::GetFileManifest(const FString & Filename) const
```

Возвращает результат FileManifests.Find с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает FileManifests.Find(Filename)
```

<a id="sym-1500922"></a>

## BuildPatchServices::FMockManifest::IsFileDataManifest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 320 · function

```
bool BuildPatchServices::FMockManifest::IsFileDataManifest() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 320–323

```
322 Возвращает false
```

<a id="sym-1500923"></a>

## BuildPatchServices::FMockManifest::GetChunkHash

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 325 · function

```
bool BuildPatchServices::FMockManifest::GetChunkHash(const FGuid & ChunkGuid,uint64 & OutHash) const
```

AST · строки 325–333

```
327 Если (ChunkInfos.Contains(ChunkGuid))
329   Записывает в OutHash значение ChunkInfos[ChunkGuid].Hash
330   Возвращает true
332 Возвращает false
```

<a id="sym-1500924"></a>

## BuildPatchServices::FMockManifest::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 335 · function

```
bool BuildPatchServices::FMockManifest::GetChunkShaHash(const FGuid & ChunkGuid,FSHAHash & OutHash) const
```

AST · строки 335–344

```
337 Объявляет — static const uint8 Zero[FSHA1::DigestSize] = { 0 };
338 Если (ChunkInfos.Contains(ChunkGuid))
340   Записывает в OutHash значение ChunkInfos[ChunkGuid].ShaHash
341   Возвращает FMemory::Memcmp(OutHash.Hash, Zero, FSHA1::DigestSize) != 0
343 Возвращает false
```

<a id="sym-1500925"></a>

## BuildPatchServices::FMockManifest::GetChunkEncryptionSecretId

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 346 · function

```
bool BuildPatchServices::FMockManifest::GetChunkEncryptionSecretId(const FGuid & ChunkGuid,FGuid & OutEncryptionSecretId) const
```

AST · строки 346–354

```
348 Если (ChunkInfos.Contains(ChunkGuid))
350   Записывает в OutEncryptionSecretId значение ChunkInfos[ChunkGuid].EncryptionSecretId
351   Возвращает OutEncryptionSecretId.IsValid()
353 Возвращает false
```

<a id="sym-1500926"></a>

## BuildPatchServices::FMockManifest::GetChunkInfo

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 356 · function

```
const FChunkInfo * BuildPatchServices::FMockManifest::GetChunkInfo(const FGuid & ChunkGuid) const
```

AST · строки 356–363

```
358 Если (ChunkInfos.Contains(ChunkGuid))
360   Возвращает &ChunkInfos[ChunkGuid]
362 Возвращает nullptr
```

<a id="sym-1500927"></a>

## BuildPatchServices::FMockManifest::GetFileHash

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 365 · function

```
bool BuildPatchServices::FMockManifest::GetFileHash(const FGuid & FileGuid,FSHAHash & OutHash) const
```

AST · строки 365–373

```
367 Если (FileIdToHashes.Contains(FileGuid))
369   Записывает в OutHash значение FileIdToHashes[FileGuid]
370   Возвращает true
372 Возвращает false
```

<a id="sym-1500928"></a>

## BuildPatchServices::FMockManifest::GetFileHash

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 375 · function

```
bool BuildPatchServices::FMockManifest::GetFileHash(const FString & Filename,FSHAHash & OutHash) const
```

AST · строки 375–383

```
377 Если (FileNameToHashes.Contains(Filename))
379   Записывает в OutHash значение FileNameToHashes[Filename]
380   Возвращает true
382 Возвращает false
```

<a id="sym-1500929"></a>

## BuildPatchServices::FMockManifest::GetFilePartHash

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 385 · function

```
bool BuildPatchServices::FMockManifest::GetFilePartHash(const FGuid & FilePartGuid,uint64 & OutHash) const
```

AST · строки 385–393

```
387 Если (FilePartHashes.Contains(FilePartGuid))
389   Записывает в OutHash значение FilePartHashes[FilePartGuid]
390   Возвращает true
392 Возвращает false
```

<a id="sym-1500930"></a>

## BuildPatchServices::FMockManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 395 · function

```
void BuildPatchServices::FMockManifest::GetOutdatedFiles(const IBuildManifestRef & OldManifest,TSet<FString> & OutOutdatedFiles) const
```

AST · строки 395–395

```
395 Вызывает GetOutdatedFiles(FBuildPatchAppManifestPtr(StaticCastSharedRef<FBuildPatchAppManifest>(OldManifest)), TEXT(""), OutOutdatedFiles)
```

<a id="sym-1500931"></a>

## BuildPatchServices::FMockManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 396 · function

```
void BuildPatchServices::FMockManifest::GetOutdatedFiles(const FBuildPatchAppManifestPtr & OldManifest,const FString & InstallDirectory,TSet<FString> & OutOutdatedFiles) const
```

AST · строки 396–396

```
396 Вызывает GetOutdatedFiles(OldManifest.Get(), InstallDirectory, OutOutdatedFiles)
```

<a id="sym-1500932"></a>

## BuildPatchServices::FMockManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 397 · function

```
void BuildPatchServices::FMockManifest::GetOutdatedFiles(const FBuildPatchAppManifest * OldManifest,const FString & InstallDirectory,TSet<FString> & OutOutdatedFiles) const
```

AST · строки 397–397

```
397 Вызывает GetOutdatedFiles(OldManifest, InstallDirectory, TSet<FString>(), OutOutdatedFiles)
```

<a id="sym-1500933"></a>

## BuildPatchServices::FMockManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 398 · function

```
void BuildPatchServices::FMockManifest::GetOutdatedFiles(const FBuildPatchAppManifest * OldManifest,const FString & InstallDirectory,const TSet<FString> & FilesToCheck,TSet<FString> & OutOutdatedFiles) const
```

AST · строки 398–401

```
400 Записывает в OutOutdatedFiles значение OutOutdatedFiles.Union(OutdatedFiles)
```

<a id="sym-1500934"></a>

## BuildPatchServices::FMockManifest::IsFileOutdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 403 · function

```
bool BuildPatchServices::FMockManifest::IsFileOutdated(const FBuildPatchAppManifestRef & OldManifest,const FString & Filename) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 403–406

```
405 Возвращает true
```

<a id="sym-1500935"></a>

## BuildPatchServices::FMockManifest::HasFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 408 · function

```
bool BuildPatchServices::FMockManifest::HasFileAttributes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 408–411

```
410 Возвращает true
```

<a id="sym-1500936"></a>

## BuildPatchServices::FMockManifest::SyncInternalManifestStructures

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/Manifest.mock.h, строка 413 · function

```
void BuildPatchServices::FMockManifest::SyncInternalManifestStructures()
```

AST · строки 413–423

```
417 Перебор — for (const TPair<FString, FFileManifest>& FileManifest : FileManifests)
419   Вызывает FileManifestList.FileList.Add(FileManifest.Value)
422 Вызывает InitLookups()
```

<a id="sym-1500937"></a>

## BuildPatchServices::FMockManifestField::AsString

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ManifestField.mock.h, строка 15 · function

```
FString BuildPatchServices::FMockManifestField::AsString() const
```

AST · строки 15–18

```
17 Возвращает String
```

<a id="sym-1500938"></a>

## BuildPatchServices::FMockManifestField::AsDouble

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ManifestField.mock.h, строка 20 · function

```
double BuildPatchServices::FMockManifestField::AsDouble() const
```

AST · строки 20–23

```
22 Возвращает Double
```

<a id="sym-1500939"></a>

## BuildPatchServices::FMockManifestField::AsInteger

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/ManifestField.mock.h, строка 25 · function

```
int64 BuildPatchServices::FMockManifestField::AsInteger() const
```

AST · строки 25–28

```
27 Возвращает Integer
```

<a id="sym-1500940"></a>

## BuildPatchServices::FMockMemoryChunkStoreStat::OnChunkStored

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MemoryChunkStoreStat.mock.h, строка 23 · function

```
void BuildPatchServices::FMockMemoryChunkStoreStat::OnChunkStored(const FGuid & ChunkId)
```

AST · строки 23–26

```
25 Вызывает RxChunkStored.Emplace(FStatsCollector::GetSeconds(), ChunkId)
```

<a id="sym-1500941"></a>

## BuildPatchServices::FMockMemoryChunkStoreStat::OnChunkReleased

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MemoryChunkStoreStat.mock.h, строка 28 · function

```
void BuildPatchServices::FMockMemoryChunkStoreStat::OnChunkReleased(const FGuid & ChunkId)
```

AST · строки 28–31

```
30 Вызывает RxChunkReleased.Emplace(FStatsCollector::GetSeconds(), ChunkId)
```

<a id="sym-1500942"></a>

## BuildPatchServices::FMockMemoryChunkStoreStat::OnChunkBooted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MemoryChunkStoreStat.mock.h, строка 33 · function

```
void BuildPatchServices::FMockMemoryChunkStoreStat::OnChunkBooted(const FGuid & ChunkId)
```

AST · строки 33–36

```
35 Вызывает RxChunkBooted.Emplace(FStatsCollector::GetSeconds(), ChunkId)
```

<a id="sym-1500943"></a>

## BuildPatchServices::FMockMemoryChunkStoreStat::OnStoreUseUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MemoryChunkStoreStat.mock.h, строка 38 · function

```
void BuildPatchServices::FMockMemoryChunkStoreStat::OnStoreUseUpdated(int32 ChunkCount)
```

AST · строки 38–41

```
40 Вызывает RxStoreUseUpdated.Emplace(FStatsCollector::GetSeconds(), ChunkCount)
```

<a id="sym-1500944"></a>

## BuildPatchServices::FMockMemoryChunkStoreStat::OnStoreSizeUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MemoryChunkStoreStat.mock.h, строка 43 · function

```
void BuildPatchServices::FMockMemoryChunkStoreStat::OnStoreSizeUpdated(int32 Size)
```

AST · строки 43–46

```
45 Вызывает RxStoreSizeUpdated.Emplace(FStatsCollector::GetSeconds(), Size)
```

<a id="sym-1500945"></a>

## BuildPatchServices::FMockMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MessagePump.mock.h, строка 14 · function

```
void BuildPatchServices::FMockMessagePump::SendMessage(FChunkSourceEvent Message)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1500946"></a>

## BuildPatchServices::FMockMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MessagePump.mock.h, строка 18 · function

```
void BuildPatchServices::FMockMessagePump::SendMessage(FInstallationFileAction Message)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1500947"></a>

## BuildPatchServices::FMockMessagePump::SendMessage

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MessagePump.mock.h, строка 22 · function

```
void BuildPatchServices::FMockMessagePump::SendMessage(FGenericMessage Message)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1500948"></a>

## BuildPatchServices::FMockMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MessagePump.mock.h, строка 26 · function

```
void BuildPatchServices::FMockMessagePump::PumpMessages(const TArray<FMessageHandler * > & Handlers)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1500949"></a>

## BuildPatchServices::FMockMessagePump::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MessagePump.mock.h, строка 29 · function

```
void BuildPatchServices::FMockMessagePump::PumpMessages()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-1500950"></a>

## BuildPatchServices::FMockMessagePump::SendRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MessagePump.mock.h, строка 32 · function

```
void BuildPatchServices::FMockMessagePump::SendRequest(FDeltaUriRequest Request,TFunction<void (FExpiratedUrisResponse)> OnResponse)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1500951"></a>

## BuildPatchServices::FMockMessagePump::SendRequest

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MessagePump.mock.h, строка 36 · function

```
bool BuildPatchServices::FMockMessagePump::SendRequest(FChunkUriRequest Request,TFunction<void (FChunkUriResponse)> OnResponse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-1500952"></a>

## BuildPatchServices::FMockMessagePump::RegisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MessagePump.mock.h, строка 41 · function

```
void BuildPatchServices::FMockMessagePump::RegisterMessageHandler(FMessageHandler * MessageHandler)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1500953"></a>

## BuildPatchServices::FMockMessagePump::UnregisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/MessagePump.mock.h, строка 45 · function

```
void BuildPatchServices::FMockMessagePump::UnregisterMessageHandler(FMessageHandler * MessageHandler)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1500954"></a>

## BuildPatchServices::FMockPlatformMisc::GetLastError

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/PlatformMisc.mock.h, строка 13 · function

```
uint32 BuildPatchServices::FMockPlatformMisc::GetLastError()
```

AST · строки 13–16

```
15 Возвращает 0
```

<a id="sym-1500955"></a>

## BuildPatchServices::FMockPlatformProcess::ExecElevatedProcess

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/PlatformProcess.mock.h, строка 13 · function

```
bool BuildPatchServices::FMockPlatformProcess::ExecElevatedProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode)
```

AST · строки 13–17

```
15 Записывает в *OutReturnCode значение 0
16 Возвращает true
```

<a id="sym-1500956"></a>

## BuildPatchServices::FMockPlatformProcess::SleepNoStats

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/PlatformProcess.mock.h, строка 19 · function

```
void BuildPatchServices::FMockPlatformProcess::SleepNoStats(float Seconds)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1500957"></a>

## BuildPatchServices::FMockVerifierStat::OnFileStarted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/VerifierStat.mock.h, строка 23 · function

```
void BuildPatchServices::FMockVerifierStat::OnFileStarted(const FString & Filename,int64 FileSize)
```

AST · строки 23–26

```
25 Вызывает RxOnFileStarted.Emplace(FStatsCollector::GetSeconds(), Filename, FileSize)
```

<a id="sym-1500958"></a>

## BuildPatchServices::FMockVerifierStat::OnFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/VerifierStat.mock.h, строка 28 · function

```
void BuildPatchServices::FMockVerifierStat::OnFileProgress(const FString & Filename,int64 TotalBytes)
```

AST · строки 28–35

```
30 Если (OnFileProgressFunc)
32   Вызывает OnFileProgressFunc(Filename, TotalBytes)
34 Вызывает RxOnFileProgress.Emplace(FStatsCollector::GetSeconds(), Filename, TotalBytes)
```

<a id="sym-1500959"></a>

## BuildPatchServices::FMockVerifierStat::OnFileCompleted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/VerifierStat.mock.h, строка 37 · function

```
void BuildPatchServices::FMockVerifierStat::OnFileCompleted(const FString & Filename,EVerifyResult VerifyResult)
```

AST · строки 37–44

```
39 Если (OnFileCompletedFunc)
41   Вызывает OnFileCompletedFunc(Filename, VerifyResult)
43 Вызывает RxOnFileCompleted.Emplace(FStatsCollector::GetSeconds(), Filename, VerifyResult)
```

<a id="sym-1500960"></a>

## BuildPatchServices::FMockVerifierStat::OnFileRead

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/VerifierStat.mock.h, строка 46 · function

```
void BuildPatchServices::FMockVerifierStat::OnFileRead(const ISpeedRecorder::FRecord & Record)
```

AST · строки 46–49

```
48 Вызывает RxOnFileRead.Emplace(FStatsCollector::GetSeconds(), Record)
```

<a id="sym-1500961"></a>

## BuildPatchServices::FMockVerifierStat::OnProcessedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/VerifierStat.mock.h, строка 51 · function

```
void BuildPatchServices::FMockVerifierStat::OnProcessedDataUpdated(int64 TotalBytes)
```

AST · строки 51–54

```
53 Вызывает RxOnProcessedDataUpdated.Emplace(FStatsCollector::GetSeconds(), TotalBytes)
```

<a id="sym-1500962"></a>

## BuildPatchServices::FMockVerifierStat::OnTotalRequiredUpdated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Mock/VerifierStat.mock.h, строка 56 · function

```
void BuildPatchServices::FMockVerifierStat::OnTotalRequiredUpdated(int64 TotalBytes)
```

AST · строки 56–59

```
58 Вызывает RxOnTotalRequiredUpdated.Emplace(FStatsCollector::GetSeconds(), TotalBytes)
```

<a id="sym-1500963"></a>

## BuildPatchTestHelpers::TestEqual

Source/Runtime/Online/BuildPatchServices/Private/Tests/TestHelpers.h, строка 12 · function

```
bool BuildPatchTestHelpers::TestEqual(const FString & Description,T1 Expression,T2 Expected,FAutomationSpecBase * This)
```

AST · строки 12–16

```
14 Вызывает This->TestEqual(Description, Expression, Expected)
15 Возвращает Expression == Expected
```

<a id="sym-1500964"></a>

## BuildPatchTestHelpers::TestNotEqual

Source/Runtime/Online/BuildPatchServices/Private/Tests/TestHelpers.h, строка 19 · function

```
bool BuildPatchTestHelpers::TestNotEqual(const FString & Description,T1 Expression,T2 Expected,FAutomationSpecBase * This)
```

AST · строки 19–23

```
21 Вызывает This->TestNotEqual(Description, Expression, Expected)
22 Возвращает Expression != Expected
```

<a id="sym-1500965"></a>

## BuildPatchTestHelpers::TestNull

Source/Runtime/Online/BuildPatchServices/Private/Tests/TestHelpers.h, строка 26 · function

```
bool BuildPatchTestHelpers::TestNull(const FString & Description,T Expression,FAutomationSpecBase * This)
```

AST · строки 26–30

```
28 Вызывает This->TestNull(Description, Expression)
29 Возвращает Expression == nullptr
```

<a id="sym-1500966"></a>

## BuildPatchTestHelpers::TestNotNull

Source/Runtime/Online/BuildPatchServices/Private/Tests/TestHelpers.h, строка 33 · function

```
bool BuildPatchTestHelpers::TestNotNull(const FString & Description,T Expression,FAutomationSpecBase * This)
```

AST · строки 33–37

```
35 Вызывает This->TestNotNull(Description, Expression)
36 Возвращает Expression != nullptr
```

<a id="sym-1500967"></a>

## BuildPatchTestHelpers::WaitUntilTrue

Source/Runtime/Online/BuildPatchServices/Private/Tests/TestHelpers.h, строка 39 · function

```
bool BuildPatchTestHelpers::WaitUntilTrue(const TFunction<bool ()> & Pred,const TFunction<bool ()> & TestResult,double TimeoutSeconds)
```

AST · строки 39–47

```
41 Объявляет — const double TimeoutEnd = FPlatformTime::Seconds() + TimeoutSeconds;
42 Цикл с условием — while (!Pred() && FPlatformTime::Seconds() < TimeoutEnd)
44   Вызывает FPlatformProcess::Sleep(0)
46 Возвращает TestResult()
```

<a id="sym-1500968"></a>

## SetsAreEqual

Source/Runtime/Online/BuildPatchServices/Private/Tests/TestHelpers.h, строка 100 · function

```
bool SetsAreEqual(const TSet<ElementType> & LHS,const TSet<ElementType> & RHS)
```

AST · строки 100–105

```
102 Возвращает (LHS.Num() == RHS.Num()) && (LHS.Difference(RHS).Num() == 0) && (RHS.Difference(LHS).Num() == 0)
```

<a id="sym-1500969"></a>

## __anonc8e065000111::operator +

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 12 · function

```
TArray<ElementType> __anonc8e065000111::operator +(const TArray<ElementType> & LHS,const TArray<ElementType> & RHS)
```

AST · строки 12–19

```
14 Объявляет — TArray<ElementType> Result;
15 Вызывает Result.Empty(LHS.Num() + RHS.Num())
16 Вызывает Result.Append(LHS)
17 Вызывает Result.Append(RHS)
18 Возвращает Result
```

<a id="sym-1500970"></a>

## __anonc8e065000111::ArrayLeft

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 22 · function

```
TArray<ElementType> __anonc8e065000111::ArrayLeft(const TArray<ElementType> & Array,int32 Count)
```

AST · строки 22–28

```
24 Объявляет — TArray<ElementType> Result;
25 Вызывает Result.Empty(Count)
26 Вызывает Result.Append(Array.GetData(), Count)
27 Возвращает Result
```

<a id="sym-1500971"></a>

## __anonc8e065000111::ArrayRight

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 31 · function

```
TArray<ElementType> __anonc8e065000111::ArrayRight(const TArray<ElementType> & Array,int32 Count)
```

AST · строки 31–37

```
33 Объявляет — TArray<ElementType> Result;
34 Вызывает Result.Empty(Count)
35 Вызывает Result.Append(Array.GetData() + (Array.Num() - Count), Count)
36 Возвращает Result
```

<a id="sym-1500972"></a>

## __anonc8e065000111::ArrayChopLeft

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 40 · function

```
TArray<ElementType> __anonc8e065000111::ArrayChopLeft(const TArray<ElementType> & Array,int32 Count)
```

AST · строки 40–46

```
42 Объявляет — TArray<ElementType> Result;
43 Вызывает Result.Empty(Array.Num() - Count)
44 Вызывает Result.Append(Array.GetData() + Count, Array.Num() - Count)
45 Возвращает Result
```

<a id="sym-1500973"></a>

## __anonc8e065000111::ArrayChopRight

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 49 · function

```
TArray<ElementType> __anonc8e065000111::ArrayChopRight(const TArray<ElementType> & Array,int32 Count)
```

AST · строки 49–55

```
51 Объявляет — TArray<ElementType> Result;
52 Вызывает Result.Empty(Array.Num() - Count)
53 Вызывает Result.Append(Array.GetData(), Array.Num() - Count)
54 Возвращает Result
```

<a id="sym-1500974"></a>

## __anonc8e065000111::ArrayHead

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 58 · function

```
TArray<ElementType> __anonc8e065000111::ArrayHead(const TArray<ElementType> & Array)
```

Возвращает результат ArrayLeft с аргументами Array, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает ArrayLeft(Array, 2)
```

<a id="sym-1500975"></a>

## __anonc8e065000111::ArrayTail

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 64 · function

```
TArray<ElementType> __anonc8e065000111::ArrayTail(const TArray<ElementType> & Array)
```

Возвращает результат ArrayRight с аргументами Array, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает ArrayRight(Array, 2)
```

<a id="sym-1500976"></a>

## __anonc8e065000111::ArrayClobber

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 70 · function

```
TArray<ElementType> __anonc8e065000111::ArrayClobber(const TArray<ElementType> & Array,int32 Start,const TArray<ElementType> & Elements)
```

AST · строки 70–81

```
72 Объявляет — TArray<ElementType> Result;
73 Объявляет — int32 NewLength = FMath::Max(Array.Num(), Start + (Elements.Num() - 1));
74 Вызывает Result.Empty(NewLength)
75 Вызывает Result.Append(Array)
76 Цикл — for (int32 ElementIdx = 0; ElementIdx < Elements.Num(); ++ElementIdx)
78   Записывает в Result[Start + ElementIdx] значение Elements[ElementIdx]
80 Возвращает Result
```

<a id="sym-1500977"></a>

## IsLooping

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 93 · prototype

```
bool IsLooping(const BuildPatchServices::FBlockStructure & Structure)
```

Комментарий исходника

```
Test helpers.
```

<a id="sym-1500978"></a>

## IsMirrored

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 94 · prototype

```
bool IsMirrored(const BuildPatchServices::FBlockStructure & Structure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1500979"></a>

## ToArrayU64

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 95 · prototype

```
TArray<uint64> ToArrayU64(const BuildPatchServices::FBlockStructure & Structure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1500980"></a>

## EnumeratePtrs

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 96 · prototype

```
TSet<const BuildPatchServices::FBlockEntry * > EnumeratePtrs(const BuildPatchServices::FBlockStructure & Structure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1500981"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 97 · function

```
END_DEFINE_SPEC(FBlockStructureSpec)
```

Границы Ctags · строки 97–1418

```
101 Объявляет — using namespace BuildPatchServices;
104 Записывает в DirNames значение {TEXT("FromStart"), TEXT("FromEnd")}
105 Записывает в DirTypes значение {ESearchDir::FromStart, ESearchDir::FromEnd}
106 Записывает в SetupBlocks значение {10, 5, 20, 7, 30, 3, 40, 5}
109 Вызывает BeforeEach([this]() { BlockStructure = FBlockStructure(); OtherStructure = FBlockStructure(); })
115 Вызывает Describe("BlockStructure", [this]() { Describe("Copy Constructor", [this]() { Describe("when copying an empty structure", [this]() { It("should create an empty structure.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should create an equal structure.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(NewBlockStructure)); }); It("should not share memory.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_TRUE(EnumeratePtrs(NewBlockStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0); }); }); }); Describe("Move Constructor", [this]() { Describe("when currently an empty structure", [this]() { It("should create an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); It("should leave source as an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should create a structure with same data.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); const FBlockEntry* TailPtr = BlockStructure.GetTail(); FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_EQUAL(NewBlockStructure.GetHead(), HeadPtr); TEST_EQUAL(NewBlockStructure.GetTail(), TailPtr); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); It("should leave source as an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); }); Describe("Copy Assignment Operator", [this]() { BeforeEach([this]() { OtherStructure.Add(5, 7); OtherStructure.Add(19, 12); OtherStructure.Add(42, 2); }); Describe("when copying an empty structure", [this]() { It("should create an empty structure.", [this]() { OtherStructure = BlockStructure; TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should create an equal structure.", [this]() { OtherStructure = BlockStructure; TEST_EQUAL(ToArrayU64(OtherStructure), ToArrayU64(BlockStructure)); }); It("should not share memory.", [this]() { OtherStructure = BlockStructure; TEST_TRUE(EnumeratePtrs(OtherStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0); }); }); }); Describe("Move Assignment Operator", [this]() { BeforeEach([this]() { OtherStructure.Add(5, 7); OtherStructure.Add(19, 12); OtherStructure.Add(42, 2); }); Describe("when moving from an empty structure", [this]() { It("should become an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); It("should leave source as an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when moving from a non-empty structure", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should take memory ownership.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); const FBlockEntry* TailPtr = BlockStructure.GetTail(); OtherStructure = MoveTemp(BlockStructure); TEST_EQUAL(OtherStructure.GetHead(), HeadPtr); TEST_EQUAL(OtherStructure.GetTail(), TailPtr); }); It("should become a structure with same data.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); }); It("should make source an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); }); Describe("GetHead", [this]() { Describe("when currently an empty structure", [this]() { It("should return nullptr.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); TEST_NULL(HeadPtr); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return valid ptr.", [this]() { TEST_NOT_NULL(BlockStructure.GetHead()); }); It("should return the ptr to the head block.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); if (HeadPtr != nullptr) { TEST_EQUAL(ARRAYU64(HeadPtr->GetOffset(), HeadPtr->GetSize()), ArrayHead(SetupBlocks)); } }); }); }); Describe("GetTail", [this]() { Describe("when currently an empty structure", [this]() { It("should return nullptr.", [this]() { const FBlockEntry* TailPtr = BlockStructure.GetTail(); TEST_NULL(TailPtr); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return valid ptr.", [this]() { TEST_NOT_NULL(BlockStructure.GetTail()); }); It("should return the ptr to the head block.", [this]() { const FBlockEntry* TailPtr = BlockStructure.GetTail(); if (TailPtr != nullptr) { TEST_EQUAL(ARRAYU64(TailPtr->GetOffset(), TailPtr->GetSize()), ArrayTail(SetupBlocks)); } }); }); }); Describe("Empty", [this]() { Describe("when currently an empty structure", [this]() { It("should stay as an empty structure.", [this]() { BlockStructure.Empty(); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should become an empty structure.", [this]() { BlockStructure.Empty(); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); }); Describe("Add", [this]() { for (int32 DirIdx = 0; DirIdx < DirTypes.Num(); ++DirIdx) { ESearchDir::Type Dir = DirTypes[DirIdx]; Describe(FString::Printf(TEXT("when called with %s"), *DirNames[DirIdx]), [this, Dir]() { Describe("when currently an empty structure", [this, Dir]() { Describe("when adding a single block", [this, Dir]() { It("should result in containing the single block.", [this, Dir]() { BlockStructure.Add(70, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(70, 10)); }); It("should stay empty when adding zero.", [this, Dir]() { BlockStructure.Add(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when adding multiple blocks", [this, Dir]() { It("should result in containing each of the blocks.", [this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should combine right adjacent blocks.", [this, Dir]() { BlockStructure.Add(10, 7, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(22, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); It("should combine left adjacent blocks.", [this, Dir]() { BlockStructure.Add(22, 9, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(10, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); }); Describe("when adding another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(OtherStructure)); }); }); }); Describe("when some blocks already exist", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should ignore zero size block left of head.", [this, Dir]() { BlockStructure.Add(0, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block right of tail.", [this, Dir]() { BlockStructure.Add(100, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block in empty space.", [this, Dir]() { BlockStructure.Add(28, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new head.", [this, Dir]() { BlockStructure.Add(0, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(0, 6) + SetupBlocks); }); It("should grow left an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(8, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow left an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(8, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow left an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow right an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(15, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow right an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(12, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow right an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(10, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow outwards an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 9))); }); It("should combine an existing head with second block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(15, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); }); It("should combine an existing head with second block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(13, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); }); It("should swallow a block enclosed in existing head from left edge to inside.", [this, Dir]() { BlockStructure.Add(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing head from inside to right edge.", [this, Dir]() { BlockStructure.Add(12, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing head.", [this, Dir]() { BlockStructure.Add(11, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing head.", [this, Dir]() { BlockStructure.Add(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new tail.", [this, Dir]() { BlockStructure.Add(50, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks + ARRAYU64(50, 6)); }); It("should grow left an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(38, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow left an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(38, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow left an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow right an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(45, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow right an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(42, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow right an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(40, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow outwards an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 9))); }); It("should combine an existing tail with second last block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(33, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); }); It("should combine an existing tail with second last block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(31, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); }); It("should swallow a block enclosed in existing tail from left edge to inside.", [this, Dir]() { BlockStructure.Add(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing tail from inside to right edge.", [this, Dir]() { BlockStructure.Add(42, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing tail.", [this, Dir]() { BlockStructure.Add(41, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing tail.", [this, Dir]() { BlockStructure.Add(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new middle block.", [this, Dir]() { BlockStructure.Add(16, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 2) + ArrayChopLeft(SetupBlocks, 2)); }); It("should grow left an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(18, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow left an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(18, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow left an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow right an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(27, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow right an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(26, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow right an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(20, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow outwards an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 11))); }); It("should combine existing blocks when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine existing blocks when overlapping the gap.", [this, Dir]() { BlockStructure.Add(26, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should swallow a block enclosed in existing middle block from left edge to inside.", [this, Dir]() { BlockStructure.Add(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing middle block from inside to right edge.", [this, Dir]() { BlockStructure.Add(24, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing middle block.", [this, Dir]() { BlockStructure.Add(21, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing middle block.", [this, Dir]() { BlockStructure.Add(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should combine blocks when left of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(5, 25, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 28) + ArrayTail(SetupBlocks)); }); It("should combine blocks when start of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(10, 20, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when inside of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(12, 18, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when left of second block up to right of second last block.", [this, Dir]() { BlockStructure.Add(16, 23, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when start of second block up to end of second last block.", [this, Dir]() { BlockStructure.Add(20, 13, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when inside of second block up to inside of second last block.", [this, Dir]() { BlockStructure.Add(22, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when end of second block up to start of second last block.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when overlapping whole structure.", [this, Dir]() { BlockStructure.Add(5, 45, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 45)); }); Describe("when adding another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); }); Describe("when adding a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 3, 10, 5, 16, 3, 20, 7, 28, 1, 30, 3, 35, 4, 40, 5, 50, 6)); }); }); Describe("when adding a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 5, Dir); OtherStructure.Add(19, 9, Dir); OtherStructure.Add(33, 7, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 10, 19, 9, 30, 15)); }); }); }); }); } }); Describe("Remove", [this]() { for (int32 DirIdx = 0; DirIdx < DirTypes.Num(); ++DirIdx) { ESearchDir::Type Dir = DirTypes[DirIdx]; Describe(FString::Printf(TEXT("when called with %s"), *DirNames[DirIdx]), [this, Dir]() { Describe("when currently an empty structure", [this, Dir]() { Describe("when removing a block", [this, Dir]() { It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when removing another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); }); Describe("when some blocks already exist", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should ignore zero size block on head.", [this, Dir]() { BlockStructure.Remove(11, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block on tail.", [this, Dir]() { BlockStructure.Remove(41, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block on middle block.", [this, Dir]() { BlockStructure.Remove(21, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block before head.", [this, Dir]() { BlockStructure.Remove(5, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block after tail.", [this, Dir]() { BlockStructure.Remove(45, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block inside gap.", [this, Dir]() { BlockStructure.Remove(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should remove head when exact match.", [this, Dir]() { BlockStructure.Remove(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); }); It("should remove head when overlapping.", [this, Dir]() { BlockStructure.Remove(9, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); }); It("should shrink start of head.", [this, Dir]() { BlockStructure.Remove(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(12, 3))); }); It("should shrink end of head.", [this, Dir]() { BlockStructure.Remove(13, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 3))); }); It("should split head.", [this, Dir]() { BlockStructure.Remove(12, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2) + ArrayClobber(SetupBlocks, 0, ARRAYU64(13, 2))); }); It("should remove tail when exact match.", [this, Dir]() { BlockStructure.Remove(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); }); It("should remove tail when overlapping.", [this, Dir]() { BlockStructure.Remove(39, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); }); It("should shrink start of tail.", [this, Dir]() { BlockStructure.Remove(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(42, 3))); }); It("should shrink end of tail.", [this, Dir]() { BlockStructure.Remove(43, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 3))); }); It("should split tail.", [this, Dir]() { BlockStructure.Remove(42, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 2)) + ARRAYU64(43, 2)); }); It("should remove block when exact match.", [this, Dir]() { BlockStructure.Remove(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); }); It("should remove block when overlapping.", [this, Dir]() { BlockStructure.Remove(19, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); }); It("should shrink start of block.", [this, Dir]() { BlockStructure.Remove(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(22, 5))); }); It("should shrink end of block.", [this, Dir]() { BlockStructure.Remove(25, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 5))); }); It("should split block.", [this, Dir]() { BlockStructure.Remove(22, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ARRAYU64(20, 2, 25, 2) + ArrayRight(SetupBlocks, 4)); }); It("should remove all blocks with exact overlap.", [this, Dir]() { BlockStructure.Remove(10, 35, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); It("should remove all blocks with extra overlap.", [this, Dir]() { BlockStructure.Remove(0, 100, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); It("should shrink semi overlapped head and tail, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(12, 31, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2, 43, 2)); }); It("should shrink semi overlapped blocks, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(21, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 1, 32, 1) + ArrayTail(SetupBlocks)); }); Describe("when removing another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in an empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when removing a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the original structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); }); Describe("when removing a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 7, Dir); OtherStructure.Add(19, 12, Dir); OtherStructure.Add(42, 2, Dir); }); It("should result in the chopped structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(12, 3, 31, 2, 40, 2, 44, 1)); }); }); }); }); } }); Describe("SelectSerialBytes", [this]() { Describe("when the structure is empty", [this]() { It("should return 0.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 100, OtherStructure), 0); }); It("should not effect OutputStructure.", [this]() { BlockStructure.SelectSerialBytes(0, 100, OtherStructure); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); }); Describe("when the structure has enough bytes", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should supply exactly selected entire structure.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 20, OtherStructure), 20); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); }); It("should supply exactly selected serial blocks.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 10, OtherStructure), 10); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3)); }); It("should supply partially selected serial blocks, shrinking head and tail.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(2, 15, OtherStructure), 15); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(12, 3, 20, 7, 30, 3, 40, 2)); }); It("should supply partially selected serial blocks, shrinking two blocks.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(7, 6, OtherStructure), 6); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(22, 5, 30, 1)); }); It("should supply single portion of one block.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 5, OtherStructure), 5); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 5)); }); It("should supply partially selected serial blocks, skipping head by adjacent index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 15, OtherStructure), 15); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3, 40, 5)); }); It("should supply empty structure for selecting nothing, with intersecting index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 0, OtherStructure), 0); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); It("should supply empty structure for selecting nothing, with blank index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(100, 0, OtherStructure), 0); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); }); Describe("when the structure has less bytes than requested", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should supply entire structure.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 1000, OtherStructure), 20); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); }); It("should supply last part of structure, with intersecting index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 1000, OtherStructure), 14); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 6, 30, 3, 40, 5)); }); }); }); Describe("Intersect", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); Describe("when the given an empty structure", [this]() { It("should return an empty structure.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); }); Describe("when given the same structure", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return a structure of the same blocks.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); }); Describe("when given an inverted structure", [this]() { BeforeEach([this]() { OtherStructure.Add(0, 50); for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Remove(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return an empty structure.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); }); Describe("when given an fully overlapping structure", [this]() { BeforeEach([this]() { OtherStructure.Add(0, 50); }); It("should return a structure of the same blocks.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); }); Describe("when given a structure with just the same head", [this]() { BeforeEach([this]() { OtherStructure.Add(ArrayHead(SetupBlocks)[0], ArrayHead(SetupBlocks)[1]); }); It("should return a structure with just the same head.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayHead(SetupBlocks)); }); }); Describe("when given a structure with just the same tail", [this]() { BeforeEach([this]() { OtherStructure.Add(ArrayTail(SetupBlocks)[0], ArrayTail(SetupBlocks)[1]); }); It("should return a structure with just the same tail.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayTail(SetupBlocks)); }); }); Describe("when given a structure with a single matching block", [this]() { BeforeEach([this]() { OtherStructure.Add(30, 3); }); It("should return a structure with the single matching block.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(30, 3)); }); }); Describe("when given a structure with every block slightly shrunk", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2); } }); It("should return a structure with every block slightly shrunk.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(11, 3, 21, 5, 31, 1, 41, 3)); }); }); Describe("when given a structure with every block slightly grown", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx] - 1, SetupBlocks[Idx + 1] + 2); } }); It("should return a structure with every original block.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); }); Describe("when given a structure with start and end overlaps for all blocks", [this]() { BeforeEach([this]() { OtherStructure.Add(0, 50); for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Remove(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2); } }); It("should return a structure with just the start and end bytes.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(10, 1, 14, 1, 20, 1, 26, 1, 30, 1, 32, 1, 40, 1, 44, 1)); }); }); }); Describe("ToString", [this]() { Describe("when the structure is empty", [this]() { It("should return empty string.", [this]() { TEST_EQUAL(BlockStructure.ToString(), TEXT("")); }); }); Describe("when the structure has blocks", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return full string representation.", [this]() { TEST_EQUAL(BlockStructure.ToString(), TEXT("[10,5]-[20,7]-[30,3]-[40,5].")); }); It("should return clamped string representation.", [this]() { TEST_EQUAL(BlockStructure.ToString(2), TEXT("[10,5]-[20,7].. 2 more.")); }); }); }); })
```

<a id="sym-1500982"></a>

## END_DEFINE_SPEC::__anonc8e065000202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 110 · function

```
END_DEFINE_SPEC::__anonc8e065000202()
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [this]
111 Записывает в BlockStructure значение FBlockStructure()
112 Записывает в OtherStructure значение FBlockStructure()
```

<a id="sym-1500983"></a>

## END_DEFINE_SPEC::__anonc8e065000302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 116 · function

```
END_DEFINE_SPEC::__anonc8e065000302()
```

Лямбда AST · строки 116–1417

```
115 Захват лямбды — [this]
117 Вызывает Describe("Copy Constructor", [this]() { Describe("when copying an empty structure", [this]() { It("should create an empty structure.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should create an equal structure.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(NewBlockStructure)); }); It("should not share memory.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_TRUE(EnumeratePtrs(NewBlockStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0); }); }); })
153 Вызывает Describe("Move Constructor", [this]() { Describe("when currently an empty structure", [this]() { It("should create an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); It("should leave source as an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should create a structure with same data.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); const FBlockEntry* TailPtr = BlockStructure.GetTail(); FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_EQUAL(NewBlockStructure.GetHead(), HeadPtr); TEST_EQUAL(NewBlockStructure.GetTail(), TailPtr); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); It("should leave source as an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); })
201 Вызывает Describe("Copy Assignment Operator", [this]() { BeforeEach([this]() { OtherStructure.Add(5, 7); OtherStructure.Add(19, 12); OtherStructure.Add(42, 2); }); Describe("when copying an empty structure", [this]() { It("should create an empty structure.", [this]() { OtherStructure = BlockStructure; TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should create an equal structure.", [this]() { OtherStructure = BlockStructure; TEST_EQUAL(ToArrayU64(OtherStructure), ToArrayU64(BlockStructure)); }); It("should not share memory.", [this]() { OtherStructure = BlockStructure; TEST_TRUE(EnumeratePtrs(OtherStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0); }); }); })
244 Вызывает Describe("Move Assignment Operator", [this]() { BeforeEach([this]() { OtherStructure.Add(5, 7); OtherStructure.Add(19, 12); OtherStructure.Add(42, 2); }); Describe("when moving from an empty structure", [this]() { It("should become an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); It("should leave source as an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when moving from a non-empty structure", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should take memory ownership.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); const FBlockEntry* TailPtr = BlockStructure.GetTail(); OtherStructure = MoveTemp(BlockStructure); TEST_EQUAL(OtherStructure.GetHead(), HeadPtr); TEST_EQUAL(OtherStructure.GetTail(), TailPtr); }); It("should become a structure with same data.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); }); It("should make source an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); })
304 Вызывает Describe("GetHead", [this]() { Describe("when currently an empty structure", [this]() { It("should return nullptr.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); TEST_NULL(HeadPtr); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return valid ptr.", [this]() { TEST_NOT_NULL(BlockStructure.GetHead()); }); It("should return the ptr to the head block.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); if (HeadPtr != nullptr) { TEST_EQUAL(ARRAYU64(HeadPtr->GetOffset(), HeadPtr->GetSize()), ArrayHead(SetupBlocks)); } }); }); })
341 Вызывает Describe("GetTail", [this]() { Describe("when currently an empty structure", [this]() { It("should return nullptr.", [this]() { const FBlockEntry* TailPtr = BlockStructure.GetTail(); TEST_NULL(TailPtr); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return valid ptr.", [this]() { TEST_NOT_NULL(BlockStructure.GetTail()); }); It("should return the ptr to the head block.", [this]() { const FBlockEntry* TailPtr = BlockStructure.GetTail(); if (TailPtr != nullptr) { TEST_EQUAL(ARRAYU64(TailPtr->GetOffset(), TailPtr->GetSize()), ArrayTail(SetupBlocks)); } }); }); })
378 Вызывает Describe("Empty", [this]() { Describe("when currently an empty structure", [this]() { It("should stay as an empty structure.", [this]() { BlockStructure.Empty(); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should become an empty structure.", [this]() { BlockStructure.Empty(); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); })
409 Вызывает Describe("Add", [this]() { for (int32 DirIdx = 0; DirIdx < DirTypes.Num(); ++DirIdx) { ESearchDir::Type Dir = DirTypes[DirIdx]; Describe(FString::Printf(TEXT("when called with %s"), *DirNames[DirIdx]), [this, Dir]() { Describe("when currently an empty structure", [this, Dir]() { Describe("when adding a single block", [this, Dir]() { It("should result in containing the single block.", [this, Dir]() { BlockStructure.Add(70, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(70, 10)); }); It("should stay empty when adding zero.", [this, Dir]() { BlockStructure.Add(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when adding multiple blocks", [this, Dir]() { It("should result in containing each of the blocks.", [this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should combine right adjacent blocks.", [this, Dir]() { BlockStructure.Add(10, 7, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(22, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); It("should combine left adjacent blocks.", [this, Dir]() { BlockStructure.Add(22, 9, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(10, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); }); Describe("when adding another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(OtherStructure)); }); }); }); Describe("when some blocks already exist", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should ignore zero size block left of head.", [this, Dir]() { BlockStructure.Add(0, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block right of tail.", [this, Dir]() { BlockStructure.Add(100, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block in empty space.", [this, Dir]() { BlockStructure.Add(28, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new head.", [this, Dir]() { BlockStructure.Add(0, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(0, 6) + SetupBlocks); }); It("should grow left an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(8, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow left an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(8, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow left an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow right an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(15, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow right an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(12, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow right an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(10, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow outwards an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 9))); }); It("should combine an existing head with second block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(15, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); }); It("should combine an existing head with second block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(13, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); }); It("should swallow a block enclosed in existing head from left edge to inside.", [this, Dir]() { BlockStructure.Add(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing head from inside to right edge.", [this, Dir]() { BlockStructure.Add(12, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing head.", [this, Dir]() { BlockStructure.Add(11, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing head.", [this, Dir]() { BlockStructure.Add(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new tail.", [this, Dir]() { BlockStructure.Add(50, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks + ARRAYU64(50, 6)); }); It("should grow left an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(38, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow left an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(38, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow left an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow right an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(45, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow right an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(42, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow right an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(40, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow outwards an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 9))); }); It("should combine an existing tail with second last block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(33, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); }); It("should combine an existing tail with second last block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(31, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); }); It("should swallow a block enclosed in existing tail from left edge to inside.", [this, Dir]() { BlockStructure.Add(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing tail from inside to right edge.", [this, Dir]() { BlockStructure.Add(42, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing tail.", [this, Dir]() { BlockStructure.Add(41, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing tail.", [this, Dir]() { BlockStructure.Add(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new middle block.", [this, Dir]() { BlockStructure.Add(16, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 2) + ArrayChopLeft(SetupBlocks, 2)); }); It("should grow left an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(18, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow left an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(18, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow left an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow right an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(27, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow right an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(26, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow right an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(20, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow outwards an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 11))); }); It("should combine existing blocks when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine existing blocks when overlapping the gap.", [this, Dir]() { BlockStructure.Add(26, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should swallow a block enclosed in existing middle block from left edge to inside.", [this, Dir]() { BlockStructure.Add(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing middle block from inside to right edge.", [this, Dir]() { BlockStructure.Add(24, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing middle block.", [this, Dir]() { BlockStructure.Add(21, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing middle block.", [this, Dir]() { BlockStructure.Add(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should combine blocks when left of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(5, 25, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 28) + ArrayTail(SetupBlocks)); }); It("should combine blocks when start of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(10, 20, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when inside of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(12, 18, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when left of second block up to right of second last block.", [this, Dir]() { BlockStructure.Add(16, 23, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when start of second block up to end of second last block.", [this, Dir]() { BlockStructure.Add(20, 13, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when inside of second block up to inside of second last block.", [this, Dir]() { BlockStructure.Add(22, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when end of second block up to start of second last block.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when overlapping whole structure.", [this, Dir]() { BlockStructure.Add(5, 45, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 45)); }); Describe("when adding another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); }); Describe("when adding a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 3, 10, 5, 16, 3, 20, 7, 28, 1, 30, 3, 35, 4, 40, 5, 50, 6)); }); }); Describe("when adding a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 5, Dir); OtherStructure.Add(19, 9, Dir); OtherStructure.Add(33, 7, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 10, 19, 9, 30, 15)); }); }); }); }); } })
863 Вызывает Describe("Remove", [this]() { for (int32 DirIdx = 0; DirIdx < DirTypes.Num(); ++DirIdx) { ESearchDir::Type Dir = DirTypes[DirIdx]; Describe(FString::Printf(TEXT("when called with %s"), *DirNames[DirIdx]), [this, Dir]() { Describe("when currently an empty structure", [this, Dir]() { Describe("when removing a block", [this, Dir]() { It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when removing another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); }); Describe("when some blocks already exist", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should ignore zero size block on head.", [this, Dir]() { BlockStructure.Remove(11, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block on tail.", [this, Dir]() { BlockStructure.Remove(41, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block on middle block.", [this, Dir]() { BlockStructure.Remove(21, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block before head.", [this, Dir]() { BlockStructure.Remove(5, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block after tail.", [this, Dir]() { BlockStructure.Remove(45, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block inside gap.", [this, Dir]() { BlockStructure.Remove(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should remove head when exact match.", [this, Dir]() { BlockStructure.Remove(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); }); It("should remove head when overlapping.", [this, Dir]() { BlockStructure.Remove(9, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); }); It("should shrink start of head.", [this, Dir]() { BlockStructure.Remove(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(12, 3))); }); It("should shrink end of head.", [this, Dir]() { BlockStructure.Remove(13, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 3))); }); It("should split head.", [this, Dir]() { BlockStructure.Remove(12, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2) + ArrayClobber(SetupBlocks, 0, ARRAYU64(13, 2))); }); It("should remove tail when exact match.", [this, Dir]() { BlockStructure.Remove(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); }); It("should remove tail when overlapping.", [this, Dir]() { BlockStructure.Remove(39, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); }); It("should shrink start of tail.", [this, Dir]() { BlockStructure.Remove(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(42, 3))); }); It("should shrink end of tail.", [this, Dir]() { BlockStructure.Remove(43, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 3))); }); It("should split tail.", [this, Dir]() { BlockStructure.Remove(42, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 2)) + ARRAYU64(43, 2)); }); It("should remove block when exact match.", [this, Dir]() { BlockStructure.Remove(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); }); It("should remove block when overlapping.", [this, Dir]() { BlockStructure.Remove(19, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); }); It("should shrink start of block.", [this, Dir]() { BlockStructure.Remove(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(22, 5))); }); It("should shrink end of block.", [this, Dir]() { BlockStructure.Remove(25, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 5))); }); It("should split block.", [this, Dir]() { BlockStructure.Remove(22, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ARRAYU64(20, 2, 25, 2) + ArrayRight(SetupBlocks, 4)); }); It("should remove all blocks with exact overlap.", [this, Dir]() { BlockStructure.Remove(10, 35, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); It("should remove all blocks with extra overlap.", [this, Dir]() { BlockStructure.Remove(0, 100, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); It("should shrink semi overlapped head and tail, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(12, 31, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2, 43, 2)); }); It("should shrink semi overlapped blocks, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(21, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 1, 32, 1) + ArrayTail(SetupBlocks)); }); Describe("when removing another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in an empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when removing a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the original structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); }); Describe("when removing a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 7, Dir); OtherStructure.Add(19, 12, Dir); OtherStructure.Add(42, 2, Dir); }); It("should result in the chopped structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(12, 3, 31, 2, 40, 2, 44, 1)); }); }); }); }); } })
1119 Вызывает Describe("SelectSerialBytes", [this]() { Describe("when the structure is empty", [this]() { It("should return 0.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 100, OtherStructure), 0); }); It("should not effect OutputStructure.", [this]() { BlockStructure.SelectSerialBytes(0, 100, OtherStructure); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); }); Describe("when the structure has enough bytes", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should supply exactly selected entire structure.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 20, OtherStructure), 20); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); }); It("should supply exactly selected serial blocks.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 10, OtherStructure), 10); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3)); }); It("should supply partially selected serial blocks, shrinking head and tail.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(2, 15, OtherStructure), 15); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(12, 3, 20, 7, 30, 3, 40, 2)); }); It("should supply partially selected serial blocks, shrinking two blocks.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(7, 6, OtherStructure), 6); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(22, 5, 30, 1)); }); It("should supply single portion of one block.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 5, OtherStructure), 5); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 5)); }); It("should supply partially selected serial blocks, skipping head by adjacent index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 15, OtherStructure), 15); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3, 40, 5)); }); It("should supply empty structure for selecting nothing, with intersecting index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 0, OtherStructure), 0); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); It("should supply empty structure for selecting nothing, with blank index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(100, 0, OtherStructure), 0); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); }); Describe("when the structure has less bytes than requested", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should supply entire structure.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 1000, OtherStructure), 20); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); }); It("should supply last part of structure, with intersecting index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 1000, OtherStructure), 14); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 6, 30, 3, 40, 5)); }); }); })
1221 Вызывает Describe("Intersect", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); Describe("when the given an empty structure", [this]() { It("should return an empty structure.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); }); Describe("when given the same structure", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return a structure of the same blocks.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); }); Describe("when given an inverted structure", [this]() { BeforeEach([this]() { OtherStructure.Add(0, 50); for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Remove(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return an empty structure.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); }); Describe("when given an fully overlapping structure", [this]() { BeforeEach([this]() { OtherStructure.Add(0, 50); }); It("should return a structure of the same blocks.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); }); Describe("when given a structure with just the same head", [this]() { BeforeEach([this]() { OtherStructure.Add(ArrayHead(SetupBlocks)[0], ArrayHead(SetupBlocks)[1]); }); It("should return a structure with just the same head.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayHead(SetupBlocks)); }); }); Describe("when given a structure with just the same tail", [this]() { BeforeEach([this]() { OtherStructure.Add(ArrayTail(SetupBlocks)[0], ArrayTail(SetupBlocks)[1]); }); It("should return a structure with just the same tail.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayTail(SetupBlocks)); }); }); Describe("when given a structure with a single matching block", [this]() { BeforeEach([this]() { OtherStructure.Add(30, 3); }); It("should return a structure with the single matching block.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(30, 3)); }); }); Describe("when given a structure with every block slightly shrunk", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2); } }); It("should return a structure with every block slightly shrunk.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(11, 3, 21, 5, 31, 1, 41, 3)); }); }); Describe("when given a structure with every block slightly grown", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx] - 1, SetupBlocks[Idx + 1] + 2); } }); It("should return a structure with every original block.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); }); Describe("when given a structure with start and end overlaps for all blocks", [this]() { BeforeEach([this]() { OtherStructure.Add(0, 50); for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Remove(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2); } }); It("should return a structure with just the start and end bytes.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(10, 1, 14, 1, 20, 1, 26, 1, 30, 1, 32, 1, 40, 1, 44, 1)); }); }); })
1386 Вызывает Describe("ToString", [this]() { Describe("when the structure is empty", [this]() { It("should return empty string.", [this]() { TEST_EQUAL(BlockStructure.ToString(), TEXT("")); }); }); Describe("when the structure has blocks", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return full string representation.", [this]() { TEST_EQUAL(BlockStructure.ToString(), TEXT("[10,5]-[20,7]-[30,3]-[40,5].")); }); It("should return clamped string representation.", [this]() { TEST_EQUAL(BlockStructure.ToString(2), TEXT("[10,5]-[20,7].. 2 more.")); }); }); })
```

<a id="sym-1500984"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 118 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402()
```

Лямбда AST · строки 118–151

```
117 Захват лямбды — [this]
119 Вызывает Describe("when copying an empty structure", [this]() { It("should create an empty structure.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); })
129 Вызывает Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should create an equal structure.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(NewBlockStructure)); }); It("should not share memory.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_TRUE(EnumeratePtrs(NewBlockStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0); }); })
```

<a id="sym-1500985"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 120 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000502()
```

Лямбда AST · строки 120–127

```
119 Захват лямбды — [this]
121 Вызывает It("should create an empty structure.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); })
```

<a id="sym-1500986"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000502::__anonc8e065000602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 122 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000502::__anonc8e065000602()
```

Лямбда AST · строки 122–126

```
121 Захват лямбды — [this]
123 Объявляет — FBlockStructure NewBlockStructure(BlockStructure);
124 Вызывает TEST_NULL(NewBlockStructure.GetHead())
125 Вызывает TEST_NULL(NewBlockStructure.GetTail())
```

<a id="sym-1500987"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 130 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000702()
```

Лямбда AST · строки 130–150

```
129 Захват лямбды — [this]
131 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
139 Вызывает It("should create an equal structure.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(NewBlockStructure)); })
145 Вызывает It("should not share memory.", [this]() { FBlockStructure NewBlockStructure(BlockStructure); TEST_TRUE(EnumeratePtrs(NewBlockStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0); })
```

<a id="sym-1500988"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000702::__anonc8e065000802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 132 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000702::__anonc8e065000802()
```

Лямбда AST · строки 132–137

```
131 Захват лямбды — [this]
133 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
135   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1500989"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000702::__anonc8e065000902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 140 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000702::__anonc8e065000902()
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [this]
141 Объявляет — FBlockStructure NewBlockStructure(BlockStructure);
142 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(NewBlockStructure))
```

<a id="sym-1500990"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000702::__anonc8e065000a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 146 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000402::__anonc8e065000702::__anonc8e065000a02()
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — [this]
147 Объявляет — FBlockStructure NewBlockStructure(BlockStructure);
148 Вызывает TEST_TRUE(EnumeratePtrs(NewBlockStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0)
```

<a id="sym-1500991"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 154 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02()
```

Лямбда AST · строки 154–199

```
153 Захват лямбды — [this]
155 Вызывает Describe("when currently an empty structure", [this]() { It("should create an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); It("should leave source as an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
172 Вызывает Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should create a structure with same data.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); const FBlockEntry* TailPtr = BlockStructure.GetTail(); FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_EQUAL(NewBlockStructure.GetHead(), HeadPtr); TEST_EQUAL(NewBlockStructure.GetTail(), TailPtr); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); It("should leave source as an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
```

<a id="sym-1500992"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 156 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000c02()
```

Лямбда AST · строки 156–170

```
155 Захват лямбды — [this]
157 Вызывает It("should create an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); })
164 Вызывает It("should leave source as an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1500993"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000c02::__anonc8e065000d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 158 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000c02::__anonc8e065000d02()
```

Лямбда AST · строки 158–162

```
157 Захват лямбды — [this]
159 Объявляет — FBlockStructure NewBlockStructure(MoveTemp(BlockStructure));
160 Вызывает TEST_NULL(NewBlockStructure.GetHead())
161 Вызывает TEST_NULL(NewBlockStructure.GetTail())
```

<a id="sym-1500994"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000c02::__anonc8e065000e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 165 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000c02::__anonc8e065000e02()
```

Лямбда AST · строки 165–169

```
164 Захват лямбды — [this]
166 Объявляет — FBlockStructure NewBlockStructure(MoveTemp(BlockStructure));
167 Вызывает TEST_NULL(BlockStructure.GetHead())
168 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1500995"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 173 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000f02()
```

Лямбда AST · строки 173–198

```
172 Захват лямбды — [this]
174 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
182 Вызывает It("should create a structure with same data.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); const FBlockEntry* TailPtr = BlockStructure.GetTail(); FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_EQUAL(NewBlockStructure.GetHead(), HeadPtr); TEST_EQUAL(NewBlockStructure.GetTail(), TailPtr); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); })
192 Вызывает It("should leave source as an empty structure.", [this]() { FBlockStructure NewBlockStructure(MoveTemp(BlockStructure)); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1500996"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000f02::__anonc8e065001002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 175 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000f02::__anonc8e065001002()
```

Лямбда AST · строки 175–180

```
174 Захват лямбды — [this]
176 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
178   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1500997"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000f02::__anonc8e065001102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 183 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000f02::__anonc8e065001102()
```

Лямбда AST · строки 183–190

```
182 Захват лямбды — [this]
184 Объявляет — const FBlockEntry* HeadPtr = BlockStructure.GetHead();
185 Объявляет — const FBlockEntry* TailPtr = BlockStructure.GetTail();
186 Объявляет — FBlockStructure NewBlockStructure(MoveTemp(BlockStructure));
187 Вызывает TEST_EQUAL(NewBlockStructure.GetHead(), HeadPtr)
188 Вызывает TEST_EQUAL(NewBlockStructure.GetTail(), TailPtr)
189 Вызывает TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks)
```

<a id="sym-1500998"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000f02::__anonc8e065001202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 193 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065000b02::__anonc8e065000f02::__anonc8e065001202()
```

Лямбда AST · строки 193–197

```
192 Захват лямбды — [this]
194 Объявляет — FBlockStructure NewBlockStructure(MoveTemp(BlockStructure));
195 Вызывает TEST_NULL(BlockStructure.GetHead())
196 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1500999"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 202 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302()
```

Лямбда AST · строки 202–242

```
201 Захват лямбды — [this]
203 Вызывает BeforeEach([this]() { OtherStructure.Add(5, 7); OtherStructure.Add(19, 12); OtherStructure.Add(42, 2); })
210 Вызывает Describe("when copying an empty structure", [this]() { It("should create an empty structure.", [this]() { OtherStructure = BlockStructure; TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); })
220 Вызывает Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should create an equal structure.", [this]() { OtherStructure = BlockStructure; TEST_EQUAL(ToArrayU64(OtherStructure), ToArrayU64(BlockStructure)); }); It("should not share memory.", [this]() { OtherStructure = BlockStructure; TEST_TRUE(EnumeratePtrs(OtherStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0); }); })
```

<a id="sym-1501000"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 204 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001402()
```

Лямбда AST · строки 204–208

```
203 Захват лямбды — [this]
205 Вызывает OtherStructure.Add(5, 7)
206 Вызывает OtherStructure.Add(19, 12)
207 Вызывает OtherStructure.Add(42, 2)
```

