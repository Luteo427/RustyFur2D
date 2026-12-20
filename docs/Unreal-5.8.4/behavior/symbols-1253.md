# Записи 1252001–1253000

[По модулям](README.md) · [Предыдущий том](symbols-1252.md) · [Следующий том](symbols-1254.md)

<a id="sym-1252001"></a>

## FPackageObjectIndex::ToExport

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 139 · function

```
uint32 FPackageObjectIndex::ToExport() const
```

AST · строки 139–143

```
141 Вызывает check(IsExport())
142 Возвращает uint32(TypeAndId)
```

<a id="sym-1252002"></a>

## FPackageObjectIndex::ToPackageImportRef

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 145 · function

```
FPackageImportReference FPackageObjectIndex::ToPackageImportRef() const
```

AST · строки 145–150

```
147 Объявляет — uint32 ImportedPackageIndex = static_cast<uint32>((TypeAndId & IndexMask) >> 32);
148 Объявляет — uint32 ExportHash = static_cast<uint32>(TypeAndId);
149 Возвращает FPackageImportReference(ImportedPackageIndex, ExportHash)
```

<a id="sym-1252003"></a>

## FPackageObjectIndex::Value

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 152 · function

```
uint64 FPackageObjectIndex::Value() const
```

AST · строки 152–155

```
154 Возвращает TypeAndId & IndexMask
```

<a id="sym-1252004"></a>

## FPackageObjectIndex::operator ==

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 157 · function

```
bool FPackageObjectIndex::operator ==(FPackageObjectIndex Other) const
```

Результат определяет оператор == для левого операнда TypeAndId и правого операнда Other.TypeAndId.

AST · строки 157–160

```
159 Возвращает TypeAndId == Other.TypeAndId
```

<a id="sym-1252005"></a>

## FPackageObjectIndex::operator !=

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 162 · function

```
bool FPackageObjectIndex::operator !=(FPackageObjectIndex Other) const
```

Результат определяет оператор != для левого операнда TypeAndId и правого операнда Other.TypeAndId.

AST · строки 162–165

```
164 Возвращает TypeAndId != Other.TypeAndId
```

<a id="sym-1252006"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 167 · function

```
FArchive & operator <<(FArchive & Ar,FPackageObjectIndex & Value)
```

Границы Ctags · строки 167–171

```
169 Операция — Ar << Value.TypeAndId
170 Возвращает Ar
```

<a id="sym-1252007"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 173 · function

```
uint32 GetTypeHash(const FPackageObjectIndex & Value)
```

Возвращает результат uint32 с аргументами Value.TypeAndId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает uint32(Value.TypeAndId)
```

<a id="sym-1252008"></a>

## FPublicExportKey::FPublicExportKey

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 182 · function

```
FPublicExportKey::FPublicExportKey()
```

AST · строки 182–184

```
183 Пустое тело функции.
```

<a id="sym-1252009"></a>

## FPublicExportKey::IsNull

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 186 · function

```
bool FPublicExportKey::IsNull() const
```

AST · строки 186–189

```
188 Возвращает GetExportHash() == 0
```

<a id="sym-1252010"></a>

## FPublicExportKey::GetPackageId

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 191 · function

```
FPackageId FPublicExportKey::GetPackageId() const
```

AST · строки 191–194

```
193 Возвращает FPackageId::FromValue(uint64(PackageIdHigh) << 32 | PackageIdLow)
```

<a id="sym-1252011"></a>

## FPublicExportKey::GetExportHash

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 196 · function

```
uint64 FPublicExportKey::GetExportHash() const
```

AST · строки 196–199

```
198 Возвращает uint64(ExportHashHigh) << 32 | ExportHashLow
```

<a id="sym-1252012"></a>

## FPublicExportKey::operator ==

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 201 · function

```
bool FPublicExportKey::operator ==(const FPublicExportKey & Other) const
```

AST · строки 201–205

```
203 Возвращает GetExportHash() == Other.GetExportHash() && GetPackageId() == Other.GetPackageId()
```

<a id="sym-1252013"></a>

## FPublicExportKey::operator !=

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 207 · function

```
bool FPublicExportKey::operator !=(const FPublicExportKey & Other) const
```

AST · строки 207–211

```
209 Возвращает GetExportHash() != Other.GetExportHash() || GetPackageId() != Other.GetPackageId()
```

<a id="sym-1252014"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 213 · function

```
uint32 GetTypeHash(const FPublicExportKey & In)
```

AST · строки 213–216

```
215 Возвращает HashCombine(GetTypeHash(In.GetPackageId()), GetTypeHash(In.GetExportHash()))
```

<a id="sym-1252015"></a>

## FPublicExportKey::MakeKey

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 218 · function

```
FPublicExportKey FPublicExportKey::MakeKey(FPackageId PackageId,uint64 ExportHash)
```

AST · строки 218–224

```
220 Вызывает check(PackageId.IsValid())
221 Вызывает check(ExportHash)
222 Объявляет — uint64 PackageIdValue = PackageId.Value();
223 Возвращает FPublicExportKey(uint32(PackageIdValue >> 32), uint32(PackageIdValue), uint32(ExportHash >> 32), uint32(ExportHash))
```

<a id="sym-1252016"></a>

## FPublicExportKey::FromPackageImport

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 226 · function

```
FPublicExportKey FPublicExportKey::FromPackageImport(FPackageObjectIndex ObjectIndex,const TArrayView<const FPackageId> & ImportedPackageIds,const TArrayView<const uint64> & ImportedPublicExportHashes)
```

AST · строки 226–233

```
228 Вызывает check(ObjectIndex.IsPackageImport())
229 Объявляет — FPackageImportReference PackageImportRef = ObjectIndex.ToPackageImportRef();
230 Объявляет — FPackageId PackageId = ImportedPackageIds[PackageImportRef.GetImportedPackageIndex()];
231 Объявляет — uint64 ExportHash = ImportedPublicExportHashes[PackageImportRef.GetImportedPublicExportHashIndex()];
232 Возвращает MakeKey(PackageId, ExportHash)
```

<a id="sym-1252017"></a>

## FPublicExportKey::FPublicExportKey

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 236 · function

```
FPublicExportKey::FPublicExportKey(uint32 InPackageIdHigh,uint32 InPackageIdLow,uint32 InExportHashHigh,uint32 InExportHashLow)
```

AST · строки 236–242

```
237 Инициализирует — : PackageIdHigh(InPackageIdHigh) , PackageIdLow(InPackageIdLow) , ExportHashHigh(InExportHashHigh) , ExportHashLow(InExportHashLow)
241 Пустое тело функции.
```

<a id="sym-1252018"></a>

## LexToString

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 259 · function

```
const TCHAR * LexToString(EExportFilterFlags Flags)
```

AST · строки 259–269

```
261 Выбор ветви — switch (Flags)
263   Ветка EExportFilterFlags::NotForServer
263     Возвращает TEXT("NotForServer")
264   Ветка EExportFilterFlags::NotForClient
264     Возвращает TEXT("NotForClient")
265   Ветка EExportFilterFlags::None
265     Возвращает TEXT("None")
266   Ветка default
266     Вызывает checkNoEntry()
268 Возвращает TEXT("")
```

<a id="sym-1252019"></a>

## FScriptObjectEntry::FScriptObjectEntry

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 367 · function

```
FScriptObjectEntry::FScriptObjectEntry()
```

AST · строки 367–367

```
367 Пустое тело функции.
```

<a id="sym-1252020"></a>

## FindAllRuntimeScriptPackages

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 427 · prototype

```
void FindAllRuntimeScriptPackages(FRuntimeScriptPackages & OutPackages)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239902)

<a id="sym-1252021"></a>

## MakeAsyncPackageLoader2

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 436 · prototype

```
IAsyncPackageLoader * MakeAsyncPackageLoader2(FIoDispatcher & InIoDispatcher)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240585)

Комментарий исходника

```
Creates a new instance of the AsyncPackageLoader #2.

@param InIoDispatcher				The I/O dispatcher.

@return The async package loader.
```

<a id="sym-1252022"></a>

## NotifyRegistrationEvent

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingEvents.h, строка 30 · prototype

```
void NotifyRegistrationEvent(FName PackageName,FName Name,ENotifyRegistrationType NotifyRegistrationType,ENotifyRegistrationPhase NotifyRegistrationPhase,UObject * (* InRegister)(ETypeConstructPhase)=nullptr,bool InbDynamic=false,UObject * FinishedObject=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 709](symbols-1249.md#sym-1248119) · [строка 715](symbols-1249.md#sym-1248120) · [строка 725](symbols-1249.md#sym-1248121) · [строка 731](symbols-1249.md#sym-1248122)

<a id="sym-1252023"></a>

## NotifyScriptVersePackage

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingEvents.h, строка 31 · prototype

```
void NotifyScriptVersePackage(Verse::VPackage * Package)
```

Реализация для этой записи пока не установлена.

<a id="sym-1252024"></a>

## NotifyRegistrationComplete

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingEvents.h, строка 32 · prototype

```
void NotifyRegistrationComplete()
```

Реализация для этой записи пока не установлена.

<a id="sym-1252025"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(AsyncLoadingFlush,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1252026"></a>

## DECLARE_DELEGATE

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 14 · prototype

```
DECLARE_DELEGATE(FOnAsyncLoadingFlushComplete)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAsyncLoadingFlushComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1252027"></a>

## FAsyncLoadingFlushContext::FAsyncLoadingFlushContext

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 22 · prototype

```
FAsyncLoadingFlushContext::FAsyncLoadingFlushContext(const FString & Context)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240591)

<a id="sym-1252028"></a>

## FAsyncLoadingFlushContext::FAsyncLoadingFlushContext

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 23 · prototype

```
FAsyncLoadingFlushContext::FAsyncLoadingFlushContext(FString && Context)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240592)

<a id="sym-1252029"></a>

## FAsyncLoadingFlushContext::~FAsyncLoadingFlushContext

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 24 · prototype

```
FAsyncLoadingFlushContext::~FAsyncLoadingFlushContext()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240593)

<a id="sym-1252030"></a>

## FAsyncLoadingFlushContext::Flush

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 26 · prototype

```
void FAsyncLoadingFlushContext::Flush(const FOnAsyncLoadingFlushComplete & OnFlushComplete)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240594)

<a id="sym-1252031"></a>

## FAsyncLoadingFlushContext::GetId

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 28 · function

```
int32 FAsyncLoadingFlushContext::GetId() const
```

AST · строки 28–28

```
28 Возвращает Id
```

<a id="sym-1252032"></a>

## FAsyncLoadingFlushContext::FAsyncLoadingFlushContext

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 31 · prototype

```
FAsyncLoadingFlushContext::FAsyncLoadingFlushContext()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252033"></a>

## FAsyncLoadingFlushContext::CleanupTickers

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 33 · prototype

```
void FAsyncLoadingFlushContext::CleanupTickers()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240595)

<a id="sym-1252034"></a>

## FAsyncLoadingFlushContext::OnAsyncLoadingCheck

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 35 · prototype

```
bool FAsyncLoadingFlushContext::OnAsyncLoadingCheck(float DeltaTime)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240596)

<a id="sym-1252035"></a>

## FAsyncLoadingFlushContext::OnAsyncLoadingWarn

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoadingFlushContext.h, строка 36 · prototype

```
bool FAsyncLoadingFlushContext::OnAsyncLoadingWarn(float DeltaTime)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240597)

<a id="sym-1252036"></a>

## IsGarbageCollectionLocked

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 43 · prototype

```
bool IsGarbageCollectionLocked()
```

Комментарий исходника

```
Returns true if we're inside a FGCScopeGuard
```

<a id="sym-1252037"></a>

## IsNativeCodePackage

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 46 · prototype

```
bool IsNativeCodePackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240649)

<a id="sym-1252038"></a>

## CanPostLoadOnAsyncLoadingThread

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 49 · prototype

```
bool CanPostLoadOnAsyncLoadingThread(UObject * Object)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240650)

Комментарий исходника

```
Checks if the object can have PostLoad called on the Async Loading Thread
```

<a id="sym-1252039"></a>

## ClearFlagsAndDissolveClustersFromLoadedObjects

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 53 · function

```
void ClearFlagsAndDissolveClustersFromLoadedObjects(T & LoadedObjects)
```

AST · строки 53–67

```
55 Объявляет — const EObjectFlags ObjectLoadFlags = RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects | RF_WasLoaded;
56 Перебор — for (UObject* ObjRef : LoadedObjects)
58   Если (ObjRef)
60     Вызывает ObjRef->AtomicallyClearFlags(ObjectLoadFlags)
61     Если (ObjRef->HasAnyInternalFlags(EInternalObjectFlags::ClusterRoot))
63       Вызывает GUObjectClusters.DissolveCluster(ObjRef)
```

<a id="sym-1252040"></a>

## FAsyncLoadingThreadSettings::FAsyncLoadingThreadSettings

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 80 · prototype

```
FAsyncLoadingThreadSettings::FAsyncLoadingThreadSettings()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240647)

<a id="sym-1252041"></a>

## FAsyncLoadingThreadSettings::Get

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 83 · prototype

```
FAsyncLoadingThreadSettings & FAsyncLoadingThreadSettings::Get()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240648)

Комментарий исходника

```
Gets the ALT settigns from ini (or command line).
```

<a id="sym-1252042"></a>

## IAsyncPackageLoader::~IAsyncPackageLoader

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 92 · prototype

```
IAsyncPackageLoader::~IAsyncPackageLoader()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252043"></a>

## IAsyncPackageLoader::InitializeLoading

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 97 · prototype

```
void IAsyncPackageLoader::InitializeLoading()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252044"></a>

## IAsyncPackageLoader::ShutdownLoading

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 102 · prototype

```
void IAsyncPackageLoader::ShutdownLoading()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252045"></a>

## IAsyncPackageLoader::StartThread

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 104 · prototype

```
void IAsyncPackageLoader::StartThread()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252046"></a>

## IAsyncPackageLoader::ShouldAlwaysLoadPackageAsync

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 107 · function

```
bool IAsyncPackageLoader::ShouldAlwaysLoadPackageAsync(const FPackagePath & PackagePath)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-1252047"></a>

## IAsyncPackageLoader::LoadPackage

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 122 · prototype

```
int32 IAsyncPackageLoader::LoadPackage(const FPackagePath & PackagePath,FName CustomPackageName,FLoadPackageAsyncDelegate InCompletionDelegate,EPackageFlags InPackageFlags,int32 InPIEInstanceID,int32 InPackagePriority,const FLinkerInstancingContext * InInstancingContext,uint32 InLoadFlags)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252048"></a>

## IAsyncPackageLoader::LoadPackage

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 139 · function

```
int32 IAsyncPackageLoader::LoadPackage(const FPackagePath & PackagePath,FLoadPackageAsyncOptionalParams OptionalParams)
```

AST · строки 139–143

```
141 Вызывает checkf(false, TEXT("Not Implemented"))
142 Возвращает INDEX_NONE
```

<a id="sym-1252049"></a>

## IAsyncPackageLoader::ProcessLoading

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 152 · prototype

```
EAsyncPackageState::Type IAsyncPackageLoader::ProcessLoading(bool bUseTimeLimit,bool bUseFullTimeLimit,double TimeLimit)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252050"></a>

## IAsyncPackageLoader::ProcessLoadingUntilComplete

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 160 · prototype

```
EAsyncPackageState::Type IAsyncPackageLoader::ProcessLoadingUntilComplete(TFunctionRef<bool ()> CompletionPredicate,double TimeLimit)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252051"></a>

## IAsyncPackageLoader::CancelLoading

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 167 · prototype

```
void IAsyncPackageLoader::CancelLoading()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252052"></a>

## IAsyncPackageLoader::SuspendLoading

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 174 · prototype

```
void IAsyncPackageLoader::SuspendLoading()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252053"></a>

## IAsyncPackageLoader::ResumeLoading

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 181 · prototype

```
void IAsyncPackageLoader::ResumeLoading()
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252054"></a>

## IAsyncPackageLoader::FlushLoading

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 188 · prototype

```
void IAsyncPackageLoader::FlushLoading(TConstArrayView<int32> RequestIds)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252055"></a>

## IAsyncPackageLoader::GetNumQueuedPackages

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 193 · prototype

```
int32 IAsyncPackageLoader::GetNumQueuedPackages()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252056"></a>

## IAsyncPackageLoader::GetNumAsyncPackages

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 198 · prototype

```
int32 IAsyncPackageLoader::GetNumAsyncPackages()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252057"></a>

## IAsyncPackageLoader::GetAsyncLoadPercentage

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 205 · prototype

```
float IAsyncPackageLoader::GetAsyncLoadPercentage(const FName & PackageName)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252058"></a>

## IAsyncPackageLoader::IsAsyncLoadingSuspended

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 210 · prototype

```
bool IAsyncPackageLoader::IsAsyncLoadingSuspended()
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252059"></a>

## IAsyncPackageLoader::IsInAsyncLoadThread

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 215 · prototype

```
bool IAsyncPackageLoader::IsInAsyncLoadThread()
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252060"></a>

## IAsyncPackageLoader::IsMultithreaded

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 222 · prototype

```
bool IAsyncPackageLoader::IsMultithreaded()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252061"></a>

## IAsyncPackageLoader::IsAsyncLoadingPackages

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 229 · prototype

```
bool IAsyncPackageLoader::IsAsyncLoadingPackages()
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252062"></a>

## IAsyncPackageLoader::NotifyConstructedDuringAsyncLoading

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 231 · prototype

```
void IAsyncPackageLoader::NotifyConstructedDuringAsyncLoading(UObject * Object,bool bSubObject)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252063"></a>

## IAsyncPackageLoader::NotifyUnreachableObjects

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 233 · prototype

```
void IAsyncPackageLoader::NotifyUnreachableObjects(const TArrayView<FUObjectItem * > & UnreachableObjects)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252064"></a>

## IAsyncPackageLoader::NotifyRegistrationEvent

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 235 · prototype

```
void IAsyncPackageLoader::NotifyRegistrationEvent(FName PackageName,FName Name,ENotifyRegistrationType NotifyRegistrationType,ENotifyRegistrationPhase NotifyRegistrationPhase,FTypeConstructFunc * InRegister,bool InbDynamic,UObject * FinishedObject)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252065"></a>

## IAsyncPackageLoader::NotifyScriptVersePackage

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 238 · function

```
void IAsyncPackageLoader::NotifyScriptVersePackage(Verse::VPackage * Package)
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-1252066"></a>

## IAsyncPackageLoader::NotifyRegistrationComplete

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 240 · prototype

```
void IAsyncPackageLoader::NotifyRegistrationComplete()
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252067"></a>

## IAsyncPackageLoader::GetLoaderType

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 242 · prototype

```
ELoaderType IAsyncPackageLoader::GetLoaderType() const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252068"></a>

## IAsyncPackageLoader::GetNextRequestId

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 245 · prototype

```
int32 IAsyncPackageLoader::GetNextRequestId()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240639)

<a id="sym-1252069"></a>

## ResetAsyncLoadingStats

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 256 · prototype

```
void ResetAsyncLoadingStats()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240695)

<a id="sym-1252070"></a>

## IsTimeLimitExceededPrint

Source/Runtime/CoreUObject/Public/Serialization/AsyncPackageLoader.h, строка 263 · prototype

```
void IsTimeLimitExceededPrint(double InTickStartTime,double CurrentTime,double LastTestTime,double InTimeLimit,const TCHAR * InLastTypeOfWorkPerformed=nullptr,UObject * InLastObjectWorkWasPerformedOn=nullptr)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240696)

<a id="sym-1252071"></a>

## FBasePackageWriter::CreateLinkerArchive

Source/Runtime/CoreUObject/Public/Serialization/BasePackageWriter.h, строка 12 · prototype

```
TUniquePtr<FLargeMemoryWriter> FBasePackageWriter::CreateLinkerArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240701)

Комментарий исходника

```
Create the FLargeMemoryWriter to which the Header and Exports are written during the save.
```

<a id="sym-1252072"></a>

## FBasePackageWriter::CreateLinkerExportsArchive

Source/Runtime/CoreUObject/Public/Serialization/BasePackageWriter.h, строка 16 · prototype

```
TUniquePtr<FLargeMemoryWriter> FBasePackageWriter::CreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240702)

Комментарий исходника

```
Returns an archive to be used when serializing exports.
```

<a id="sym-1252073"></a>

## FBaseCookedPackageWriter::CreateLinkerArchive

Source/Runtime/CoreUObject/Public/Serialization/BasePackageWriter.h, строка 25 · prototype

```
TUniquePtr<FLargeMemoryWriter> FBaseCookedPackageWriter::CreateLinkerArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240703)

Комментарий исходника

```
Create the FLargeMemoryWriter to which the Header and Exports are written during the save.
```

<a id="sym-1252074"></a>

## FBaseCookedPackageWriter::CreateLinkerExportsArchive

Source/Runtime/CoreUObject/Public/Serialization/BasePackageWriter.h, строка 29 · prototype

```
TUniquePtr<FLargeMemoryWriter> FBaseCookedPackageWriter::CreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240704)

Комментарий исходника

```
Returns an archive to be used when serializing exports.
```

<a id="sym-1252075"></a>

## UE::PackageWriter::Private::HashAndWrite

Source/Runtime/CoreUObject/Public/Serialization/BasePackageWriter.h, строка 43 · prototype

```
void UE::PackageWriter::Private::HashAndWrite(const UE::PackageWriter::Private::FWriteFileData & WriteFileData,FMD5 & AccumulatedHash,const TRefCountPtr<FPackageHashes> & PackageHashes,IPackageWriter::EWriteOptions WriteOptions)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240700)

Комментарий исходника

```
Synchronously write if requested and hash if requested the data in WriteFileData to the filename in WriteFileData,
based on the given WriteOptions and WriteFileData's filetype flags.
This function is a cooker implementation detail and might be changed without deprecation in a future version.
```

<a id="sym-1252076"></a>

## MakeIoFilenameHash

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 72 · prototype

```
FIoFilenameHash MakeIoFilenameHash(const FString & Filename)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240709)

Комментарий исходника

```
Helpers to create the hash from a filename. Returns IOFILENAMEHASH_NONE if and only if the filename is empty.
```

<a id="sym-1252077"></a>

## MakeIoFilenameHash

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 74 · prototype

```
FIoFilenameHash MakeIoFilenameHash(const FPackagePath & Filename)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240708)

Комментарий исходника

```
Helpers to create the hash from a FPackagePath. Returns IOFILENAMEHASH_NONE if and only if the PackagePath is empty.
```

<a id="sym-1252078"></a>

## MakeIoFilenameHash

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 76 · prototype

```
FIoFilenameHash MakeIoFilenameHash(const FIoChunkId & ChunkID)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240710)

Комментарий исходника

```
Helpers to create the hash from a chunk id. Returns IOFILENAMEHASH_NONE if and only if the chunk id is invalid.
```

<a id="sym-1252079"></a>

## IBulkDataIORequest::~IBulkDataIORequest

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 87 · prototype

```
IBulkDataIORequest::~IBulkDataIORequest()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252080"></a>

## IBulkDataIORequest::PollCompletion

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 89 · prototype

```
bool IBulkDataIORequest::PollCompletion() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252081"></a>

## IBulkDataIORequest::WaitCompletion

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 90 · prototype

```
bool IBulkDataIORequest::WaitCompletion(float TimeLimitSeconds=0.0f)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252082"></a>

## IBulkDataIORequest::GetReadResults

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 92 · prototype

```
uint8 * IBulkDataIORequest::GetReadResults()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252083"></a>

## IBulkDataIORequest::GetSize

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 93 · prototype

```
int64 IBulkDataIORequest::GetSize() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252084"></a>

## IBulkDataIORequest::Cancel

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 95 · prototype

```
void IBulkDataIORequest::Cancel()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252085"></a>

## LexToString

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 173 · prototype

```
FStringBuilderBase & LexToString(EBulkDataFlags Flags,FStringBuilderBase & Sb)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240705)

<a id="sym-1252086"></a>

## LexToString

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 174 · prototype

```
FString LexToString(EBulkDataFlags Flags)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240706)

<a id="sym-1252087"></a>

## GetIoChunkTypeFromFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 177 · prototype

```
EIoChunkType GetIoChunkTypeFromFlags(EBulkDataFlags Flags)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240707)

Комментарий исходника

```
Returns the IoChunk type that we expect to be produced from a given EBulkDataFlags
```

<a id="sym-1252088"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 183 · function

```
FArchive & operator <<(FArchive & Ar,EBulkDataFlags & Flags)
```

Границы Ctags · строки 183–187

```
185 Операция — Ar << (uint32&)Flags
186 Возвращает Ar
```

<a id="sym-1252089"></a>

## FOwnedBulkDataPtr::FOwnedBulkDataPtr

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 221 · function

```
FOwnedBulkDataPtr::FOwnedBulkDataPtr(void * InAllocatedData)
```

AST · строки 221–227

```
222 Инициализирует — : AllocatedData(InAllocatedData) , MappedHandle(nullptr) , MappedRegion(nullptr)
225 Пустое тело функции.
```

<a id="sym-1252090"></a>

## FOwnedBulkDataPtr::FOwnedBulkDataPtr

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 229 · function

```
FOwnedBulkDataPtr::FOwnedBulkDataPtr(IMappedFileHandle * Handle,IMappedFileRegion * Region)
```

AST · строки 229–235

```
230 Инициализирует — : AllocatedData(nullptr) , MappedHandle(Handle) , MappedRegion(Region)
233 Пустое тело функции.
```

<a id="sym-1252091"></a>

## FOwnedBulkDataPtr::~FOwnedBulkDataPtr

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 237 · prototype

```
FOwnedBulkDataPtr::~FOwnedBulkDataPtr()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240735)

<a id="sym-1252092"></a>

## FOwnedBulkDataPtr::GetPointer

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 238 · prototype

```
const void * FOwnedBulkDataPtr::GetPointer()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240736)

<a id="sym-1252093"></a>

## FOwnedBulkDataPtr::GetMappedHandle

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 240 · function

```
IMappedFileHandle * FOwnedBulkDataPtr::GetMappedHandle()
```

AST · строки 240–243

```
242 Возвращает MappedHandle
```

<a id="sym-1252094"></a>

## FOwnedBulkDataPtr::GetMappedRegion

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 244 · function

```
IMappedFileRegion * FOwnedBulkDataPtr::GetMappedRegion()
```

AST · строки 244–247

```
246 Возвращает MappedRegion
```

<a id="sym-1252095"></a>

## FOwnedBulkDataPtr::IsDataMemoryMapped

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 248 · function

```
bool FOwnedBulkDataPtr::IsDataMemoryMapped() const
```

Результат определяет оператор != для левого операнда MappedHandle и правого операнда nullptr.

AST · строки 248–251

```
250 Возвращает MappedHandle != nullptr
```

<a id="sym-1252096"></a>

## FOwnedBulkDataPtr::RelinquishOwnership

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 253 · function

```
void FOwnedBulkDataPtr::RelinquishOwnership()
```

AST · строки 253–258

```
255 Записывает в AllocatedData значение nullptr
256 Записывает в MappedHandle значение nullptr
257 Записывает в MappedRegion значение nullptr
```

<a id="sym-1252097"></a>

## FOwnedBulkDataPtr::FOwnedBulkDataPtr

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 262 · function

```
FOwnedBulkDataPtr::FOwnedBulkDataPtr()
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1252098"></a>

## UE::BulkData::Private::FBulkMetaData::FBulkMetaData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 320 · function

```
UE::BulkData::Private::FBulkMetaData::FBulkMetaData()
```

AST · строки 320–326

```
322 Вызывает SetOffset(-1)
323 Ветка препроцессора — #if !USE_RUNTIME_BULKDATA
324   Вызывает SetSizeOnDisk(-1)
```

<a id="sym-1252099"></a>

## UE::BulkData::Private::FBulkMetaData::FBulkMetaData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 328 · function

```
UE::BulkData::Private::FBulkMetaData::FBulkMetaData(EBulkDataFlags Flags)
```

AST · строки 328–332

```
329 Инициализирует — : FBulkMetaData()
331 Вызывает SetFlags(Flags)
```

<a id="sym-1252100"></a>

## UE::BulkData::Private::FBulkMetaData::GetSize

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 334 · function

```
int64 UE::BulkData::Private::FBulkMetaData::GetSize() const
```

AST · строки 334–337

```
336 Возвращает static_cast<int64>(ReadUInt40(Data))
```

<a id="sym-1252101"></a>

## UE::BulkData::Private::FBulkMetaData::SetSize

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 339 · function

```
void UE::BulkData::Private::FBulkMetaData::SetSize(int64 Size)
```

AST · строки 339–343

```
341 Вызывает check(Size <= MaxSize)
342 Вызывает WriteUInt40(Data, uint64(Size))
```

<a id="sym-1252102"></a>

## UE::BulkData::Private::FBulkMetaData::GetSizeOnDisk

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 345 · function

```
int64 UE::BulkData::Private::FBulkMetaData::GetSizeOnDisk() const
```

AST · строки 345–352

```
347 Ветка препроцессора — #if USE_RUNTIME_BULKDATA
348   Возвращает GetSize()
349   Ветка препроцессора — #else
350     Возвращает static_cast<int64>(*reinterpret_cast<const int64*>(&Data[16]))
```

<a id="sym-1252103"></a>

## UE::BulkData::Private::FBulkMetaData::SetSizeOnDisk

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 354 · function

```
void UE::BulkData::Private::FBulkMetaData::SetSizeOnDisk(int64 SizeOnDisk)
```

AST · строки 354–359

```
356 Ветка препроцессора — #if !USE_RUNTIME_BULKDATA
357   Записывает в *reinterpret_cast<int64*>(&Data[16]) значение SizeOnDisk
```

<a id="sym-1252104"></a>

## UE::BulkData::Private::FBulkMetaData::GetOffset

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 361 · function

```
int64 UE::BulkData::Private::FBulkMetaData::GetOffset() const
```

AST · строки 361–365

```
363 Объявляет — const int64 Offset = static_cast<int64>(ReadUInt40(Data + 5));
364 Возвращает Offset > MaxOffset ? INDEX_NONE : Offset
```

<a id="sym-1252105"></a>

## UE::BulkData::Private::FBulkMetaData::SetOffset

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 367 · function

```
void UE::BulkData::Private::FBulkMetaData::SetOffset(int64 Offset)
```

AST · строки 367–377

```
369 Вызывает check(Offset <= MaxOffset)
371 Если (Offset < 0)
373   Записывает в Offset значение MAX_int64
376 Вызывает WriteUInt40(Data + 5, uint64(Offset))
```

<a id="sym-1252106"></a>

## UE::BulkData::Private::FBulkMetaData::GetOffsetAndLength

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 379 · prototype

```
FIoOffsetAndLength UE::BulkData::Private::FBulkMetaData::GetOffsetAndLength() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240719)

<a id="sym-1252107"></a>

## UE::BulkData::Private::FBulkMetaData::GetLockStatus

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 381 · function

```
EBulkDataLockStatus UE::BulkData::Private::FBulkMetaData::GetLockStatus() const
```

AST · строки 381–384

```
383 Возвращает static_cast<EBulkDataLockStatus>(Data[11])
```

<a id="sym-1252108"></a>

## UE::BulkData::Private::FBulkMetaData::SetLockStatus

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 386 · function

```
void UE::BulkData::Private::FBulkMetaData::SetLockStatus(EBulkDataLockStatus Status)
```

AST · строки 386–389

```
388 Записывает в Data[11] значение uint8(Status)
```

<a id="sym-1252109"></a>

## UE::BulkData::Private::FBulkMetaData::GetFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 391 · function

```
EBulkDataFlags UE::BulkData::Private::FBulkMetaData::GetFlags() const
```

AST · строки 391–394

```
393 Возвращает static_cast<EBulkDataFlags>(*reinterpret_cast<const uint32*>(&Data[12]))
```

<a id="sym-1252110"></a>

## UE::BulkData::Private::FBulkMetaData::SetFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 396 · function

```
void UE::BulkData::Private::FBulkMetaData::SetFlags(EBulkDataFlags Flags)
```

AST · строки 396–399

```
398 Записывает в *reinterpret_cast<uint32*>(&Data[12]) значение static_cast<uint32>(Flags)
```

<a id="sym-1252111"></a>

## UE::BulkData::Private::FBulkMetaData::AddFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 401 · function

```
void UE::BulkData::Private::FBulkMetaData::AddFlags(EBulkDataFlags Flags)
```

AST · строки 401–404

```
403 Обновляет *reinterpret_cast<uint32*>(&Data[12]) операцией |= с static_cast<uint32>(Flags)
```

<a id="sym-1252112"></a>

## UE::BulkData::Private::FBulkMetaData::ClearFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 406 · function

```
void UE::BulkData::Private::FBulkMetaData::ClearFlags(EBulkDataFlags Flags)
```

AST · строки 406–409

```
408 Обновляет *reinterpret_cast<uint32*>(&Data[12]) операцией &= с ~static_cast<uint32>(Flags)
```

<a id="sym-1252113"></a>

## UE::BulkData::Private::FBulkMetaData::HasAnyFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 411 · function

```
bool UE::BulkData::Private::FBulkMetaData::HasAnyFlags(EBulkDataFlags Flags) const
```

AST · строки 411–414

```
413 Возвращает (GetFlags() & Flags) != 0
```

<a id="sym-1252114"></a>

## UE::BulkData::Private::FBulkMetaData::HasAllFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 416 · function

```
bool UE::BulkData::Private::FBulkMetaData::HasAllFlags(EBulkDataFlags Flags) const
```

AST · строки 416–419

```
418 Возвращает (GetFlags() & Flags) == Flags
```

<a id="sym-1252115"></a>

## UE::BulkData::Private::FBulkMetaData::FromSerialized

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 427 · prototype

```
bool UE::BulkData::Private::FBulkMetaData::FromSerialized(FArchive & Ar,int64 ElementSize,FBulkMetaData & OutMetaData,int64 & OutDuplicateOffset)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240718)

Комментарий исходника

```
Serializes FBulkMetaResource from the given archive and builds the returned FBulkMetaData from it. 
The offset for duplicated data will also be returned

All fields of OutMetaData will be overwritten, including lock status.
```

<a id="sym-1252116"></a>

## UE::BulkData::Private::FBulkMetaData::FromSerialized

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 430 · function

```
bool UE::BulkData::Private::FBulkMetaData::FromSerialized(FArchive & Ar,int64 ElementSize,FBulkMetaData & OutMetaData)
```

AST · строки 430–434

```
432 Объявляет — int64 DuplicateOffset = INDEX_NONE;
433 Возвращает FromSerialized(Ar, ElementSize, OutMetaData, DuplicateOffset)
```

<a id="sym-1252117"></a>

## UE::BulkData::Private::FBulkMetaData::ReadUInt40

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 437 · function

```
uint64 UE::BulkData::Private::FBulkMetaData::ReadUInt40(const uint8 * Memory)
```

AST · строки 437–440

```
439 Возвращает static_cast<int64>(uint64(Memory[0]) | uint64(Memory[1]) << 8 | uint64(Memory[2]) << 16 | uint64(Memory[3]) << 24 | uint64(Memory[4]) << 32)
```

<a id="sym-1252118"></a>

## UE::BulkData::Private::FBulkMetaData::WriteUInt40

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 442 · function

```
void UE::BulkData::Private::FBulkMetaData::WriteUInt40(uint8 * Memory,uint64 Value)
```

AST · строки 442–445

```
444 Записывает в Memory[0] значение uint8(Value)
444 Записывает в Memory[1] значение uint8(Value >> 8)
444 Записывает в Memory[2] значение uint8(Value >> 16)
444 Записывает в Memory[3] значение uint8(Value >> 24)
444 Записывает в Memory[4] значение uint8(Value >> 32)
```

<a id="sym-1252119"></a>

## FBulkData::FAllocatedPtr::FAllocatedPtr

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 478 · prototype

```
FBulkData::FAllocatedPtr::FAllocatedPtr()
```

Явное объявление · строки 478–478

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252120"></a>

## FBulkData::FAllocatedPtr::~FAllocatedPtr

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 479 · prototype

```
FBulkData::FAllocatedPtr::~FAllocatedPtr()
```

Явное объявление · строки 479–479

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252121"></a>

## FBulkData::FAllocatedPtr::IsLoaded

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 481 · function

```
bool FBulkData::FAllocatedPtr::IsLoaded() const
```

Результат определяет оператор != для левого операнда Allocation.RawData и правого операнда nullptr.

AST · строки 481–484

```
483 Возвращает Allocation.RawData != nullptr
```

<a id="sym-1252122"></a>

## FBulkData::FAllocatedPtr::Free

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 486 · prototype

```
void FBulkData::FAllocatedPtr::Free(FBulkData * Owner)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240720)

<a id="sym-1252123"></a>

## FBulkData::FAllocatedPtr::ReallocateData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 488 · prototype

```
void * FBulkData::FAllocatedPtr::ReallocateData(FBulkData * Owner,int64 SizeInBytes)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240721)

<a id="sym-1252124"></a>

## FBulkData::FAllocatedPtr::SetData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 490 · prototype

```
void FBulkData::FAllocatedPtr::SetData(FBulkData * Owner,void * Buffer)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240722)

<a id="sym-1252125"></a>

## FBulkData::FAllocatedPtr::SetMemoryMappedData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 491 · prototype

```
void FBulkData::FAllocatedPtr::SetMemoryMappedData(FBulkData * Owner,IMappedFileHandle * MappedHandle,IMappedFileRegion * MappedRegion)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240723)

<a id="sym-1252126"></a>

## FBulkData::FAllocatedPtr::GetAllocationForWrite

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 493 · prototype

```
void * FBulkData::FAllocatedPtr::GetAllocationForWrite(const FBulkData * Owner) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240724)

<a id="sym-1252127"></a>

## FBulkData::FAllocatedPtr::GetAllocationReadOnly

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 494 · prototype

```
const void * FBulkData::FAllocatedPtr::GetAllocationReadOnly(const FBulkData * Owner) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240725)

<a id="sym-1252128"></a>

## FBulkData::FAllocatedPtr::StealFileMapping

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 496 · prototype

```
FOwnedBulkDataPtr * FBulkData::FAllocatedPtr::StealFileMapping(FBulkData * Owner)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240726)

<a id="sym-1252129"></a>

## FBulkData::FAllocatedPtr::Swap

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 497 · prototype

```
void FBulkData::FAllocatedPtr::Swap(FBulkData * Owner,void ** DstBuffer)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240727)

<a id="sym-1252130"></a>

## FBulkData::FBulkData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 530 · prototype

```
FBulkData::FBulkData()
```

Явное объявление · строки 530–530

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252131"></a>

## FBulkData::FBulkData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 537 · prototype

```
FBulkData::FBulkData(const FBulkData & Other)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240737)

Комментарий исходника

```
Copy constructor. Use the common routine to perform the copy.

@param Other the source array to copy
```

<a id="sym-1252132"></a>

## FBulkData::~FBulkData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 542 · prototype

```
FBulkData::~FBulkData()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240738)

Комментарий исходника

```
Virtual destructor, free'ing allocated memory.
```

<a id="sym-1252133"></a>

## FBulkData::operator =

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 549 · prototype

```
FBulkData & FBulkData::operator =(const FBulkData & Other)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240739)

Комментарий исходника

```
Copies the source array into this one after detaching from archive.

@param Other the source array to copy
```

<a id="sym-1252134"></a>

## FBulkData::DumpBulkDataUsage

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 560 · prototype

```
void FBulkData::DumpBulkDataUsage(FOutputDevice & Log)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240740)

Комментарий исходника

```
Dumps detailed information of bulk data usage.

@param Log FOutputDevice to use for logging
```

<a id="sym-1252135"></a>

## FBulkData::GetBulkDataSize

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 571 · prototype

```
int64 FBulkData::GetBulkDataSize() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240742)

Комментарий исходника

```
Returns the size of the bulk data in bytes.

@return Size of the bulk data in bytes
```

<a id="sym-1252136"></a>

## FBulkData::GetBulkDataSizeOnDisk

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 578 · prototype

```
int64 FBulkData::GetBulkDataSizeOnDisk() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240743)

Комментарий исходника

```
Returns the size of the bulk data on disk. This can differ from GetBulkDataSize if
BULKDATA_SerializeCompressed is set.

@return Size of the bulk data on disk or INDEX_NONE in case there's no association
```

<a id="sym-1252137"></a>

## FBulkData::GetBulkDataOffsetInFile

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 584 · prototype

```
int64 FBulkData::GetBulkDataOffsetInFile() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240744)

Комментарий исходника

```
Returns the offset into the file the bulk data is located at.

@return Offset into the file or INDEX_NONE in case there is no association
```

<a id="sym-1252138"></a>

## FBulkData::IsStoredCompressedOnDisk

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 590 · prototype

```
bool FBulkData::IsStoredCompressedOnDisk() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240745)

Комментарий исходника

```
Returns whether the bulk data is stored compressed on disk.

@return true if data is compressed on disk, false otherwise
```

<a id="sym-1252139"></a>

## FBulkData::CanLoadFromDisk

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 595 · prototype

```
bool FBulkData::CanLoadFromDisk() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240746)

Комментарий исходника

```
Returns true if the data can be loaded from disk.
```

<a id="sym-1252140"></a>

## FBulkData::DoesExist

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 600 · prototype

```
bool FBulkData::DoesExist() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240747)

Комментарий исходника

```
Returns true if the data references a file that currently exists and can be referenced by the file system.
```

<a id="sym-1252141"></a>

## FBulkData::GetDecompressionFormat

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 607 · prototype

```
FName FBulkData::GetDecompressionFormat() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240748)

Комментарий исходника

```
Returns flags usable to decompress the bulk data

@return NAME_None if the data was not compressed on disk, or valid format to pass to FCompression::UncompressMemory for this data
```

<a id="sym-1252142"></a>

## FBulkData::IsBulkDataLoaded

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 614 · prototype

```
bool FBulkData::IsBulkDataLoaded() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240750)

Комментарий исходника

```
Returns whether the bulk data is currently loaded and resident in memory.

@return true if bulk data is loaded, false otherwise
```

<a id="sym-1252143"></a>

## FBulkData::IsOptional

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 621 · function

```
bool FBulkData::IsOptional() const
```

AST · строки 621–624

```
623 Возвращает (GetBulkDataFlags() & BULKDATA_OptionalPayload) != 0
```

<a id="sym-1252144"></a>

## FBulkData::IsInlined

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 630 · function

```
bool FBulkData::IsInlined() const
```

AST · строки 630–633

```
632 Возвращает (GetBulkDataFlags() & BULKDATA_PayloadAtEndOfFile) == 0
```

<a id="sym-1252145"></a>

## FBulkData::IsInSeparateFile

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 639 · function

```
bool FBulkData::IsInSeparateFile() const
```

AST · строки 639–642

```
641 Возвращает (GetBulkDataFlags() & BULKDATA_PayloadInSeparateFile) != 0
```

<a id="sym-1252146"></a>

## FBulkData::IsInExternalResource

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 648 · function

```
bool FBulkData::IsInExternalResource() const
```

AST · строки 648–651

```
650 Возвращает IsInSeparateFile() && (GetBulkDataFlags() & BULKDATA_WorkspaceDomainPayload)
```

<a id="sym-1252147"></a>

## FBulkData::IsUsingIODispatcher

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 657 · function

```
bool FBulkData::IsUsingIODispatcher() const
```

AST · строки 657–660

```
659 Возвращает (GetBulkDataFlags() & BULKDATA_UsesIoDispatcher) != 0
```

<a id="sym-1252148"></a>

## FBulkData::IsDataMemoryMapped

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 665 · function

```
bool FBulkData::IsDataMemoryMapped() const
```

AST · строки 665–668

```
667 Возвращает (GetBulkDataFlags() & BULKDATA_DataIsMemoryMapped) != 0
```

<a id="sym-1252149"></a>

## FBulkData::IsSingleUse

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 673 · function

```
bool FBulkData::IsSingleUse() const
```

AST · строки 673–676

```
675 Возвращает (GetBulkDataFlags() & BULKDATA_SingleUse) != 0
```

<a id="sym-1252150"></a>

## FBulkData::IsDuplicateNonOptional

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 682 · function

```
bool FBulkData::IsDuplicateNonOptional() const
```

AST · строки 682–685

```
684 Возвращает (GetBulkDataFlags() & BULKDATA_DuplicateNonOptionalPayload) != 0
```

<a id="sym-1252151"></a>

## FBulkData::SetBulkDataFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 692 · prototype

```
void FBulkData::SetBulkDataFlags(uint32 BulkDataFlagsToSet)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240762)

Комментарий исходника

```
Enables the given flags without affecting any previously set flags.

@param BulkDataFlagsToSet	Bulk data flags to set
```

<a id="sym-1252152"></a>

## FBulkData::ResetBulkDataFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 701 · prototype

```
void FBulkData::ResetBulkDataFlags(uint32 BulkDataFlagsToSet)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240763)

Комментарий исходника

```
Enable the given flags and disable all other flags.
This can be used with ::GetBulkDataFlags() to effectively
reset the flags to a previous state.

@param BulkDataFlagsToSet	Bulk data flags to set
```

<a id="sym-1252153"></a>

## FBulkData::GetBulkDataFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 708 · prototype

```
uint32 FBulkData::GetBulkDataFlags() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240764)

Комментарий исходника

```
Gets the current bulk data flags.

@return Bulk data flags currently set
```

<a id="sym-1252154"></a>

## FBulkData::SetCookedIndex

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 711 · prototype

```
void FBulkData::SetCookedIndex(FBulkDataCookedIndex Index)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240765)

<a id="sym-1252155"></a>

## FBulkData::GetBulkDataAlignment

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 718 · prototype

```
uint32 FBulkData::GetBulkDataAlignment() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240766)

Комментарий исходника

```
Gets the current bulk data alignment.

@return Bulk data alignment currently set
```

<a id="sym-1252156"></a>

## FBulkData::ClearBulkDataFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 725 · prototype

```
void FBulkData::ClearBulkDataFlags(uint32 BulkDataFlagsToClear)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240767)

Комментарий исходника

```
Clears the passed in bulk data flags.

@param BulkDataFlagsToClear	Bulk data flags to clear
```

<a id="sym-1252157"></a>

## FBulkData::GetIoFilenameHash

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 732 · function

```
FIoFilenameHash FBulkData::GetIoFilenameHash() const
```

Возвращает результат MakeIoFilenameHash с аргументами BulkChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–732

```
732 Возвращает MakeIoFilenameHash(BulkChunkId)
```

<a id="sym-1252158"></a>

## FBulkData::CreateChunkId

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 735 · prototype

```
FIoChunkId FBulkData::CreateChunkId() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240768)

Комментарий исходника

```
Returns a FIoChunkId for the bulkdata payload, this will be invalid if the bulkdata is not stored in the IoStore
```

<a id="sym-1252159"></a>

## FBulkData::GetDebugName

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 738 · prototype

```
FString FBulkData::GetDebugName() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240769)

Комментарий исходника

```
Returns a string representing the bulk data for debugging purposes.
```

<a id="sym-1252160"></a>

## FBulkData::GetCopy

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 750 · prototype

```
void FBulkData::GetCopy(void ** Dest,bool bDiscardInternalCopy=true)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240751)

Комментарий исходника

```
Retrieves a copy of the bulk data.

@param Dest [in/out] Pointer to pointer going to hold copy, can point to NULL pointer in which case memory is allocated
@param bDiscardInternalCopy Whether to discard/ free the potentially internally allocated copy of the data
```

<a id="sym-1252161"></a>

## FBulkData::Lock

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 757 · prototype

```
void * FBulkData::Lock(uint32 LockFlags,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1241.md#sym-1240752)

Комментарий исходника

```
Locks the bulk data and returns a pointer to it.

@param	LockFlags	Flags determining lock behavior
```

<a id="sym-1252162"></a>

## FBulkData::LockReadOnly

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 763 · prototype

```
const void * FBulkData::LockReadOnly(UE::FSourceLocation Location=UE::FSourceLocation::Current ()) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240753)

Комментарий исходника

```
Locks the bulk data and returns a read-only pointer to it.
This variant can be called on a const bulkdata
```

<a id="sym-1252163"></a>

## FBulkData::Realloc

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 771 · prototype

```
void * FBulkData::Realloc(int64 ElementCount,int64 ElementSize)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240754)

Комментарий исходника

```
Change size of locked bulk data. Only valid if locked via read-write lock.

@param ElementCount	Number of elements to allocate.
@param ElementSize	Size in bytes of the individual element.
```

<a id="sym-1252164"></a>

## FBulkData::Unlock

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 776 · prototype

```
void FBulkData::Unlock() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240755)

Комментарий исходника

```
Unlocks bulk data after which point the pointer returned by Lock no longer is valid.
```

<a id="sym-1252165"></a>

## FBulkData::IsLocked

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 781 · function

```
bool FBulkData::IsLocked() const
```

AST · строки 781–781

```
781 Возвращает BulkMeta.GetLockStatus() != LOCKSTATUS_Unlocked
```

<a id="sym-1252166"></a>

## FBulkData::IsUnlocked

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 786 · function

```
bool FBulkData::IsUnlocked() const
```

AST · строки 786–786

```
786 Возвращает BulkMeta.GetLockStatus() == LOCKSTATUS_Unlocked
```

<a id="sym-1252167"></a>

## FBulkData::RemoveBulkData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 794 · prototype

```
void FBulkData::RemoveBulkData()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240756)

Комментарий исходника

```
Clears/removes any currently allocated data payload and resets element count to 0.

Note that once this has been called, the bulkdata object will no longer be able to reload
it's payload from disk!
```

<a id="sym-1252168"></a>

## FBulkData::LoadBulkDataWithFileReader

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 801 · prototype

```
bool FBulkData::LoadBulkDataWithFileReader()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240758)

Комментарий исходника

```
Load the bulk data using a file reader. Works even when no archive is attached to the bulk data..
@return Whether the operation succeeded.
```

<a id="sym-1252169"></a>

## FBulkData::CanLoadBulkDataWithFileReader

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 807 · prototype

```
bool FBulkData::CanLoadBulkDataWithFileReader() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240760)

Комментарий исходника

```
Test if it is possible to load the bulk data using a file reader, even when no archive is attached to the bulk data.
@return Whether the operation is allowed.
```

<a id="sym-1252170"></a>

## FBulkData::ForceBulkDataResident

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 813 · prototype

```
void FBulkData::ForceBulkDataResident()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240761)

Комментарий исходника

```
Forces the bulk data to be resident in memory and detaches the archive.
```

<a id="sym-1252171"></a>

## FBulkData::StoreCompressedOnDisk

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 824 · prototype

```
void FBulkData::StoreCompressedOnDisk(FName CompressionFormat)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240778)

Комментарий исходника

```
Sets whether we should store the data compressed on disk.

@param CompressionFormat		The format to use for compression e.g. NAME_None or NAME_Oodle.

This should likely not be used - bulk data that gets deployed should be compressed via UnrealPak so that
it can leverage hardware compression as available, and editor bulk data is compressed by default and should use 
FEditorBulkData::SetCompressionOptions to control that if necessary.
```

<a id="sym-1252172"></a>

## FBulkData::UnloadBulkData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 832 · prototype

```
bool FBulkData::UnloadBulkData()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240757)

Комментарий исходника

```
Deallocates bulk data without detaching the archive, so that further bulk data accesses require a reload.
Only supported in editor builds.

@return Whether the operation succeeded.
```

<a id="sym-1252173"></a>

## FBulkData::Serialize

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 849 · prototype

```
void FBulkData::Serialize(FArchive & Ar,UObject * Owner,bool bAttemptFileMapping,int32 ElementSize,EFileRegionType FileRegionType)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240774)

Комментарий исходника

```
Serialize function used to serialize this bulk data structure.

@param Ar	Archive to serialize with
@param Owner	Object owning the bulk data
@param Idx	Index of bulk data item being serialized
@param bAttemptFileMapping	If true, attempt to map this instead of loading it into malloc'ed memory
@param FileRegionType	When cooking, a hint describing the type of data, used by some platforms to improve compression ratios
```

<a id="sym-1252174"></a>

## FBulkData::SerializeBulkData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 858 · function

```
void FBulkData::SerializeBulkData(FArchive & Ar,void * Data,EBulkDataFlags InBulkDataFlags)
```

AST · строки 858–861

```
860 Вызывает SerializeBulkData(Ar, Data, GetBulkDataSize(), InBulkDataFlags)
```

<a id="sym-1252175"></a>

## FBulkData::StealFileMapping

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 863 · function

```
FOwnedBulkDataPtr * FBulkData::StealFileMapping()
```

Возвращает результат DataAllocation.StealFileMapping с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–867

```
866 Возвращает DataAllocation.StealFileMapping(this)
```

<a id="sym-1252176"></a>

## FBulkData::GetBulkDataVersions

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 877 · prototype

```
void FBulkData::GetBulkDataVersions(FArchive & InlineArchive,FPackageFileVersion & OutUEVersion,int32 & OutLicenseeUEVersion,FCustomVersionContainer & OutCustomVersions) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240776)

Комментарий исходника

```
Get the CustomVersions used in the file containing the BulkData payload. If !IsInSeparateFile, this will be
the custom versions from the archive used to serialize the FBulkData, which the caller must provide.
Otherwise, the CustomVersions come from the separate file and this function will look them up.

@param InlineArchive The archive that was used to load this object
```

<a id="sym-1252177"></a>

## FBulkData::SetFlagsFromDiskWrittenValues

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 887 · prototype

```
void FBulkData::SetFlagsFromDiskWrittenValues(EBulkDataFlags InBulkDataFlags,int64 InBulkDataOffsetInFile,int64 InBulkDataSizeOnDisk,int64 LinkerSummaryBulkDataStartOffset)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240775)

Комментарий исходника

```
When saving BulkData, if we are overwriting the file we need to update the BulkData's (flags,offset,size) to be
able to load from the new file. But SerializeBulkData modifies those values when loading, so the in-memory values after
loading from disk are not the same as the values on disk.
This function handles running the same steps that SerializeBulkData does, but skips the deserialization of the BulkData.
```

<a id="sym-1252178"></a>

## FBulkData::OpenAsyncReadHandle

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 899 · prototype

```
IAsyncReadFileHandle * FBulkData::OpenAsyncReadHandle() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240781)

Комментарий исходника

```
Opens a new IAsyncReadFileHandle that references the file that the BulkData object represents.

@return A valid handle if the file can be accessed, if it cannot then nullptr.
```

<a id="sym-1252179"></a>

## FBulkData::CreateStreamingRequest

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 910 · prototype

```
IBulkDataIORequest * FBulkData::CreateStreamingRequest(EAsyncIOPriorityAndFlags Priority,FBulkDataIORequestCallBack * CompleteCallback,uint8 * UserSuppliedMemory) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240782)

Комментарий исходника

```
Create an async read request for the bulk data.
This version will load the entire data range that the FBulkData represents.

@param Priority				Priority and flags of the request. If this includes AIOP_FLAG_PRECACHE, then memory will never be returned. The request should always be canceled and waited for, even for a precache request.
@param CompleteCallback		Called from an arbitrary thread when the request is complete. Can be nullptr, if non-null, must remain valid until it is called. It will always be called.
@param UserSuppliedMemory	A pointer to memory for the IO request to be written to, it is up to the caller to make sure that it is large enough. If the pointer is null then the system will allocate memory instead.
@return						A request for the read. This is owned by the caller and must be deleted by the caller.
```

<a id="sym-1252180"></a>

## FBulkData::CreateStreamingRequest

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 923 · prototype

```
IBulkDataIORequest * FBulkData::CreateStreamingRequest(int64 OffsetInBulkData,int64 BytesToRead,EAsyncIOPriorityAndFlags Priority,FBulkDataIORequestCallBack * CompleteCallback,uint8 * UserSuppliedMemory) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240783)

Комментарий исходника

```
Create an async read request for the bulk data.
This version allows the user to request a subset of the data that the FBulkData represents.

@param OffsetInBulkData		Offset into the bulk data to start reading from.
@param BytesToRead			The number of bytes to read. If this request is AIOP_Preache, the size can be anything, even MAX_int64, otherwise the size and offset must be fully contained in the file.
@param Priority				Priority and flags of the request. If this includes AIOP_FLAG_PRECACHE, then memory will never be returned. The request should always be canceled and waited for, even for a precache request.
@param CompleteCallback		Called from an arbitrary thread when the request is complete. Can be nullptr, if non-null, must remain valid until it is called. It will always be called.
@param UserSuppliedMemory	A pointer to memory for the IO request to be written to, it is up to the caller to make sure that it is large enough. If the pointer is null then the system will allocate memory instead.
@return						A request for the read. This is owned by the caller and must be deleted by the caller.
```

<a id="sym-1252181"></a>

## FBulkData::SetBulkDataFlagsOn

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 926 · prototype

```
void FBulkData::SetBulkDataFlagsOn(EBulkDataFlags & InOutAccumulator,EBulkDataFlags FlagsToSet)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240771)

Комментарий исходника

```
Enable the given flags in the given accumulator variable.
```

<a id="sym-1252182"></a>

## FBulkData::ClearBulkDataFlagsOn

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 928 · prototype

```
void FBulkData::ClearBulkDataFlagsOn(EBulkDataFlags & InOutAccumulator,EBulkDataFlags FlagsToClear)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240772)

Комментарий исходника

```
Disable the given flags in the given accumulator variable.
```

<a id="sym-1252183"></a>

## FBulkData::HasFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 930 · prototype

```
bool FBulkData::HasFlags(EBulkDataFlags Flags,EBulkDataFlags Contains)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240773)

Комментарий исходника

```
Returns whether all of the specified flags are set.
```

<a id="sym-1252184"></a>

## FBulkData::GetDecompressionFormat

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 932 · prototype

```
FName FBulkData::GetDecompressionFormat(EBulkDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240749)

Комментарий исходника

```
Returns decompress method flags specified by the given bulk data flags.
```

<a id="sym-1252185"></a>

## FBulkData::SerializeBulkData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 940 · prototype

```
void FBulkData::SerializeBulkData(FArchive & Ar,void * Data,int64 DataSize,EBulkDataFlags InBulkDataFlags)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240779)

<a id="sym-1252186"></a>

## FBulkData::SerializePayload

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 944 · prototype

```
int64 FBulkData::SerializePayload(FArchive & Ar,EBulkDataFlags SerializationFlags,const TOptional<EFileRegionType> & RegionType)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240780)

<a id="sym-1252187"></a>

## FBulkData::DetachFromArchive

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 953 · prototype

```
void FBulkData::DetachFromArchive(FArchive * Ar,bool bEnsureBulkDataIsLoaded)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240777)

Комментарий исходника

```
Detaches the bulk data from the passed in archive. Needs to match the archive we are currently
attached to.

@param Ar						Archive to detach from
@param bEnsureBulkDataIsLoaded	whether to ensure that bulk data is load before detaching from archive
```

<a id="sym-1252188"></a>

## FBulkData::MakeSureBulkDataIsLoaded

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 963 · prototype

```
void FBulkData::MakeSureBulkDataIsLoaded()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240784)

Комментарий исходника

```
Loads the bulk data if it is not already loaded.
```

<a id="sym-1252189"></a>

## FBulkData::TryLoadDataIntoMemory

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 973 · prototype

```
bool FBulkData::TryLoadDataIntoMemory(FIoBuffer Dest)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240785)

Комментарий исходника

```
Loads the data from disk into the specified memory block. This requires us still being attached to an
archive we can use for serialization.

@param Dest Memory to serialize data into

@return Whether the load succeeded
```

<a id="sym-1252190"></a>

## FBulkData::NeedsOffsetFixup

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 976 · prototype

```
bool FBulkData::NeedsOffsetFixup() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240770)

Комментарий исходника

```
Returns if the offset needs fixing when serialized
```

<a id="sym-1252191"></a>

## FBulkData::CanDiscardInternalData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 978 · prototype

```
bool FBulkData::CanDiscardInternalData() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240787)

<a id="sym-1252192"></a>

## FBulkData::ReallocateData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 981 · function

```
void * FBulkData::ReallocateData(int64 SizeInBytes)
```

Возвращает результат DataAllocation.ReallocateData с аргументами this, SizeInBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–981

```
981 Возвращает DataAllocation.ReallocateData(this, SizeInBytes)
```

<a id="sym-1252193"></a>

## FBulkData::FreeData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 984 · function

```
void FBulkData::FreeData()
```

Передаёт управление DataAllocation.Free с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 984–984

```
984 Вызывает DataAllocation.Free(this)
```

<a id="sym-1252194"></a>

## FBulkData::GetDataBufferForWrite

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 987 · function

```
void * FBulkData::GetDataBufferForWrite() const
```

Возвращает результат DataAllocation.GetAllocationForWrite с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 987–987

```
987 Возвращает DataAllocation.GetAllocationForWrite(this)
```

<a id="sym-1252195"></a>

## FBulkData::GetDataBufferReadOnly

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 990 · function

```
const void * FBulkData::GetDataBufferReadOnly() const
```

Возвращает результат DataAllocation.GetAllocationReadOnly с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–990

```
990 Возвращает DataAllocation.GetAllocationReadOnly(this)
```

<a id="sym-1252196"></a>

## TBulkData::GetElementSize

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1036 · function

```
int32 TBulkData::GetElementSize() const
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1036–1039

```
1038 Возвращает sizeof(ElementType)
```

<a id="sym-1252197"></a>

## TBulkData::GetElementCount

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1046 · function

```
int64 TBulkData::GetElementCount() const
```

AST · строки 1046–1049

```
1048 Возвращает GetBulkDataSize() / sizeof(ElementType)
```

<a id="sym-1252198"></a>

## TBulkData::Realloc

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1056 · function

```
ElementType * TBulkData::Realloc(int64 ElementCount)
```

AST · строки 1056–1059

```
1058 Возвращает (ElementType*)FBulkData::Realloc(ElementCount, sizeof(ElementType))
```

<a id="sym-1252199"></a>

## TBulkData::GetCopyAsBuffer

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1070 · function

```
FBulkDataBuffer<ElementType> TBulkData::GetCopyAsBuffer(int64 RequestedElementCount,bool bDiscardInternalCopy)
```

AST · строки 1070–1082

```
1072 Объявляет — const int64 MaxElementCount = GetElementCount();
1074 Вызывает check(RequestedElementCount <= MaxElementCount)
1076 Объявляет — ElementType* Ptr = nullptr;
1077 Вызывает GetCopy((void**)& Ptr, bDiscardInternalCopy)
1079 Объявляет — const int64 BufferSize = (RequestedElementCount > 0 ? RequestedElementCount : MaxElementCount);
1081 Возвращает FBulkDataBuffer<ElementType>(Ptr, BufferSize)
```

<a id="sym-1252200"></a>

## TBulkData::Serialize

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1093 · function

```
void TBulkData::Serialize(FArchive & Ar,UObject * Owner,int32 Idx=INDEX_NONE,bool bAttemptFileMapping=false,EFileRegionType FileRegionType=EFileRegionType::None)
```

AST · строки 1093–1096

```
1095 Вызывает FBulkData::Serialize(Ar, Owner, bAttemptFileMapping, GetElementSize(), FileRegionType)
```

<a id="sym-1252201"></a>

## TBulkData::SerializeWithFlags

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1107 · function

```
void TBulkData::SerializeWithFlags(FArchive & Ar,UObject * Owner,uint32 SaveOverrideFlags,bool bAttemptFileMapping=false,EFileRegionType FileRegionType=EFileRegionType::None)
```

AST · строки 1107–1120

```
1109 Если (Ar.IsSaving())
1111   Объявляет — const uint32 OriginalBulkDataFlags = GetBulkDataFlags();
1112   Вызывает SetBulkDataFlags(SaveOverrideFlags)
1113   Вызывает FBulkData::Serialize(Ar, Owner, bAttemptFileMapping, GetElementSize(), FileRegionType)
1114   Вызывает ResetBulkDataFlags(OriginalBulkDataFlags)
1116 Иначе
1118   Вызывает FBulkData::Serialize(Ar, Owner, bAttemptFileMapping, GetElementSize(), FileRegionType)
```

<a id="sym-1252202"></a>

## FFormatContainer::~FFormatContainer

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1134 · function

```
FFormatContainer::~FFormatContainer()
```

Передаёт управление FlushData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1134–1137

```
1136 Вызывает FlushData()
```

<a id="sym-1252203"></a>

## FFormatContainer::Contains

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1138 · function

```
bool FFormatContainer::Contains(FName Format) const
```

Возвращает результат Formats.Contains с аргументами Format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1138–1141

```
1140 Возвращает Formats.Contains(Format)
```

<a id="sym-1252204"></a>

## FFormatContainer::GetContainedFormats

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1142 · function

```
void FFormatContainer::GetContainedFormats(TArray<FName> & OutFormats) const
```

Передаёт управление Formats.GenerateKeyArray с аргументами OutFormats. Сам вызов записан как отдельная инструкция.

AST · строки 1142–1145

```
1144 Вызывает Formats.GenerateKeyArray(OutFormats)
```

<a id="sym-1252205"></a>

## FFormatContainer::GetFormat

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1146 · function

```
FByteBulkData & FFormatContainer::GetFormat(FName Format)
```

Границы Ctags · строки 1146–1155

```
1148 Объявляет — FByteBulkData* Result = Formats.FindRef(Format);
1149 Если (!Result)
1151   Записывает в Result значение new FByteBulkData
1152   Вызывает Formats.Add(Format, Result)
1154 Возвращает *Result
```

<a id="sym-1252206"></a>

## FFormatContainer::FlushData

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1156 · function

```
void FFormatContainer::FlushData()
```

AST · строки 1156–1164

```
1158 Перебор — for (const TPair<FName, FByteBulkData*>& Format : Formats)
1160   Объявляет — FByteBulkData* BulkData = Format.Value;
1161   Операция — delete BulkData
1163 Вызывает Formats.Empty()
```

<a id="sym-1252207"></a>

## FFormatContainer::DeepCopy

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1166 · function

```
void FFormatContainer::DeepCopy(const FFormatContainer & Other)
```

AST · строки 1166–1176

```
1169 Вызывает FlushData()
1171 Перебор — for (const TPair<FName, FByteBulkData*>& Format : Other.Formats)
1173   Объявляет — FByteBulkData* Copy = new FByteBulkData(*Format.Value);
1174   Вызывает Formats.Add(Format.Key, Copy)
```

<a id="sym-1252208"></a>

## FFormatContainer::Serialize

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1178 · prototype

```
void FFormatContainer::Serialize(FArchive & Ar,UObject * Owner,const TArray<FName> * FormatsToSave=nullptr,bool bSingleUse=true,uint16 InAlignment=DEFAULT_ALIGNMENT,bool bInline=true,bool bMapped=false)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240788)

<a id="sym-1252209"></a>

## FFormatContainer::SerializeAttemptMappedLoad

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1179 · prototype

```
void FFormatContainer::SerializeAttemptMappedLoad(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240789)

<a id="sym-1252210"></a>

## FBulkDataRequest::IHandle::~IHandle

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1205 · prototype

```
FBulkDataRequest::IHandle::~IHandle()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240878)

<a id="sym-1252211"></a>

## FBulkDataRequest::IHandle::AddRef

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1207 · prototype

```
void FBulkDataRequest::IHandle::AddRef()
```

Явное объявление · строки 1207–1207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252212"></a>

## FBulkDataRequest::IHandle::Release

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1208 · prototype

```
void FBulkDataRequest::IHandle::Release()
```

Явное объявление · строки 1208–1208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252213"></a>

## FBulkDataRequest::IHandle::GetRefCount

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1209 · prototype

```
uint32 FBulkDataRequest::IHandle::GetRefCount() const
```

Явное объявление · строки 1209–1209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252214"></a>

## FBulkDataRequest::IHandle::GetStatus

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1211 · prototype

```
FBulkDataRequest::EStatus FBulkDataRequest::IHandle::GetStatus() const
```

Явное объявление · строки 1211–1211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252215"></a>

## FBulkDataRequest::IHandle::Cancel

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1212 · prototype

```
bool FBulkDataRequest::IHandle::Cancel()
```

Явное объявление · строки 1212–1212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252216"></a>

## FBulkDataRequest::IHandle::Wait

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1213 · prototype

```
bool FBulkDataRequest::IHandle::Wait(uint32 Milliseconds)
```

Явное объявление · строки 1213–1213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252217"></a>

## FBulkDataRequest::IHandle::UpdatePriority

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1214 · prototype

```
void FBulkDataRequest::IHandle::UpdatePriority(const EAsyncIOPriorityAndFlags Priority)
```

Явное объявление · строки 1214–1214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252218"></a>

## FBulkDataRequest::FBulkDataRequest

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1225 · prototype

```
FBulkDataRequest::FBulkDataRequest()
```

Явное объявление · строки 1225–1225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252219"></a>

## FBulkDataRequest::~FBulkDataRequest

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1228 · prototype

```
FBulkDataRequest::~FBulkDataRequest()
```

Явное объявление · строки 1228–1228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252220"></a>

## FBulkDataRequest::FBulkDataRequest

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1231 · prototype

```
FBulkDataRequest::FBulkDataRequest(FBulkDataRequest &&)
```

Явное объявление · строки 1231–1231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252221"></a>

## FBulkDataRequest::operator =

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1232 · prototype

```
FBulkDataRequest & FBulkDataRequest::operator =(FBulkDataRequest &&)
```

Явное объявление · строки 1232–1232

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1252222"></a>

## FBulkDataRequest::FBulkDataRequest

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1235 · prototype

```
FBulkDataRequest::FBulkDataRequest(const FBulkDataRequest &)
```

Явное объявление · строки 1235–1235

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252223"></a>

## FBulkDataRequest::operator =

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1236 · prototype

```
FBulkDataRequest & FBulkDataRequest::operator =(const FBulkDataRequest &)
```

Явное объявление · строки 1236–1236

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1252224"></a>

## FBulkDataRequest::GetStatus

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1239 · function

```
EStatus FBulkDataRequest::GetStatus() const
```

AST · строки 1239–1239

```
1239 Возвращает Handle.IsValid() ? Handle->GetStatus() : EStatus::None
```

<a id="sym-1252225"></a>

## FBulkDataRequest::IsNone

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1242 · function

```
bool FBulkDataRequest::IsNone() const
```

AST · строки 1242–1242

```
1242 Возвращает FBulkDataRequest::EStatus::None == GetStatus()
```

<a id="sym-1252226"></a>

## FBulkDataRequest::IsPending

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1245 · function

```
bool FBulkDataRequest::IsPending() const
```

AST · строки 1245–1245

```
1245 Возвращает FBulkDataRequest::EStatus::Pending == GetStatus()
```

<a id="sym-1252227"></a>

## FBulkDataRequest::IsOk

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1248 · function

```
bool FBulkDataRequest::IsOk() const
```

AST · строки 1248–1248

```
1248 Возвращает FBulkDataRequest::EStatus::Ok == GetStatus()
```

<a id="sym-1252228"></a>

## FBulkDataRequest::IsCompleted

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1251 · function

```
bool FBulkDataRequest::IsCompleted() const
```

AST · строки 1251–1251

```
1251 Возвращает GetStatus() > EStatus::Pending
```

<a id="sym-1252229"></a>

## FBulkDataRequest::Cancel

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1254 · function

```
void FBulkDataRequest::Cancel()
```

AST · строки 1254–1254

```
1254 Если (Handle.IsValid())
1254   Вызывает Handle->Cancel()
```

<a id="sym-1252230"></a>

## FBulkDataRequest::Reset

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1257 · function

```
void FBulkDataRequest::Reset()
```

Передаёт управление Handle.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1257–1257

```
1257 Вызывает Handle.SafeRelease()
```

<a id="sym-1252231"></a>

## FBulkDataRequest::FBulkDataRequest

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1264 · function

```
FBulkDataRequest::FBulkDataRequest(FBulkDataRequest::IHandle * InHandle)
```

AST · строки 1264–1268

```
1265 Инициализирует — : Handle(InHandle)
1267 Вызывает check(InHandle != nullptr)
```

<a id="sym-1252232"></a>

## FBulkDataBatchRequest::FBuilder::~FBuilder

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1293 · prototype

```
FBulkDataBatchRequest::FBuilder::~FBuilder()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240913)

<a id="sym-1252233"></a>

## FBulkDataBatchRequest::FBuilder::FBuilder

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1294 · prototype

```
FBulkDataBatchRequest::FBuilder::FBuilder(const FBuilder &)
```

Явное объявление · строки 1294–1294

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252234"></a>

## FBulkDataBatchRequest::FBuilder::operator =

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1295 · prototype

```
FBuilder & FBulkDataBatchRequest::FBuilder::operator =(const FBuilder &)
```

Явное объявление · строки 1295–1295

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1252235"></a>

## FBulkDataBatchRequest::FBuilder::FBuilder

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1298 · prototype

```
FBulkDataBatchRequest::FBuilder::FBuilder(int32 MaxCount)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240912)

<a id="sym-1252236"></a>

## FBulkDataBatchRequest::FBuilder::GetBatch

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1299 · prototype

```
FBulkDataBatchRequest::FBatchHandle & FBulkDataBatchRequest::FBuilder::GetBatch()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240914)

<a id="sym-1252237"></a>

## FBulkDataBatchRequest::FBuilder::IssueBatch

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1300 · prototype

```
void FBulkDataBatchRequest::FBuilder::IssueBatch(FBulkDataBatchRequest * OutRequest,FCompletionCallback && Callback)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240915)

<a id="sym-1252238"></a>

## FBulkDataBatchRequest::Wait

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1314 · prototype

```
void FBulkDataBatchRequest::Wait()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240908)

Комментарий исходника

```
Blocks the calling thread until the request is completed. Waiting on an invalid request will immediately return.
```

<a id="sym-1252239"></a>

## FBulkDataBatchRequest::WaitFor

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1320 · prototype

```
bool FBulkDataBatchRequest::WaitFor(uint32 Milliseconds)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240909)

Комментарий исходника

```
Waits the specified amount of time in milliseconds for the request to be completed.
@return True if the request was completed before the wait time elapsed, otherwise false. Waiting on an invalid request returns false.
```

<a id="sym-1252240"></a>

## FBulkDataBatchRequest::WaitFor

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1326 · prototype

```
bool FBulkDataBatchRequest::WaitFor(const FTimespan & WaitTime)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240910)

Комментарий исходника

```
Waits the specified amount of time for the request to be completed.
@return True if the request was completed before the wait time elapsed, otherwise false. Waiting on an invalid request returns false.
```

<a id="sym-1252241"></a>

## FBulkDataBatchRequest::UpdatePriority

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1332 · prototype

```
void FBulkDataBatchRequest::UpdatePriority(const EAsyncIOPriorityAndFlags Priority)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240911)

Комментарий исходника

```
Adjusts the priority of the request(s) (if possible).
@param Priority The new priority to use
```

<a id="sym-1252242"></a>

## FBulkDataBatchRequest::FBatchBuilder::FBatchBuilder

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1338 · prototype

```
FBulkDataBatchRequest::FBatchBuilder::FBatchBuilder(int32 MaxCount)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240916)

<a id="sym-1252243"></a>

## FBulkDataBatchRequest::FBatchBuilder::IsEmpty

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1340 · prototype

```
bool FBulkDataBatchRequest::FBatchBuilder::IsEmpty() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240917)

Комментарий исходника

```
Returns whether the batch is empty.
```

<a id="sym-1252244"></a>

## FBulkDataBatchRequest::FBatchBuilder::Read

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1342 · prototype

```
FBatchBuilder & FBulkDataBatchRequest::FBatchBuilder::Read(FBulkData & BulkData,EAsyncIOPriorityAndFlags Priority=DefaultPriority)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240918)

Комментарий исходника

```
Read the entire bulk data and copy the result to the specified instance.
```

<a id="sym-1252245"></a>

## FBulkDataBatchRequest::FBatchBuilder::Read

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1351 · function

```
FBatchBuilder & FBulkDataBatchRequest::FBatchBuilder::Read(const FBulkData & BulkData,uint64 Offset,uint64 Size,EAsyncIOPriorityAndFlags Priority,FIoBuffer & Dst)
```

Возвращает результат Read с аргументами BulkData, Offset, Size, Priority, Dst, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1351–1354

```
1353 Возвращает Read(BulkData, Offset, Size, Priority, Dst, nullptr)
```

<a id="sym-1252246"></a>

## FBulkDataBatchRequest::FBatchBuilder::Read

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1364 · function

```
FBatchBuilder & FBulkDataBatchRequest::FBatchBuilder::Read(const FBulkData & BulkData,uint64 Offset,uint64 Size,EAsyncIOPriorityAndFlags Priority,FIoBuffer & Dst,FBulkDataBatchReadRequest & OutRequest)
```

Возвращает результат Read с аргументами BulkData, Offset, Size, Priority, Dst, &OutRequest. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1364–1367

```
1366 Возвращает Read(BulkData, Offset, Size, Priority, Dst, &OutRequest)
```

<a id="sym-1252247"></a>

## FBulkDataBatchRequest::FBatchBuilder::Issue

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1374 · prototype

```
void FBulkDataBatchRequest::FBatchBuilder::Issue(FCompletionCallback && Callback,FBulkDataBatchRequest & OutRequest)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240921)

Комментарий исходника

```
Issue the batch.
@param Callback		Completion callback.	
@param OutRequest	A handle to the batch request.
```

<a id="sym-1252248"></a>

## FBulkDataBatchRequest::FBatchBuilder::Issue

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1379 · prototype

```
void FBulkDataBatchRequest::FBatchBuilder::Issue(FBulkDataBatchRequest & OutRequest)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240922)

Комментарий исходника

```
Issue the batch.
@param OutRequest	A handle to the batch request.
```

<a id="sym-1252249"></a>

## FBulkDataBatchRequest::FBatchBuilder::Issue

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1385 · prototype

```
void FBulkDataBatchRequest::FBatchBuilder::Issue()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240923)

Комментарий исходника

```
Issue the batch. 

@note Assumes one or more handle(s) has been passed into any of the read operations.
```

<a id="sym-1252250"></a>

## FBulkDataBatchRequest::FBatchBuilder::Read

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1388 · prototype

```
FBatchBuilder & FBulkDataBatchRequest::FBatchBuilder::Read(const FBulkData & BulkData,uint64 Offset,uint64 Size,EAsyncIOPriorityAndFlags Priority,FIoBuffer & Dst,FBulkDataBatchReadRequest * OutRequest)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240920)

<a id="sym-1252251"></a>

## FBulkDataBatchRequest::FScatterGatherBuilder::FScatterGatherBuilder

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1395 · prototype

```
FBulkDataBatchRequest::FScatterGatherBuilder::FScatterGatherBuilder(int32 MaxCount)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240924)

<a id="sym-1252252"></a>

## FBulkDataBatchRequest::FScatterGatherBuilder::Read

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1397 · prototype

```
FScatterGatherBuilder & FBulkDataBatchRequest::FScatterGatherBuilder::Read(const FBulkData & BulkData,uint64 Offset=0,uint64 Size=MAX_uint64)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240925)

Комментарий исходника

```
Read the bulk data from the specified offset and size.
```

<a id="sym-1252253"></a>

## FBulkDataBatchRequest::FScatterGatherBuilder::Issue

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1407 · prototype

```
void FBulkDataBatchRequest::FScatterGatherBuilder::Issue(FIoBuffer & Dst,EAsyncIOPriorityAndFlags Priority,FCompletionCallback && Callback,FBulkDataBatchRequest & OutRequest)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240926)

Комментарий исходника

```
Issue the batch.
@param Dst			An empty or preallocated I/O buffer.	
@param Priority		The I/O priority.
@param Callback		A callback triggered when the operation is completed.
@param OutRequest	A handle to the batch request.

@note Assumes one or more handle(s) has been passed into any of the read operations.
```

<a id="sym-1252254"></a>

## FBulkDataBatchRequest::NewBatch

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1421 · function

```
FBatchBuilder FBulkDataBatchRequest::NewBatch(int32 MaxCount=-1)
```

Возвращает результат FBatchBuilder с аргументами MaxCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1421

```
1421 Возвращает FBatchBuilder(MaxCount)
```

<a id="sym-1252255"></a>

## FBulkDataBatchRequest::ScatterGather

Source/Runtime/CoreUObject/Public/Serialization/BulkData.h, строка 1424 · function

```
FScatterGatherBuilder FBulkDataBatchRequest::ScatterGather(int32 MaxCount=-1)
```

Возвращает результат FScatterGatherBuilder с аргументами MaxCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1424–1424

```
1424 Возвращает FScatterGatherBuilder(MaxCount)
```

<a id="sym-1252256"></a>

## FBulkDataBuffer::FBulkDataBuffer

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 21 · prototype

```
FBulkDataBuffer::FBulkDataBuffer()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252257"></a>

## FBulkDataBuffer::FBulkDataBuffer

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 30 · function

```
FBulkDataBuffer::FBulkDataBuffer(const FBulkDataBuffer & Other)
```

AST · строки 30–33

```
32 Записывает в *this значение Other
```

<a id="sym-1252258"></a>

## FBulkDataBuffer::FBulkDataBuffer

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 40 · function

```
FBulkDataBuffer::FBulkDataBuffer(FBulkDataBuffer && Other)
```

AST · строки 40–44

```
42 Записывает в View значение Other.View
43 Записывает в Other.View значение ViewType()
```

<a id="sym-1252259"></a>

## FBulkDataBuffer::FBulkDataBuffer

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 50 · function

```
FBulkDataBuffer::FBulkDataBuffer(DataType * InBuffer,int64 InNumberOfElements)
```

AST · строки 50–54

```
51 Инициализирует — : View(InBuffer, InNumberOfElements)
52 Пустое тело функции.
```

<a id="sym-1252260"></a>

## FBulkDataBuffer::~FBulkDataBuffer

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 57 · function

```
FBulkDataBuffer::~FBulkDataBuffer()
```

Передаёт управление FreeBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FreeBuffer()
```

<a id="sym-1252261"></a>

## FBulkDataBuffer::operator =

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 69 · function

```
FBulkDataBuffer & FBulkDataBuffer::operator =(const FBulkDataBuffer & Other)
```

Границы Ctags · строки 69–84

```
71 Вызывает FreeBuffer()
73 Если (this != &Other)
75   Объявляет — const int64 BufferSize = Other.View.Num();
77   Объявляет — DataType* BufferCopy = (DataType*)FMemory::Malloc(BufferSize);
78   Вызывает FMemory::Memcpy(BufferCopy, Other.View.GetData(), BufferSize)
80   Записывает в View значение ViewType(BufferCopy, BufferSize)
83 Возвращает *this
```

<a id="sym-1252262"></a>

## FBulkDataBuffer::operator =

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 91 · function

```
FBulkDataBuffer & FBulkDataBuffer::operator =(FBulkDataBuffer && Other)
```

Границы Ctags · строки 91–102

```
93 Если (this != &Other)
95   Вызывает FreeBuffer()
97   Записывает в View значение Other.View
98   Записывает в Other.View значение ViewType()
101 Возвращает *this
```

<a id="sym-1252263"></a>

## FBulkDataBuffer::Empty

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 108 · function

```
void FBulkDataBuffer::Empty()
```

AST · строки 108–113

```
110 Вызывает FreeBuffer()
112 Записывает в View значение ViewType()
```

<a id="sym-1252264"></a>

## FBulkDataBuffer::Reset

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 122 · function

```
void FBulkDataBuffer::Reset(DataType * InBuffer,uint64 InNumberOfElements)
```

AST · строки 122–127

```
124 Вызывает FreeBuffer()
126 Записывает в View значение ViewType(InBuffer, InNumberOfElements)
```

<a id="sym-1252265"></a>

## FBulkDataBuffer::GetView

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 133 · function

```
const ViewType & FBulkDataBuffer::GetView() const
```

Границы Ctags · строки 133–136

```
135 Возвращает View
```

<a id="sym-1252266"></a>

## FBulkDataBuffer::FreeBuffer

Source/Runtime/CoreUObject/Public/Serialization/BulkDataBuffer.h, строка 140 · function

```
void FBulkDataBuffer::FreeBuffer()
```

AST · строки 140–146

```
142 Если (View.GetData() != nullptr)
144   Вызывает FMemory::Free(View.GetData())
```

<a id="sym-1252267"></a>

## FBulkDataCookedIndex::FBulkDataCookedIndex

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 44 · prototype

```
FBulkDataCookedIndex::FBulkDataCookedIndex()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252268"></a>

## FBulkDataCookedIndex::FBulkDataCookedIndex

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 45 · function

```
FBulkDataCookedIndex::FBulkDataCookedIndex(ValueType InValue)
```

AST · строки 45–49

```
46 Инициализирует — : Value(InValue)
47 Пустое тело функции.
```

<a id="sym-1252269"></a>

## FBulkDataCookedIndex::~FBulkDataCookedIndex

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 51 · prototype

```
FBulkDataCookedIndex::~FBulkDataCookedIndex()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252270"></a>

## FBulkDataCookedIndex::IsDefault

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 53 · function

```
bool FBulkDataCookedIndex::IsDefault() const
```

AST · строки 53–60

```
55 Ветка препроцессора — #if UE_DEFAULT_ZERO
56   Возвращает Value == 0
57   Ветка препроцессора — #else
58     Возвращает Value == TNumericLimits<ValueType>::Max()
```

<a id="sym-1252271"></a>

## FBulkDataCookedIndex::GetAsExtension

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 62 · function

```
FString FBulkDataCookedIndex::GetAsExtension() const
```

AST · строки 62–72

```
64 Если (IsDefault())
66   Возвращает FString()
68 Иначе
70   Возвращает FString::Printf(TEXT(".%03hhu"), Value)
```

<a id="sym-1252272"></a>

## FBulkDataCookedIndex::GetValue

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 74 · function

```
ValueType FBulkDataCookedIndex::GetValue() const
```

AST · строки 74–77

```
76 Возвращает Value
```

<a id="sym-1252273"></a>

## FBulkDataCookedIndex::operator ==

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 79 · function

```
bool FBulkDataCookedIndex::operator ==(const FBulkDataCookedIndex & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 79–82

```
81 Возвращает Value == Other.Value
```

<a id="sym-1252274"></a>

## FBulkDataCookedIndex::operator <

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 84 · function

```
bool FBulkDataCookedIndex::operator <(const FBulkDataCookedIndex & Other) const
```

Результат определяет оператор < для левого операнда Value и правого операнда Other.Value.

AST · строки 84–87

```
86 Возвращает Value < Other.Value
```

<a id="sym-1252275"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 89 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FBulkDataCookedIndex & ChunkGroup)
```

AST · строки 89–92

```
91 Операция — Slot << ChunkGroup.Value
```

<a id="sym-1252276"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 94 · function

```
uint32 GetTypeHash(const FBulkDataCookedIndex & ChunkGroup)
```

Возвращает результат GetTypeHash с аргументами ChunkGroup.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает GetTypeHash(ChunkGroup.Value)
```

<a id="sym-1252277"></a>

## FBulkDataCookedIndex::ParseFromPath

Source/Runtime/CoreUObject/Public/Serialization/BulkDataCookedIndex.h, строка 100 · function

```
FBulkDataCookedIndex FBulkDataCookedIndex::ParseFromPath(FStringView Path)
```

AST · строки 100–134

```
102 Объявляет — int32 ExtensionStartIndex = -1;
103 Цикл — for (int32 Index = Path.Len() - 1; Index >= 0; --Index)
105   Если (FPathViews::IsSeparator(Path[Index]))
107     Возвращает FBulkDataCookedIndex()
109   Иначе
109     Если (Path[Index] == '.')
111       Если (ExtensionStartIndex != -1)
113         Объявляет — FStringView Extension = Path.SubStr(Index + 1, (ExtensionStartIndex - Index) - 1);
114         Если (UE::String::IsNumericOnlyDigits(Extension))
116           Объявляет — ValueType Value = 0;
117           Вызывает LexFromString(Value, Extension)
119           Возвращает FBulkDataCookedIndex(Value)
121         Иначе
123           Возвращает FBulkDataCookedIndex()
126       Иначе
128         Записывает в ExtensionStartIndex значение Index
133 Возвращает FBulkDataCookedIndex()
```

<a id="sym-1252278"></a>

## FBulkDataReader::FBulkDataReader

Source/Runtime/CoreUObject/Public/Serialization/BulkDataReader.h, строка 19 · function

```
FBulkDataReader::FBulkDataReader(FByteBulkData & InBulkData,bool bIsPersistent=false)
```

AST · строки 19–23

```
20 Инициализирует — : FBufferReaderBase( InBulkData.Lock( LOCK_READ_ONLY ), InBulkData.GetBulkDataSize(), false, bIsPersistent ) , BulkData( InBulkData )
22 Пустое тело функции.
```

<a id="sym-1252279"></a>

## FBulkDataReader::~FBulkDataReader

Source/Runtime/CoreUObject/Public/Serialization/BulkDataReader.h, строка 25 · function

```
FBulkDataReader::~FBulkDataReader()
```

AST · строки 25–29

```
27 Вызывает BulkData.Unlock()
28 Вызывает Close()
```

<a id="sym-1252280"></a>

## FBulkDataReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/BulkDataReader.h, строка 33 · function

```
FArchive & FBulkDataReader::operator <<(class FName & Name)
```

Границы Ctags · строки 33–40

```
36 Объявляет — FString StringName;
37 Операция — *this << StringName
38 Записывает в Name значение FName( *StringName )
39 Возвращает *this
```

<a id="sym-1252281"></a>

## FBulkDataReader::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/BulkDataReader.h, строка 42 · function

```
FString FBulkDataReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами  "FBulkDataReader" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT( "FBulkDataReader" )
```

<a id="sym-1252282"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBulkDataRegistry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1252283"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 30 · prototype

```
DECLARE_DELEGATE_RetVal(IBulkDataRegistry *,FSetBulkDataRegistry)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (IBulkDataRegistry *,FSetBulkDataRegistry). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1252284"></a>

## LexToString

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 47 · prototype

```
const TCHAR * LexToString(UE::BulkDataRegistry::ERegisterResult Value)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240791)

<a id="sym-1252285"></a>

## IBulkDataRegistry::IsEnabled

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 79 · prototype

```
bool IBulkDataRegistry::IsEnabled()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240810)

Комментарий исходника

```
The BulkDataRegistry can be configured off. Return whether it is enabled. A stub is used if not enabled.
```

<a id="sym-1252286"></a>

## IBulkDataRegistry::Get

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 81 · prototype

```
IBulkDataRegistry & IBulkDataRegistry::Get()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240811)

Комментарий исходника

```
Get the global BulkDataRegistry; always returns a valid interface, so long as Initialize has been called.
```

<a id="sym-1252287"></a>

## IBulkDataRegistry::TryRegister

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 85 · prototype

```
UE::BulkDataRegistry::ERegisterResult IBulkDataRegistry::TryRegister(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252288"></a>

## IBulkDataRegistry::UpdateRegistrationData

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 87 · prototype

```
void IBulkDataRegistry::UpdateRegistrationData(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252289"></a>

## IBulkDataRegistry::Unregister

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 89 · prototype

```
void IBulkDataRegistry::Unregister(const UE::Serialization::FEditorBulkData & BulkData)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252290"></a>

## IBulkDataRegistry::OnExitMemory

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 91 · prototype

```
void IBulkDataRegistry::OnExitMemory(const UE::Serialization::FEditorBulkData & BulkData)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252291"></a>

## IBulkDataRegistry::UpdatePlaceholderPayloadId

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 96 · prototype

```
void IBulkDataRegistry::UpdatePlaceholderPayloadId(const UE::Serialization::FEditorBulkData & BulkData)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252292"></a>

## IBulkDataRegistry::GetMeta

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 99 · prototype

```
TFuture<UE::BulkDataRegistry::FMetaData> IBulkDataRegistry::GetMeta(const FGuid & BulkDataId)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252293"></a>

## IBulkDataRegistry::GetData

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 105 · prototype

```
TFuture<UE::BulkDataRegistry::FData> IBulkDataRegistry::GetData(const FGuid & BulkDataId)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252294"></a>

## IBulkDataRegistry::TryGetBulkData

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 111 · prototype

```
bool IBulkDataRegistry::TryGetBulkData(const FGuid & BulkDataId,UE::Serialization::FEditorBulkData * OutBulk=nullptr,FName * OutOwner=nullptr)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252295"></a>

## IBulkDataRegistry::GetBulkDataResaveSize

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 120 · prototype

```
uint64 IBulkDataRegistry::GetBulkDataResaveSize(FName PackageName)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252296"></a>

## IBulkDataRegistry::Initialize

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 123 · prototype

```
void IBulkDataRegistry::Initialize()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240812)

Комментарий исходника

```
Set and intialize global IBulkDataRegistry; Get fatally fails before.
```

<a id="sym-1252297"></a>

## IBulkDataRegistry::Shutdown

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 125 · prototype

```
void IBulkDataRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240813)

Комментарий исходника

```
Shutdown and deallocate global IBulkDataRegistry; Get fatally fails afterwards.
```

<a id="sym-1252298"></a>

## IBulkDataRegistry::GetSetBulkDataRegistryDelegate

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 127 · prototype

```
FSetBulkDataRegistry & IBulkDataRegistry::GetSetBulkDataRegistryDelegate()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240814)

Комментарий исходника

```
Subscribe to set the class for the global IBulkDataRegistry.
```

<a id="sym-1252299"></a>

## IBulkDataRegistry::~IBulkDataRegistry

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 130 · prototype

```
IBulkDataRegistry::~IBulkDataRegistry()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252300"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::FResaveSizeTracker

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 140 · prototype

```
UE::BulkDataRegistry::Private::FResaveSizeTracker::FResaveSizeTracker()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240817)

<a id="sym-1252301"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::~FResaveSizeTracker

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 141 · prototype

```
UE::BulkDataRegistry::Private::FResaveSizeTracker::~FResaveSizeTracker()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240818)

<a id="sym-1252302"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::Register

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 143 · prototype

```
void UE::BulkDataRegistry::Private::FResaveSizeTracker::Register(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240820)

<a id="sym-1252303"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::UpdateRegistrationData

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 144 · prototype

```
void UE::BulkDataRegistry::Private::FResaveSizeTracker::UpdateRegistrationData(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240821)

<a id="sym-1252304"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::GetBulkDataResaveSize

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 145 · prototype

```
uint64 UE::BulkDataRegistry::Private::FResaveSizeTracker::GetBulkDataResaveSize(FName PackageName)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240822)

<a id="sym-1252305"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::OnEndLoadPackage

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 148 · prototype

```
void UE::BulkDataRegistry::Private::FResaveSizeTracker::OnEndLoadPackage(const FEndLoadPackageContext & Context)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240823)

<a id="sym-1252306"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::OnAllModuleLoadingPhasesComplete

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 149 · prototype

```
void UE::BulkDataRegistry::Private::FResaveSizeTracker::OnAllModuleLoadingPhasesComplete()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240819)

<a id="sym-1252307"></a>

## GetGlobalBuildInputResolver

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 164 · prototype

```
UE::DerivedData::IBuildInputResolver * GetGlobalBuildInputResolver()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240815)

<a id="sym-1252308"></a>

## SetGlobalBuildInputResolver

Source/Runtime/CoreUObject/Public/Serialization/BulkDataRegistry.h, строка 165 · prototype

```
void SetGlobalBuildInputResolver(UE::DerivedData::IBuildInputResolver * InResolver)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240816)

<a id="sym-1252309"></a>

## TBulkDataScopedReadLock::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 18 · prototype

```
TBulkDataScopedReadLock::UE_NONCOPYABLE(TBulkDataScopedReadLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1252310"></a>

## TBulkDataScopedReadLock::TBulkDataScopedReadLock

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 20 · function

```
TBulkDataScopedReadLock::TBulkDataScopedReadLock(const TBulkData<ElementType> & InBulkData)
```

AST · строки 20–24

```
21 Инициализирует — : BulkData(InBulkData)
23 Записывает в Data значение reinterpret_cast<const ElementType*>(InBulkData.LockReadOnly())
```

<a id="sym-1252311"></a>

## TBulkDataScopedReadLock::~TBulkDataScopedReadLock

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 26 · function

```
TBulkDataScopedReadLock::~TBulkDataScopedReadLock()
```

Передаёт управление BulkData.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает BulkData.Unlock()
```

<a id="sym-1252312"></a>

## TBulkDataScopedReadLock::Num

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 32 · function

```
int64 TBulkDataScopedReadLock::Num() const
```

Возвращает результат BulkData.GetElementCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает BulkData.GetElementCount()
```

<a id="sym-1252313"></a>

## TBulkDataScopedReadLock::GetAllocatedSize

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 38 · function

```
int64 TBulkDataScopedReadLock::GetAllocatedSize() const
```

Возвращает результат BulkData.GetBulkDataSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает BulkData.GetBulkDataSize()
```

<a id="sym-1252314"></a>

## TBulkDataScopedReadLock::GetData

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 44 · function

```
const ElementType * TBulkDataScopedReadLock::GetData() const
```

AST · строки 44–47

```
46 Возвращает Data
```

<a id="sym-1252315"></a>

## TBulkDataScopedReadLock::GetView

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 50 · function

```
TConstArrayView64<ElementType> TBulkDataScopedReadLock::GetView() const
```

AST · строки 50–53

```
52 Возвращает TConstArrayView64<ElementType>(Data, Num())
```

<a id="sym-1252316"></a>

## TBulkDataScopedWriteLock::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 70 · prototype

```
TBulkDataScopedWriteLock::UE_NONCOPYABLE(TBulkDataScopedWriteLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1252317"></a>

## TBulkDataScopedWriteLock::TBulkDataScopedWriteLock

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 72 · function

```
TBulkDataScopedWriteLock::TBulkDataScopedWriteLock(TBulkData<ElementType> & InBulkData)
```

AST · строки 72–76

```
73 Инициализирует — : BulkData(InBulkData)
75 Записывает в Data значение reinterpret_cast<ElementType*>(InBulkData.Lock(LOCK_READ_WRITE))
```

<a id="sym-1252318"></a>

## TBulkDataScopedWriteLock::~TBulkDataScopedWriteLock

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 78 · function

```
TBulkDataScopedWriteLock::~TBulkDataScopedWriteLock()
```

Передаёт управление BulkData.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает BulkData.Unlock()
```

<a id="sym-1252319"></a>

## TBulkDataScopedWriteLock::Num

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 84 · function

```
int64 TBulkDataScopedWriteLock::Num() const
```

Возвращает результат BulkData.GetElementCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает BulkData.GetElementCount()
```

<a id="sym-1252320"></a>

## TBulkDataScopedWriteLock::GetAllocatedSize

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 90 · function

```
int64 TBulkDataScopedWriteLock::GetAllocatedSize() const
```

Возвращает результат BulkData.GetBulkDataSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает BulkData.GetBulkDataSize()
```

<a id="sym-1252321"></a>

## TBulkDataScopedWriteLock::GetData

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 96 · function

```
ElementType * TBulkDataScopedWriteLock::GetData() const
```

AST · строки 96–99

```
98 Возвращает Data
```

<a id="sym-1252322"></a>

## TBulkDataScopedWriteLock::GetView

Source/Runtime/CoreUObject/Public/Serialization/BulkDataScopedLock.h, строка 102 · function

```
TArrayView64<ElementType> TBulkDataScopedWriteLock::GetView() const
```

AST · строки 102–105

```
104 Возвращает TArrayView64<ElementType>(Data, Num())
```

<a id="sym-1252323"></a>

## FBulkDataWriter::FBulkDataWriter

Source/Runtime/CoreUObject/Public/Serialization/BulkDataWriter.h, строка 19 · function

```
FBulkDataWriter::FBulkDataWriter(FByteBulkData & InBulkData,bool bIsPersistent=false)
```

AST · строки 19–27

```
20 Инициализирует — : BulkData( InBulkData ) , WriterPos( BulkData.GetBulkDataSize() ) , WriterSize( WriterPos )
24 Вызывает SetIsSaving( true )
25 Вызывает SetIsPersistent( bIsPersistent )
26 Записывает в Buffer значение BulkData.Lock( LOCK_READ_WRITE )
```

<a id="sym-1252324"></a>

## FBulkDataWriter::~FBulkDataWriter

Source/Runtime/CoreUObject/Public/Serialization/BulkDataWriter.h, строка 29 · function

```
FBulkDataWriter::~FBulkDataWriter()
```

AST · строки 29–34

```
32 Вызывает BulkData.Realloc( WriterSize )
33 Вызывает BulkData.Unlock()
```

<a id="sym-1252325"></a>

## FBulkDataWriter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/BulkDataWriter.h, строка 36 · function

```
void FBulkDataWriter::Serialize(void * Data,int64 Num)
```

AST · строки 36–50

```
39 Объявляет — const int64 NewPos = WriterPos + Num;
40 Вызывает check( NewPos >= WriterPos )
41 Если ( NewPos > BulkData.GetBulkDataSize() )
44   Записывает в Buffer значение BulkData.Realloc( NewPos + 3 * NewPos / 8 + 16 )
47 Вызывает FMemory::Memcpy( static_cast<unsigned char*>( Buffer ) + WriterPos, Data, Num )
48 Обновляет WriterPos операцией += с Num
49 Записывает в WriterSize значение FMath::Max( WriterSize, WriterPos )
```

<a id="sym-1252326"></a>

## FBulkDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/BulkDataWriter.h, строка 54 · function

```
FArchive & FBulkDataWriter::operator <<(class FName & Name)
```

Границы Ctags · строки 54–60

```
57 Объявляет — FString StringName = Name.ToString();
58 Операция — *this << StringName
59 Возвращает *this
```

<a id="sym-1252327"></a>

## FBulkDataWriter::Tell

Source/Runtime/CoreUObject/Public/Serialization/BulkDataWriter.h, строка 62 · function

```
int64 FBulkDataWriter::Tell()
```

AST · строки 62–62

```
62 Возвращает WriterPos
```

<a id="sym-1252328"></a>

## FBulkDataWriter::TotalSize

Source/Runtime/CoreUObject/Public/Serialization/BulkDataWriter.h, строка 63 · function

```
int64 FBulkDataWriter::TotalSize()
```

AST · строки 63–63

```
63 Возвращает WriterSize
```

<a id="sym-1252329"></a>

## FBulkDataWriter::Seek

Source/Runtime/CoreUObject/Public/Serialization/BulkDataWriter.h, строка 65 · function

```
void FBulkDataWriter::Seek(int64 InPos)
```

AST · строки 65–70

```
67 Вызывает check( InPos >= 0 )
68 Вызывает check( InPos <= WriterSize )
69 Записывает в WriterPos значение InPos
```

<a id="sym-1252330"></a>

## FBulkDataWriter::AtEnd

Source/Runtime/CoreUObject/Public/Serialization/BulkDataWriter.h, строка 72 · function

```
bool FBulkDataWriter::AtEnd()
```

Результат определяет оператор >= для левого операнда WriterPos и правого операнда WriterSize.

AST · строки 72–75

```
74 Возвращает WriterPos >= WriterSize
```

<a id="sym-1252331"></a>

## FBulkDataWriter::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/BulkDataWriter.h, строка 77 · function

```
FString FBulkDataWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами  "FBulkDataWriter" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает TEXT( "FBulkDataWriter" )
```

<a id="sym-1252332"></a>

## FDeferredMessageLog::AddMessage

Source/Runtime/CoreUObject/Public/Serialization/DeferredMessageLog.h, строка 33 · prototype

```
void FDeferredMessageLog::AddMessage(TSharedRef<FTokenizedMessage> & Message)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240928)

<a id="sym-1252333"></a>

## FDeferredMessageLog::FDeferredMessageLog

Source/Runtime/CoreUObject/Public/Serialization/DeferredMessageLog.h, строка 36 · prototype

```
FDeferredMessageLog::FDeferredMessageLog(const FName & InLogCategory)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240927)

<a id="sym-1252334"></a>

## FDeferredMessageLog::Info

Source/Runtime/CoreUObject/Public/Serialization/DeferredMessageLog.h, строка 38 · prototype

```
TSharedRef<FTokenizedMessage> FDeferredMessageLog::Info(const FText & Message)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240929)

<a id="sym-1252335"></a>

## FDeferredMessageLog::Warning

Source/Runtime/CoreUObject/Public/Serialization/DeferredMessageLog.h, строка 39 · prototype

```
TSharedRef<FTokenizedMessage> FDeferredMessageLog::Warning(const FText & Message)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240930)

<a id="sym-1252336"></a>

## FDeferredMessageLog::Error

Source/Runtime/CoreUObject/Public/Serialization/DeferredMessageLog.h, строка 40 · prototype

```
TSharedRef<FTokenizedMessage> FDeferredMessageLog::Error(const FText & Message)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240931)

<a id="sym-1252337"></a>

## FDeferredMessageLog::Flush

Source/Runtime/CoreUObject/Public/Serialization/DeferredMessageLog.h, строка 42 · prototype

```
void FDeferredMessageLog::Flush()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240932)

<a id="sym-1252338"></a>

## FDeferredMessageLog::Cleanup

Source/Runtime/CoreUObject/Public/Serialization/DeferredMessageLog.h, строка 43 · prototype

```
void FDeferredMessageLog::Cleanup()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240933)

<a id="sym-1252339"></a>

## UE::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 42 · prototype

```
UE::ENUM_CLASS_FLAGS(EDerivedDataFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1252340"></a>

## UE::DerivedData::Private::FCookedData::operator bool

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 47 · function

```
UE::DerivedData::Private::FCookedData::operator bool() const
```

Границы Ctags · строки 47–51

```
50 Возвращает ChunkId[11] != 0
```

<a id="sym-1252341"></a>

## UE::DerivedData::Private::FCookedData::ReferenceEquals

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 53 · prototype

```
bool UE::DerivedData::Private::FCookedData::ReferenceEquals(const FCookedData & Other) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240935)

<a id="sym-1252342"></a>

## UE::DerivedData::Private::FCookedData::ReferenceHash

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 54 · prototype

```
uint32 UE::DerivedData::Private::FCookedData::ReferenceHash() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240936)

<a id="sym-1252343"></a>

## UE::DerivedData::Private::FCookedData::Serialize

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 56 · prototype

```
void UE::DerivedData::Private::FCookedData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240937)

<a id="sym-1252344"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 86 · prototype

```
UE::FDerivedData::FDerivedData()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252345"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 89 · prototype

```
UE::FDerivedData::FDerivedData(const DerivedData::Private::FCookedData & CookedData)
```

[Разбор связанной реализации](symbols-1253.md#sym-1252362)

Комментарий исходника

```
Constructs a reference from the private representation of a cooked reference.
```

<a id="sym-1252346"></a>

## UE::FDerivedData::Reset

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 92 · function

```
void UE::FDerivedData::Reset()
```

AST · строки 92–92

```
92 Записывает в *this значение FDerivedData()
```

<a id="sym-1252347"></a>

## UE::FDerivedData::IsNull

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 95 · prototype

```
bool UE::FDerivedData::IsNull() const
```

[Разбор связанной реализации](symbols-1253.md#sym-1252363)

Комментарий исходника

```
Returns true if this is a null reference.
```

<a id="sym-1252348"></a>

## UE::FDerivedData::operator bool

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 98 · function

```
UE::FDerivedData::operator bool() const
```

Границы Ctags · строки 98–98

```
98 Возвращает !IsNull()
```

<a id="sym-1252349"></a>

## UE::FDerivedData::HasData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 101 · function

```
bool UE::FDerivedData::HasData() const
```

AST · строки 101–101

```
101 Возвращает !IsNull()
```

<a id="sym-1252350"></a>

## UE::FDerivedData::IsCooked

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 104 · function

```
bool UE::FDerivedData::IsCooked() const
```

AST · строки 104–104

```
104 Возвращает !!CookedData
```

<a id="sym-1252351"></a>

## UE::FDerivedData::GetFlags

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 107 · function

```
EDerivedDataFlags UE::FDerivedData::GetFlags() const
```

AST · строки 107–107

```
107 Возвращает CookedData.Flags
```

<a id="sym-1252352"></a>

## UE::FDerivedData::ReferenceEquals

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 113 · prototype

```
UE_API bool UE::FDerivedData::ReferenceEquals(const FDerivedData & Other) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240957)

Комментарий исходника

```
Returns true if this and the other are equivalent references.
```

<a id="sym-1252353"></a>

## UE::FDerivedData::ReferenceHash

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 116 · prototype

```
UE_API uint32 UE::FDerivedData::ReferenceHash() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240958)

Комментарий исходника

```
Returns a hash that factors in the same members as ReferenceEquals.
```

<a id="sym-1252354"></a>

## UE::FDerivedData::Serialize

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 119 · prototype

```
UE_API void UE::FDerivedData::Serialize(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240959)

Комментарий исходника

```
Serializes this reference to or from a cooked package.
```

<a id="sym-1252355"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 123 · prototype

```
UE_API UE::FDerivedData::FDerivedData(const FSharedString & Name,const FSharedBuffer & Data)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240961)

Комментарий исходника

```
References a value that is stored in a buffer.
```

<a id="sym-1252356"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 124 · prototype

```
UE_API UE::FDerivedData::FDerivedData(const FSharedString & Name,const FCompositeBuffer & Data)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240962)

<a id="sym-1252357"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 125 · prototype

```
UE_API UE::FDerivedData::FDerivedData(const FSharedString & Name,const FCompressedBuffer & Data)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240963)

<a id="sym-1252358"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 128 · prototype

```
UE_API UE::FDerivedData::FDerivedData(const FSharedString & Name,const DerivedData::FCacheKey & Key)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240964)

Комментарий исходника

```
References a value that was saved using ICache::PutValue.
```

<a id="sym-1252359"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 130 · prototype

```
UE_API UE::FDerivedData::FDerivedData(const FSharedString & Name,const DerivedData::FCacheKey & Key,const DerivedData::FValueId & ValueId)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240965)

Комментарий исходника

```
References a value in a record that was saved using ICache::Put.
```

<a id="sym-1252360"></a>

## UE::FDerivedData::GetName

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 133 · prototype

```
UE_API const FSharedString & UE::FDerivedData::GetName() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240966)

Комментарий исходника

```
Returns the name of the reference if available.
```

<a id="sym-1252361"></a>

## UE::FDerivedData::SetFlags

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 136 · prototype

```
UE_API void UE::FDerivedData::SetFlags(EDerivedDataFlags Flags)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240967)

Комментарий исходника

```
Overwrites the existing flags.
```

<a id="sym-1252362"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 150 · function

```
UE::FDerivedData::FDerivedData(const DerivedData::Private::FCookedData & InCookedData)
```

AST · строки 150–153

```
151 Инициализирует — : CookedData(InCookedData)
152 Пустое тело функции.
```

<a id="sym-1252363"></a>

## UE::FDerivedData::IsNull

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 155 · function

```
bool UE::FDerivedData::IsNull() const
```

AST · строки 155–162

```
157 Ветка препроцессора — #if WITH_EDITORONLY_DATA
158   Возвращает !EditorData && !CookedData
159   Ветка препроцессора — #else
160     Возвращает !CookedData
```

<a id="sym-1252364"></a>

## UE::FDerivedDataIoPriority::InterpolateTo

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 175 · function

```
FDerivedDataIoPriority UE::FDerivedDataIoPriority::InterpolateTo(const FDerivedDataIoPriority Target,const float Alpha) const
```

AST · строки 175–183

```
178 Если (*this == Blocking() || Target == Blocking())
180   Возвращает Blocking()
182 Возвращает {Value + int32((int64(Target.Value) - int64(Value)) * double(Alpha))}
```

<a id="sym-1252365"></a>

## UE::FDerivedDataIoPriority::Lowest

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 185 · function

```
FDerivedDataIoPriority UE::FDerivedDataIoPriority::Lowest()
```

AST · строки 185–185

```
185 Возвращает {MIN_int32}
```

<a id="sym-1252366"></a>

## UE::FDerivedDataIoPriority::Low

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 186 · function

```
FDerivedDataIoPriority UE::FDerivedDataIoPriority::Low()
```

AST · строки 186–186

```
186 Возвращает {MIN_int32 / 2}
```

<a id="sym-1252367"></a>

## UE::FDerivedDataIoPriority::Normal

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 187 · function

```
FDerivedDataIoPriority UE::FDerivedDataIoPriority::Normal()
```

AST · строки 187–187

```
187 Возвращает {0}
```

<a id="sym-1252368"></a>

## UE::FDerivedDataIoPriority::High

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 188 · function

```
FDerivedDataIoPriority UE::FDerivedDataIoPriority::High()
```

AST · строки 188–188

```
188 Возвращает {MAX_int32 / 2}
```

<a id="sym-1252369"></a>

## UE::FDerivedDataIoPriority::Highest

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 189 · function

```
FDerivedDataIoPriority UE::FDerivedDataIoPriority::Highest()
```

AST · строки 189–189

```
189 Возвращает {MAX_int32 - 1}
```

<a id="sym-1252370"></a>

## UE::FDerivedDataIoPriority::Blocking

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 190 · function

```
FDerivedDataIoPriority UE::FDerivedDataIoPriority::Blocking()
```

AST · строки 190–190

```
190 Возвращает {MAX_int32}
```

<a id="sym-1252371"></a>

## UE::operator ==

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 192 · function

```
bool UE::operator ==(FDerivedDataIoPriority A,FDerivedDataIoPriority B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 192–192

```
192 Возвращает A.Value == B.Value
```

<a id="sym-1252372"></a>

## UE::operator !=

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 193 · function

```
bool UE::operator !=(FDerivedDataIoPriority A,FDerivedDataIoPriority B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 193–193

```
193 Возвращает A.Value != B.Value
```

<a id="sym-1252373"></a>

## UE::operator <

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 194 · function

```
bool UE::operator <(FDerivedDataIoPriority A,FDerivedDataIoPriority B)
```

Результат определяет оператор < для левого операнда A.Value и правого операнда B.Value.

AST · строки 194–194

```
194 Возвращает A.Value < B.Value
```

<a id="sym-1252374"></a>

## UE::FDerivedDataIoRequest::Reset

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 220 · function

```
void UE::FDerivedDataIoRequest::Reset()
```

Выполняет присваивание Index из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–220

```
220 Записывает в Index значение -1
```

<a id="sym-1252375"></a>

## UE::FDerivedDataIoRequest::IsNull

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 223 · function

```
bool UE::FDerivedDataIoRequest::IsNull() const
```

Результат определяет оператор == для левого операнда Index и правого операнда -1.

AST · строки 223–223

```
223 Возвращает Index == -1
```

<a id="sym-1252376"></a>

## UE::FDerivedDataIoRequest::operator bool

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 226 · function

```
UE::FDerivedDataIoRequest::operator bool() const
```

Границы Ctags · строки 226–226

```
226 Возвращает !IsNull()
```

<a id="sym-1252377"></a>

## UE::FDerivedDataIoResponse::Reset

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 245 · function

```
void UE::FDerivedDataIoResponse::Reset()
```

Передаёт управление Response.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–245

```
245 Вызывает Response.Reset()
```

<a id="sym-1252378"></a>

## UE::FDerivedDataIoResponse::IsNull

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 248 · function

```
bool UE::FDerivedDataIoResponse::IsNull() const
```

Возвращает результат применения оператора ! к Response.

AST · строки 248–248

```
248 Возвращает !Response
```

<a id="sym-1252379"></a>

## UE::FDerivedDataIoResponse::operator bool

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 251 · function

```
UE::FDerivedDataIoResponse::operator bool() const
```

Границы Ctags · строки 251–251

```
251 Возвращает !IsNull()
```

<a id="sym-1252380"></a>

## UE::FDerivedDataIoResponse::SetPriority

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 254 · prototype

```
UE_API void UE::FDerivedDataIoResponse::SetPriority(FDerivedDataIoPriority Priority)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241019)

Комментарий исходника

```
Sets the priority of the associated requests if they are not complete.
```

<a id="sym-1252381"></a>

## UE::FDerivedDataIoResponse::Cancel

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 261 · prototype

```
UE_API bool UE::FDerivedDataIoResponse::Cancel()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241020)

Комментарий исходника

```
Cancels the associated requests if they are not complete.

@return true if cancellation completed synchronously, or false if further polling is needed.
```

<a id="sym-1252382"></a>

## UE::FDerivedDataIoResponse::Poll

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 264 · prototype

```
UE_API bool UE::FDerivedDataIoResponse::Poll() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241021)

Комментарий исходника

```
Returns true if the associated requests are complete and the optional callback was invoked.
```

<a id="sym-1252383"></a>

## UE::FDerivedDataIoResponse::GetOverallStatus

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 275 · prototype

```
UE_API EDerivedDataIoStatus UE::FDerivedDataIoResponse::GetOverallStatus() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241022)

Комментарий исходника

```
Returns the overall status of the requests. See EDerivedDataIoStatus.

The status of the overall response is, in priority order,
- Unknown if any request status is Unknown, or
- Canceled if any request status is Canceled, or
- Error if any request status is Error, otherwise
- Ok because every request status must be Ok.
```

<a id="sym-1252384"></a>

## UE::FDerivedDataIoResponse::GetStatus

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 278 · prototype

```
UE_API EDerivedDataIoStatus UE::FDerivedDataIoResponse::GetStatus(FDerivedDataIoRequest Handle) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241023)

Комментарий исходника

```
Returns the status of the request. See EDerivedDataIoStatus.
```

<a id="sym-1252385"></a>

## UE::FDerivedDataIoResponse::GetData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 281 · prototype

```
UE_API FSharedBuffer UE::FDerivedDataIoResponse::GetData(FDerivedDataIoRequest Handle) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241024)

Комментарий исходника

```
Returns the data for the request. Null if executing, failed, or canceled.
```

<a id="sym-1252386"></a>

## UE::FDerivedDataIoResponse::GetSize

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 284 · prototype

```
UE_API uint64 UE::FDerivedDataIoResponse::GetSize(FDerivedDataIoRequest Handle) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241025)

Комментарий исходника

```
Returns the size for the request. Zero if not available, executing, failed, or canceled.
```

<a id="sym-1252387"></a>

## UE::FDerivedDataIoResponse::GetHash

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 288 · prototype

```
UE_API const FIoHash * UE::FDerivedDataIoResponse::GetHash(FDerivedDataIoRequest Handle) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241026)

Комментарий исходника

```
Returns the hash of the entire derived data. Null if not available, executing, failed, or canceled.
```

<a id="sym-1252388"></a>

## UE::FDerivedDataIoResponse::GetCacheKey

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 291 · prototype

```
UE_API const DerivedData::FCacheKey * UE::FDerivedDataIoResponse::GetCacheKey(FDerivedDataIoRequest Handle) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241027)

Комментарий исходника

```
Returns the cache key for the request. Null if not applicable, executing, failed, or canceled.
```

<a id="sym-1252389"></a>

## UE::FDerivedDataIoResponse::GetCacheValueId

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 294 · prototype

```
UE_API const DerivedData::FValueId * UE::FDerivedDataIoResponse::GetCacheValueId(FDerivedDataIoRequest Handle) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241028)

Комментарий исходника

```
Returns the cache value ID for the request. Null if not applicable, executing, failed, or canceled.
```

<a id="sym-1252390"></a>

## UE::FDerivedDataIoResponse::GetCompressedData

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 297 · prototype

```
UE_API const FCompressedBuffer * UE::FDerivedDataIoResponse::GetCompressedData(FDerivedDataIoRequest Handle) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241029)

Комментарий исходника

```
Returns the compressed data for the request. Null if not applicable, executing, failed, or canceled.
```

<a id="sym-1252391"></a>

## UE::FDerivedDataIoOptions::FDerivedDataIoOptions

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 311 · prototype

```
UE::FDerivedDataIoOptions::FDerivedDataIoOptions()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252392"></a>

## UE::FDerivedDataIoOptions::FDerivedDataIoOptions

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 318 · function

```
UE::FDerivedDataIoOptions::FDerivedDataIoOptions(FMutableMemoryView TargetView,uint64 SourceOffset=0)
```

AST · строки 318–323

```
319 Инициализирует — : Target(TargetView.GetData()) , Size(TargetView.GetSize()) , Offset(SourceOffset)
322 Пустое тело функции.
```

<a id="sym-1252393"></a>

## UE::FDerivedDataIoOptions::FDerivedDataIoOptions

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 330 · function

```
UE::FDerivedDataIoOptions::FDerivedDataIoOptions(uint64 SourceOffset,uint64 SourceSize=MAX_uint64)
```

AST · строки 330–334

```
331 Инициализирует — : Size(SourceSize) , Offset(SourceOffset)
333 Пустое тело функции.
```

<a id="sym-1252394"></a>

## UE::FDerivedDataIoOptions::GetTarget

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 336 · function

```
void * UE::FDerivedDataIoOptions::GetTarget() const
```

AST · строки 336–336

```
336 Возвращает Target
```

<a id="sym-1252395"></a>

## UE::FDerivedDataIoOptions::GetSize

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 337 · function

```
uint64 UE::FDerivedDataIoOptions::GetSize() const
```

AST · строки 337–337

```
337 Возвращает Size
```

<a id="sym-1252396"></a>

## UE::FDerivedDataIoOptions::GetOffset

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 338 · function

```
uint64 UE::FDerivedDataIoOptions::GetOffset() const
```

AST · строки 338–338

```
338 Возвращает Offset
```

<a id="sym-1252397"></a>

## UE::FDerivedDataIoBatch::Reset

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 362 · function

```
void UE::FDerivedDataIoBatch::Reset()
```

Передаёт управление Response.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–362

```
362 Вызывает Response.Reset()
```

<a id="sym-1252398"></a>

## UE::FDerivedDataIoBatch::IsEmpty

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 365 · function

```
bool UE::FDerivedDataIoBatch::IsEmpty() const
```

Возвращает результат применения оператора ! к Response.

AST · строки 365–365

```
365 Возвращает !Response
```

<a id="sym-1252399"></a>

## UE::FDerivedDataIoBatch::Read

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 374 · prototype

```
UE_API FDerivedDataIoRequest UE::FDerivedDataIoBatch::Read(const FDerivedData & Data,const FDerivedDataIoOptions & Options={})
```

[Разбор связанной реализации](symbols-1242.md#sym-1241030)

Комментарий исходника

```
Reads the derived data into memory. Not executed until Dispatch() is invoked.

The data, size, and status will be available on the response.

@return A request to query the response with. May be discarded by the caller if not needed.
```

<a id="sym-1252400"></a>

## UE::FDerivedDataIoBatch::Cache

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 383 · prototype

```
UE_API FDerivedDataIoRequest UE::FDerivedDataIoBatch::Cache(const FDerivedData & Data,const FDerivedDataIoOptions & Options={})
```

[Разбор связанной реализации](symbols-1242.md#sym-1241031)

Комментарий исходника

```
Caches the derived data into local storage without loading it. Not executed until Dispatch() is invoked.

The size and status will be available on the response. Status is Ok if it caches and Error if not.

@return A request to query the response with. May be discarded by the caller if not needed.
```

<a id="sym-1252401"></a>

## UE::FDerivedDataIoBatch::Exists

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 392 · prototype

```
UE_API FDerivedDataIoRequest UE::FDerivedDataIoBatch::Exists(const FDerivedData & Data,const FDerivedDataIoOptions & Options={})
```

[Разбор связанной реализации](symbols-1242.md#sym-1241032)

Комментарий исходника

```
Caches the derived data into local storage without loading it. Not executed until Dispatch() is invoked.

The size and status will be available on the response. Status is Ok if it exists and Error if not.

@return A request to query the response with. May be discarded by the caller if not needed.
```

<a id="sym-1252402"></a>

## UE::FDerivedDataIoBatch::Compress

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 402 · prototype

```
UE_API FDerivedDataIoRequest UE::FDerivedDataIoBatch::Compress(const FDerivedData & Data)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241033)

Комментарий исходника

```
Compresses the derived data. Not executed until Dispatch() is invoked.

The compressed data, size, and status will be available on the response.

@return A request to query the response with. May be discarded by the caller if not needed.
```

<a id="sym-1252403"></a>

## UE::FDerivedDataIoBatch::Dispatch

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 414 · prototype

```
UE_API void UE::FDerivedDataIoBatch::Dispatch(FDerivedDataIoResponse & OutResponse)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241034)

Комментарий исходника

```
Dispatches the requests that have been queued to this batch and resets this batch to empty.

The response must be kept alive until the batch completes, otherwise it will be automatically canceled.

@param OutResponse   Response that is assigned before any requests begin executing.
@param Priority      Priority of this batch relative to other batches.
@param OnComplete    Completion callback invoked when the entire batch is complete or canceled.
```

<a id="sym-1252404"></a>

## UE::FDerivedDataIoBatch::Dispatch

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 415 · prototype

```
UE_API void UE::FDerivedDataIoBatch::Dispatch(FDerivedDataIoResponse & OutResponse,FDerivedDataIoPriority Priority)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241035)

<a id="sym-1252405"></a>

## UE::FDerivedDataIoBatch::Dispatch

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 416 · prototype

```
UE_API void UE::FDerivedDataIoBatch::Dispatch(FDerivedDataIoResponse & OutResponse,FDerivedDataIoPriority Priority,FDerivedDataIoComplete && OnComplete)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241037)

<a id="sym-1252406"></a>

## UE::FDerivedDataIoBatch::Dispatch

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 417 · prototype

```
UE_API void UE::FDerivedDataIoBatch::Dispatch(FDerivedDataIoResponse & OutResponse,FDerivedDataIoComplete && OnComplete)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241036)

<a id="sym-1252407"></a>

## UE::FDerivedDataIoBatch::GetTypeHash

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 422 · function

```
uint32 UE::FDerivedDataIoBatch::GetTypeHash(const FDerivedDataIoPriority & Priority)
```

Возвращает результат uint32 с аргументами Priority.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает uint32(Priority.Value)
```

<a id="sym-1252408"></a>

## UE::DerivedData::IoStore::InitializeIoDispatcher

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 433 · function

```
void UE::DerivedData::IoStore::InitializeIoDispatcher()
```

AST · строки 433–435

```
434 Пустое тело функции.
```

<a id="sym-1252409"></a>

## UE::DerivedData::IoStore::TearDownIoDispatcher

Source/Runtime/CoreUObject/Public/Serialization/DerivedData.h, строка 437 · function

```
void UE::DerivedData::IoStore::TearDownIoDispatcher()
```

AST · строки 437–439

```
438 Пустое тело функции.
```

<a id="sym-1252410"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 32 · prototype

```
FArchive & FDuplicateDataReader::operator <<(FName & N)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241041)

<a id="sym-1252411"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 33 · prototype

```
FArchive & FDuplicateDataReader::operator <<(UObject * & Object)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241042)

<a id="sym-1252412"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 35 · prototype

```
FArchive & FDuplicateDataReader::operator <<(Verse::VCell * & Cell)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241043)

<a id="sym-1252413"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 37 · prototype

```
FArchive & FDuplicateDataReader::operator <<(FObjectPtr & Object)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241044)

<a id="sym-1252414"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 38 · prototype

```
FArchive & FDuplicateDataReader::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241045)

<a id="sym-1252415"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 39 · prototype

```
FArchive & FDuplicateDataReader::operator <<(FSoftObjectPath & SoftObjectPath)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241046)

<a id="sym-1252416"></a>

## FDuplicateDataReader::SerializeFail

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 41 · prototype

```
void FDuplicateDataReader::SerializeFail()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241040)

<a id="sym-1252417"></a>

## FDuplicateDataReader::Serialize

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 43 · function

```
void FDuplicateDataReader::Serialize(void * Data,int64 Num)
```

AST · строки 43–53

```
45 Если (ObjectData.Read(Data, Offset, Num))
47   Обновляет Offset операцией += с Num
49 Иначе
51   Вызывает SerializeFail()
```

<a id="sym-1252418"></a>

## FDuplicateDataReader::Seek

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 56 · function

```
void FDuplicateDataReader::Seek(int64 InPos)
```

Выполняет присваивание Offset из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в Offset значение InPos
```

<a id="sym-1252419"></a>

## FDuplicateDataReader::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 67 · function

```
FString FDuplicateDataReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FDuplicateDataReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает TEXT("FDuplicateDataReader")
```

<a id="sym-1252420"></a>

## FDuplicateDataReader::Tell

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 69 · function

```
int64 FDuplicateDataReader::Tell()
```

AST · строки 69–72

```
71 Возвращает Offset
```

<a id="sym-1252421"></a>

## FDuplicateDataReader::TotalSize

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 73 · function

```
int64 FDuplicateDataReader::TotalSize()
```

Возвращает результат ObjectData.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ObjectData.GetSize()
```

<a id="sym-1252422"></a>

## FDuplicateDataReader::FDuplicateDataReader

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 84 · prototype

```
FDuplicateDataReader::FDuplicateDataReader(FDuplicatedObjectAnnotation & InDuplicatedObjectAnnotation,const FLargeMemoryData & InObjectData,uint32 InPortFlags,UObject * InDestOuter)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241038)

Комментарий исходника

```
Constructor

@param	InDuplicatedObjectAnnotation		Annotation for storing a mapping from source to duplicated object
@param	InObjectData					Object data to read from
```

<a id="sym-1252423"></a>

## FDuplicateDataReader::SetDuplicatedCells

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataReader.h, строка 85 · prototype

```
void FDuplicateDataReader::SetDuplicatedCells(Verse::FDuplicationContext & InDuplicatedCells)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241039)

<a id="sym-1252424"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 44 · prototype

```
FArchive & FDuplicateDataWriter::operator <<(FName & N)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241049)

<a id="sym-1252425"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 45 · prototype

```
FArchive & FDuplicateDataWriter::operator <<(UObject * & Object)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241050)

<a id="sym-1252426"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 47 · prototype

```
FArchive & FDuplicateDataWriter::operator <<(Verse::VCell * & Cell)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241051)

<a id="sym-1252427"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 49 · prototype

```
FArchive & FDuplicateDataWriter::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241053)

<a id="sym-1252428"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 50 · prototype

```
FArchive & FDuplicateDataWriter::operator <<(FField * & Field)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241056)

<a id="sym-1252429"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 51 · prototype

```
FArchive & FDuplicateDataWriter::operator <<(FObjectPtr & Object)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241052)

<a id="sym-1252430"></a>

## FDuplicateDataWriter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 53 · function

```
void FDuplicateDataWriter::Serialize(void * Data,int64 Num)
```

AST · строки 53–59

```
55 Если (ObjectData.Write(Data, Offset, Num))
57   Обновляет Offset операцией += с Num
```

<a id="sym-1252431"></a>

## FDuplicateDataWriter::Seek

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 61 · function

```
void FDuplicateDataWriter::Seek(int64 InPos)
```

Выполняет присваивание Offset из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в Offset значение InPos
```

<a id="sym-1252432"></a>

## FDuplicateDataWriter::AddDuplicate

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 72 · prototype

```
void FDuplicateDataWriter::AddDuplicate(UObject * SourceObject,UObject * DuplicateObject)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241054)

Комментарий исходника

```
Places a new duplicate in the DuplicatedObjects map as well as the UnserializedObjects list

@param	SourceObject	the original version of the object
@param	DuplicateObject	the copy of the object
```

<a id="sym-1252433"></a>

## FDuplicateDataWriter::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 81 · function

```
FString FDuplicateDataWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FDuplicateDataWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает TEXT("FDuplicateDataWriter")
```

<a id="sym-1252434"></a>

## FDuplicateDataWriter::Tell

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 83 · function

```
int64 FDuplicateDataWriter::Tell()
```

AST · строки 83–86

```
85 Возвращает Offset
```

<a id="sym-1252435"></a>

## FDuplicateDataWriter::TotalSize

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 88 · function

```
int64 FDuplicateDataWriter::TotalSize()
```

Возвращает результат ObjectData.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает ObjectData.GetSize()
```

<a id="sym-1252436"></a>

## FDuplicateDataWriter::GetDuplicatedObject

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 103 · prototype

```
UObject * FDuplicateDataWriter::GetDuplicatedObject(UObject * Object,bool bCreateIfMissing=true)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241055)

Комментарий исходника

```
Returns a pointer to the duplicate of a given object, creating the duplicate object if necessary.

@param	Object	the object to find a duplicate for
@param	bCreateIfMissing Create the duplicated object if it's missing.

@return	a pointer to the duplicate of the specified object
```

<a id="sym-1252437"></a>

## FDuplicateDataWriter::FDuplicateDataWriter

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 116 · prototype

```
FDuplicateDataWriter::FDuplicateDataWriter(FDuplicatedObjectAnnotation & InDuplicatedObjects,FLargeMemoryData & InObjectData,UObject * SourceObject,UObject * DestObject,EObjectFlags InFlagMask,EObjectFlags InApplyMask,EInternalObjectFlags InInternalFlagMask,EInternalObjectFlags InApplyInternalFlags,FObjectInstancingGraph * InInstanceGraph,uint32 InPortFlags,bool InAssignExternalPackages)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241047)

Комментарий исходника

```
Constructor

@param	InDuplicatedObjects		Annotation for storing a mapping from source to duplicated object
@param	InObjectData			will store the serialized data
@param	SourceObject			the object to copy
@param	DestObject				the object to copy to
@param	InFlagMask				the flags that should be copied when the object is duplicated
@param	InApplyFlags			the flags that should always be set on the duplicated objects (regardless of whether they're set on the source)
@param	InInstanceGraph			the instancing graph to use when creating the duplicate objects.
```

<a id="sym-1252438"></a>

## FDuplicateDataWriter::SetDuplicatedCells

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedDataWriter.h, строка 128 · prototype

```
void FDuplicateDataWriter::SetDuplicatedCells(Verse::FDuplicationContext & InDuplicatedCells)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241048)

<a id="sym-1252439"></a>

## FDuplicatedObject::FDuplicatedObject

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedObject.h, строка 21 · function

```
FDuplicatedObject::FDuplicatedObject()
```

AST · строки 21–24

```
22 Инициализирует — : bIsDefault(true)
23 Пустое тело функции.
```

<a id="sym-1252440"></a>

## FDuplicatedObject::FDuplicatedObject

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedObject.h, строка 26 · function

```
FDuplicatedObject::FDuplicatedObject(UObject * InDuplicatedObject)
```

AST · строки 26–30

```
27 Инициализирует — : bIsDefault( !InDuplicatedObject ) , DuplicatedObject( InDuplicatedObject != INVALID_OBJECT ? InDuplicatedObject : nullptr )
29 Пустое тело функции.
```

<a id="sym-1252441"></a>

## FDuplicatedObject::IsDefault

Source/Runtime/CoreUObject/Public/Serialization/DuplicatedObject.h, строка 35 · function

```
UE_FORCEINLINE_HINT bool FDuplicatedObject::IsDefault()
```

AST · строки 35–38

```
37 Возвращает bIsDefault
```

<a id="sym-1252442"></a>

## UE::Serialization::Private::FCompressionSettings::FCompressionSettings

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 42 · prototype

```
UE::Serialization::Private::FCompressionSettings::FCompressionSettings()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241075)

<a id="sym-1252443"></a>

## UE::Serialization::Private::FCompressionSettings::FCompressionSettings

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 43 · prototype

```
UE::Serialization::Private::FCompressionSettings::FCompressionSettings(const FCompressedBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241076)

<a id="sym-1252444"></a>

## UE::Serialization::Private::FCompressionSettings::operator ==

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 45 · prototype

```
bool UE::Serialization::Private::FCompressionSettings::operator ==(const FCompressionSettings & Other) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241077)

<a id="sym-1252445"></a>

## UE::Serialization::Private::FCompressionSettings::operator !=

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 46 · prototype

```
bool UE::Serialization::Private::FCompressionSettings::operator !=(const FCompressionSettings & Other) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241078)

<a id="sym-1252446"></a>

## UE::Serialization::Private::FCompressionSettings::Reset

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 48 · prototype

```
void UE::Serialization::Private::FCompressionSettings::Reset()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241079)

<a id="sym-1252447"></a>

## UE::Serialization::Private::FCompressionSettings::Set

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 50 · prototype

```
void UE::Serialization::Private::FCompressionSettings::Set(ECompressedBufferCompressor InCompressor,ECompressedBufferCompressionLevel InCompressionLevel)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241080)

<a id="sym-1252448"></a>

## UE::Serialization::Private::FCompressionSettings::SetToDefault

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 51 · prototype

```
void UE::Serialization::Private::FCompressionSettings::SetToDefault()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241081)

<a id="sym-1252449"></a>

## UE::Serialization::Private::FCompressionSettings::SetToDisabled

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 52 · prototype

```
void UE::Serialization::Private::FCompressionSettings::SetToDisabled()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241082)

<a id="sym-1252450"></a>

## UE::Serialization::Private::FCompressionSettings::IsSet

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 54 · prototype

```
bool UE::Serialization::Private::FCompressionSettings::IsSet() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241083)

<a id="sym-1252451"></a>

## UE::Serialization::Private::FCompressionSettings::IsCompressed

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 55 · prototype

```
bool UE::Serialization::Private::FCompressionSettings::IsCompressed() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241084)

<a id="sym-1252452"></a>

## UE::Serialization::Private::FCompressionSettings::GetCompressor

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 57 · prototype

```
ECompressedBufferCompressor UE::Serialization::Private::FCompressionSettings::GetCompressor() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241085)

<a id="sym-1252453"></a>

## UE::Serialization::Private::FCompressionSettings::GetCompressionLevel

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 58 · prototype

```
ECompressedBufferCompressionLevel UE::Serialization::Private::FCompressionSettings::GetCompressionLevel()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241086)

<a id="sym-1252454"></a>

## UE::Serialization::FEditorBulkData::FEditorBulkData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 130 · prototype

```
UE::Serialization::FEditorBulkData::FEditorBulkData()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252455"></a>

## UE::Serialization::FEditorBulkData::~FEditorBulkData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 131 · prototype

```
UE::Serialization::FEditorBulkData::~FEditorBulkData()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241087)

<a id="sym-1252456"></a>

## UE::Serialization::FEditorBulkData::FEditorBulkData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 133 · prototype

```
UE::Serialization::FEditorBulkData::FEditorBulkData(FEditorBulkData && Other)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241088)

<a id="sym-1252457"></a>

## UE::Serialization::FEditorBulkData::operator =

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 134 · prototype

```
FEditorBulkData & UE::Serialization::FEditorBulkData::operator =(FEditorBulkData && Other)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241089)

<a id="sym-1252458"></a>

## UE::Serialization::FEditorBulkData::FEditorBulkData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 136 · prototype

```
UE::Serialization::FEditorBulkData::FEditorBulkData(const FEditorBulkData & Other)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241090)

<a id="sym-1252459"></a>

## UE::Serialization::FEditorBulkData::operator =

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 137 · prototype

```
FEditorBulkData & UE::Serialization::FEditorBulkData::operator =(const FEditorBulkData & Other)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241091)

<a id="sym-1252460"></a>

## UE::Serialization::FEditorBulkData::CreateFromBulkData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 146 · prototype

```
void UE::Serialization::FEditorBulkData::CreateFromBulkData(FBulkData & BulkData,const FGuid & Guid,UObject * Owner)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241101)

Комментарий исходника

```
Convenience method to make it easier to convert from FBulkData to FEditorBulkData and sets the Guid 

@param BulkData	The bulkdata object to create from.
@param Guid		A guid associated with the bulkdata object which will be used to identify the payload.
				This MUST remain the same between sessions so that the payloads key remains consistent!
```

<a id="sym-1252461"></a>

## UE::Serialization::FEditorBulkData::CreateLegacyUniqueIdentifier

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 152 · prototype

```
void UE::Serialization::FEditorBulkData::CreateLegacyUniqueIdentifier(UObject * Owner)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241102)

Комментарий исходника

```
Fix legacy content that created the Id from non-unique Guids.
Run on objects created before FUE5MainStreamObjectVersion::VirtualizedBulkDataHaveUniqueGuids
```

<a id="sym-1252462"></a>

## UE::Serialization::FEditorBulkData::Serialize

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 164 · prototype

```
void UE::Serialization::FEditorBulkData::Serialize(FArchive & Ar,UObject * Owner,bool bAllowRegister=true)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241103)

Комментарий исходника

```
Used to serialize the bulkdata to/from a FArchive

@param Ar	The archive to serialize the bulkdata.
@param Owner	The UObject that contains the bulkdata object, if this is a nullptr then the bulkdata will
			assume that it must serialize the payload immediately to memory as it will not be able to
			identify it's package path.
@param bAllowRegistry Legacy parameter to skip registration when loading BulkData we know we will need to
			modify the identifier of. Should always be true for non-legacy serialization.
```

<a id="sym-1252463"></a>

## UE::Serialization::FEditorBulkData::Reset

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 167 · prototype

```
void UE::Serialization::FEditorBulkData::Reset()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241118)

Комментарий исходника

```
Reset to a truly empty state
```

<a id="sym-1252464"></a>

## UE::Serialization::FEditorBulkData::UnloadData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 173 · prototype

```
void UE::Serialization::FEditorBulkData::UnloadData()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241119)

Комментарий исходника

```
Unloads the data (if possible) but leaves it in a state where the data can be reloaded
```

<a id="sym-1252465"></a>

## UE::Serialization::FEditorBulkData::DetachFromDisk

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 183 · prototype

```
void UE::Serialization::FEditorBulkData::DetachFromDisk(FArchive * Ar,bool bEnsurePayloadIsLoaded)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241120)

Комментарий исходника

```
Removes the ability for the bulkdata object to load it's payload from disk (if it was doing so) 

@param Ar						The archive that the bulkdata is being detached from. This should match AttachedAr.
@param bEnsurePayloadIsLoaded	If true and the bulkdata currently is storing it's payload as a package on disk then
								the payload should be loaded into memory so that it can be accessed in the future.
								If false then the payload is not important and does not need to be loaded.
```

<a id="sym-1252466"></a>

## UE::Serialization::FEditorBulkData::GetIdentifier

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 186 · prototype

```
FGuid UE::Serialization::FEditorBulkData::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241121)

Комментарий исходника

```
Returns a unique identifier for the object itself.
```

<a id="sym-1252467"></a>

## UE::Serialization::FEditorBulkData::GetPayloadId

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 189 · prototype

```
const FIoHash & UE::Serialization::FEditorBulkData::GetPayloadId() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241122)

Комментарий исходника

```
Returns an unique identifier for the content of the payload.
```

<a id="sym-1252468"></a>

## UE::Serialization::FEditorBulkData::GetPayloadSize

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 192 · function

```
int64 UE::Serialization::FEditorBulkData::GetPayloadSize() const
```

AST · строки 192–195

```
194 Возвращает PayloadSize
```

<a id="sym-1252469"></a>

## UE::Serialization::FEditorBulkData::HasPayloadData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 198 · function

```
bool UE::Serialization::FEditorBulkData::HasPayloadData() const
```

Результат определяет оператор > для левого операнда PayloadSize и правого операнда 0.

AST · строки 198–201

```
200 Возвращает PayloadSize > 0
```

<a id="sym-1252470"></a>

## UE::Serialization::FEditorBulkData::IsPayloadLoaded

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 207 · prototype

```
bool UE::Serialization::FEditorBulkData::IsPayloadLoaded() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241132)

Комментарий исходника

```
Returns whether the payload is loaded in memory and we have a pointer to it.
If true, calling GetPayload will return immediately with the value (unless modified inbetween).
```

<a id="sym-1252471"></a>

## UE::Serialization::FEditorBulkData::DoesPayloadNeedLoading

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 210 · prototype

```
bool UE::Serialization::FEditorBulkData::DoesPayloadNeedLoading() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241133)

Комментарий исходника

```
Returns if the payload would require loading in order to be accessed. Returns false if IsPayloadLoaded or GetPayloadSize() == 0.
```

<a id="sym-1252472"></a>

## UE::Serialization::FEditorBulkData::GetPayload

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 213 · prototype

```
TFuture<FSharedBuffer> UE::Serialization::FEditorBulkData::GetPayload() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241134)

Комментарий исходника

```
Returns an immutable FCompressedBuffer reference to the payload data.
```

<a id="sym-1252473"></a>

## UE::Serialization::FEditorBulkData::GetCompressedPayload

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 222 · prototype

```
TFuture<FCompressedBuffer> UE::Serialization::FEditorBulkData::GetCompressedPayload() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241135)

Комментарий исходника

```
Returns an immutable FCompressedBuffer reference to the payload data.

Note that depending on the internal storage formats, the payload might not actually be compressed, but that
will be handled by the FCompressedBuffer interface. Call FCompressedBuffer::Decompress() to get access to
the payload in FSharedBuffer format.
```

<a id="sym-1252474"></a>

## UE::Serialization::FEditorBulkData::UpdatePayload

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 238 · prototype

```
void UE::Serialization::FEditorBulkData::UpdatePayload(FSharedBuffer InPayload,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241136)

Комментарий исходника

```
Replaces the existing payload (if any) with a new one. 
It is important to consider the ownership model of the payload being passed in to the method.

To pass in a raw pointer use 'FSharedBuffer::...(Data, Size)' to create a valid FSharedBuffer.
Use 'FSharedBuffer::MakeView' if you want to retain ownership on the data being passed in, and use
'FSharedBuffer::TakeOwnership' if you are okay with the bulkdata object taking over ownership of it.
The bulkdata object must own its internal buffer, so if you pass in a non-owned FSharedBuffer (ie
by using 'FSharedBuffer::MakeView') then a clone of the data will be created internally and assigned
to the bulkdata object.

@param InPayload	The payload that this bulkdata object should reference. @see FSharedBuffer
@param Owner The object that owns the bulkdata, or null to not associate with a UObject.
```

<a id="sym-1252475"></a>

## UE::Serialization::FEditorBulkData::UpdatePayload

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 248 · prototype

```
void UE::Serialization::FEditorBulkData::UpdatePayload(FCompressedBuffer InPayload,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241137)

Комментарий исходника

```
Replaces the existing payload (if any) with a new one.
Note that FCompressedBuffers already know the FIoHash of the raw payload and so we do not
recalculate it, making this method much faster for larger payloads than the other overloads.

@param InPayload	The payload that this bulkdata object should reference. @see FCompressedBuffer
@param Owner The object that owns the bulkdata, or null to not associate with a UObject.
```

<a id="sym-1252476"></a>

## UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 255 · prototype

```
UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID(FSharedBuffer InPayload)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241138)

<a id="sym-1252477"></a>

## UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 257 · prototype

```
UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252478"></a>

## UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 258 · prototype

```
UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID(FSharedBufferWithID &&)
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252479"></a>

## UE::Serialization::FEditorBulkData::FSharedBufferWithID::operator =

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 259 · prototype

```
FSharedBufferWithID & UE::Serialization::FEditorBulkData::FSharedBufferWithID::operator =(FSharedBufferWithID &&)
```

Явное объявление · строки 259–259

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1252480"></a>

## UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 261 · prototype

```
UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID(const FSharedBufferWithID &)
```

Явное объявление · строки 261–261

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252481"></a>

## UE::Serialization::FEditorBulkData::FSharedBufferWithID::operator =

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 262 · prototype

```
FSharedBufferWithID & UE::Serialization::FEditorBulkData::FSharedBufferWithID::operator =(const FSharedBufferWithID &)
```

Явное объявление · строки 262–262

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1252482"></a>

## UE::Serialization::FEditorBulkData::FSharedBufferWithID::GetPayload

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 264 · function

```
FSharedBuffer UE::Serialization::FEditorBulkData::FSharedBufferWithID::GetPayload()
```

AST · строки 264–264

```
264 Возвращает Payload
```

<a id="sym-1252483"></a>

## UE::Serialization::FEditorBulkData::UpdatePayload

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 289 · prototype

```
void UE::Serialization::FEditorBulkData::UpdatePayload(FSharedBufferWithID InPayload,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241139)

Комментарий исходника

```
Allows the existing payload to be replaced with a new one.


To pass in a raw pointer use 'FSharedBuffer::...(Data, Size)' to create a valid FSharedBuffer.
Use 'FSharedBuffer::MakeView' if you want to retain ownership on the data being passed in, and use
'FSharedBuffer::TakeOwnership' if you are okay with the bulkdata object taking over ownership of it.
The bulkdata object must own its internal buffer, so if you pass in a non-owned FSharedBuffer (ie
by using 'FSharedBuffer::MakeView') then a clone of the data will be created internally and assigned
to the bulkdata object.

Use this override if you want compute PayloadId before updating the bulkdata

@param InPayload	The payload to update the bulkdata with
@param Owner The object that owns the bulkdata, or null to not associate with a UObject.
```

<a id="sym-1252484"></a>

## UE::Serialization::FEditorBulkData::SetCompressionOptions

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 299 · prototype

```
void UE::Serialization::FEditorBulkData::SetCompressionOptions(ECompressionOptions Option)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241140)

Комментарий исходника

```
Sets the compression options to be applied to the payload during serialization.

These settings will continue to be used until the bulkdata object is reset, a subsequent
call to ::SetCompressionOptions is made or the owning package is serialized to disk.

@param Option	The high level option to use. @see UE::Serialization::ECompressionOptions
```

<a id="sym-1252485"></a>

## UE::Serialization::FEditorBulkData::SetCompressionOptions

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 310 · prototype

```
void UE::Serialization::FEditorBulkData::SetCompressionOptions(ECompressedBufferCompressor Compressor,ECompressedBufferCompressionLevel CompressionLevel)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241141)

Комментарий исходника

```
Sets the compression options to be applied to the payload during serialization.

These settings will continue to be used until the bulkdata object is reset, a subsequent
call to ::SetCompressionOptions is made or the owning package is serialized to disk.

@param Compressor		The Oodle compressor to use. @see ECompressedBufferCompressor
@param CompressionLevel	The Oodle compression level to use. @see ECompressedBufferCompressionLevel
```

<a id="sym-1252486"></a>

## UE::Serialization::FEditorBulkData::GetBulkDataVersions

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 317 · prototype

```
void UE::Serialization::FEditorBulkData::GetBulkDataVersions(FArchive & InlineArchive,FPackageFileVersion & OutUEVersion,int32 & OutLicenseeUEVersion,FCustomVersionContainer & OutCustomVersions) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241142)

Комментарий исходника

```
Get the versions used in the file containing the payload.

@param InlineArchive The archive that was used to load this object
```

<a id="sym-1252487"></a>

## UE::Serialization::FEditorBulkData::TearOff

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 325 · prototype

```
void UE::Serialization::FEditorBulkData::TearOff()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241093)

Комментарий исходника

```
Set this BulkData into Torn-Off mode. It will no longer register with the BulkDataRegistry, even if
copied from another BulkData, and it will pass on this flag to any BulkData copied/moved from it.
Use Reset() to remove this state. Torn-off BulkDatas share the guid with the BulkData they copy from.
```

<a id="sym-1252488"></a>

## UE::Serialization::FEditorBulkData::CopyTornOff

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 328 · function

```
FEditorBulkData UE::Serialization::FEditorBulkData::CopyTornOff() const
```

AST · строки 328–331

```
330 Возвращает FEditorBulkData(*this, ETornOff())
```

<a id="sym-1252489"></a>

## UE::Serialization::FEditorBulkData::SerializeForRegistry

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 336 · prototype

```
void UE::Serialization::FEditorBulkData::SerializeForRegistry(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241104)

Комментарий исходника

```
Used to serialize the bulkdata to/from a limited cache system used by the BulkDataRegistry.
```

<a id="sym-1252490"></a>

## UE::Serialization::FEditorBulkData::CanSaveForRegistry

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 339 · prototype

```
bool UE::Serialization::FEditorBulkData::CanSaveForRegistry() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241105)

Комментарий исходника

```
Return true if the bulkdata has a source location that persists between editor processes (package file or virtualization).
```

<a id="sym-1252491"></a>

## UE::Serialization::FEditorBulkData::HasPlaceholderPayloadId

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 342 · function

```
bool UE::Serialization::FEditorBulkData::HasPlaceholderPayloadId() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EFlags::LegacyKeyWasGuidDerived. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает EnumHasAnyFlags(Flags, EFlags::LegacyKeyWasGuidDerived)
```

<a id="sym-1252492"></a>

## UE::Serialization::FEditorBulkData::IsMemoryOnlyPayload

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 348 · prototype

```
bool UE::Serialization::FEditorBulkData::IsMemoryOnlyPayload() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241117)

Комментарий исходника

```
Return whether the BulkData is an in-memory payload without a persistent source location.
```

<a id="sym-1252493"></a>

## UE::Serialization::FEditorBulkData::UpdatePayloadId

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 351 · prototype

```
void UE::Serialization::FEditorBulkData::UpdatePayloadId()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241143)

Комментарий исходника

```
Load the payload and set the correct payload id, if the bulkdata has a PlaceholderPayloadId.
```

<a id="sym-1252494"></a>

## UE::Serialization::FEditorBulkData::LocationMatches

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 354 · prototype

```
bool UE::Serialization::FEditorBulkData::LocationMatches(const FEditorBulkData & Other) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241144)

Комментарий исходника

```
Return whether *this has the same source for the bulkdata (e.g. identical file locations if from file) as Other
```

<a id="sym-1252495"></a>

## UE::Serialization::FEditorBulkData::UpdateRegistrationOwner

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 361 · prototype

```
void UE::Serialization::FEditorBulkData::UpdateRegistrationOwner(UObject * Owner)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241094)

Комментарий исходника

```
Update the Owner of this BulkData in the BulkDataRegistry to include the Owner information.
Has no effect if the BulkData is not valid for registration.
The Owner information is lost and this function must be called again if the BulkData's payload information is modified.
```

<a id="sym-1252496"></a>

## UE::Serialization::FEditorBulkData::FEditorBulkData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 365 · prototype

```
UE::Serialization::FEditorBulkData::FEditorBulkData(const FEditorBulkData & Other,ETornOff)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241092)

<a id="sym-1252497"></a>

## UE::Serialization::FEditorBulkData::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 402 · prototype

```
UE::Serialization::FEditorBulkData::FRIEND_ENUM_CLASS_FLAGS(EFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1252498"></a>

## UE::Serialization::FEditorBulkData::SerializeToLegacyPath

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 417 · prototype

```
void UE::Serialization::FEditorBulkData::SerializeToLegacyPath(FLinkerSave & LinkerSave,FCompressedBuffer PayloadToSerialize,EFlags UpdatedFlags,UObject * Owner)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241123)

Комментарий исходника

```
Old legacy path that saved the payload to the end of the package
```

<a id="sym-1252499"></a>

## UE::Serialization::FEditorBulkData::SerializeToPackageTrailer

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 419 · prototype

```
void UE::Serialization::FEditorBulkData::SerializeToPackageTrailer(FLinkerSave & LinkerSave,FCompressedBuffer PayloadToSerialize,EFlags UpdatedFlags,UObject * Owner)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241127)

Комментарий исходника

```
The new path that saves payloads to the FPackageTrailer which is then appended to the end of the package file
```

<a id="sym-1252500"></a>

## UE::Serialization::FEditorBulkData::UpdatePayloadImpl

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 421 · prototype

```
void UE::Serialization::FEditorBulkData::UpdatePayloadImpl(FSharedBuffer && InPayload,const FIoHash & InPayloadID,UObject * Owner)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241130)

<a id="sym-1252501"></a>

## UE::Serialization::FEditorBulkData::GetDataInternal

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 423 · prototype

```
FCompressedBuffer UE::Serialization::FEditorBulkData::GetDataInternal() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241131)

<a id="sym-1252502"></a>

## UE::Serialization::FEditorBulkData::LoadFromDisk

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 425 · prototype

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromDisk() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241106)

<a id="sym-1252503"></a>

## UE::Serialization::FEditorBulkData::LoadFromPackageFile

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 426 · prototype

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromPackageFile() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241107)

<a id="sym-1252504"></a>

## UE::Serialization::FEditorBulkData::LoadFromPackageTrailer

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 427 · prototype

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromPackageTrailer() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241108)

<a id="sym-1252505"></a>

## UE::Serialization::FEditorBulkData::LoadFromSidecarFile

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 428 · prototype

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromSidecarFile() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241110)

<a id="sym-1252506"></a>

## UE::Serialization::FEditorBulkData::LoadFromSidecarFileInternal

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 429 · prototype

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromSidecarFileInternal(ErrorVerbosity Verbosity) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241109)

<a id="sym-1252507"></a>

## UE::Serialization::FEditorBulkData::SerializeData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 431 · prototype

```
bool UE::Serialization::FEditorBulkData::SerializeData(FArchive & Ar,FCompressedBuffer & Payload,const EFlags PayloadFlags) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241111)

<a id="sym-1252508"></a>

## UE::Serialization::FEditorBulkData::PushData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 433 · prototype

```
void UE::Serialization::FEditorBulkData::PushData(const FPackagePath & InPackagePath)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241112)

<a id="sym-1252509"></a>

## UE::Serialization::FEditorBulkData::PullData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 434 · prototype

```
FCompressedBuffer UE::Serialization::FEditorBulkData::PullData() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241113)

<a id="sym-1252510"></a>

## UE::Serialization::FEditorBulkData::CanUnloadData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 436 · prototype

```
bool UE::Serialization::FEditorBulkData::CanUnloadData() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241115)

<a id="sym-1252511"></a>

## UE::Serialization::FEditorBulkData::CanLoadDataFromDisk

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 437 · prototype

```
bool UE::Serialization::FEditorBulkData::CanLoadDataFromDisk() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241116)

<a id="sym-1252512"></a>

## UE::Serialization::FEditorBulkData::UpdateKeyIfNeeded

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 439 · prototype

```
void UE::Serialization::FEditorBulkData::UpdateKeyIfNeeded()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241145)

<a id="sym-1252513"></a>

## UE::Serialization::FEditorBulkData::UpdateKeyIfNeeded

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 440 · prototype

```
void UE::Serialization::FEditorBulkData::UpdateKeyIfNeeded(FCompressedBuffer InPayload) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241146)

<a id="sym-1252514"></a>

## UE::Serialization::FEditorBulkData::RecompressForSerialization

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 442 · prototype

```
void UE::Serialization::FEditorBulkData::RecompressForSerialization(FCompressedBuffer & InOutPayload,EFlags PayloadFlags) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241147)

<a id="sym-1252515"></a>

## UE::Serialization::FEditorBulkData::BuildFlagsForSerialization

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 443 · prototype

```
EFlags UE::Serialization::FEditorBulkData::BuildFlagsForSerialization(FArchive & Ar,bool bKeepFileDataByReference) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241148)

<a id="sym-1252516"></a>

## UE::Serialization::FEditorBulkData::IsDataVirtualized

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 445 · function

```
bool UE::Serialization::FEditorBulkData::IsDataVirtualized() const
```

Возвращает результат IsDataVirtualized с аргументами Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает IsDataVirtualized(Flags)
```

<a id="sym-1252517"></a>

## UE::Serialization::FEditorBulkData::IsDataVirtualized

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 450 · function

```
bool UE::Serialization::FEditorBulkData::IsDataVirtualized(EFlags InFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InFlags, EFlags::IsVirtualized. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает EnumHasAnyFlags(InFlags, EFlags::IsVirtualized)
```

<a id="sym-1252518"></a>

## UE::Serialization::FEditorBulkData::HasPayloadSidecarFile

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 455 · function

```
bool UE::Serialization::FEditorBulkData::HasPayloadSidecarFile() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EFlags::HasPayloadSidecarFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает EnumHasAnyFlags(Flags, EFlags::HasPayloadSidecarFile)
```

<a id="sym-1252519"></a>

## UE::Serialization::FEditorBulkData::IsReferencingOldBulkData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 460 · function

```
bool UE::Serialization::FEditorBulkData::IsReferencingOldBulkData() const
```

Возвращает результат IsReferencingOldBulkData с аргументами Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает IsReferencingOldBulkData(Flags)
```

<a id="sym-1252520"></a>

## UE::Serialization::FEditorBulkData::IsReferencingOldBulkData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 464 · function

```
bool UE::Serialization::FEditorBulkData::IsReferencingOldBulkData(EFlags InFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InFlags, EFlags::ReferencesLegacyFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает EnumHasAnyFlags(InFlags, EFlags::ReferencesLegacyFile)
```

<a id="sym-1252521"></a>

## UE::Serialization::FEditorBulkData::IsReferencingWorkspaceDomain

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 469 · function

```
bool UE::Serialization::FEditorBulkData::IsReferencingWorkspaceDomain() const
```

Возвращает результат IsReferencingWorkspaceDomain с аргументами Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает IsReferencingWorkspaceDomain(Flags)
```

<a id="sym-1252522"></a>

## UE::Serialization::FEditorBulkData::IsReferencingWorkspaceDomain

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 473 · function

```
bool UE::Serialization::FEditorBulkData::IsReferencingWorkspaceDomain(EFlags InFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InFlags, EFlags::ReferencesWorkspaceDomain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает EnumHasAnyFlags(InFlags, EFlags::ReferencesWorkspaceDomain)
```

<a id="sym-1252523"></a>

## UE::Serialization::FEditorBulkData::IsReferencingByPackagePath

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 478 · function

```
bool UE::Serialization::FEditorBulkData::IsReferencingByPackagePath() const
```

Возвращает результат IsReferencingByPackagePath с аргументами Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает IsReferencingByPackagePath(Flags)
```

<a id="sym-1252524"></a>

## UE::Serialization::FEditorBulkData::IsReferencingByPackagePath

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 482 · function

```
bool UE::Serialization::FEditorBulkData::IsReferencingByPackagePath(EFlags InFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InFlags, EFlags::ReferencesLegacyFile | EFlags::ReferencesWorkspaceDomain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает EnumHasAnyFlags(InFlags, EFlags::ReferencesLegacyFile | EFlags::ReferencesWorkspaceDomain)
```

<a id="sym-1252525"></a>

## UE::Serialization::FEditorBulkData::IsStoredInPackageTrailer

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 487 · function

```
bool UE::Serialization::FEditorBulkData::IsStoredInPackageTrailer() const
```

Возвращает результат IsStoredInPackageTrailer с аргументами Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает IsStoredInPackageTrailer(Flags)
```

<a id="sym-1252526"></a>

## UE::Serialization::FEditorBulkData::IsStoredInPackageTrailer

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 491 · function

```
bool UE::Serialization::FEditorBulkData::IsStoredInPackageTrailer(EFlags InFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InFlags, EFlags::StoredInPackageTrailer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает EnumHasAnyFlags(InFlags, EFlags::StoredInPackageTrailer)
```

<a id="sym-1252527"></a>

## UE::Serialization::FEditorBulkData::HasAttachedArchive

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 500 · function

```
bool UE::Serialization::FEditorBulkData::HasAttachedArchive() const
```

Результат определяет оператор != для левого операнда AttachedAr и правого операнда nullptr.

AST · строки 500–503

```
502 Возвращает AttachedAr != nullptr
```

<a id="sym-1252528"></a>

## UE::Serialization::FEditorBulkData::Register

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 505 · prototype

```
void UE::Serialization::FEditorBulkData::Register(UObject * Owner,const TCHAR * LogCallerName,bool bAllowUpdateId)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241096)

<a id="sym-1252529"></a>

## UE::Serialization::FEditorBulkData::Unregister

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 507 · prototype

```
void UE::Serialization::FEditorBulkData::Unregister()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241098)

Комментарий исходника

```
Used when we need to clear the registration for our bulkdataId because its ownership is transferring elsewhere.
```

<a id="sym-1252530"></a>

## UE::Serialization::FEditorBulkData::OnExitMemory

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 512 · prototype

```
void UE::Serialization::FEditorBulkData::OnExitMemory()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241097)

Комментарий исходника

```
Used when we want to keep registration of our BulkDataId tied to our Payload location, but this BulkData is exiting memory
and the registry needs to know so it can drop its copy of the payload and allow us to reregister later if reloaded.
```

<a id="sym-1252531"></a>

## UE::Serialization::FEditorBulkData::UpdateRegistrationData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 514 · prototype

```
void UE::Serialization::FEditorBulkData::UpdateRegistrationData(UObject * Owner,const TCHAR * LogCallerName,bool bAllowUpdateId)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241099)

Комментарий исходника

```
Check whether we should be registered, and register/unregister/update as necessary to match.
```

<a id="sym-1252532"></a>

## UE::Serialization::FEditorBulkData::LogRegisterError

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 515 · prototype

```
void UE::Serialization::FEditorBulkData::LogRegisterError(UE::BulkDataRegistry::ERegisterResult Value,UObject * Owner,const FGuid & FailedBulkDataId,const TCHAR * CallerName,bool bHandledbyCreateUniqueGuid) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241100)

<a id="sym-1252533"></a>

## UE::Serialization::FEditorBulkData::TryPayloadValidationForSaving

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 524 · prototype

```
bool UE::Serialization::FEditorBulkData::TryPayloadValidationForSaving(const FCompressedBuffer & PayloadForSaving,FLinkerSave * LinkerSave) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241149)

Комментарий исходника

```
Checks to make sure that the payload we are saving is what we expect it to be. If not then we need to log an error to the
user, mark the archive as having an error and return.
This error is not reasonable to expect, if it occurs then it means something has gone very wrong, which is why there is
also an ensure to make sure that any instances of it occurring as properly recorded and can be investigated.
```

<a id="sym-1252534"></a>

## UE::Serialization::FEditorBulkData::GetCorruptedPayloadErrorMsgForSave

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 532 · prototype

```
FText UE::Serialization::FEditorBulkData::GetCorruptedPayloadErrorMsgForSave(FLinkerSave * Linker) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241150)

Комментарий исходника

```
Utility to return an apt error message if the payload is invalid when trying to save the bulkdata. It will try to provide the best info from the given options.

@param Linker	The FLinkerSave being used to save the bulkdata at the point of error. This can be nullptr if the bulkdata is not being saved to a package on disk.
@return			The formatted error message.
```

<a id="sym-1252535"></a>

## UE::Serialization::FEditorBulkData::ValidatePackageTrailerBuilder

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 546 · prototype

```
void UE::Serialization::FEditorBulkData::ValidatePackageTrailerBuilder(const FLinkerSave * LinkerSave,const FIoHash & Id,EFlags PayloadFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241151)

Комментарий исходника

```
A utility for validating that a package trailer builder was created correctly. If a problem is encountered we will assert
to prevent a corrupted package from being saved.
The main thing we check is that the payload was added to the correct list for the correct payload storage type based on
the flags we have for the payload.
Note that it is not expected that we will ever encounter these problems (so asserting is acceptable) and the checks could
be considered a little over cautious. We should consider just removing this check in 5.2 onwards.

@param LinkerSave	The linker containing the package trailer builder
@param Id			The hash of the payload we want to verify
@param PayloadFlags	The flags for the payload.
```

<a id="sym-1252536"></a>

## UE::Serialization::FEditorBulkData::ShouldUseLegacySerialization

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 549 · prototype

```
bool UE::Serialization::FEditorBulkData::ShouldUseLegacySerialization(const FLinkerSave * LinkerSave) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241152)

Комментарий исходника

```
Returns true if we should use legacy serialization instead of the FPackageTrailer system.
```

<a id="sym-1252537"></a>

## UE::Serialization::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 588 · prototype

```
UE::Serialization::ENUM_CLASS_FLAGS(FEditorBulkData::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1252538"></a>

## UE::Serialization::IoHashToGuid

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkData.h, строка 594 · prototype

```
FGuid UE::Serialization::IoHashToGuid(const FIoHash & Hash)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241071)

Комментарий исходника

```
Returns a FGuid representation of a FIoHash, to be used in existing code paths that require the id of 
an FEditorBulkData payload to be in FGuid form
```

<a id="sym-1252539"></a>

## UE::Serialization::Private::DataAccessWrapper::DataAccessWrapper

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 21 · function

```
UE::Serialization::Private::DataAccessWrapper::DataAccessWrapper(FEditorBulkData & InBulkData)
```

AST · строки 21–26

```
22 Инициализирует — : Payload(InBulkData.GetPayload().Get())
24 Пустое тело функции.
```

<a id="sym-1252540"></a>

## UE::Serialization::Private::DataAccessWrapper::~DataAccessWrapper

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 28 · prototype

```
UE::Serialization::Private::DataAccessWrapper::~DataAccessWrapper()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252541"></a>

## UE::Serialization::Private::DataAccessWrapper::IsValid

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 30 · function

```
bool UE::Serialization::Private::DataAccessWrapper::IsValid() const
```

AST · строки 30–33

```
32 Возвращает !Payload.IsNull()
```

<a id="sym-1252542"></a>

## UE::Serialization::Private::DataAccessWrapper::GetData

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 35 · function

```
void * UE::Serialization::Private::DataAccessWrapper::GetData() const
```

AST · строки 35–41

```
40 Возвращает const_cast<void*>(Payload.GetData())
```

<a id="sym-1252543"></a>

## UE::Serialization::Private::DataAccessWrapper::GetDataLength

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 43 · function

```
int64 UE::Serialization::Private::DataAccessWrapper::GetDataLength() const
```

Возвращает результат Payload.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Payload.GetSize()
```

<a id="sym-1252544"></a>

## UE::Serialization::FEditorBulkDataReader::FEditorBulkDataReader

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 57 · function

```
UE::Serialization::FEditorBulkDataReader::FEditorBulkDataReader(FEditorBulkData & InBulkData,bool bIsPersistent=false)
```

AST · строки 57–61

```
58 Инициализирует — : DataAccessWrapper(InBulkData) , FBufferReaderBase(GetData(), GetDataLength(), false, bIsPersistent)
60 Пустое тело функции.
```

<a id="sym-1252545"></a>

## UE::Serialization::FEditorBulkDataReader::~FEditorBulkDataReader

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 63 · prototype

```
UE::Serialization::FEditorBulkDataReader::~FEditorBulkDataReader()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252546"></a>

## UE::Serialization::FEditorBulkDataReader::IsValid

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 66 · function

```
bool UE::Serialization::FEditorBulkDataReader::IsValid() const
```

Возвращает результат Private::DataAccessWrapper::IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает Private::DataAccessWrapper::IsValid()
```

<a id="sym-1252547"></a>

## UE::Serialization::FEditorBulkDataReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 73 · function

```
FArchive & UE::Serialization::FEditorBulkDataReader::operator <<(class FName & Name)
```

Границы Ctags · строки 73–80

```
76 Объявляет — FString StringName;
77 Операция — *this << StringName
78 Записывает в Name значение FName(*StringName)
79 Возвращает *this
```

<a id="sym-1252548"></a>

## UE::Serialization::FEditorBulkDataReader::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataReader.h, строка 82 · function

```
FString UE::Serialization::FEditorBulkDataReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FEditorBulkDataReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает TEXT("FEditorBulkDataReader")
```

<a id="sym-1252549"></a>

## UE::Serialization::FEditorBulkDataWriter::FEditorBulkDataWriter

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 15 · function

```
UE::Serialization::FEditorBulkDataWriter::FEditorBulkDataWriter(FEditorBulkData & InBulkData,bool bIsPersistent=false)
```

AST · строки 15–46

```
16 Инициализирует — : BulkData(InBulkData)
18 Вызывает SetIsSaving(true)
19 Вызывает SetIsPersistent(bIsPersistent)
21 Объявляет — FSharedBuffer Payload = InBulkData.GetPayload().Get();
23 Если (Payload)
25   Объявляет — const int64 CurrentDataLength = Payload.GetSize();
29   Записывает в Buffer значение FMemory::Malloc(CurrentDataLength, DEFAULT_ALIGNMENT)
30   Вызывает FMemory::Memcpy(Buffer, Payload.GetData(), CurrentDataLength)
32   Записывает в BufferLength значение CurrentDataLength
35   Записывает в CurPos значение CurrentDataLength
36   Записывает в DataLength значение CurrentDataLength
38 Иначе
40   Записывает в Buffer значение nullptr
41   Записывает в BufferLength значение 0
43   Записывает в CurPos значение 0
44   Записывает в DataLength значение 0
```

<a id="sym-1252550"></a>

## UE::Serialization::FEditorBulkDataWriter::~FEditorBulkDataWriter

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 48 · function

```
UE::Serialization::FEditorBulkDataWriter::~FEditorBulkDataWriter()
```

AST · строки 48–53

```
51 Записывает в Buffer значение FMemory::Realloc(Buffer, DataLength, DEFAULT_ALIGNMENT)
52 Вызывает BulkData.UpdatePayload(FSharedBuffer::TakeOwnership(Buffer, DataLength, FMemory::Free))
```

<a id="sym-1252551"></a>

## UE::Serialization::FEditorBulkDataWriter::IsValid

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 56 · function

```
bool UE::Serialization::FEditorBulkDataWriter::IsValid() const
```

Результат определяет оператор != для левого операнда Buffer и правого операнда nullptr.

AST · строки 56–59

```
58 Возвращает Buffer != nullptr
```

<a id="sym-1252552"></a>

## UE::Serialization::FEditorBulkDataWriter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 61 · function

```
void UE::Serialization::FEditorBulkDataWriter::Serialize(void * Data,int64 Num)
```

AST · строки 61–79

```
64 Объявляет — const int64 NewPos = CurPos + Num;
65 Вызывает checkf(NewPos >= CurPos, TEXT("Serialization has somehow gone backwards"))
67 Если (NewPos > BufferLength)
70   Объявляет — const int64 NewLength = NewPos + 3 * NewPos / 8 + 16;
71   Записывает в Buffer значение FMemory::Realloc(Buffer, NewLength, DEFAULT_ALIGNMENT)
72   Записывает в BufferLength значение NewLength
75 Вызывает FMemory::Memcpy(static_cast<unsigned char*>(Buffer) + CurPos, Data, Num)
77 Обновляет CurPos операцией += с Num
78 Записывает в DataLength значение FMath::Max(DataLength, CurPos)
```

<a id="sym-1252553"></a>

## UE::Serialization::FEditorBulkDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 83 · function

```
FArchive & UE::Serialization::FEditorBulkDataWriter::operator <<(class FName & Name)
```

Границы Ctags · строки 83–89

```
86 Объявляет — FString StringName = Name.ToString();
87 Операция — *this << StringName
88 Возвращает *this
```

<a id="sym-1252554"></a>

## UE::Serialization::FEditorBulkDataWriter::Tell

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 91 · function

```
int64 UE::Serialization::FEditorBulkDataWriter::Tell()
```

AST · строки 91–91

```
91 Возвращает CurPos
```

<a id="sym-1252555"></a>

## UE::Serialization::FEditorBulkDataWriter::TotalSize

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 92 · function

```
int64 UE::Serialization::FEditorBulkDataWriter::TotalSize()
```

AST · строки 92–92

```
92 Возвращает DataLength
```

<a id="sym-1252556"></a>

## UE::Serialization::FEditorBulkDataWriter::Seek

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 94 · function

```
void UE::Serialization::FEditorBulkDataWriter::Seek(int64 InPos)
```

AST · строки 94–99

```
96 Вызывает check(InPos >= 0)
97 Вызывает check(InPos <= DataLength)
98 Записывает в CurPos значение InPos
```

<a id="sym-1252557"></a>

## UE::Serialization::FEditorBulkDataWriter::AtEnd

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 101 · function

```
bool UE::Serialization::FEditorBulkDataWriter::AtEnd()
```

Результат определяет оператор >= для левого операнда CurPos и правого операнда DataLength.

AST · строки 101–104

```
103 Возвращает CurPos >= DataLength
```

<a id="sym-1252558"></a>

## UE::Serialization::FEditorBulkDataWriter::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/EditorBulkDataWriter.h, строка 106 · function

```
FString UE::Serialization::FEditorBulkDataWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FEditorBulkDataWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает TEXT("FEditorBulkDataWriter")
```

<a id="sym-1252559"></a>

## TFindObjectReferencers::TFindObjectReferencers

Source/Runtime/CoreUObject/Public/Serialization/FindObjectReferencers.h, строка 31 · function

```
TFindObjectReferencers::TFindObjectReferencers(TArray<T * > TargetObjects,UPackage * PackageToCheck=NULL,bool bIgnoreTemplates=true,bool bFindAlsoWeakReferences=false)
```

AST · строки 31–62

```
32 Инициализирует — : TMultiMap< T*, UObject* >()
34 Объявляет — TArray<UObject*> ReferencedObjects;
35 Объявляет — TMap<UObject*, int32> ReferenceCounts;
37 Объявляет — FFindReferencersArchive FindReferencerAr(nullptr, (TArray<UObject*>&)TargetObjects, bFindAlsoWeakReferences);
40 Цикл — for (FThreadSafeObjectIterator It; It; ++It)
42   Объявляет — UObject* PotentialReferencer = *It;
43   Если ( !TargetObjects.Contains(PotentialReferencer) && (PackageToCheck == NULL || PotentialReferencer->IsIn(PackageToCheck)) && (!bIgnoreTemplates || !PotentialReferencer->IsTemplate()) )
47     Вызывает FindReferencerAr.ResetPotentialReferencer(PotentialReferencer)
49     Вызывает ReferenceCounts.Reset()
50     Если ( FindReferencerAr.GetReferenceCounts(ReferenceCounts) > 0 )
53       Вызывает ReferencedObjects.Reset()
54       Вызывает ReferenceCounts.GenerateKeyArray(ReferencedObjects)
55       Цикл — for ( int32 RefIndex = 0; RefIndex < ReferencedObjects.Num(); RefIndex++ )
57         Вызывает this->Add(static_cast<T*>(ReferencedObjects[RefIndex]), PotentialReferencer)
```

<a id="sym-1252560"></a>

## FFindReferencersArchive::FFindReferencersArchive

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 36 · prototype

```
FFindReferencersArchive::FFindReferencersArchive(class UObject * PotentialReferencer,TArrayView<class UObject * > InTargetObjects,bool bFindAlsoWeakReferences=false)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241153)

Комментарий исходника

```
Constructor

@param	PotentialReferencer		the object to serialize which may contain references to our target objects
@param	InTargetObjects			array of objects to search for references to
@param	bFindAlsoWeakReferences should we also look into weak references?
```

<a id="sym-1252561"></a>

## FFindReferencersArchive::GetReferenceCount

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 48 · prototype

```
int32 FFindReferencersArchive::GetReferenceCount(class UObject * TargetObject,TArray<class FProperty * > * out_ReferencingProperties=NULL) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241160)

Комментарий исходника

```
Retrieves the number of references from PotentialReferencer to the object specified.

@param	TargetObject	the object to might be referenced
@param	out_ReferencingProperties
						receives the list of properties which were holding references to TargetObject

@return	the number of references to TargetObject which were encountered when PotentialReferencer
		was serialized.
```

<a id="sym-1252562"></a>

## FFindReferencersArchive::GetReferenceCounts

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 57 · prototype

```
int32 FFindReferencersArchive::GetReferenceCounts(TMap<class UObject *,int32> & out_ReferenceCounts) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241161)

Комментарий исходника

```
Retrieves the number of references from PotentialReferencer list of TargetObjects

@param	out_ReferenceCounts		receives the number of references to each of the TargetObjects

@return	the number of objects which were referenced by PotentialReferencer.
```

<a id="sym-1252563"></a>

## FFindReferencersArchive::AppendReferenceCounts

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 60 · prototype

```
int32 FFindReferencersArchive::AppendReferenceCounts(TMap<class UObject *,int32> & out_ReferenceCounts) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241162)

Комментарий исходника

```
GetReferenceCounts without empyting out map
```

<a id="sym-1252564"></a>

## FFindReferencersArchive::GetReferenceCounts

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 70 · prototype

```
int32 FFindReferencersArchive::GetReferenceCounts(TMap<class UObject *,int32> & out_ReferenceCounts,TMultiMap<class UObject *,class FProperty * > & out_ReferencingProperties) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241163)

Комментарий исходника

```
Retrieves the number of references from PotentialReferencer list of TargetObjects

@param	out_ReferenceCounts			receives the number of references to each of the TargetObjects
@param	out_ReferencingProperties	receives the map of properties holding references to each referenced object.

@return	the number of objects which were referenced by PotentialReferencer.
```

<a id="sym-1252565"></a>

## FFindReferencersArchive::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 78 · function

```
FString FFindReferencersArchive::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FFindReferencersArchive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает TEXT("FFindReferencersArchive")
```

<a id="sym-1252566"></a>

## FFindReferencersArchive::ResetPotentialReferencer

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 84 · prototype

```
void FFindReferencersArchive::ResetPotentialReferencer(UObject * InPotentialReferencer)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241154)

Комментарий исходника

```
Resets the reference counts.  Keeps the same target objects but sets up everything to test a new potential referencer.
@param	PotentialReferencer		the object to serialize which may contain references to our target objects
```

<a id="sym-1252567"></a>

## FFindReferencersArchive::FTargetObjectContainer::Reserve

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 97 · function

```
void FFindReferencersArchive::FTargetObjectContainer::Reserve(int32 Num)
```

AST · строки 97–102

```
99 Вызывает CheckUnfrozen()
101 Вызывает TargetObjects.Reserve(Num)
```

<a id="sym-1252568"></a>

## FFindReferencersArchive::FTargetObjectContainer::AddObject

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 104 · function

```
void FFindReferencersArchive::FTargetObjectContainer::AddObject(UObject * Object)
```

AST · строки 104–109

```
106 Вызывает CheckUnfrozen()
108 Вызывает TargetObjects.Add(Object)
```

<a id="sym-1252569"></a>

## FFindReferencersArchive::FTargetObjectContainer::Freeze

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 111 · function

```
void FFindReferencersArchive::FTargetObjectContainer::Freeze()
```

AST · строки 111–118

```
113 Вызывает CheckUnfrozen()
115 Записывает в bFrozen значение true
116 Вызывает Algo::Sort(TargetObjects)
117 Вызывает ResetRefCounts()
```

<a id="sym-1252570"></a>

## FFindReferencersArchive::FTargetObjectContainer::GetRefCountPtr

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 123 · function

```
int32 * FFindReferencersArchive::FTargetObjectContainer::GetRefCountPtr(UObject * Object)
```

AST · строки 123–139

```
125 Вызывает CheckFrozen()
127 Объявляет — int32 ExistingIndex = Algo::BinarySearch(TargetObjects, Object);
128 Если (ExistingIndex == INDEX_NONE)
130   Возвращает nullptr
133 Если (ExistingIndex >= RefCounts.Num())
135   Вызывает RefCounts.SetNumZeroed(ExistingIndex+1, EAllowShrinking::No)
138 Возвращает &RefCounts[ExistingIndex]
```

<a id="sym-1252571"></a>

## FFindReferencersArchive::FTargetObjectContainer::TryGetRefCountPtr

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 142 · function

```
const int32 * FFindReferencersArchive::FTargetObjectContainer::TryGetRefCountPtr(UObject * Object) const
```

AST · строки 142–153

```
144 Вызывает CheckFrozen()
146 Объявляет — int32 ExistingIndex = Algo::BinarySearch(TargetObjects, Object);
147 Если (ExistingIndex == INDEX_NONE)
149   Возвращает nullptr
152 Возвращает (ExistingIndex < RefCounts.Num()) ? &RefCounts[ExistingIndex] : nullptr
```

<a id="sym-1252572"></a>

## FFindReferencersArchive::FTargetObjectContainer::ResetRefCounts

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 155 · function

```
void FFindReferencersArchive::FTargetObjectContainer::ResetRefCounts()
```

AST · строки 155–158

```
157 Вызывает RefCounts.Empty(TargetObjects.Num())
```

<a id="sym-1252573"></a>

## FFindReferencersArchive::FTargetObjectContainer::RefCountNum

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 160 · function

```
int32 FFindReferencersArchive::FTargetObjectContainer::RefCountNum() const
```

Возвращает результат RefCounts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает RefCounts.Num()
```

<a id="sym-1252574"></a>

## FFindReferencersArchive::FTargetObjectContainer::GetObject

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 165 · function

```
UObject * FFindReferencersArchive::FTargetObjectContainer::GetObject(int32 Index) const
```

Возвращает результат индексирования TargetObjects значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа TargetObjects.

AST · строки 165–168

```
167 Возвращает TargetObjects[Index]
```

<a id="sym-1252575"></a>

## FFindReferencersArchive::FTargetObjectContainer::GetRefCount

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 171 · function

```
int32 FFindReferencersArchive::FTargetObjectContainer::GetRefCount(int32 Index) const
```

Возвращает результат индексирования RefCounts значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа RefCounts.

AST · строки 171–174

```
173 Возвращает RefCounts[Index]
```

<a id="sym-1252576"></a>

## FFindReferencersArchive::FTargetObjectContainer::CheckFrozen

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 177 · function

```
UE_FORCEINLINE_HINT void FFindReferencersArchive::FTargetObjectContainer::CheckFrozen() const
```

AST · строки 177–180

```
179 Вызывает checkf(bFrozen, TEXT("Container has not been frozen and cannot be searched yet"))
```

<a id="sym-1252577"></a>

## FFindReferencersArchive::FTargetObjectContainer::CheckUnfrozen

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 182 · function

```
UE_FORCEINLINE_HINT void FFindReferencersArchive::FTargetObjectContainer::CheckUnfrozen() const
```

AST · строки 182–185

```
184 Вызывает checkf(!bFrozen, TEXT("Container has been frozen and cannot be modified anymore"))
```

<a id="sym-1252578"></a>

## FFindReferencersArchive::operator <<

Source/Runtime/CoreUObject/Public/Serialization/FindReferencersArchive.h, строка 205 · prototype

```
FArchive & FFindReferencersArchive::operator <<(class UObject * & Obj)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241164)

Комментарий исходника

```
Serializer - if Obj is one of the objects we're looking for, increments the reference count for that object
```

<a id="sym-1252579"></a>

## FJsonArchiveInputFormatter::FJsonArchiveInputFormatter

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 37 · prototype

```
FJsonArchiveInputFormatter::FJsonArchiveInputFormatter(FJsonArchiveInputFormatter &&)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252580"></a>

## FJsonArchiveInputFormatter::FJsonArchiveInputFormatter

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 38 · prototype

```
FJsonArchiveInputFormatter::FJsonArchiveInputFormatter(const FJsonArchiveInputFormatter &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252581"></a>

## FJsonArchiveInputFormatter::operator =

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 39 · prototype

```
FJsonArchiveInputFormatter & FJsonArchiveInputFormatter::operator =(FJsonArchiveInputFormatter &&)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1252582"></a>

## FJsonArchiveInputFormatter::operator =

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 40 · prototype

```
FJsonArchiveInputFormatter & FJsonArchiveInputFormatter::operator =(const FJsonArchiveInputFormatter &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1252583"></a>

## FJsonArchiveInputFormatter::FJsonArchiveInputFormatter

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 42 · prototype

```
FJsonArchiveInputFormatter::FJsonArchiveInputFormatter(FArchive & InInner,TFunction<UObject * (const FPackageIndex)> InResolveObject=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241165)

<a id="sym-1252584"></a>

## FJsonArchiveInputFormatter::~FJsonArchiveInputFormatter

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 43 · prototype

```
FJsonArchiveInputFormatter::~FJsonArchiveInputFormatter()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241167)

<a id="sym-1252585"></a>

## FJsonArchiveInputFormatter::GetUnderlyingArchive

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 45 · prototype

```
FArchive & FJsonArchiveInputFormatter::GetUnderlyingArchive()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241168)

<a id="sym-1252586"></a>

## FJsonArchiveInputFormatter::CreateSubtreeReader

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 46 · prototype

```
FStructuredArchiveFormatter * FJsonArchiveInputFormatter::CreateSubtreeReader()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241169)

<a id="sym-1252587"></a>

## FJsonArchiveInputFormatter::HasDocumentTree

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 48 · prototype

```
bool FJsonArchiveInputFormatter::HasDocumentTree() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241170)

<a id="sym-1252588"></a>

## FJsonArchiveInputFormatter::EnterRecord

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 50 · prototype

```
void FJsonArchiveInputFormatter::EnterRecord()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241171)

<a id="sym-1252589"></a>

## FJsonArchiveInputFormatter::LeaveRecord

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 51 · prototype

```
void FJsonArchiveInputFormatter::LeaveRecord()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241172)

<a id="sym-1252590"></a>

## FJsonArchiveInputFormatter::EnterField

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 52 · prototype

```
void FJsonArchiveInputFormatter::EnterField(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241173)

<a id="sym-1252591"></a>

## FJsonArchiveInputFormatter::LeaveField

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 53 · prototype

```
void FJsonArchiveInputFormatter::LeaveField()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241174)

<a id="sym-1252592"></a>

## FJsonArchiveInputFormatter::TryEnterField

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 54 · prototype

```
bool FJsonArchiveInputFormatter::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241175)

<a id="sym-1252593"></a>

## FJsonArchiveInputFormatter::EnterArray

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 56 · prototype

```
void FJsonArchiveInputFormatter::EnterArray(int32 & NumElements)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241176)

<a id="sym-1252594"></a>

## FJsonArchiveInputFormatter::LeaveArray

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 57 · prototype

```
void FJsonArchiveInputFormatter::LeaveArray()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241177)

<a id="sym-1252595"></a>

## FJsonArchiveInputFormatter::EnterArrayElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 58 · prototype

```
void FJsonArchiveInputFormatter::EnterArrayElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241178)

<a id="sym-1252596"></a>

## FJsonArchiveInputFormatter::LeaveArrayElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 59 · prototype

```
void FJsonArchiveInputFormatter::LeaveArrayElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241179)

<a id="sym-1252597"></a>

## FJsonArchiveInputFormatter::EnterStream

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 61 · prototype

```
void FJsonArchiveInputFormatter::EnterStream()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241180)

<a id="sym-1252598"></a>

## FJsonArchiveInputFormatter::LeaveStream

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 62 · prototype

```
void FJsonArchiveInputFormatter::LeaveStream()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241181)

<a id="sym-1252599"></a>

## FJsonArchiveInputFormatter::EnterStreamElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 63 · prototype

```
void FJsonArchiveInputFormatter::EnterStreamElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241182)

<a id="sym-1252600"></a>

## FJsonArchiveInputFormatter::LeaveStreamElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 64 · prototype

```
void FJsonArchiveInputFormatter::LeaveStreamElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241183)

<a id="sym-1252601"></a>

## FJsonArchiveInputFormatter::EnterMap

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 66 · prototype

```
void FJsonArchiveInputFormatter::EnterMap(int32 & NumElements)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241184)

<a id="sym-1252602"></a>

## FJsonArchiveInputFormatter::LeaveMap

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 67 · prototype

```
void FJsonArchiveInputFormatter::LeaveMap()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241185)

<a id="sym-1252603"></a>

## FJsonArchiveInputFormatter::EnterMapElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 68 · prototype

```
void FJsonArchiveInputFormatter::EnterMapElement(FString & Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241186)

<a id="sym-1252604"></a>

## FJsonArchiveInputFormatter::LeaveMapElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 69 · prototype

```
void FJsonArchiveInputFormatter::LeaveMapElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241187)

<a id="sym-1252605"></a>

## FJsonArchiveInputFormatter::EnterAttributedValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 71 · prototype

```
void FJsonArchiveInputFormatter::EnterAttributedValue()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241188)

<a id="sym-1252606"></a>

## FJsonArchiveInputFormatter::EnterAttribute

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 72 · prototype

```
void FJsonArchiveInputFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241189)

<a id="sym-1252607"></a>

## FJsonArchiveInputFormatter::EnterAttributedValueValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 73 · prototype

```
void FJsonArchiveInputFormatter::EnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241190)

<a id="sym-1252608"></a>

## FJsonArchiveInputFormatter::LeaveAttribute

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 74 · prototype

```
void FJsonArchiveInputFormatter::LeaveAttribute()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241192)

<a id="sym-1252609"></a>

## FJsonArchiveInputFormatter::LeaveAttributedValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 75 · prototype

```
void FJsonArchiveInputFormatter::LeaveAttributedValue()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241193)

<a id="sym-1252610"></a>

## FJsonArchiveInputFormatter::TryEnterAttribute

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 76 · prototype

```
bool FJsonArchiveInputFormatter::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSavin)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241194)

<a id="sym-1252611"></a>

## FJsonArchiveInputFormatter::TryEnterAttributedValueValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 77 · prototype

```
bool FJsonArchiveInputFormatter::TryEnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241191)

<a id="sym-1252612"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 79 · prototype

```
void FJsonArchiveInputFormatter::Serialize(uint8 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241195)

<a id="sym-1252613"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 80 · prototype

```
void FJsonArchiveInputFormatter::Serialize(uint16 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241196)

<a id="sym-1252614"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 81 · prototype

```
void FJsonArchiveInputFormatter::Serialize(uint32 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241197)

<a id="sym-1252615"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 82 · prototype

```
void FJsonArchiveInputFormatter::Serialize(uint64 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241198)

<a id="sym-1252616"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 83 · prototype

```
void FJsonArchiveInputFormatter::Serialize(int8 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241199)

<a id="sym-1252617"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 84 · prototype

```
void FJsonArchiveInputFormatter::Serialize(int16 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241200)

<a id="sym-1252618"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 85 · prototype

```
void FJsonArchiveInputFormatter::Serialize(int32 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241201)

<a id="sym-1252619"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 86 · prototype

```
void FJsonArchiveInputFormatter::Serialize(int64 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241202)

<a id="sym-1252620"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 87 · prototype

```
void FJsonArchiveInputFormatter::Serialize(float & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241204)

<a id="sym-1252621"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 88 · prototype

```
void FJsonArchiveInputFormatter::Serialize(double & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241205)

<a id="sym-1252622"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 89 · prototype

```
void FJsonArchiveInputFormatter::Serialize(bool & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241206)

<a id="sym-1252623"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 90 · prototype

```
void FJsonArchiveInputFormatter::Serialize(UTF32CHAR & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241207)

<a id="sym-1252624"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 91 · prototype

```
void FJsonArchiveInputFormatter::Serialize(FString & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241208)

<a id="sym-1252625"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 92 · prototype

```
void FJsonArchiveInputFormatter::Serialize(FName & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241209)

<a id="sym-1252626"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 93 · prototype

```
void FJsonArchiveInputFormatter::Serialize(UObject * & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241210)

<a id="sym-1252627"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 95 · prototype

```
void FJsonArchiveInputFormatter::Serialize(Verse::VCell * & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241211)

<a id="sym-1252628"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 97 · prototype

```
void FJsonArchiveInputFormatter::Serialize(FText & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241212)

<a id="sym-1252629"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 98 · prototype

```
void FJsonArchiveInputFormatter::Serialize(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241213)

<a id="sym-1252630"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 99 · prototype

```
void FJsonArchiveInputFormatter::Serialize(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241214)

<a id="sym-1252631"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 100 · prototype

```
void FJsonArchiveInputFormatter::Serialize(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241215)

<a id="sym-1252632"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 101 · prototype

```
void FJsonArchiveInputFormatter::Serialize(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241216)

<a id="sym-1252633"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 102 · prototype

```
void FJsonArchiveInputFormatter::Serialize(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241217)

<a id="sym-1252634"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 103 · prototype

```
void FJsonArchiveInputFormatter::Serialize(TArray<uint8> & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241218)

<a id="sym-1252635"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 104 · prototype

```
void FJsonArchiveInputFormatter::Serialize(void * Data,uint64 DataSize)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241219)

<a id="sym-1252636"></a>

## FJsonArchiveInputFormatter::SetResolveCell

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 107 · prototype

```
void FJsonArchiveInputFormatter::SetResolveCell(TFunction<Verse::VCell * (const FPackageIndex)> && InResolveCell)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241223)

<a id="sym-1252637"></a>

## FJsonArchiveInputFormatter::FJsonArchiveInputFormatter

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 114 · prototype

```
FJsonArchiveInputFormatter::FJsonArchiveInputFormatter(FArchive & InInner,TFunction<UObject * (const FPackageIndex)> && InResolveObject,TSharedPtr<FJsonValue> && RootObject)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241166)

Комментарий исходника

```
Used for the subtree parser
```

<a id="sym-1252638"></a>

## FJsonArchiveInputFormatter::FObjectRecord::FObjectRecord

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 118 · function

```
FJsonArchiveInputFormatter::FObjectRecord::FObjectRecord(TSharedPtr<FJsonObject> InJsonObject,int64 InValueCount)
```

AST · строки 118–123

```
119 Инициализирует — : JsonObject(InJsonObject) , ValueCountOnCreation(InValueCount)
121 Пустое тело функции.
```

<a id="sym-1252639"></a>

## FJsonArchiveInputFormatter::EscapeFieldName

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 138 · prototype

```
FString FJsonArchiveInputFormatter::EscapeFieldName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241220)

<a id="sym-1252640"></a>

## FJsonArchiveInputFormatter::UnescapeFieldName

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 139 · prototype

```
FString FJsonArchiveInputFormatter::UnescapeFieldName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241221)

<a id="sym-1252641"></a>

## FJsonArchiveInputFormatter::GetValueType

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveInputFormatter.h, строка 141 · prototype

```
EArchiveValueType FJsonArchiveInputFormatter::GetValueType(const FJsonValue & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241222)

<a id="sym-1252642"></a>

## FJsonArchiveOutputFormatter::FJsonArchiveOutputFormatter

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 31 · prototype

```
FJsonArchiveOutputFormatter::FJsonArchiveOutputFormatter(FJsonArchiveOutputFormatter &&)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252643"></a>

## FJsonArchiveOutputFormatter::FJsonArchiveOutputFormatter

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 32 · prototype

```
FJsonArchiveOutputFormatter::FJsonArchiveOutputFormatter(const FJsonArchiveOutputFormatter &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252644"></a>

## FJsonArchiveOutputFormatter::operator =

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 33 · prototype

```
FJsonArchiveOutputFormatter & FJsonArchiveOutputFormatter::operator =(FJsonArchiveOutputFormatter &&)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1252645"></a>

## FJsonArchiveOutputFormatter::operator =

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 34 · prototype

```
FJsonArchiveOutputFormatter & FJsonArchiveOutputFormatter::operator =(const FJsonArchiveOutputFormatter &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1252646"></a>

## FJsonArchiveOutputFormatter::FJsonArchiveOutputFormatter

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 36 · prototype

```
FJsonArchiveOutputFormatter::FJsonArchiveOutputFormatter(FArchive & InInner)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241224)

<a id="sym-1252647"></a>

## FJsonArchiveOutputFormatter::~FJsonArchiveOutputFormatter

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 37 · prototype

```
FJsonArchiveOutputFormatter::~FJsonArchiveOutputFormatter()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241225)

<a id="sym-1252648"></a>

## FJsonArchiveOutputFormatter::GetUnderlyingArchive

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 39 · prototype

```
FArchive & FJsonArchiveOutputFormatter::GetUnderlyingArchive()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241226)

<a id="sym-1252649"></a>

## FJsonArchiveOutputFormatter::HasDocumentTree

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 41 · prototype

```
bool FJsonArchiveOutputFormatter::HasDocumentTree() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241227)

<a id="sym-1252650"></a>

## FJsonArchiveOutputFormatter::EnterRecord

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 43 · prototype

```
void FJsonArchiveOutputFormatter::EnterRecord()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241228)

<a id="sym-1252651"></a>

## FJsonArchiveOutputFormatter::LeaveRecord

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 44 · prototype

```
void FJsonArchiveOutputFormatter::LeaveRecord()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241229)

<a id="sym-1252652"></a>

## FJsonArchiveOutputFormatter::EnterField

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 45 · prototype

```
void FJsonArchiveOutputFormatter::EnterField(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241230)

<a id="sym-1252653"></a>

## FJsonArchiveOutputFormatter::LeaveField

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 46 · prototype

```
void FJsonArchiveOutputFormatter::LeaveField()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241231)

<a id="sym-1252654"></a>

## FJsonArchiveOutputFormatter::TryEnterField

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 47 · prototype

```
bool FJsonArchiveOutputFormatter::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241232)

<a id="sym-1252655"></a>

## FJsonArchiveOutputFormatter::EnterArray

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 49 · prototype

```
void FJsonArchiveOutputFormatter::EnterArray(int32 & NumElements)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241233)

<a id="sym-1252656"></a>

## FJsonArchiveOutputFormatter::LeaveArray

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 50 · prototype

```
void FJsonArchiveOutputFormatter::LeaveArray()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241234)

<a id="sym-1252657"></a>

## FJsonArchiveOutputFormatter::EnterArrayElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 51 · prototype

```
void FJsonArchiveOutputFormatter::EnterArrayElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241235)

<a id="sym-1252658"></a>

## FJsonArchiveOutputFormatter::LeaveArrayElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 52 · prototype

```
void FJsonArchiveOutputFormatter::LeaveArrayElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241236)

<a id="sym-1252659"></a>

## FJsonArchiveOutputFormatter::EnterStream

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 54 · prototype

```
void FJsonArchiveOutputFormatter::EnterStream()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241237)

<a id="sym-1252660"></a>

## FJsonArchiveOutputFormatter::LeaveStream

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 55 · prototype

```
void FJsonArchiveOutputFormatter::LeaveStream()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241238)

<a id="sym-1252661"></a>

## FJsonArchiveOutputFormatter::EnterStreamElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 56 · prototype

```
void FJsonArchiveOutputFormatter::EnterStreamElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241239)

<a id="sym-1252662"></a>

## FJsonArchiveOutputFormatter::LeaveStreamElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 57 · prototype

```
void FJsonArchiveOutputFormatter::LeaveStreamElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241240)

<a id="sym-1252663"></a>

## FJsonArchiveOutputFormatter::EnterMap

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 59 · prototype

```
void FJsonArchiveOutputFormatter::EnterMap(int32 & NumElements)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241241)

<a id="sym-1252664"></a>

## FJsonArchiveOutputFormatter::LeaveMap

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 60 · prototype

```
void FJsonArchiveOutputFormatter::LeaveMap()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241242)

<a id="sym-1252665"></a>

## FJsonArchiveOutputFormatter::EnterMapElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 61 · prototype

```
void FJsonArchiveOutputFormatter::EnterMapElement(FString & Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241243)

<a id="sym-1252666"></a>

## FJsonArchiveOutputFormatter::LeaveMapElement

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 62 · prototype

```
void FJsonArchiveOutputFormatter::LeaveMapElement()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241244)

<a id="sym-1252667"></a>

## FJsonArchiveOutputFormatter::EnterAttributedValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 64 · prototype

```
void FJsonArchiveOutputFormatter::EnterAttributedValue()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241245)

<a id="sym-1252668"></a>

## FJsonArchiveOutputFormatter::EnterAttribute

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 65 · prototype

```
void FJsonArchiveOutputFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241246)

<a id="sym-1252669"></a>

## FJsonArchiveOutputFormatter::EnterAttributedValueValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 66 · prototype

```
void FJsonArchiveOutputFormatter::EnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241249)

<a id="sym-1252670"></a>

## FJsonArchiveOutputFormatter::LeaveAttribute

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 67 · prototype

```
void FJsonArchiveOutputFormatter::LeaveAttribute()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241247)

<a id="sym-1252671"></a>

## FJsonArchiveOutputFormatter::LeaveAttributedValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 68 · prototype

```
void FJsonArchiveOutputFormatter::LeaveAttributedValue()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241248)

<a id="sym-1252672"></a>

## FJsonArchiveOutputFormatter::TryEnterAttribute

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 69 · prototype

```
bool FJsonArchiveOutputFormatter::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241251)

<a id="sym-1252673"></a>

## FJsonArchiveOutputFormatter::TryEnterAttributedValueValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 71 · prototype

```
bool FJsonArchiveOutputFormatter::TryEnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241250)

<a id="sym-1252674"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 73 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(uint8 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241252)

<a id="sym-1252675"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 74 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(uint16 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241253)

<a id="sym-1252676"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 75 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(uint32 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241254)

<a id="sym-1252677"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 76 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(uint64 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241255)

<a id="sym-1252678"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 77 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(int8 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241256)

<a id="sym-1252679"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 78 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(int16 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241257)

<a id="sym-1252680"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 79 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(int32 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241258)

<a id="sym-1252681"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 80 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(int64 & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241259)

<a id="sym-1252682"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 81 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(float & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241260)

<a id="sym-1252683"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 82 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(double & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241261)

<a id="sym-1252684"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 83 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(bool & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241262)

<a id="sym-1252685"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 84 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(UTF32CHAR & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241263)

<a id="sym-1252686"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 85 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(FString & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241264)

<a id="sym-1252687"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 86 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(FName & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241265)

<a id="sym-1252688"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 87 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(UObject * & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241266)

<a id="sym-1252689"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 89 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(Verse::VCell * & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241267)

<a id="sym-1252690"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 91 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(FText & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241268)

<a id="sym-1252691"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 92 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241269)

<a id="sym-1252692"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 93 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241270)

<a id="sym-1252693"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 94 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241271)

<a id="sym-1252694"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 95 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241272)

<a id="sym-1252695"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 96 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241273)

<a id="sym-1252696"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 97 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(TArray<uint8> & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241274)

<a id="sym-1252697"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 98 · prototype

```
void FJsonArchiveOutputFormatter::Serialize(void * Data,uint64 DataSize)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241275)

<a id="sym-1252698"></a>

## FJsonArchiveOutputFormatter::SetObjectIndicesMap

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 100 · function

```
void FJsonArchiveOutputFormatter::SetObjectIndicesMap(const TMap<TObjectPtr<UObject>,FPackageIndex> * InObjectIndicesMap)
```

Выполняет присваивание ObjectIndicesMap из InObjectIndicesMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в ObjectIndicesMap значение InObjectIndicesMap
```

<a id="sym-1252699"></a>

## FJsonArchiveOutputFormatter::SetCellIndicesMap

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 105 · function

```
void FJsonArchiveOutputFormatter::SetCellIndicesMap(const TMap<Verse::VCell *,FPackageIndex> * InCellIndicesMap)
```

Выполняет присваивание CellIndicesMap из InCellIndicesMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в CellIndicesMap значение InCellIndicesMap
```

<a id="sym-1252700"></a>

## FJsonArchiveOutputFormatter::Write

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 126 · prototype

```
void FJsonArchiveOutputFormatter::Write(ANSICHAR Character)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241276)

<a id="sym-1252701"></a>

## FJsonArchiveOutputFormatter::Write

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 128 · prototype

```
void FJsonArchiveOutputFormatter::Write(const ANSICHAR * Text)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241277)

<a id="sym-1252702"></a>

## FJsonArchiveOutputFormatter::Write

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 129 · prototype

```
void FJsonArchiveOutputFormatter::Write(const FString & Text)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241278)

<a id="sym-1252703"></a>

## FJsonArchiveOutputFormatter::WriteFieldName

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 131 · prototype

```
void FJsonArchiveOutputFormatter::WriteFieldName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241279)

<a id="sym-1252704"></a>

## FJsonArchiveOutputFormatter::WriteValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 132 · prototype

```
void FJsonArchiveOutputFormatter::WriteValue(const FString & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241280)

<a id="sym-1252705"></a>

## FJsonArchiveOutputFormatter::WriteOptionalComma

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 134 · prototype

```
void FJsonArchiveOutputFormatter::WriteOptionalComma()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241281)

<a id="sym-1252706"></a>

## FJsonArchiveOutputFormatter::WriteOptionalNewline

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 135 · prototype

```
void FJsonArchiveOutputFormatter::WriteOptionalNewline()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241282)

<a id="sym-1252707"></a>

## FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockOpening

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 136 · prototype

```
void FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockOpening()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241283)

<a id="sym-1252708"></a>

## FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockValue

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 137 · prototype

```
void FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockValue()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241284)

<a id="sym-1252709"></a>

## FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockClosing

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 138 · prototype

```
void FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockClosing()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241285)

<a id="sym-1252710"></a>

## FJsonArchiveOutputFormatter::SerializeStringInternal

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 140 · prototype

```
void FJsonArchiveOutputFormatter::SerializeStringInternal(const FString & String)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241286)

<a id="sym-1252711"></a>

## FJsonArchiveOutputFormatter::IsObjectAllowed

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 142 · prototype

```
bool FJsonArchiveOutputFormatter::IsObjectAllowed(UObject * InObject) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241287)

<a id="sym-1252712"></a>

## FJsonArchiveOutputFormatter::IsCellAllowed

Source/Runtime/CoreUObject/Public/Serialization/Formatters/JsonArchiveOutputFormatter.h, строка 144 · prototype

```
bool FJsonArchiveOutputFormatter::IsCellAllowed(Verse::VCell * InCell) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241288)

<a id="sym-1252713"></a>

## UE::Serialization::Private::FImportTypeHierarchy::GetSuperTypes

Source/Runtime/CoreUObject/Public/Serialization/ImportTypeHierarchy.h, строка 44 · function

```
UE_INTERNAL const TArray<FTypeResource> & UE::Serialization::Private::FImportTypeHierarchy::GetSuperTypes() const
```

Границы Ctags · строки 44–44

```
44 Возвращает SuperTypes
```

<a id="sym-1252714"></a>

## UE::Serialization::Private::FImportTypeHierarchy::AddSuperType

Source/Runtime/CoreUObject/Public/Serialization/ImportTypeHierarchy.h, строка 45 · function

```
UE_INTERNAL void UE::Serialization::Private::FImportTypeHierarchy::AddSuperType(const FTypeResource & SuperType)
```

Передаёт управление SuperTypes.Add с аргументами SuperType. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает SuperTypes.Add(SuperType)
```

<a id="sym-1252715"></a>

## UE::Serialization::Private::FImportTypeHierarchy::AddSuperType

Source/Runtime/CoreUObject/Public/Serialization/ImportTypeHierarchy.h, строка 46 · function

```
UE_INTERNAL void UE::Serialization::Private::FImportTypeHierarchy::AddSuperType(FTypeResource && SuperType)
```

Передаёт управление SuperTypes.Add с аргументами SuperType. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает SuperTypes.Add(SuperType)
```

<a id="sym-1252716"></a>

## FObjectAndNameAsStringProxyArchive::FObjectAndNameAsStringProxyArchive

Source/Runtime/CoreUObject/Public/Serialization/ObjectAndNameAsStringProxyArchive.h, строка 29 · prototype

```
FObjectAndNameAsStringProxyArchive::FObjectAndNameAsStringProxyArchive(FArchive & InInnerArchive,bool bInLoadIfFindFails)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239818)

Комментарий исходника

```
Creates and initializes a new instance.

@param InInnerArchive - The inner archive to proxy.
@param bInLoadIfFindFails - Indicates whether to try and load a ref'd object if we don't find it
```

<a id="sym-1252717"></a>

## FObjectAndNameAsStringProxyArchive::~FObjectAndNameAsStringProxyArchive

Source/Runtime/CoreUObject/Public/Serialization/ObjectAndNameAsStringProxyArchive.h, строка 31 · prototype

```
FObjectAndNameAsStringProxyArchive::~FObjectAndNameAsStringProxyArchive()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239819)

<a id="sym-1252718"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectAndNameAsStringProxyArchive.h, строка 48 · prototype

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239820)

<a id="sym-1252719"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectAndNameAsStringProxyArchive.h, строка 49 · prototype

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(FWeakObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239821)

<a id="sym-1252720"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectAndNameAsStringProxyArchive.h, строка 50 · prototype

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239822)

<a id="sym-1252721"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectAndNameAsStringProxyArchive.h, строка 51 · prototype

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239823)

<a id="sym-1252722"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectAndNameAsStringProxyArchive.h, строка 52 · prototype

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(FObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239824)

<a id="sym-1252723"></a>

## FObjectReader::FObjectReader

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 31 · function

```
FObjectReader::FObjectReader(UObject * Obj,const TArray<uint8> & InBytes,bool bIgnoreClassRef=false,bool bIgnoreArchetypeRef=false)
```

AST · строки 31–47

```
32 Инициализирует — : Bytes(InBytes)
34 Вызывает this->SetIsLoading(true)
35 Вызывает this->SetIsPersistent(false)
36 Записывает в ArIgnoreClassRef значение bIgnoreClassRef
37 Записывает в ArIgnoreArchetypeRef значение bIgnoreArchetypeRef
39 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
40   Если (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
42     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(Obj))
46 Вызывает Obj->Serialize(*this)
```

<a id="sym-1252724"></a>

## FObjectReader::TotalSize

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 51 · function

```
int64 FObjectReader::TotalSize()
```

AST · строки 51–54

```
53 Возвращает (int64)Bytes.Num()
```

<a id="sym-1252725"></a>

## FObjectReader::Serialize

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 56 · function

```
void FObjectReader::Serialize(void * Data,int64 Num)
```

AST · строки 56–71

```
58 Если (Num && !IsError())
61   Если (Offset + Num <= TotalSize())
63     Вызывает FMemory::Memcpy(Data, &Bytes[IntCastChecked<int32>(Offset)], Num)
64     Обновляет Offset операцией += с Num
66   Иначе
68     Вызывает SetError()
```

<a id="sym-1252726"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 73 · prototype

```
FArchive & FObjectReader::operator <<(FName & N)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241348)

<a id="sym-1252727"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 74 · prototype

```
FArchive & FObjectReader::operator <<(UObject * & Res)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241349)

<a id="sym-1252728"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 76 · prototype

```
FArchive & FObjectReader::operator <<(Verse::VCell * & Res)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241350)

<a id="sym-1252729"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 78 · prototype

```
FArchive & FObjectReader::operator <<(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241351)

<a id="sym-1252730"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 79 · prototype

```
FArchive & FObjectReader::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241352)

<a id="sym-1252731"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 80 · prototype

```
FArchive & FObjectReader::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241353)

<a id="sym-1252732"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 81 · prototype

```
FArchive & FObjectReader::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241354)

<a id="sym-1252733"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 82 · prototype

```
FArchive & FObjectReader::operator <<(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241355)

<a id="sym-1252734"></a>

## FObjectReader::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 83 · prototype

```
FString FObjectReader::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241356)

<a id="sym-1252735"></a>

## FObjectReader::FObjectReader

Source/Runtime/CoreUObject/Public/Serialization/ObjectReader.h, строка 87 · function

```
FObjectReader::FObjectReader(const TArray<uint8> & InBytes)
```

AST · строки 87–94

```
88 Инициализирует — : Bytes(InBytes)
90 Вызывает this->SetIsLoading(true)
91 Вызывает this->SetIsPersistent(false)
92 Записывает в ArIgnoreClassRef значение false
93 Записывает в ArIgnoreArchetypeRef значение false
```

<a id="sym-1252736"></a>

## FObjectWriter::FObjectWriter

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 31 · function

```
FObjectWriter::FObjectWriter(UObject * Obj,TArray<uint8> & InBytes,bool bIgnoreClassRef=false,bool bIgnoreArchetypeRef=false,bool bDoDelta=true,uint32 AdditionalPortFlags=0)
```

AST · строки 31–47

```
32 Инициализирует — : FMemoryWriter(InBytes)
34 Записывает в ArIgnoreClassRef значение bIgnoreClassRef
35 Записывает в ArIgnoreArchetypeRef значение bIgnoreArchetypeRef
36 Записывает в ArNoDelta значение !bDoDelta
37 Обновляет ArPortFlags операцией |= с AdditionalPortFlags
39 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
40   Если (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
42     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(Obj))
46 Вызывает Obj->Serialize(*this)
```

<a id="sym-1252737"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 50 · prototype

```
FArchive & FObjectWriter::operator <<(FName & N)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241357)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-1252738"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 51 · prototype

```
FArchive & FObjectWriter::operator <<(UObject * & Res)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241358)

<a id="sym-1252739"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 53 · prototype

```
FArchive & FObjectWriter::operator <<(Verse::VCell * & Res)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241359)

<a id="sym-1252740"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 55 · prototype

```
FArchive & FObjectWriter::operator <<(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241360)

<a id="sym-1252741"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 56 · prototype

```
FArchive & FObjectWriter::operator <<(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241361)

<a id="sym-1252742"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 57 · prototype

```
FArchive & FObjectWriter::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241362)

<a id="sym-1252743"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 58 · prototype

```
FArchive & FObjectWriter::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241363)

<a id="sym-1252744"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 59 · prototype

```
FArchive & FObjectWriter::operator <<(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241364)

<a id="sym-1252745"></a>

## FObjectWriter::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 60 · prototype

```
FString FObjectWriter::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241365)

<a id="sym-1252746"></a>

## FObjectWriter::FObjectWriter

Source/Runtime/CoreUObject/Public/Serialization/ObjectWriter.h, строка 63 · function

```
FObjectWriter::FObjectWriter(TArray<uint8> & InBytes)
```

AST · строки 63–68

```
64 Инициализирует — : FMemoryWriter(InBytes)
66 Записывает в ArIgnoreClassRef значение false
67 Записывает в ArIgnoreArchetypeRef значение false
```

<a id="sym-1252747"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 33 · prototype

```
ENUM_CLASS_FLAGS(EPackageLoader)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1252748"></a>

## LexToString

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 46 · prototype

```
const TCHAR * LexToString(EPackageStoreEntryStatus PackageLoader)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241367)

<a id="sym-1252749"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 113 · prototype

```
ENUM_CLASS_FLAGS(EPackageStoreEntryFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1252750"></a>

## FPackageStoreEntryResource::GetPackageId

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 139 · function

```
FPackageId FPackageStoreEntryResource::GetPackageId() const
```

AST · строки 139–142

```
141 Возвращает PackageId
```

<a id="sym-1252751"></a>

## FPackageStoreEntryResource::IsAutoOptional

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 145 · function

```
bool FPackageStoreEntryResource::IsAutoOptional() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EPackageStoreEntryFlags::AutoOptional. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает EnumHasAnyFlags(Flags, EPackageStoreEntryFlags::AutoOptional)
```

<a id="sym-1252752"></a>

## FPackageStoreEntryResource::HasOptionalSegment

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 150 · function

```
bool FPackageStoreEntryResource::HasOptionalSegment() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EPackageStoreEntryFlags::OptionalSegment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает EnumHasAnyFlags(Flags, EPackageStoreEntryFlags::OptionalSegment)
```

<a id="sym-1252753"></a>

## FPackageStoreEntryResource::HasPackageData

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 155 · function

```
bool FPackageStoreEntryResource::HasPackageData() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EPackageStoreEntryFlags::HasPackageData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает EnumHasAnyFlags(Flags, EPackageStoreEntryFlags::HasPackageData)
```

<a id="sym-1252754"></a>

## FPackageStoreEntryResource::HasCookError

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 160 · function

```
bool FPackageStoreEntryResource::HasCookError() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EPackageStoreEntryFlags::HasCookError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает EnumHasAnyFlags(Flags, EPackageStoreEntryFlags::HasCookError)
```

<a id="sym-1252755"></a>

## FPackageStoreEntryResource::FromCbObject

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 169 · prototype

```
FPackageStoreEntryResource FPackageStoreEntryResource::FromCbObject(FCbObjectView Obj)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241391)

<a id="sym-1252756"></a>

## FPackageStoreEntryResource::CreateEmptyPackage

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 176 · prototype

```
FPackageStoreEntryResource FPackageStoreEntryResource::CreateEmptyPackage(FName PackageName,bool bHasCookError)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241392)

Комментарий исходника

```
Creates a PackageStoreEntryResource that records a packagename and will be in an op with possible metadata
stored in attachments, but for which the op has no packagedata. This is used for tracking build dependencies
on packages even if those packages fail to cook due to error or editoronly.
```

<a id="sym-1252757"></a>

## FPackageStoreBackendContext::DECLARE_EVENT

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 183 · prototype

```
FPackageStoreBackendContext::DECLARE_EVENT(FPackageStoreBackendContext,FPendingEntriesAddedEvent)
```

Явное объявление · строки 183–183

```
Объявляет событие. Аргументы объявления — (FPackageStoreBackendContext,FPendingEntriesAddedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1252758"></a>

## IPackageStoreBackend::~IPackageStoreBackend

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 194 · prototype

```
IPackageStoreBackend::~IPackageStoreBackend()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252759"></a>

## IPackageStoreBackend::GetSupportedLoaders

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 197 · function

```
EPackageLoader IPackageStoreBackend::GetSupportedLoaders()
```

AST · строки 197–200

```
199 Возвращает EPackageLoader::Zen
```

<a id="sym-1252760"></a>

## IPackageStoreBackend::OnMounted

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 203 · prototype

```
void IPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext> Context)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252761"></a>

## IPackageStoreBackend::BeginRead

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 206 · prototype

```
void IPackageStoreBackend::BeginRead()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252762"></a>

## IPackageStoreBackend::EndRead

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 209 · prototype

```
void IPackageStoreBackend::EndRead()
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252763"></a>

## IPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 212 · prototype

```
EPackageStoreEntryStatus IPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252764"></a>

## IPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 216 · prototype

```
bool IPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1252765"></a>

## IPackageStoreBackend::GetSoftReferences

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 219 · function

```
TConstArrayView<uint32> IPackageStoreBackend::GetSoftReferences(FPackageId PackageId,TConstArrayView<FPackageId> & OutPackageIds)
```

AST · строки 219–222

```
221 Возвращает TConstArrayView<uint32>()
```

<a id="sym-1252766"></a>

## FPackageStore::Get

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 233 · prototype

```
FPackageStore & FPackageStore::Get()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241397)

<a id="sym-1252767"></a>

## FPackageStore::Mount

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 236 · prototype

```
void FPackageStore::Mount(TSharedRef<IPackageStoreBackend> Backend,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241398)

Комментарий исходника

```
Mount a package store backend.
```

<a id="sym-1252768"></a>

## FPackageStore::GetPackageStoreEntry

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 239 · prototype

```
EPackageStoreEntryStatus FPackageStore::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241400)

Комментарий исходника

```
Returns the package store entry data with export info and imported packages for the specified package ID.
```

<a id="sym-1252769"></a>

## FPackageStore::GetPackageRedirectInfo

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 242 · prototype

```
bool FPackageStore::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241401)

Комментарий исходника

```
Returns the redirected package ID and source package name for the specified package ID if it's being redirected.
```

<a id="sym-1252770"></a>

## FPackageStore::GetSoftReferences

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 245 · prototype

```
TConstArrayView<uint32> FPackageStore::GetSoftReferences(FPackageId PackageId,TConstArrayView<FPackageId> & OutPackageIds)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241402)

Комментарий исходника

```
Returns all soft referenced package IDs for the specified package ID.
```

<a id="sym-1252771"></a>

## FPackageStore::OnPendingEntriesAdded

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 247 · prototype

```
FPackageStoreBackendContext::FPendingEntriesAddedEvent & FPackageStore::OnPendingEntriesAdded()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241403)

<a id="sym-1252772"></a>

## FPackageStore::HasAnyBackendsMounted

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 249 · prototype

```
bool FPackageStore::HasAnyBackendsMounted() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241404)

<a id="sym-1252773"></a>

## FPackageStore::FPackageStore

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 255 · prototype

```
FPackageStore::FPackageStore()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241395)

<a id="sym-1252774"></a>

## FPackageStore::IterateBackends

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 257 · prototype

```
void FPackageStore::IterateBackends(FVisitPackageStoreBackend && Visit)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241405)

<a id="sym-1252775"></a>

## FPackageStoreReadScope::FPackageStoreReadScope

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 275 · prototype

```
FPackageStoreReadScope::FPackageStoreReadScope(FPackageStore & InPackageStore)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241393)

<a id="sym-1252776"></a>

## FPackageStoreReadScope::~FPackageStoreReadScope

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 276 · prototype

```
FPackageStoreReadScope::~FPackageStoreReadScope()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241394)

<a id="sym-1252777"></a>

## FHybridPackageStoreBackend::FHybridPackageStoreBackend

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 286 · prototype

```
FHybridPackageStoreBackend::FHybridPackageStoreBackend(TSharedPtr<IPackageStoreBackend> InLoosePackageStore,TSharedPtr<IPackageStoreBackend> InCookedPackageStore)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241381)

<a id="sym-1252778"></a>

## FHybridPackageStoreBackend::GetSupportedLoaders

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 288 · prototype

```
EPackageLoader FHybridPackageStoreBackend::GetSupportedLoaders()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241382)

<a id="sym-1252779"></a>

## FHybridPackageStoreBackend::OnMounted

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 289 · prototype

```
void FHybridPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext>)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241383)

<a id="sym-1252780"></a>

## FHybridPackageStoreBackend::BeginRead

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 290 · prototype

```
void FHybridPackageStoreBackend::BeginRead()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241384)

<a id="sym-1252781"></a>

## FHybridPackageStoreBackend::EndRead

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 291 · prototype

```
void FHybridPackageStoreBackend::EndRead()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241385)

<a id="sym-1252782"></a>

## FHybridPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 292 · prototype

```
bool FHybridPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241386)

<a id="sym-1252783"></a>

## FHybridPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 293 · prototype

```
EPackageStoreEntryStatus FHybridPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241387)

<a id="sym-1252784"></a>

## FHybridPackageStoreBackend::ForceLoadPackageAsLoose

Source/Runtime/CoreUObject/Public/Serialization/PackageStore.h, строка 299 · prototype

```
void FHybridPackageStoreBackend::ForceLoadPackageAsLoose(FPackageId PackageId)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241388)

Комментарий исходника

```
Used by the editor to tell a package to stop loading the cooked version.
This can be used to "uncook" an asset to allow for editing
```

<a id="sym-1252785"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 77 · prototype

```
ENUM_CLASS_FLAGS(EPropertyLocalizationGathererTextFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1252786"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 106 · prototype

```
ENUM_CLASS_FLAGS(EPropertyLocalizationGathererResultFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1252787"></a>

## FPropertyLocalizationDataGatherer::FGatherableFieldsForType::IsEmpty

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 124 · function

```
bool FPropertyLocalizationDataGatherer::FGatherableFieldsForType::IsEmpty() const
```

AST · строки 124–130

```
126 Возвращает Properties.Num() == 0 && Functions.Num() == 0 && !CustomObjectCallback && !CustomStructCallback
```

<a id="sym-1252788"></a>

## FPropertyLocalizationDataGatherer::FPropertyLocalizationDataGatherer

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 133 · prototype

```
FPropertyLocalizationDataGatherer::FPropertyLocalizationDataGatherer(TArray<FGatherableTextData> & InOutGatherableTextDataArray,const UPackage * const InPackage,EPropertyLocalizationGathererResultFlags & OutResultFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241420)

<a id="sym-1252789"></a>

## FPropertyLocalizationDataGatherer::FPropertyLocalizationDataGatherer

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 136 · prototype

```
FPropertyLocalizationDataGatherer::FPropertyLocalizationDataGatherer(const FPropertyLocalizationDataGatherer &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252790"></a>

## FPropertyLocalizationDataGatherer::operator =

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 137 · prototype

```
FPropertyLocalizationDataGatherer & FPropertyLocalizationDataGatherer::operator =(const FPropertyLocalizationDataGatherer &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1252791"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObjectWithCallbacks

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 139 · prototype

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObjectWithCallbacks(const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241428)

<a id="sym-1252792"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObject

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 140 · prototype

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObject(const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241429)

<a id="sym-1252793"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObjectFields

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 141 · prototype

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObjectFields(const FString & PathToParent,const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241431)

<a id="sym-1252794"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStructWithCallbacks

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 143 · prototype

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStructWithCallbacks(const FString & PathToParent,const UScriptStruct * Struct,const void * StructData,const void * DefaultStructData,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241432)

<a id="sym-1252795"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStruct

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 144 · prototype

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStruct(const FString & PathToParent,const UScriptStruct * Struct,const void * StructData,const void * DefaultStructData,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241433)

<a id="sym-1252796"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStructFields

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 145 · prototype

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStructFields(const FString & PathToParent,const UStruct * Struct,const void * StructData,const void * DefaultStructData,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241434)

<a id="sym-1252797"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromChildTextProperties

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 147 · prototype

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromChildTextProperties(const FString & PathToParent,const FProperty * const Property,const void * const ValueAddress,const void * const DefaultValueAddress,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241435)

<a id="sym-1252798"></a>

## FPropertyLocalizationDataGatherer::GatherTextInstance

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 149 · prototype

```
void FPropertyLocalizationDataGatherer::GatherTextInstance(const FText & Text,const FString & Description,const bool bIsEditorOnly)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241436)

<a id="sym-1252799"></a>

## FPropertyLocalizationDataGatherer::GatherScriptBytecode

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 150 · prototype

```
void FPropertyLocalizationDataGatherer::GatherScriptBytecode(const FString & PathToScript,const TArray<uint8> & ScriptData,const bool bIsEditorOnly)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241446)

<a id="sym-1252800"></a>

## FPropertyLocalizationDataGatherer::IsDefaultTextInstance

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 152 · prototype

```
bool FPropertyLocalizationDataGatherer::IsDefaultTextInstance(const FText & Text) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241447)

<a id="sym-1252801"></a>

## FPropertyLocalizationDataGatherer::MarkDefaultTextInstance

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 153 · prototype

```
void FPropertyLocalizationDataGatherer::MarkDefaultTextInstance(const FText & Text)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241448)

<a id="sym-1252802"></a>

## FPropertyLocalizationDataGatherer::ShouldProcessObject

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 155 · prototype

```
bool FPropertyLocalizationDataGatherer::ShouldProcessObject(const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241422)

<a id="sym-1252803"></a>

## FPropertyLocalizationDataGatherer::MarkObjectProcessed

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 156 · prototype

```
void FPropertyLocalizationDataGatherer::MarkObjectProcessed(const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241423)

<a id="sym-1252804"></a>

## FPropertyLocalizationDataGatherer::GetGatherableFieldsForType

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 158 · prototype

```
const FGatherableFieldsForType & FPropertyLocalizationDataGatherer::GetGatherableFieldsForType(const UStruct * InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1252805"></a>

## FPropertyLocalizationDataGatherer::IsEditorOnlyProperty

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 160 · prototype

```
bool FPropertyLocalizationDataGatherer::IsEditorOnlyProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241449)

<a id="sym-1252806"></a>

## FPropertyLocalizationDataGatherer::ExtractTextIdentity

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 162 · prototype

```
bool FPropertyLocalizationDataGatherer::ExtractTextIdentity(const FText & Text,FString & OutNamespace,FString & OutKey,const bool bCleanNamespace)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241450)

<a id="sym-1252807"></a>

## FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataObjectGatheringCallbacks

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 164 · prototype

```
FLocalizationDataObjectGatheringCallbackMap & FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataObjectGatheringCallbacks()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241451)

<a id="sym-1252808"></a>

## FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataStructGatheringCallbacks

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 165 · prototype

```
FLocalizationDataStructGatheringCallbackMap & FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataStructGatheringCallbacks()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241452)

<a id="sym-1252809"></a>

## FPropertyLocalizationDataGatherer::GetGatherableTextDataArray

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 167 · function

```
UE_FORCEINLINE_HINT TArray<FGatherableTextData> & FPropertyLocalizationDataGatherer::GetGatherableTextDataArray() const
```

Границы Ctags · строки 167–170

```
169 Возвращает GatherableTextDataArray
```

<a id="sym-1252810"></a>

## FPropertyLocalizationDataGatherer::IsObjectValidForGather

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 172 · function

```
UE_FORCEINLINE_HINT bool FPropertyLocalizationDataGatherer::IsObjectValidForGather(const UObject * Object) const
```

Возвращает результат AllObjectsInPackage.Contains с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает AllObjectsInPackage.Contains(Object)
```

<a id="sym-1252811"></a>

## FPropertyLocalizationDataGatherer::GetPackage

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 177 · function

```
const UPackage * FPropertyLocalizationDataGatherer::GetPackage() const
```

AST · строки 177–177

```
177 Возвращает Package
```

<a id="sym-1252812"></a>

## FPropertyLocalizationDataGatherer::CacheGatherableFieldsForType

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 180 · prototype

```
const FGatherableFieldsForType & FPropertyLocalizationDataGatherer::CacheGatherableFieldsForType(const UStruct * InType)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 88](symbols-1242.md#sym-1241424)

<a id="sym-1252813"></a>

## FPropertyLocalizationDataGatherer::CanGatherFromInnerProperty

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 181 · prototype

```
bool FPropertyLocalizationDataGatherer::CanGatherFromInnerProperty(const FProperty * InInnerProperty)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241427)

<a id="sym-1252814"></a>

## FPropertyLocalizationDataGatherer::FObjectAndGatherFlags::FObjectAndGatherFlags

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 185 · function

```
FPropertyLocalizationDataGatherer::FObjectAndGatherFlags::FObjectAndGatherFlags(const UObject * InObject,const EPropertyLocalizationGathererTextFlags InGatherTextFlags)
```

AST · строки 185–192

```
186 Инициализирует — : Object(InObject) , GatherTextFlags(InGatherTextFlags) , KeyHash(0)
190 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Object))
191 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(GatherTextFlags))
```

<a id="sym-1252815"></a>

## FPropertyLocalizationDataGatherer::FObjectAndGatherFlags::operator ==

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 194 · function

```
bool FPropertyLocalizationDataGatherer::FObjectAndGatherFlags::operator ==(const FObjectAndGatherFlags & Other) const
```

AST · строки 194–198

```
196 Возвращает Object == Other.Object && GatherTextFlags == Other.GatherTextFlags
```

<a id="sym-1252816"></a>

## FPropertyLocalizationDataGatherer::FObjectAndGatherFlags::operator !=

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 200 · function

```
UE_FORCEINLINE_HINT bool FPropertyLocalizationDataGatherer::FObjectAndGatherFlags::operator !=(const FObjectAndGatherFlags & Other) const
```

AST · строки 200–203

```
202 Возвращает !(*this == Other)
```

<a id="sym-1252817"></a>

## FPropertyLocalizationDataGatherer::GetTypeHash

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 205 · function

```
uint32 FPropertyLocalizationDataGatherer::GetTypeHash(const FObjectAndGatherFlags & Key)
```

AST · строки 205–208

```
207 Возвращает Key.KeyHash
```

<a id="sym-1252818"></a>

## FAutoRegisterLocalizationDataGatheringCallback::FAutoRegisterLocalizationDataGatheringCallback

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 229 · function

```
UE_FORCEINLINE_HINT FAutoRegisterLocalizationDataGatheringCallback::FAutoRegisterLocalizationDataGatheringCallback(const UClass * InClass,const FPropertyLocalizationDataGatherer::FLocalizationDataObjectGatheringCallback & InCallback)
```

AST · строки 229–232

```
231 Вызывает FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataObjectGatheringCallbacks().Add(InClass, InCallback)
```

<a id="sym-1252819"></a>

## FAutoRegisterLocalizationDataGatheringCallback::FAutoRegisterLocalizationDataGatheringCallback

Source/Runtime/CoreUObject/Public/Serialization/PropertyLocalizationDataGathering.h, строка 234 · function

```
UE_FORCEINLINE_HINT FAutoRegisterLocalizationDataGatheringCallback::FAutoRegisterLocalizationDataGatheringCallback(const UScriptStruct * InStruct,const FPropertyLocalizationDataGatherer::FLocalizationDataStructGatheringCallback & InCallback)
```

AST · строки 234–237

```
236 Вызывает FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataStructGatheringCallbacks().Add(InStruct, InCallback)
```

<a id="sym-1252820"></a>

## FSerializedPropertyScope::PushProperty

Source/Runtime/CoreUObject/Public/Serialization/SerializedPropertyScope.h, строка 16 · prototype

```
void FSerializedPropertyScope::PushProperty()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239825)

<a id="sym-1252821"></a>

## FSerializedPropertyScope::PopProperty

Source/Runtime/CoreUObject/Public/Serialization/SerializedPropertyScope.h, строка 17 · prototype

```
void FSerializedPropertyScope::PopProperty()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239826)

<a id="sym-1252822"></a>

## FSerializedPropertyScope::FSerializedPropertyScope

Source/Runtime/CoreUObject/Public/Serialization/SerializedPropertyScope.h, строка 19 · function

```
FSerializedPropertyScope::FSerializedPropertyScope(FArchive & InAr,FProperty * InProperty,const FProperty * OnlyIfOldProperty=nullptr)
```

AST · строки 19–31

```
20 Инициализирует — : Ar(InAr) , Property(InProperty)
23 Если (!OnlyIfOldProperty || Ar.GetSerializedProperty() == OnlyIfOldProperty)
25   Вызывает PushProperty()
27 Иначе
29   Записывает в Property значение nullptr
```

<a id="sym-1252823"></a>

## FSerializedPropertyScope::~FSerializedPropertyScope

Source/Runtime/CoreUObject/Public/Serialization/SerializedPropertyScope.h, строка 32 · function

```
FSerializedPropertyScope::~FSerializedPropertyScope()
```

Передаёт управление PopProperty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает PopProperty()
```

<a id="sym-1252824"></a>

## FTestUndeclaredScriptStructObjectReferencesTest::Serialize

Source/Runtime/CoreUObject/Public/Serialization/TestUndeclaredScriptStructObjectReferences.h, строка 29 · prototype

```
bool FTestUndeclaredScriptStructObjectReferencesTest::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242310)

<a id="sym-1252825"></a>

## FTextReferenceCollector::FTextReferenceCollector

Source/Runtime/CoreUObject/Public/Serialization/TextReferenceCollector.h, строка 33 · prototype

```
FTextReferenceCollector::FTextReferenceCollector(const UPackage * const InPackage,const EComparisonMode InComparisonMode,const FString & InTextNamespace,const FString & InTextKey,const FString & InTextSource,int32 & OutCount)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241463)

<a id="sym-1252826"></a>

## FTextReferenceCollector::GetTypeSpecificTextReferenceCollectorCallbacks

Source/Runtime/CoreUObject/Public/Serialization/TextReferenceCollector.h, строка 35 · prototype

```
FTextReferenceCollectorCallbackMap & FTextReferenceCollector::GetTypeSpecificTextReferenceCollectorCallbacks()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241464)

<a id="sym-1252827"></a>

## FAutoRegisterTextReferenceCollectorCallback::FAutoRegisterTextReferenceCollectorCallback

Source/Runtime/CoreUObject/Public/Serialization/TextReferenceCollector.h, строка 41 · function

```
UE_FORCEINLINE_HINT FAutoRegisterTextReferenceCollectorCallback::FAutoRegisterTextReferenceCollectorCallback(const UClass * InClass,const FTextReferenceCollector::FTextReferenceCollectorCallback & InCallback)
```

AST · строки 41–44

```
43 Вызывает FTextReferenceCollector::GetTypeSpecificTextReferenceCollectorCallbacks().Add(InClass, InCallback)
```

<a id="sym-1252828"></a>

## MakeTransactionallySafeAsyncPackageLoader

Source/Runtime/CoreUObject/Public/Serialization/TransactionallySafeAsyncLoading.h, строка 14 · prototype

```
IAsyncPackageLoader * MakeTransactionallySafeAsyncPackageLoader(IAsyncPackageLoader * WrappedPackageLoader=nullptr)
```

Комментарий исходника

```
Creates a new instance of the Transactionally Safe Async Package Loader.

@param WrappedPackageLoader The underlying package loader to use when not in a transaction.

@return The async package loader.
```

<a id="sym-1252829"></a>

## FInstancedStruct::FInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 37 · prototype

```
UE_API FInstancedStruct::FInstancedStruct()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241658)

<a id="sym-1252830"></a>

## FInstancedStruct::FInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 39 · prototype

```
UE_API FInstancedStruct::FInstancedStruct(const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241659)

<a id="sym-1252831"></a>

## FInstancedStruct::FInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 45 · prototype

```
UE_API FInstancedStruct::FInstancedStruct(const FConstStructView InOther)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241660)

Комментарий исходника

```
This constructor is explicit to avoid accidentally converting struct views to instanced structs (which would result in costly copy of the struct to be made).
Implicit conversion could happen e.g. when comparing FInstancedStruct to FConstStructView.
```

<a id="sym-1252832"></a>

## FInstancedStruct::FInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 47 · function

```
FInstancedStruct::FInstancedStruct(const FInstancedStruct & InOther)
```

AST · строки 47–50

```
49 Вызывает InitializeAs(InOther.GetScriptStruct(), InOther.GetMemory())
```

<a id="sym-1252833"></a>

## FInstancedStruct::FInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 52 · function

```
FInstancedStruct::FInstancedStruct(FInstancedStruct && InOther)
```

AST · строки 52–56

```
53 Инициализирует — : FInstancedStruct(InOther.GetScriptStruct(), InOther.GetMutableMemory())
55 Вызывает InOther.SetStructData(nullptr,nullptr)
```

<a id="sym-1252834"></a>

## FInstancedStruct::~FInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 58 · function

```
FInstancedStruct::~FInstancedStruct()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Reset()
```

<a id="sym-1252835"></a>

## FInstancedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 63 · prototype

```
UE_API FInstancedStruct & FInstancedStruct::operator =(const FConstStructView InOther)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241661)

<a id="sym-1252836"></a>

## FInstancedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 65 · function

```
FInstancedStruct & FInstancedStruct::operator =(const FInstancedStruct & InOther)
```

Границы Ctags · строки 65–72

```
67 Если (this != &InOther)
69   Вызывает InitializeAs(InOther.GetScriptStruct(), InOther.GetMemory())
71 Возвращает *this
```

<a id="sym-1252837"></a>

## FInstancedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 74 · function

```
FInstancedStruct & FInstancedStruct::operator =(FInstancedStruct && InOther)
```

Границы Ctags · строки 74–84

```
76 Если (this != &InOther)
78   Вызывает Reset()
80   Вызывает SetStructData(InOther.GetScriptStruct(), InOther.GetMutableMemory())
81   Вызывает InOther.SetStructData(nullptr,nullptr)
83 Возвращает *this
```

<a id="sym-1252838"></a>

## FInstancedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 87 · prototype

```
UE_API void FInstancedStruct::InitializeAs(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241662)

Комментарий исходника

```
Initializes from struct type and optional data.
```

<a id="sym-1252839"></a>

## FInstancedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 91 · function

```
T & FInstancedStruct::InitializeAs(TArgs &&...InArgs)
```

Границы Ctags · строки 91–120

```
93 Вызывает UE::StructUtils::CheckStructType<T>()
95 Объявляет — const UScriptStruct* Struct = TBaseStructure<T>::Get();
96 Объявляет — uint8* Memory = nullptr;
98 Объявляет — const UScriptStruct* CurrentScriptStruct = GetScriptStruct();
99 Если (Struct == CurrentScriptStruct)
102   Записывает в Memory значение GetMutableMemory()
103   Вызывает ((T*)Memory)->~T()
105 Иначе
108   Вызывает Reset()
110   Объявляет — const int32 MinAlignment = Struct->GetMinAlignment();
111   Объявляет — const int32 RequiredSize = Struct->GetStructureSize();
112   Записывает в Memory значение (uint8*)FMemory::Malloc(FMath::Max(1, RequiredSize), MinAlignment)
113   Вызывает SetStructData(Struct, Memory)
116 Вызывает check(Memory)
117 Операция — new (Memory) T(Forward<TArgs>(InArgs)...)
119 Возвращает *((T*)Memory)
```

<a id="sym-1252840"></a>

## FInstancedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 124 · function

```
FInstancedStruct FInstancedStruct::Make()
```

AST · строки 124–131

```
126 Вызывает UE::StructUtils::CheckStructType<T>()
128 Объявляет — FInstancedStruct InstancedStruct;
129 Вызывает InstancedStruct.InitializeAs(TBaseStructure<T>::Get(), nullptr)
130 Возвращает InstancedStruct
```

<a id="sym-1252841"></a>

## FInstancedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 135 · function

```
FInstancedStruct FInstancedStruct::Make(const T & Struct)
```

AST · строки 135–142

```
137 Вызывает UE::StructUtils::CheckStructType<T>()
139 Объявляет — FInstancedStruct InstancedStruct;
140 Вызывает InstancedStruct.InitializeAs(TBaseStructure<T>::Get(), reinterpret_cast<const uint8*>(&Struct))
141 Возвращает InstancedStruct
```

<a id="sym-1252842"></a>

## FInstancedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 146 · function

```
FInstancedStruct FInstancedStruct::Make(TArgs &&...InArgs)
```

AST · строки 146–153

```
148 Вызывает UE::StructUtils::CheckStructType<T>()
150 Объявляет — FInstancedStruct InstancedStruct;
151 Вызывает InstancedStruct.InitializeAs<T>(Forward<TArgs>(InArgs)...)
152 Возвращает InstancedStruct
```

<a id="sym-1252843"></a>

## FInstancedStruct::Serialize

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 156 · prototype

```
UE_API bool FInstancedStruct::Serialize(FArchive & Ar,UStruct * DefaultsStruct=nullptr,const void * Defaults=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241664)

Комментарий исходника

```
For StructOpsTypeTraits
```

<a id="sym-1252844"></a>

## FInstancedStruct::Identical

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 157 · prototype

```
UE_API bool FInstancedStruct::Identical(const FInstancedStruct * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241673)

<a id="sym-1252845"></a>

## FInstancedStruct::AddStructReferencedObjects

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 158 · prototype

```
UE_API void FInstancedStruct::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241674)

<a id="sym-1252846"></a>

## FInstancedStruct::ExportTextItem

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 159 · prototype

```
UE_API bool FInstancedStruct::ExportTextItem(FString & ValueStr,FInstancedStruct const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241666)

<a id="sym-1252847"></a>

## FInstancedStruct::ImportTextItem

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 160 · prototype

```
UE_API bool FInstancedStruct::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241667)

<a id="sym-1252848"></a>

## FInstancedStruct::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 161 · prototype

```
UE_API bool FInstancedStruct::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241669)

<a id="sym-1252849"></a>

## FInstancedStruct::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 162 · prototype

```
UE_API void FInstancedStruct::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241672)

<a id="sym-1252850"></a>

## FInstancedStruct::NetSerialize

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 163 · prototype

```
UE_API bool FInstancedStruct::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241676)

<a id="sym-1252851"></a>

## FInstancedStruct::FindInnerPropertyInstance

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 164 · prototype

```
UE_API bool FInstancedStruct::FindInnerPropertyInstance(FName PropertyName,const FProperty * & OutProp,const void * & OutData) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241677)

<a id="sym-1252852"></a>

## FInstancedStruct::Visit

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 165 · prototype

```
UE_API EPropertyVisitorControlFlow FInstancedStruct::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241678)

<a id="sym-1252853"></a>

## FInstancedStruct::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 166 · prototype

```
UE_API void * FInstancedStruct::ResolveVisitedPathInfo(const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241679)

<a id="sym-1252854"></a>

## FInstancedStruct::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 169 · function

```
const UScriptStruct * FInstancedStruct::GetScriptStruct() const
```

AST · строки 169–172

```
171 Возвращает ScriptStruct
```

<a id="sym-1252855"></a>

## FInstancedStruct::GetMemory

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 175 · function

```
const uint8 * FInstancedStruct::GetMemory() const
```

AST · строки 175–178

```
177 Возвращает StructMemory
```

<a id="sym-1252856"></a>

## FInstancedStruct::Reset

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 181 · prototype

```
UE_API void FInstancedStruct::Reset()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241663)

Комментарий исходника

```
Reset to empty.
```

<a id="sym-1252857"></a>

## FInstancedStruct::Get

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 185 · function

```
const T & FInstancedStruct::Get() const
```

Границы Ctags · строки 185–188

```
187 Возвращает UE::StructUtils::GetStructRef<T>(ScriptStruct, StructMemory)
```

<a id="sym-1252858"></a>

## FInstancedStruct::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 192 · function

```
const T * FInstancedStruct::GetPtr() const
```

AST · строки 192–195

```
194 Возвращает UE::StructUtils::GetStructPtr<T>(ScriptStruct, StructMemory)
```

<a id="sym-1252859"></a>

## FInstancedStruct::GetMutableMemory

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 198 · function

```
uint8 * FInstancedStruct::GetMutableMemory()
```

AST · строки 198–201

```
200 Возвращает StructMemory
```

<a id="sym-1252860"></a>

## FInstancedStruct::GetMutable

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 205 · function

```
T & FInstancedStruct::GetMutable()
```

Границы Ctags · строки 205–213

```
207 Объявляет — uint8* Memory = GetMutableMemory();
208 Объявляет — const UScriptStruct* Struct = GetScriptStruct();
209 Вызывает check(Memory != nullptr)
210 Вызывает check(Struct != nullptr)
211 Вызывает check(Struct->IsChildOf(TBaseStructure<T>::Get()))
212 Возвращает *((T*)Memory)
```

<a id="sym-1252861"></a>

## FInstancedStruct::GetMutablePtr

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 217 · function

```
T * FInstancedStruct::GetMutablePtr()
```

AST · строки 217–226

```
219 Объявляет — uint8* Memory = GetMutableMemory();
220 Объявляет — const UScriptStruct* Struct = GetScriptStruct();
221 Если (Memory != nullptr && Struct && Struct->IsChildOf(TBaseStructure<T>::Get()))
223   Возвращает ((T*)Memory)
225 Возвращает nullptr
```

<a id="sym-1252862"></a>

## FInstancedStruct::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 229 · function

```
bool FInstancedStruct::IsValid() const
```

AST · строки 229–232

```
231 Возвращает GetMemory() != nullptr && GetScriptStruct() != nullptr
```

<a id="sym-1252863"></a>

## FInstancedStruct::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 235 · function

```
bool FInstancedStruct::operator ==(const FInstancedStruct & Other) const
```

Возвращает результат Identical с аргументами &Other, PPF_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает Identical(&Other, PPF_None)
```

<a id="sym-1252864"></a>

## FInstancedStruct::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 240 · function

```
bool FInstancedStruct::operator !=(const FInstancedStruct & Other) const
```

AST · строки 240–243

```
242 Возвращает !Identical(&Other, PPF_None)
```

<a id="sym-1252865"></a>

## FInstancedStruct::ReplaceScriptStructInternal

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 247 · prototype

```
void FInstancedStruct::ReplaceScriptStructInternal(const UScriptStruct * NewStruct)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241675)

Комментарий исходника

```
Internal method used to replace the script struct during user defined struct instantiation.
```

<a id="sym-1252866"></a>

## FInstancedStruct::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 250 · prototype

```
FInstancedStruct::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FNetSerializeInstancedStruct,FInstancedStruct &,FArchive &,UPackageMap *)
```

Явное объявление · строки 250–250

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FNetSerializeInstancedStruct,FInstancedStruct &,FArchive &,UPackageMap *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1252867"></a>

## FInstancedStruct::FInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 255 · function

```
FInstancedStruct::FInstancedStruct(const UScriptStruct * InScriptStruct,uint8 * InStructMemory)
```

AST · строки 255–258

```
256 Инициализирует — : ScriptStruct(InScriptStruct) , StructMemory(InStructMemory)
258 Пустое тело функции.
```

<a id="sym-1252868"></a>

## FInstancedStruct::ResetStructData

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 259 · function

```
void FInstancedStruct::ResetStructData()
```

AST · строки 259–263

```
261 Записывает в StructMemory значение nullptr
262 Записывает в ScriptStruct значение nullptr
```

<a id="sym-1252869"></a>

## FInstancedStruct::SetStructData

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 264 · function

```
void FInstancedStruct::SetStructData(const UScriptStruct * InScriptStruct,uint8 * InStructMemory)
```

AST · строки 264–268

```
266 Записывает в ScriptStruct значение InScriptStruct
267 Записывает в StructMemory значение InStructMemory
```

<a id="sym-1252870"></a>

## TInstancedStruct::TInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 310 · prototype

```
TInstancedStruct::TInstancedStruct()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252871"></a>

## TInstancedStruct::TInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 317 · function

```
TInstancedStruct::TInstancedStruct(const TConstStructView<T> InOther)
```

AST · строки 317–320

```
319 Вызывает InitializeAsScriptStruct(InOther.GetScriptStruct(), InOther.GetMemory())
```

<a id="sym-1252872"></a>

## TInstancedStruct::TInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 323 · function

```
TInstancedStruct::TInstancedStruct(const UScriptStruct * InScriptStruct)
```

Передаёт управление InitializeAsScriptStruct с аргументами InScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает InitializeAsScriptStruct(InScriptStruct)
```

<a id="sym-1252873"></a>

## TInstancedStruct::TInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 329 · function

```
TInstancedStruct::TInstancedStruct(const TInstancedStruct<T> & InOther)
```

AST · строки 329–332

```
330 Инициализирует — : InstancedStruct(InOther.InstancedStruct)
331 Пустое тело функции.
```

<a id="sym-1252874"></a>

## TInstancedStruct::TInstancedStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 335 · function

```
TInstancedStruct::TInstancedStruct(TInstancedStruct<T> && InOther)
```

AST · строки 335–338

```
336 Инициализирует — : InstancedStruct(MoveTemp(InOther.InstancedStruct))
337 Пустое тело функции.
```

<a id="sym-1252875"></a>

## TInstancedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 341 · function

```
TInstancedStruct & TInstancedStruct::operator =(const TConstStructView<T> InOther)
```

Границы Ctags · строки 341–348

```
343 Если (TConstStructView<T>(*this) != InOther)
345   Вызывает InstancedStruct.InitializeAs(InOther.GetScriptStruct(), InOther.GetMemory())
347 Возвращает *this
```

<a id="sym-1252876"></a>

## TInstancedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 351 · function

```
TInstancedStruct & TInstancedStruct::operator =(const TInstancedStruct<T> & InOther)
```

Границы Ctags · строки 351–355

```
353 Записывает в InstancedStruct значение InOther.InstancedStruct
354 Возвращает *this
```

<a id="sym-1252877"></a>

## TInstancedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 358 · function

```
TInstancedStruct & TInstancedStruct::operator =(TInstancedStruct<T> && InOther)
```

Границы Ctags · строки 358–362

```
360 Записывает в InstancedStruct значение MoveTemp(InOther.InstancedStruct)
361 Возвращает *this
```

<a id="sym-1252878"></a>

## TInstancedStruct::InitializeAsScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 365 · function

```
void TInstancedStruct::InitializeAsScriptStruct(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

AST · строки 365–370

```
367 Вызывает checkf(InScriptStruct, TEXT("ScriptStruct cannot be nullptr"))
368 Вызывает checkf(InScriptStruct->IsChildOf(TBaseStructure<BaseStructT>::Get()), TEXT("ScriptStruct must be a child of BaseStruct!"))
369 Вызывает InstancedStruct.InitializeAs(InScriptStruct, InStructMemory)
```

<a id="sym-1252879"></a>

## TInstancedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 374 · function

```
T & TInstancedStruct::InitializeAs(TArgs &&...InArgs)
```

Границы Ctags · строки 374–377

```
376 Возвращает InstancedStruct.InitializeAs<T>(Forward<TArgs>(InArgs)...)
```

<a id="sym-1252880"></a>

## TInstancedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 381 · function

```
TInstancedStruct TInstancedStruct::Make()
```

AST · строки 381–386

```
383 Объявляет — TInstancedStruct This;
384 Вызывает This.InstancedStruct.InitializeAs(TBaseStructure<T>::Get(), nullptr)
385 Возвращает This
```

<a id="sym-1252881"></a>

## TInstancedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 390 · function

```
TInstancedStruct TInstancedStruct::Make(const T & Struct)
```

AST · строки 390–395

```
392 Объявляет — TInstancedStruct This;
393 Вызывает This.InstancedStruct.InitializeAs(TBaseStructure<T>::Get(), reinterpret_cast<const uint8*>(&Struct))
394 Возвращает This
```

<a id="sym-1252882"></a>

## TInstancedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 399 · function

```
TInstancedStruct TInstancedStruct::Make(TArgs &&...InArgs)
```

AST · строки 399–404

```
401 Объявляет — TInstancedStruct This;
402 Вызывает This.InstancedStruct.template InitializeAs<T>(Forward<TArgs>(InArgs)...)
403 Возвращает This
```

<a id="sym-1252883"></a>

## TInstancedStruct::operator const FInstancedStruct&

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 411 · function

```
TInstancedStruct::operator const FInstancedStruct&() const
```

Границы Ctags · строки 411–414

```
413 Возвращает InstancedStruct
```

<a id="sym-1252884"></a>

## TInstancedStruct::operator const FInstancedStruct&

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 420 · prototype

```
TInstancedStruct::operator const FInstancedStruct&()
```

Явное объявление · строки 420–420

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1252885"></a>

## TInstancedStruct::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 423 · function

```
const UScriptStruct * TInstancedStruct::GetScriptStruct() const
```

Возвращает результат InstancedStruct.GetScriptStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает InstancedStruct.GetScriptStruct()
```

<a id="sym-1252886"></a>

## TInstancedStruct::GetMemory

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 429 · function

```
const uint8 * TInstancedStruct::GetMemory() const
```

Возвращает результат InstancedStruct.GetMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает InstancedStruct.GetMemory()
```

<a id="sym-1252887"></a>

## TInstancedStruct::Reset

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 435 · function

```
void TInstancedStruct::Reset()
```

Передаёт управление InstancedStruct.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает InstancedStruct.Reset()
```

<a id="sym-1252888"></a>

## TInstancedStruct::Get

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 442 · function

```
const T & TInstancedStruct::Get() const
```

Границы Ctags · строки 442–445

```
444 Возвращает InstancedStruct.Get<T>()
```

<a id="sym-1252889"></a>

## TInstancedStruct::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 449 · function

```
const T * TInstancedStruct::GetPtr() const
```

AST · строки 449–452

```
451 Возвращает UE::StructUtils::GetStructPtr<T, BaseStructT>(InstancedStruct.GetScriptStruct(), InstancedStruct.GetMemory())
```

<a id="sym-1252890"></a>

## TInstancedStruct::GetMutableMemory

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 455 · function

```
uint8 * TInstancedStruct::GetMutableMemory()
```

Возвращает результат InstancedStruct.GetMutableMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает InstancedStruct.GetMutableMemory()
```

<a id="sym-1252891"></a>

## TInstancedStruct::GetMutable

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 462 · function

```
T & TInstancedStruct::GetMutable()
```

Границы Ctags · строки 462–465

```
464 Возвращает InstancedStruct.GetMutable<T>()
```

<a id="sym-1252892"></a>

## TInstancedStruct::GetMutablePtr

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 469 · function

```
T * TInstancedStruct::GetMutablePtr()
```

AST · строки 469–472

```
471 Возвращает UE::StructUtils::GetStructPtr<T, BaseStructT>(InstancedStruct.GetScriptStruct(), InstancedStruct.GetMutableMemory())
```

<a id="sym-1252893"></a>

## TInstancedStruct::operator *

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 475 · function

```
UE_REWRITE BaseStructT & TInstancedStruct::operator *()
```

Возвращает результат GetMutablePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 475–478

```
477 Возвращает GetMutablePtr()
```

<a id="sym-1252894"></a>

## TInstancedStruct::operator *

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 481 · function

```
UE_REWRITE const std::decay_t<BaseStructT> & TInstancedStruct::operator *() const
```

Возвращает результат GetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает GetPtr()
```

<a id="sym-1252895"></a>

## TInstancedStruct::operator ->

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 487 · function

```
UE_REWRITE BaseStructT * TInstancedStruct::operator ->()
```

Возвращает результат GetMutablePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает GetMutablePtr()
```

<a id="sym-1252896"></a>

## TInstancedStruct::operator ->

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 493 · function

```
UE_REWRITE const std::decay_t<BaseStructT> * TInstancedStruct::operator ->() const
```

Возвращает результат GetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает GetPtr()
```

<a id="sym-1252897"></a>

## TInstancedStruct::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 499 · function

```
bool TInstancedStruct::IsValid() const
```

Возвращает результат InstancedStruct.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает InstancedStruct.IsValid()
```

<a id="sym-1252898"></a>

## TInstancedStruct::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 506 · function

```
bool TInstancedStruct::operator ==(const TInstancedStruct<T> & Other) const
```

Результат определяет оператор == для левого операнда InstancedStruct и правого операнда Other.InstancedStruct.

AST · строки 506–509

```
508 Возвращает InstancedStruct == Other.InstancedStruct
```

<a id="sym-1252899"></a>

## TInstancedStruct::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 512 · function

```
bool TInstancedStruct::operator !=(const TInstancedStruct<T> & Other) const
```

Результат определяет оператор != для левого операнда InstancedStruct и правого операнда Other.InstancedStruct.

AST · строки 512–515

```
514 Возвращает InstancedStruct != Other.InstancedStruct
```

<a id="sym-1252900"></a>

## TInstancedStruct::AddReferencedObjects

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 517 · function

```
void TInstancedStruct::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление InstancedStruct.AddStructReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает InstancedStruct.AddStructReferencedObjects(Collector)
```

<a id="sym-1252901"></a>

## TInstancedStruct::Serialize

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 522 · function

```
bool TInstancedStruct::Serialize(FArchive & Ar)
```

Возвращает результат InstancedStruct.Serialize с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает InstancedStruct.Serialize(Ar)
```

<a id="sym-1252902"></a>

## TInstancedStruct::NetSerialize

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStruct.h, строка 527 · function

```
bool TInstancedStruct::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

Возвращает результат InstancedStruct.NetSerialize с аргументами Ar, Map, bOutSuccess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает InstancedStruct.NetSerialize(Ar, Map, bOutSuccess)
```

<a id="sym-1252903"></a>

## FInstancedStructContainer::FItem::FItem

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 44 · prototype

```
FInstancedStructContainer::FItem::FItem()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252904"></a>

## FInstancedStructContainer::FItem::FItem

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 45 · function

```
FInstancedStructContainer::FItem::FItem(const UScriptStruct * InScriptStruct,const int32 InOffset)
```

AST · строки 45–45

```
45 Инициализирует — : ScriptStruct(InScriptStruct), Offset(InOffset)
45 Пустое тело функции.
```

<a id="sym-1252905"></a>

## FInstancedStructContainer::FItem::GetStructureSize

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 47 · function

```
int32 FInstancedStructContainer::FItem::GetStructureSize() const
```

AST · строки 47–50

```
49 Возвращает ScriptStruct != nullptr ? ScriptStruct->GetStructureSize() : 0
```

<a id="sym-1252906"></a>

## FInstancedStructContainer::FItem::GetMinAlignment

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 52 · function

```
int32 FInstancedStructContainer::FItem::GetMinAlignment() const
```

AST · строки 52–55

```
54 Возвращает ScriptStruct != nullptr ? ScriptStruct->GetMinAlignment() : 1
```

<a id="sym-1252907"></a>

## FInstancedStructContainer::FItem::GetEndOffset

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 57 · function

```
int32 FInstancedStructContainer::FItem::GetEndOffset() const
```

AST · строки 57–60

```
59 Возвращает Offset + GetStructureSize()
```

<a id="sym-1252908"></a>

## FInstancedStructContainer::FInstancedStructContainer

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 71 · prototype

```
UE_API FInstancedStructContainer::FInstancedStructContainer()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241680)

<a id="sym-1252909"></a>

## FInstancedStructContainer::FInstancedStructContainer

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 72 · prototype

```
UE_API FInstancedStructContainer::FInstancedStructContainer(const FInstancedStructContainer & InOther)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241681)

<a id="sym-1252910"></a>

## FInstancedStructContainer::FInstancedStructContainer

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 73 · prototype

```
UE_API FInstancedStructContainer::FInstancedStructContainer(FInstancedStructContainer && InOther)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241682)

<a id="sym-1252911"></a>

## FInstancedStructContainer::~FInstancedStructContainer

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 75 · function

```
FInstancedStructContainer::~FInstancedStructContainer()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает Empty()
```

<a id="sym-1252912"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 77 · prototype

```
UE_API FInstancedStructContainer & FInstancedStructContainer::operator =(const FInstancedStructContainer & InOther)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241683)

<a id="sym-1252913"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 78 · prototype

```
UE_API FInstancedStructContainer & FInstancedStructContainer::operator =(FInstancedStructContainer && InOther)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241684)

<a id="sym-1252914"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 79 · prototype

```
UE_API FInstancedStructContainer & FInstancedStructContainer::operator =(TConstArrayView<FInstancedStruct> InItems)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241685)

<a id="sym-1252915"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 80 · prototype

```
UE_API FInstancedStructContainer & FInstancedStructContainer::operator =(TConstArrayView<FStructView> InItems)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241686)

<a id="sym-1252916"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 81 · prototype

```
UE_API FInstancedStructContainer & FInstancedStructContainer::operator =(TConstArrayView<FConstStructView> InItems)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241687)

<a id="sym-1252917"></a>

## FInstancedStructContainer::Append

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 84 · prototype

```
UE_API void FInstancedStructContainer::Append(const FInstancedStructContainer & Other)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241688)

Комментарий исходника

```
Appends items to the array.
```

<a id="sym-1252918"></a>

## FInstancedStructContainer::Append

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 85 · prototype

```
UE_API void FInstancedStructContainer::Append(TConstArrayView<FInstancedStruct> NewItemValues)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241689)

<a id="sym-1252919"></a>

## FInstancedStructContainer::Append

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 86 · prototype

```
UE_API void FInstancedStructContainer::Append(TConstArrayView<FConstStructView> NewItemValues)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241690)

<a id="sym-1252920"></a>

## FInstancedStructContainer::InsertAt

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 89 · prototype

```
UE_API void FInstancedStructContainer::InsertAt(const int32 InsertAtIndex,const FInstancedStructContainer & Other)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241691)

Комментарий исходника

```
Insert new items at specified location.
```

<a id="sym-1252921"></a>

## FInstancedStructContainer::InsertAt

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 90 · prototype

```
UE_API void FInstancedStructContainer::InsertAt(const int32 InsertAtIndex,TConstArrayView<FInstancedStruct> ValuesToInsert)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241692)

<a id="sym-1252922"></a>

## FInstancedStructContainer::InsertAt

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 91 · prototype

```
UE_API void FInstancedStructContainer::InsertAt(const int32 InsertAtIndex,TConstArrayView<FStructView> ValuesToInsert)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241693)

<a id="sym-1252923"></a>

## FInstancedStructContainer::InsertAt

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 92 · prototype

```
UE_API void FInstancedStructContainer::InsertAt(const int32 InsertAtIndex,TConstArrayView<FConstStructView> ValuesToInsert)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241694)

<a id="sym-1252924"></a>

## FInstancedStructContainer::RemoveAt

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 95 · prototype

```
UE_API void FInstancedStructContainer::RemoveAt(const int32 RemoveAtIndex,const int32 Count)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241695)

Комментарий исходника

```
Remove items at specific location. Does not change memory allocation.
```

<a id="sym-1252925"></a>

## FInstancedStructContainer::ReserveBytes

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 98 · prototype

```
UE_API void FInstancedStructContainer::ReserveBytes(const int32 NumBytes,const int32 MinAlignment=DefaultMinAlignment)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241696)

Комментарий исходника

```
Reserves at least 'NumBytes' for internal storage.
```

<a id="sym-1252926"></a>

## FInstancedStructContainer::SetNum

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 101 · prototype

```
UE_API void FInstancedStructContainer::SetNum(const int32 NewNum)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241697)

Комментарий исходника

```
Sets the number of items in the array. Note: this can only shrink the array. Does not change memory allocation.
```

<a id="sym-1252927"></a>

## FInstancedStructContainer::GetAllocatedMemory

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 104 · function

```
int32 FInstancedStructContainer::GetAllocatedMemory() const
```

AST · строки 104–104

```
104 Возвращает AllocatedSize
```

<a id="sym-1252928"></a>

## FInstancedStructContainer::Reset

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 107 · prototype

```
UE_API void FInstancedStructContainer::Reset()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241698)

Комментарий исходника

```
Empties the array, destroys entities. Does not change memory allocation.
```

<a id="sym-1252929"></a>

## FInstancedStructContainer::Empty

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 110 · prototype

```
UE_API void FInstancedStructContainer::Empty()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241699)

Комментарий исходника

```
Empties the array, destroys entities. Frees memory.
```

<a id="sym-1252930"></a>

## FInstancedStructContainer::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 113 · function

```
bool FInstancedStructContainer::IsValid() const
```

Результат определяет оператор > для левого операнда NumItems и правого операнда 0.

AST · строки 113–113

```
113 Возвращает NumItems > 0
```

<a id="sym-1252931"></a>

## FInstancedStructContainer::Num

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 116 · function

```
int32 FInstancedStructContainer::Num() const
```

AST · строки 116–116

```
116 Возвращает NumItems
```

<a id="sym-1252932"></a>

## FInstancedStructContainer::IsValidIndex

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 119 · function

```
bool FInstancedStructContainer::IsValidIndex(const int32 Index) const
```

AST · строки 119–119

```
119 Возвращает Index >= 0 && Index < NumItems
```

<a id="sym-1252933"></a>

## FInstancedStructContainer::operator []

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 122 · function

```
FConstStructView FInstancedStructContainer::operator [](const int32 Index) const
```

AST · строки 122–127

```
124 Вызывает check(IsValid() && IsValidIndex(Index))
125 Объявляет — const FItem& Item = GetItem(Index);
126 Возвращает FConstStructView(Item.ScriptStruct, Memory + Item.Offset)
```

<a id="sym-1252934"></a>

## FInstancedStructContainer::operator []

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 130 · function

```
FStructView FInstancedStructContainer::operator [](const int32 Index)
```

AST · строки 130–135

```
132 Вызывает check(IsValid() && IsValidIndex(Index))
133 Объявляет — const FItem& Item = GetItem(Index);
134 Возвращает FStructView(Item.ScriptStruct, Memory + Item.Offset)
```

<a id="sym-1252935"></a>

## FInstancedStructContainer::TIterator::operator *

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 158 · function

```
StructViewType FInstancedStructContainer::TIterator::operator *()
```

AST · строки 158–162

```
160 Объявляет — const FItem& Item = Container.GetItem(Index);
161 Возвращает StructViewType(Item.ScriptStruct, Container.Memory + Item.Offset)
```

<a id="sym-1252936"></a>

## FInstancedStructContainer::TIterator::operator ++

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 164 · function

```
TIterator & FInstancedStructContainer::TIterator::operator ++()
```

Границы Ctags · строки 164–168

```
166 Операция — Index++
167 Возвращает *this
```

<a id="sym-1252937"></a>

## FInstancedStructContainer::TIterator::operator --

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 170 · function

```
TIterator & FInstancedStructContainer::TIterator::operator --()
```

Границы Ctags · строки 170–174

```
172 Операция — Index--
173 Возвращает *this
```

<a id="sym-1252938"></a>

## FInstancedStructContainer::TIterator::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 177 · function

```
bool FInstancedStructContainer::TIterator::operator !=(const TIterator & RHS) const
```

Результат определяет оператор != для левого операнда Index и правого операнда RHS.Index.

AST · строки 177–180

```
179 Возвращает Index != RHS.Index
```

<a id="sym-1252939"></a>

## FInstancedStructContainer::TIterator::operator bool

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 183 · function

```
FInstancedStructContainer::TIterator::operator bool() const
```

Возвращает результат Container.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183–186

```
185 Возвращает Container.IsValidIndex(Index)
```

<a id="sym-1252940"></a>

## FInstancedStructContainer::TIterator::GetIndex

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 189 · function

```
int32 FInstancedStructContainer::TIterator::GetIndex() const
```

AST · строки 189–192

```
191 Возвращает Index
```

<a id="sym-1252941"></a>

## FInstancedStructContainer::TIterator::RemoveCurrent

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 195 · function

```
void FInstancedStructContainer::TIterator::RemoveCurrent()
```

AST · строки 195–200

```
197 Операция — static_assert(!std::is_const_v<T>, "Cannot remove on const container.");
198 Вызывает Container.RemoveAt(Index, 1)
199 Операция — Index--
```

<a id="sym-1252942"></a>

## FInstancedStructContainer::TIterator::TIterator

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 203 · function

```
FInstancedStructContainer::TIterator::TIterator(T & InContainer,const int32 InIndex=0)
```

AST · строки 203–207

```
204 Инициализирует — : Container(InContainer) , Index(InIndex)
206 Пустое тело функции.
```

<a id="sym-1252943"></a>

## FInstancedStructContainer::CreateIterator

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 219 · function

```
FIterator FInstancedStructContainer::CreateIterator()
```

Возвращает результат FIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает FIterator(*this, 0)
```

<a id="sym-1252944"></a>

## FInstancedStructContainer::CreateConstIterator

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 221 · function

```
FConstIterator FInstancedStructContainer::CreateConstIterator() const
```

Возвращает результат FConstIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает FConstIterator(*this, 0)
```

<a id="sym-1252945"></a>

## FInstancedStructContainer::begin

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 224 · function

```
FIterator FInstancedStructContainer::begin()
```

Возвращает результат FIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает FIterator(*this, 0)
```

<a id="sym-1252946"></a>

## FInstancedStructContainer::end

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 225 · function

```
FIterator FInstancedStructContainer::end()
```

Возвращает результат FIterator с аргументами *this, NumItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает FIterator(*this, NumItems)
```

<a id="sym-1252947"></a>

## FInstancedStructContainer::begin

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 227 · function

```
FConstIterator FInstancedStructContainer::begin() const
```

Возвращает результат FConstIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает FConstIterator(*this, 0)
```

<a id="sym-1252948"></a>

## FInstancedStructContainer::end

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 228 · function

```
FConstIterator FInstancedStructContainer::end() const
```

Возвращает результат FConstIterator с аргументами *this, NumItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает FConstIterator(*this, NumItems)
```

<a id="sym-1252949"></a>

## FInstancedStructContainer::AddStructReferencedObjects

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 231 · prototype

```
UE_API void FInstancedStructContainer::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241700)

Комментарий исходника

```
Type traits
```

<a id="sym-1252950"></a>

## FInstancedStructContainer::Identical

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 232 · prototype

```
UE_API bool FInstancedStructContainer::Identical(const FInstancedStructContainer * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241701)

<a id="sym-1252951"></a>

## FInstancedStructContainer::Serialize

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 233 · prototype

```
UE_API bool FInstancedStructContainer::Serialize(FArchive & Ar,UStruct * DefaultsStruct=nullptr,const void * Defaults=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241702)

<a id="sym-1252952"></a>

## FInstancedStructContainer::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 234 · prototype

```
UE_API void FInstancedStructContainer::GetPreloadDependencies(TArray<UObject * > & OutDeps) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241704)

<a id="sym-1252953"></a>

## FInstancedStructContainer::ExportTextItem

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 235 · prototype

```
UE_API bool FInstancedStructContainer::ExportTextItem(FString & ValueStr,FInstancedStructContainer const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241705)

<a id="sym-1252954"></a>

## FInstancedStructContainer::ImportTextItem

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 236 · prototype

```
UE_API bool FInstancedStructContainer::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241706)

<a id="sym-1252955"></a>

## FInstancedStructContainer::GetItemOffset

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 247 · function

```
int32 FInstancedStructContainer::GetItemOffset(const int32 Index) const
```

AST · строки 247–251

```
249 Вызывает check(NumItems > 0 && Index < NumItems)
250 Возвращает AllocatedSize - ((Index + 1) * ItemStride)
```

<a id="sym-1252956"></a>

## FInstancedStructContainer::GetItem

Source/Runtime/CoreUObject/Public/StructUtils/InstancedStructContainer.h, строка 254 · function

```
FItem & FInstancedStructContainer::GetItem(const int32 Index) const
```

Границы Ctags · строки 254–259

```
256 Вызывает check(NumItems > 0 && Index < NumItems)
257 Объявляет — const int32 Offset = AllocatedSize - ((Index + 1) * ItemStride);
258 Возвращает *(FItem*)(Memory + Offset)
```

<a id="sym-1252957"></a>

## FPropertyBagContainerTypes::FPropertyBagContainerTypes

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 68 · prototype

```
FPropertyBagContainerTypes::FPropertyBagContainerTypes()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252958"></a>

## FPropertyBagContainerTypes::FPropertyBagContainerTypes

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 70 · function

```
FPropertyBagContainerTypes::FPropertyBagContainerTypes(EPropertyBagContainerType ContainerType)
```

AST · строки 70–76

```
72 Если (ContainerType != EPropertyBagContainerType::None)
74   Вызывает Add(ContainerType)
```

<a id="sym-1252959"></a>

## FPropertyBagContainerTypes::FPropertyBagContainerTypes

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 78 · function

```
FPropertyBagContainerTypes::FPropertyBagContainerTypes(const std::initializer_list<EPropertyBagContainerType> & InTypes)
```

AST · строки 78–87

```
80 Перебор — for (const EPropertyBagContainerType ContainerType : InTypes)
82   Если (ContainerType != EPropertyBagContainerType::None)
84     Вызывает Add(ContainerType)
```

<a id="sym-1252960"></a>

## FPropertyBagContainerTypes::Add

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 89 · function

```
bool FPropertyBagContainerTypes::Add(const EPropertyBagContainerType PropertyBagContainerType)
```

AST · строки 89–103

```
91 Если (ensure(NumContainers < MaxNestedTypes))
93   Если (PropertyBagContainerType != EPropertyBagContainerType::None)
95     Записывает в Types[NumContainers] значение PropertyBagContainerType
96     Операция — NumContainers++
98     Возвращает true
102 Возвращает false
```

<a id="sym-1252961"></a>

## FPropertyBagContainerTypes::Reset

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 105 · function

```
void FPropertyBagContainerTypes::Reset()
```

AST · строки 105–112

```
107 Перебор — for (EPropertyBagContainerType& Type : Types)
109   Записывает в Type значение EPropertyBagContainerType::None
111 Записывает в NumContainers значение 0
```

<a id="sym-1252962"></a>

## FPropertyBagContainerTypes::IsEmpty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 114 · function

```
bool FPropertyBagContainerTypes::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumContainers и правого операнда 0.

AST · строки 114–117

```
116 Возвращает NumContainers == 0
```

<a id="sym-1252963"></a>

## FPropertyBagContainerTypes::Num

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 119 · function

```
uint32 FPropertyBagContainerTypes::Num() const
```

AST · строки 119–122

```
121 Возвращает NumContainers
```

<a id="sym-1252964"></a>

## FPropertyBagContainerTypes::CanAdd

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 124 · function

```
bool FPropertyBagContainerTypes::CanAdd() const
```

Результат определяет оператор < для левого операнда NumContainers и правого операнда MaxNestedTypes.

AST · строки 124–127

```
126 Возвращает NumContainers < MaxNestedTypes
```

<a id="sym-1252965"></a>

## FPropertyBagContainerTypes::GetFirstContainerType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 129 · function

```
EPropertyBagContainerType FPropertyBagContainerTypes::GetFirstContainerType() const
```

AST · строки 129–132

```
131 Возвращает NumContainers > 0 ? Types[0] : EPropertyBagContainerType::None
```

<a id="sym-1252966"></a>

## FPropertyBagContainerTypes::operator [] 

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 134 · function

```
EPropertyBagContainerType FPropertyBagContainerTypes::operator [] (int32 Index) const
```

AST · строки 134–137

```
136 Возвращает ensure(Index < NumContainers) ? Types[Index] : EPropertyBagContainerType::None
```

<a id="sym-1252967"></a>

## FPropertyBagContainerTypes::PopHead

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 139 · prototype

```
UE_API EPropertyBagContainerType FPropertyBagContainerTypes::PopHead()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241742)

<a id="sym-1252968"></a>

## FPropertyBagContainerTypes::Serialize

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 141 · prototype

```
UE_API void FPropertyBagContainerTypes::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241743)

<a id="sym-1252969"></a>

## operator <<

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 143 · function

```
FArchive & operator <<(FArchive & Ar,FPropertyBagContainerTypes & ContainerTypesData)
```

Границы Ctags · строки 143–147

```
145 Вызывает ContainerTypesData.Serialize(Ar)
146 Возвращает Ar
```

<a id="sym-1252970"></a>

## FPropertyBagContainerTypes::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 149 · prototype

```
UE_API bool FPropertyBagContainerTypes::operator ==(const FPropertyBagContainerTypes & Other) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241744)

<a id="sym-1252971"></a>

## FPropertyBagContainerTypes::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 151 · function

```
UE_FORCEINLINE_HINT bool FPropertyBagContainerTypes::operator !=(const FPropertyBagContainerTypes & Other) const
```

AST · строки 151–154

```
153 Возвращает !(Other == *this)
```

<a id="sym-1252972"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 156 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FPropertyBagContainerTypes & PropertyBagContainerTypes)
```

AST · строки 156–159

```
158 Возвращает GetArrayHash(PropertyBagContainerTypes.Types.GetData(), PropertyBagContainerTypes.NumContainers)
```

<a id="sym-1252973"></a>

## FPropertyBagContainerTypes::begin

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 161 · function

```
EPropertyBagContainerType * FPropertyBagContainerTypes::begin()
```

Возвращает результат Types.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает Types.GetData()
```

<a id="sym-1252974"></a>

## FPropertyBagContainerTypes::begin

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 162 · function

```
const EPropertyBagContainerType * FPropertyBagContainerTypes::begin() const
```

Возвращает результат Types.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает Types.GetData()
```

<a id="sym-1252975"></a>

## FPropertyBagContainerTypes::end

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 163 · function

```
EPropertyBagContainerType * FPropertyBagContainerTypes::end()
```

AST · строки 163–163

```
163 Возвращает Types.GetData() + NumContainers
```

<a id="sym-1252976"></a>

## FPropertyBagContainerTypes::end

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 164 · function

```
const EPropertyBagContainerType * FPropertyBagContainerTypes::end() const
```

AST · строки 164–164

```
164 Возвращает Types.GetData() + NumContainers
```

<a id="sym-1252977"></a>

## FPropertyBagPropertyDescMetaData::FPropertyBagPropertyDescMetaData

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 204 · prototype

```
FPropertyBagPropertyDescMetaData::FPropertyBagPropertyDescMetaData()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252978"></a>

## FPropertyBagPropertyDescMetaData::FPropertyBagPropertyDescMetaData

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 205 · function

```
FPropertyBagPropertyDescMetaData::FPropertyBagPropertyDescMetaData(const FName InKey,const FString & InValue)
```

AST · строки 205–209

```
206 Инициализирует — : Key(InKey) , Value(InValue)
208 Пустое тело функции.
```

<a id="sym-1252979"></a>

## FPropertyBagPropertyDescMetaData::Serialize

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 217 · prototype

```
UE_API void FPropertyBagPropertyDescMetaData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241745)

<a id="sym-1252980"></a>

## FPropertyBagPropertyDescMetaData::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 219 · function

```
bool FPropertyBagPropertyDescMetaData::operator ==(const FPropertyBagPropertyDescMetaData & Other) const
```

AST · строки 219–222

```
221 Возвращает Key == Other.Key && Value == Other.Value
```

<a id="sym-1252981"></a>

## operator <<

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 224 · function

```
FArchive & operator <<(FArchive & Ar,FPropertyBagPropertyDescMetaData & PropertyDescMetaData)
```

Границы Ctags · строки 224–228

```
226 Вызывает PropertyDescMetaData.Serialize(Ar)
227 Возвращает Ar
```

<a id="sym-1252982"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 230 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FPropertyBagPropertyDescMetaData & PropertyDescMetaData)
```

AST · строки 230–233

```
232 Возвращает HashCombine(GetTypeHash(PropertyDescMetaData.Key), GetTypeHash(PropertyDescMetaData.Value))
```

<a id="sym-1252983"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 235 · function

```
uint32 GetTypeHash(const TArrayView<const FPropertyBagPropertyDescMetaData> & MetaData)
```

AST · строки 235–243

```
237 Объявляет — uint32 Hash = GetTypeHash(MetaData.Num());
238 Перебор — for (const FPropertyBagPropertyDescMetaData& PropertyDescMetaData : MetaData)
240   Записывает в Hash значение HashCombine(Hash, GetTypeHash(PropertyDescMetaData))
242 Возвращает Hash
```

<a id="sym-1252984"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 245 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TArray<FPropertyBagPropertyDescMetaData> & MetaData)
```

AST · строки 245–248

```
247 Возвращает GetTypeHash(TArrayView<const FPropertyBagPropertyDescMetaData>(MetaData.GetData(), MetaData.Num()))
```

<a id="sym-1252985"></a>

## FPropertyBagPropertyDesc::FPropertyBagPropertyDesc

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 259 · prototype

```
FPropertyBagPropertyDesc::FPropertyBagPropertyDesc()
```

Явное объявление · строки 259–259

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1252986"></a>

## FPropertyBagPropertyDesc::FPropertyBagPropertyDesc

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 260 · prototype

```
UE_API FPropertyBagPropertyDesc::FPropertyBagPropertyDesc(const FName InName,const FProperty * InSourceProperty)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241746)

<a id="sym-1252987"></a>

## FPropertyBagPropertyDesc::FPropertyBagPropertyDesc

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 261 · function

```
FPropertyBagPropertyDesc::FPropertyBagPropertyDesc(const FName InName,const EPropertyBagPropertyType InValueType,const UObject * InValueTypeObject=nullptr)
```

AST · строки 261–266

```
262 Инициализирует — : ValueTypeObject(InValueTypeObject) , Name(InName) , ValueType(InValueType)
265 Пустое тело функции.
```

<a id="sym-1252988"></a>

## FPropertyBagPropertyDesc::FPropertyBagPropertyDesc

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 267 · function

```
FPropertyBagPropertyDesc::FPropertyBagPropertyDesc(const FName InName,const EPropertyBagContainerType InContainerType,const EPropertyBagPropertyType InValueType,const UObject * InValueTypeObject=nullptr,EPropertyFlags InPropertyFlags=CPF_Edit,const EPropertyBagPropertyType InKeyType=EPropertyBagPropertyType::None,const UObject * InKeyTypeObject=nullptr)
```

AST · строки 267–276

```
268 Инициализирует — : ValueTypeObject(InValueTypeObject) , Name(InName) , ValueType(InValueType) , ContainerTypes(InContainerType) , PropertyFlags((uint64)InPropertyFlags) , KeyType(InKeyType) , KeyTypeObject(InKeyTypeObject)
275 Пустое тело функции.
```

<a id="sym-1252989"></a>

## FPropertyBagPropertyDesc::FPropertyBagPropertyDesc

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 278 · function

```
FPropertyBagPropertyDesc::FPropertyBagPropertyDesc(const FName InName,const FPropertyBagContainerTypes & InNestedContainers,const EPropertyBagPropertyType InValueType,const UObject * InValueTypeObject=nullptr,EPropertyFlags InPropertyFlags=CPF_Edit,const EPropertyBagPropertyType InKeyType=EPropertyBagPropertyType::None,const UObject * InKeyTypeObject=nullptr)
```

AST · строки 278–287

```
279 Инициализирует — : ValueTypeObject(InValueTypeObject) , Name(InName) , ValueType(InValueType) , ContainerTypes(InNestedContainers) , PropertyFlags((uint64)InPropertyFlags) , KeyType(InKeyType) , KeyTypeObject(InKeyTypeObject)
286 Пустое тело функции.
```

<a id="sym-1252990"></a>

## FPropertyBagPropertyDesc::CompatibleType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 290 · prototype

```
UE_API bool FPropertyBagPropertyDesc::CompatibleType(const FPropertyBagPropertyDesc & Other) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241755)

Комментарий исходника

```
@return true if the two descriptors have the same type. Object types are compatible if Other can be cast to this type.
```

<a id="sym-1252991"></a>

## FPropertyBagPropertyDesc::IsNumericType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 293 · prototype

```
UE_API bool FPropertyBagPropertyDesc::IsNumericType() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241748)

Комментарий исходника

```
@return true if the property type is numeric (bool, (u)int8, (u)int16, (u)int32, (u)int64, float, double, enum)
```

<a id="sym-1252992"></a>

## FPropertyBagPropertyDesc::IsUnsignedNumericType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 296 · prototype

```
UE_API bool FPropertyBagPropertyDesc::IsUnsignedNumericType() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241749)

Комментарий исходника

```
@return true if the property type is unsigned (uint8, uint16, uint32, uint64)
```

<a id="sym-1252993"></a>

## FPropertyBagPropertyDesc::IsNumericIntegralType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 299 · prototype

```
UE_API bool FPropertyBagPropertyDesc::IsNumericIntegralType() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241750)

Комментарий исходника

```
@return true if the property type is integral ((u)int8, (u)int16, (u)int32, (u)int64)
```

<a id="sym-1252994"></a>

## FPropertyBagPropertyDesc::IsNumericFloatType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 302 · prototype

```
UE_API bool FPropertyBagPropertyDesc::IsNumericFloatType() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241751)

Комментарий исходника

```
@return true if the property type is floating point numeric (float, double)
```

<a id="sym-1252995"></a>

## FPropertyBagPropertyDesc::IsObjectType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 305 · prototype

```
UE_API bool FPropertyBagPropertyDesc::IsObjectType() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241752)

Комментарий исходника

```
@return true if the property type is object or soft object
```

<a id="sym-1252996"></a>

## FPropertyBagPropertyDesc::IsClassType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 308 · prototype

```
UE_API bool FPropertyBagPropertyDesc::IsClassType() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241753)

Комментарий исходника

```
@return true if the property type is class or soft class
```

<a id="sym-1252997"></a>

## FPropertyBagPropertyDesc::GetCachedIndex

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 311 · function

```
int32 FPropertyBagPropertyDesc::GetCachedIndex() const
```

AST · строки 311–311

```
311 Возвращает CachedIndex
```

<a id="sym-1252998"></a>

## FPropertyBagPropertyDesc::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 314 · prototype

```
UE_API bool FPropertyBagPropertyDesc::operator ==(const FPropertyBagPropertyDesc & OtherDesc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241754)

Комментарий исходника

```
@return true if the property bag's unique IDs match
```

<a id="sym-1252999"></a>

## FPropertyBagPropertyDesc::HasMetaData

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 326 · prototype

```
UE_API bool FPropertyBagPropertyDesc::HasMetaData(FName SpecifierName) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241756)

Комментарий исходника

```
@return true if the property has a metadata specifier
```

<a id="sym-1253000"></a>

## FPropertyBagPropertyDesc::SetMetaData

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 329 · prototype

```
UE_API void FPropertyBagPropertyDesc::SetMetaData(FName SpecifierName,const FString & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241758)

Комментарий исходника

```
Set the metadata specifier value. Will add the specifier if it does not exist
```

