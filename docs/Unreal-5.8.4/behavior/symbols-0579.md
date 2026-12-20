# Записи 578001–579000

[По модулям](README.md) · [Предыдущий том](symbols-0578.md) · [Следующий том](symbols-0580.md)

<a id="sym-578001"></a>

## FPCGPointInsertionDelta::FilterCandidates

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 134 · prototype

```
PCGIndexing::FPCGIndexCollection FPCGPointInsertionDelta::FilterCandidates(const UPCGData * InData) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568032)

<a id="sym-578002"></a>

## FPCGPointInsertionDelta::Apply

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePoints.h, строка 135 · prototype

```
bool FPCGPointInsertionDelta::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568033)

<a id="sym-578003"></a>

## FPCGPolygon2DDataDelta::GetDeltaNameStatic

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePolygon.h, строка 15 · prototype

```
FName FPCGPolygon2DDataDelta::GetDeltaNameStatic()
```

[Разбор связанной реализации](symbols-0569.md#sym-568034)

<a id="sym-578004"></a>

## FPCGPolygon2DDataDelta::FilterCandidates

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePolygon.h, строка 18 · prototype

```
PCGIndexing::FPCGIndexCollection FPCGPolygon2DDataDelta::FilterCandidates(const UPCGData * InData) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568035)

Комментарий исходника

```
~ Begin FPCGDeltaBase Interface
```

<a id="sym-578005"></a>

## FPCGPolygon2DDataDelta::Resolve

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePolygon.h, строка 19 · prototype

```
int32 FPCGPolygon2DDataDelta::Resolve(const UPCGData * InData,const PCGIndexing::FPCGIndexCollection & FilteredCandidates,const FPCGDeltaSettings & DeltaSettings) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568036)

<a id="sym-578006"></a>

## FPCGPolygon2DDataDelta::GetDeltaName

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePolygon.h, строка 20 · prototype

```
FName FPCGPolygon2DDataDelta::GetDeltaName() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568037)

<a id="sym-578007"></a>

## FPCGPolygon2DDataDelta::Apply

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePolygon.h, строка 21 · prototype

```
bool FPCGPolygon2DDataDelta::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568038)

<a id="sym-578008"></a>

## FPCGPolygon2DDataDelta::UsesReplacementData

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePolygon.h, строка 22 · function

```
bool FPCGPolygon2DDataDelta::UsesReplacementData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-578009"></a>

## FPCGPolygon2DDataDelta::GetReplacementData

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverridePolygon.h, строка 23 · prototype

```
UPCGData * FPCGPolygon2DDataDelta::GetReplacementData() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568039)

<a id="sym-578010"></a>

## FPCGSplineDataDelta::GetDeltaNameStatic

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideSpline.h, строка 15 · prototype

```
FName FPCGSplineDataDelta::GetDeltaNameStatic()
```

[Разбор связанной реализации](symbols-0569.md#sym-568040)

<a id="sym-578011"></a>

## FPCGSplineDataDelta::FilterCandidates

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideSpline.h, строка 18 · prototype

```
PCGIndexing::FPCGIndexCollection FPCGSplineDataDelta::FilterCandidates(const UPCGData * InData) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568041)

Комментарий исходника

```
~ Begin FPCGDeltaBase Interface
```

<a id="sym-578012"></a>

## FPCGSplineDataDelta::Resolve

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideSpline.h, строка 19 · prototype

```
int32 FPCGSplineDataDelta::Resolve(const UPCGData * InData,const PCGIndexing::FPCGIndexCollection & FilteredCandidates,const FPCGDeltaSettings & DeltaSettings) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568042)

<a id="sym-578013"></a>

## FPCGSplineDataDelta::GetDeltaName

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideSpline.h, строка 20 · prototype

```
FName FPCGSplineDataDelta::GetDeltaName() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568043)

<a id="sym-578014"></a>

## FPCGSplineDataDelta::Apply

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideSpline.h, строка 21 · prototype

```
bool FPCGSplineDataDelta::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568044)

<a id="sym-578015"></a>

## FPCGSplineDataDelta::UsesReplacementData

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideSpline.h, строка 22 · function

```
bool FPCGSplineDataDelta::UsesReplacementData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-578016"></a>

## FPCGSplineDataDelta::GetReplacementData

Plugins/PCG/Source/PCG/Public/Graph/DataOverride/PCGDataOverrideSpline.h, строка 23 · prototype

```
UPCGData * FPCGSplineDataDelta::GetReplacementData() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568045)

<a id="sym-578017"></a>

## IPCGGraphCache::IsEnabled

Plugins/PCG/Source/PCG/Public/Graph/IPCGGraphCache.h, строка 32 · prototype

```
bool IPCGGraphCache::IsEnabled() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-578018"></a>

## IPCGGraphCache::GetFromCache

Plugins/PCG/Source/PCG/Public/Graph/IPCGGraphCache.h, строка 33 · prototype

```
bool IPCGGraphCache::GetFromCache(const FPCGGetFromCacheParams & Params,FPCGDataCollection & OutCollection) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-578019"></a>

## IPCGGraphCache::StoreInCache

Plugins/PCG/Source/PCG/Public/Graph/IPCGGraphCache.h, строка 34 · prototype

```
void IPCGGraphCache::StoreInCache(const FPCGStoreInCacheParams & Params,const FPCGDataCollection & InCollection)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-578020"></a>

## FPCGGPUCompilationContext::FPCGGPUCompilationContext

Plugins/PCG/Source/PCG/Public/Graph/PCGGPUGraphCompilationContext.h, строка 16 · function

```
FPCGGPUCompilationContext::FPCGGPUCompilationContext(FPCGGraphCompiler & InGraphCompiler)
```

AST · строки 16–19

```
17 Инициализирует — : GraphCompiler(InGraphCompiler)
18 Пустое тело функции.
```

<a id="sym-578021"></a>

## FPCGGPUCompilationContext::~FPCGGPUCompilationContext

Plugins/PCG/Source/PCG/Public/Graph/PCGGPUGraphCompilationContext.h, строка 21 · function

```
FPCGGPUCompilationContext::~FPCGGPUCompilationContext()
```

AST · строки 21–43

```
24 Перебор — for (TObjectPtr<UObject>& AsyncObject : AsyncObjects)
26   Если (ensure(AsyncObject->HasAnyInternalFlags(EInternalObjectFlags::Async)))
28     Вызывает AsyncObject->ClearInternalFlags(EInternalObjectFlags::Async)
29     Вызывает ForEachObjectWithOuter( AsyncObject, [&AsyncObjects = AsyncObjects](UObject* SubObject) { if (AsyncObjects.Contains(SubObject)) { return; } SubObject->ClearInternalFlags(EInternalObjectFlags::Async); }, EGetObjectsFlags::IncludeNestedObjects)
```

<a id="sym-578022"></a>

## FPCGGPUCompilationContext::~FPCGGPUCompilationContext::__anon77edef290102

Plugins/PCG/Source/PCG/Public/Graph/PCGGPUGraphCompilationContext.h, строка 32 · function

```
FPCGGPUCompilationContext::~FPCGGPUCompilationContext::__anon77edef290102(UObject* SubObject)
```

Лямбда AST · строки 32–39

```
31 Захват лямбды — [&AsyncObjects = AsyncObjects]
33 Если (AsyncObjects.Contains(SubObject))
35   Завершает вызов без значения
38 Вызывает SubObject->ClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-578023"></a>

## FPCGGPUCompilationContext::NewObject_AnyThread

Plugins/PCG/Source/PCG/Public/Graph/PCGGPUGraphCompilationContext.h, строка 47 · function

```
T * FPCGGPUCompilationContext::NewObject_AnyThread(Args &&...InArgs)
```

AST · строки 47–63

```
49 Если (!IsInGameThread())
51   Объявляет — T* Object = nullptr;
53   Объявляет — FGCScopeGuard Scope;
54   Записывает в Object значение ::NewObject<T>(std::forward<Args>(InArgs)...)
57   Вызывает check(Object)
58   Вызывает AsyncObjects.Add(Object)
59   Возвращает Object
62 Возвращает ::NewObject<T>(std::forward<Args>(InArgs)...)
```

<a id="sym-578024"></a>

## FPCGGPUCompilationContext::GetGraphCompiler

Plugins/PCG/Source/PCG/Public/Graph/PCGGPUGraphCompilationContext.h, строка 65 · function

```
FPCGGraphCompiler & FPCGGPUCompilationContext::GetGraphCompiler()
```

Границы Ctags · строки 65–65

```
65 Возвращает GraphCompiler
```

<a id="sym-578025"></a>

## FPCGGPUCompilationContext::GetCompiledComputeGraphs

Plugins/PCG/Source/PCG/Public/Graph/PCGGPUGraphCompilationContext.h, строка 66 · function

```
TArray<TObjectPtr<UPCGComputeGraph>> & FPCGGPUCompilationContext::GetCompiledComputeGraphs()
```

Границы Ctags · строки 66–66

```
66 Возвращает CompiledComputeGraphs
```

<a id="sym-578026"></a>

## FPCGGPUCompilationContext::GetStaticAttributeTable

Plugins/PCG/Source/PCG/Public/Graph/PCGGPUGraphCompilationContext.h, строка 68 · function

```
const FPCGKernelAttributeTable * FPCGGPUCompilationContext::GetStaticAttributeTable()
```

AST · строки 68–68

```
68 Возвращает StaticAttributeTable
```

<a id="sym-578027"></a>

## FPCGGPUCompilationContext::SetStaticAttributeTable

Plugins/PCG/Source/PCG/Public/Graph/PCGGPUGraphCompilationContext.h, строка 69 · function

```
void FPCGGPUCompilationContext::SetStaticAttributeTable(const FPCGKernelAttributeTable * InStaticAttributeTable)
```

Выполняет присваивание StaticAttributeTable из InStaticAttributeTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в StaticAttributeTable значение InStaticAttributeTable
```

<a id="sym-578028"></a>

## FPCGGPUCompilationContext::AddCompiledComputeGraph

Plugins/PCG/Source/PCG/Public/Graph/PCGGPUGraphCompilationContext.h, строка 72 · function

```
int32 FPCGGPUCompilationContext::AddCompiledComputeGraph(TObjectPtr<UPCGComputeGraph> NewComputeGraph)
```

Возвращает результат CompiledComputeGraphs.Add с аргументами NewComputeGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает CompiledComputeGraphs.Add(NewComputeGraph)
```

<a id="sym-578029"></a>

## FPCGPerExecutionCacheData::FPCGPerExecutionCacheData

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 20 · prototype

```
FPCGPerExecutionCacheData::FPCGPerExecutionCacheData()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578030"></a>

## FPCGPerExecutionCacheData::~FPCGPerExecutionCacheData

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 21 · prototype

```
FPCGPerExecutionCacheData::~FPCGPerExecutionCacheData()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578031"></a>

## FPCGPerExecutionCacheData::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 23 · function

```
void FPCGPerExecutionCacheData::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-578032"></a>

## FPCGPerExecutionCachePCGData::FPCGPerExecutionCachePCGData

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 33 · prototype

```
FPCGPerExecutionCachePCGData::FPCGPerExecutionCachePCGData()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578033"></a>

## FPCGPerExecutionCachePCGData::FPCGPerExecutionCachePCGData

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 34 · function

```
FPCGPerExecutionCachePCGData::FPCGPerExecutionCachePCGData(ValueType InData)
```

AST · строки 34–37

```
35 Инициализирует — : Data(InData)
36 Пустое тело функции.
```

<a id="sym-578034"></a>

## FPCGPerExecutionCachePCGData::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 39 · prototype

```
void FPCGPerExecutionCachePCGData::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0569.md#sym-568490)

<a id="sym-578035"></a>

## FPCGPerExecutionCachePCGData::GetValue

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 41 · function

```
ValueType FPCGPerExecutionCachePCGData::GetValue() const
```

AST · строки 41–41

```
41 Возвращает Data
```

<a id="sym-578036"></a>

## FPCGPerExecutionCacheBounds::FPCGPerExecutionCacheBounds

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 54 · prototype

```
FPCGPerExecutionCacheBounds::FPCGPerExecutionCacheBounds()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578037"></a>

## FPCGPerExecutionCacheBounds::FPCGPerExecutionCacheBounds

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 55 · function

```
FPCGPerExecutionCacheBounds::FPCGPerExecutionCacheBounds(const ValueType & InBounds)
```

AST · строки 55–58

```
56 Инициализирует — : Bounds(InBounds)
57 Пустое тело функции.
```

<a id="sym-578038"></a>

## FPCGPerExecutionCacheBounds::GetValue

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 60 · function

```
const ValueType & FPCGPerExecutionCacheBounds::GetValue() const
```

Границы Ctags · строки 60–60

```
60 Возвращает Bounds
```

<a id="sym-578039"></a>

## TPCGPerExecutionCacheId::TPCGPerExecutionCacheId

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 73 · function

```
TPCGPerExecutionCacheId::TPCGPerExecutionCacheId(FGuid InGuid,const TCHAR * InDebugName=nullptr)
```

AST · строки 73–73

```
73 Инициализирует — : Guid(InGuid), DebugName(InDebugName)
73 Пустое тело функции.
```

<a id="sym-578040"></a>

## FPCGPerExecutionCacheEntry::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 93 · prototype

```
void FPCGPerExecutionCacheEntry::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0569.md#sym-568489)

<a id="sym-578041"></a>

## FPCGPerExecutionCache::GetExecutionCacheEntry

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 103 · prototype

```
TOptional<typename T::ValueType> FPCGPerExecutionCache::GetExecutionCacheEntry(const IPCGGraphExecutionSource * InSource,TPCGPerExecutionCacheId<T> InCacheId)
```

[Разбор связанной реализации](symbols-0579.md#sym-578046)

Комментарий исходника

```
Returns the cached value for the source's current task, unset otherwise.
 T is deduced from InCacheId — mismatched IDs are a compile error.
```

<a id="sym-578042"></a>

## FPCGPerExecutionCache::SetExecutionCacheEntry

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 107 · prototype

```
void FPCGPerExecutionCache::SetExecutionCacheEntry(const IPCGGraphExecutionSource * InSource,TPCGPerExecutionCacheId<T> InCacheId,typename T::ValueType InValue,bool bInValidateWritable=true,bool bEnableLogging=false)
```

[Разбор связанной реализации](symbols-0579.md#sym-578047)

Комментарий исходника

```
Stores a new value for the source's current task and typed ID. Asserts if the slot is already occupied.
```

<a id="sym-578043"></a>

## FPCGPerExecutionCache::GetOrCreateExecutionCacheValue

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 113 · prototype

```
T::ValueType FPCGPerExecutionCache::GetOrCreateExecutionCacheValue(const IPCGGraphExecutionSource * InSource,TPCGPerExecutionCacheId<T> InCacheId,const FuncType & InMakeEntry,bool bInValidateWritable=true,bool bEnableLogging=false)
```

[Разбор связанной реализации](symbols-0579.md#sym-578048)

Комментарий исходника

```
Returns the cached value if present, otherwise calls InMakeEntry() to produce one.
 If the source's task is valid the produced value is stored in the cache before returning.
 InMakeEntry must return T::ValueType by value.
```

<a id="sym-578044"></a>

## FPCGPerExecutionCache::Clear

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 115 · prototype

```
void FPCGPerExecutionCache::Clear()
```

[Разбор связанной реализации](symbols-0569.md#sym-568487)

<a id="sym-578045"></a>

## FPCGPerExecutionCache::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 116 · prototype

```
void FPCGPerExecutionCache::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0569.md#sym-568488)

<a id="sym-578046"></a>

## FPCGPerExecutionCache::GetExecutionCacheEntry

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 124 · function

```
TOptional<typename T::ValueType> FPCGPerExecutionCache::GetExecutionCacheEntry(const IPCGGraphExecutionSource * InSource,TPCGPerExecutionCacheId<T> InCacheId)
```

AST · строки 124–143

```
126 Вызывает check(InSource)
127 Объявляет — const FPCGTaskId TaskId = InSource->GetExecutionState().GetGenerationTaskId();
128 Если (TaskId != InvalidPCGTaskId)
130   Объявляет — PCG::TSharedScopeLock ReadLock(Lock, !Lock.IsLockedByCurrentThread());
131   Если (FPCGPerExecutionCacheEntry* Entry = Entries.Find(TaskId))
133     Если (TInstancedStruct<FPCGPerExecutionCacheData>* StructData = Entry->Data.Find(InCacheId.Guid))
135       Если (StructData->IsValid())
137         Возвращает StructData->Get<T>().GetValue()
142 Возвращает {}
```

<a id="sym-578047"></a>

## FPCGPerExecutionCache::SetExecutionCacheEntry

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 146 · function

```
void FPCGPerExecutionCache::SetExecutionCacheEntry(const IPCGGraphExecutionSource * InSource,TPCGPerExecutionCacheId<T> InCacheId,typename T::ValueType InValue,bool bValidateWritable,bool bEnableLogging)
```

AST · строки 146–168

```
148 Вызывает check(InSource)
149 Объявляет — const FPCGTaskId TaskId = InSource->GetExecutionState().GetGenerationTaskId();
150 Если (TaskId != InvalidPCGTaskId)
152   Объявляет — PCG::TUniqueScopeLock WriteLock(Lock);
153   Объявляет — FPCGPerExecutionCacheEntry& Entry = Entries.FindOrAdd(TaskId);
154   Объявляет — TInstancedStruct<FPCGPerExecutionCacheData>& StructData = Entry.Data.FindOrAdd(InCacheId.Guid);
155   Вызывает check(!StructData.IsValid())
157   Если (bValidateWritable)
159     Вызывает PCG_EXECUTION_CACHE_VALIDATION_CHECK(InSource)
162   Вызывает StructData.InitializeAs<T>(InValue)
164   Вызывает UE_CLOGF(bEnableLogging, LogPCG, Log, "         [%ls] CACHE SET %ls", *InSource->GetExecutionState().GetDebugName(), InCacheId.DebugName ? InCacheId.DebugName : TEXT("unknown"))
```

<a id="sym-578048"></a>

## FPCGPerExecutionCache::GetOrCreateExecutionCacheValue

Plugins/PCG/Source/PCG/Public/Graph/PCGGraphPerExecutionCache.h, строка 171 · function

```
T::ValueType FPCGPerExecutionCache::GetOrCreateExecutionCacheValue(const IPCGGraphExecutionSource * InSource,TPCGPerExecutionCacheId<T> InCacheId,const FuncType & InMakeEntry,bool bValidateWritable,bool bEnableLogging)
```

AST · строки 171–217

```
173 Вызывает check(InSource)
174 Объявляет — const FPCGTaskId TaskId = InSource->GetExecutionState().GetGenerationTaskId();
175 Если (TaskId != InvalidPCGTaskId)
178   Объявляет — PCG::TSharedScopeLock ReadLock(Lock, !Lock.IsLockedByCurrentThread());
179   Если (FPCGPerExecutionCacheEntry* Entry = Entries.Find(TaskId))
181     Если (TInstancedStruct<FPCGPerExecutionCacheData>* StructData = Entry->Data.Find(InCacheId.Guid))
183       Если (StructData->IsValid())
185         Возвращает StructData->GetMutable<T>().GetValue()
191   Объявляет — PCG::TUniqueScopeLock WriteLock(Lock);
192   Объявляет — FPCGPerExecutionCacheEntry* Entry = &Entries.FindOrAdd(TaskId);
193   Объявляет — TInstancedStruct<FPCGPerExecutionCacheData>* StructData = &Entry->Data.FindOrAdd(InCacheId.Guid);
194   Если (!StructData->IsValid())
196     Если (bValidateWritable)
198       Вызывает PCG_EXECUTION_CACHE_VALIDATION_CHECK(InSource)
201     Объявляет — typename T::ValueType EntryValue = InMakeEntry();
205     Записывает в Entry значение &Entries.FindChecked(TaskId)
206     Записывает в StructData значение &Entry->Data.FindChecked(InCacheId.Guid)
208     Вызывает StructData->InitializeAs<T>(MoveTemp(EntryValue))
210     Вызывает UE_CLOGF(bEnableLogging, LogPCG, Log, "         [%ls] CACHE SET %ls", *InSource->GetExecutionState().GetDebugName(), InCacheId.DebugName ? InCacheId.DebugName : TEXT("unknown"))
214   Возвращает StructData->GetMutable<T>().GetValue()
216 Возвращает InMakeEntry()
```

<a id="sym-578049"></a>

## T::StaticStruct

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 12 · prototype

```
T::StaticStruct()
```

Комментарий исходника

```
Concept for guaranteeing compatible script struct types for the source data types.
```

<a id="sym-578050"></a>

## FPCGSourceDataStorageKey::FPCGSourceDataStorageKey

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 23 · prototype

```
FPCGSourceDataStorageKey::FPCGSourceDataStorageKey()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578051"></a>

## FPCGSourceDataStorageKey::FPCGSourceDataStorageKey

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 24 · prototype

```
FPCGSourceDataStorageKey::FPCGSourceDataStorageKey(FName InLabel,uint64 InHash=0u)
```

[Разбор связанной реализации](symbols-0569.md#sym-568542)

<a id="sym-578052"></a>

## FPCGSourceDataStorageKey::operator ==

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 26 · prototype

```
bool FPCGSourceDataStorageKey::operator ==(const FPCGSourceDataStorageKey & Other) const
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578053"></a>

## FPCGSourceDataStorageValue::GetAs

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 50 · prototype

```
FConstSharedStruct FPCGSourceDataStorageValue::GetAs() const
```

[Разбор связанной реализации](symbols-0579.md#sym-578073)

<a id="sym-578054"></a>

## FPCGSourceDataStorageValue::GetAsMutable

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 53 · prototype

```
FSharedStruct FPCGSourceDataStorageValue::GetAsMutable()
```

[Разбор связанной реализации](symbols-0579.md#sym-578074)

<a id="sym-578055"></a>

## FPCGSourceDataContainer::FPCGSourceDataContainer

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 65 · prototype

```
FPCGSourceDataContainer::FPCGSourceDataContainer()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578056"></a>

## FPCGSourceDataContainer::~FPCGSourceDataContainer

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 66 · prototype

```
FPCGSourceDataContainer::~FPCGSourceDataContainer()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578057"></a>

## FPCGSourceDataContainer::FPCGSourceDataContainer

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 69 · prototype

```
FPCGSourceDataContainer::FPCGSourceDataContainer(const FPCGSourceDataContainer & Other)
```

[Разбор связанной реализации](symbols-0569.md#sym-568543)

Комментарий исходника

```
Required by USTRUCT
NOT THREAD SAFE: These must only be called from a single thread with no concurrent readers/writers.
```

<a id="sym-578058"></a>

## FPCGSourceDataContainer::FPCGSourceDataContainer

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 70 · prototype

```
FPCGSourceDataContainer::FPCGSourceDataContainer(FPCGSourceDataContainer && Other)
```

[Разбор связанной реализации](symbols-0569.md#sym-568544)

<a id="sym-578059"></a>

## FPCGSourceDataContainer::operator =

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 71 · prototype

```
FPCGSourceDataContainer & FPCGSourceDataContainer::operator =(const FPCGSourceDataContainer & Other)
```

[Разбор связанной реализации](symbols-0569.md#sym-568548)

<a id="sym-578060"></a>

## FPCGSourceDataContainer::operator =

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 72 · prototype

```
FPCGSourceDataContainer & FPCGSourceDataContainer::operator =(FPCGSourceDataContainer && Other)
```

[Разбор связанной реализации](symbols-0569.md#sym-568545)

<a id="sym-578061"></a>

## FPCGSourceDataContainer::Serialize

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 75 · prototype

```
bool FPCGSourceDataContainer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0569.md#sym-568546)

Комментарий исходника

```
Custom serialization for the container. Serializes type-erased FSharedStruct payloads via FInstancedStruct.
```

<a id="sym-578062"></a>

## FPCGSourceDataContainer::Store

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 80 · prototype

```
void FPCGSourceDataContainer::Store(const FPCGSourceDataStorageKey & DataKey,const T & Data)
```

[Разбор связанной реализации](symbols-0579.md#sym-578075)

Комментарий исходника

```
Store data of type T within the storage container.
```

<a id="sym-578063"></a>

## FPCGSourceDataContainer::Remove

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 83 · prototype

```
bool FPCGSourceDataContainer::Remove(const FPCGSourceDataStorageKey & DataKey)
```

[Разбор связанной реализации](symbols-0569.md#sym-568549)

Комментарий исходника

```
Remove the data attached to a specific Data Key.
```

<a id="sym-578064"></a>

## FPCGSourceDataContainer::GetMutable

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 87 · prototype

```
FSharedStruct FPCGSourceDataContainer::GetMutable(const FPCGSourceDataStorageKey & DataKey)
```

[Разбор связанной реализации](symbols-0579.md#sym-578076)

Комментарий исходника

```
Get a mutable shared reference to stored data by type. Returns an empty FSharedStruct if key or type doesn't exist.
```

<a id="sym-578065"></a>

## FPCGSourceDataContainer::MarkDirty

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 90 · prototype

```
void FPCGSourceDataContainer::MarkDirty()
```

[Разбор связанной реализации](symbols-0569.md#sym-568550)

Комментарий исходника

```
Mark the container dirty to invalidate the Crc cache.
```

<a id="sym-578066"></a>

## FPCGSourceDataContainer::SetShouldAutoDirty

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 93 · prototype

```
void FPCGSourceDataContainer::SetShouldAutoDirty(bool bShouldAutoDirty)
```

[Разбор связанной реализации](symbols-0569.md#sym-568551)

Комментарий исходника

```
Set the container to automatically dirty to invalidate the Crc cache.
```

<a id="sym-578067"></a>

## FPCGSourceDataContainer::Empty

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 96 · prototype

```
void FPCGSourceDataContainer::Empty()
```

[Разбор связанной реализации](symbols-0569.md#sym-568552)

Комментарий исходника

```
Empty the contents of the container.
```

<a id="sym-578068"></a>

## FPCGSourceDataContainer::GetDirtyGeneration

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 100 · prototype

```
uint32 FPCGSourceDataContainer::GetDirtyGeneration() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568553)

Комментарий исходника

```
Get the dirty generation value for Crc combination.
```

<a id="sym-578069"></a>

## FPCGSourceDataContainer::Num

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 103 · prototype

```
int32 FPCGSourceDataContainer::Num() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568554)

Комментарий исходника

```
Get the number of storage values.
```

<a id="sym-578070"></a>

## FPCGSourceDataContainer::IsEmpty

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 106 · prototype

```
bool FPCGSourceDataContainer::IsEmpty() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568555)

Комментарий исходника

```
True if the storage is empty.
```

<a id="sym-578071"></a>

## FPCGSourceDataContainer::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 109 · prototype

```
void FPCGSourceDataContainer::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568547)

Комментарий исходника

```
Report referenced UObjects from all stored shared structs to the GC.
```

<a id="sym-578072"></a>

## FPCGSourceDataContainer::Get

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 113 · prototype

```
FConstSharedStruct FPCGSourceDataContainer::Get(const FPCGSourceDataStorageKey & DataKey) const
```

[Разбор связанной реализации](symbols-0579.md#sym-578077)

Комментарий исходника

```
Get a const shared reference to stored data by type. Returns an empty FConstSharedStruct if key or type doesn't exist.
```

<a id="sym-578073"></a>

## FPCGSourceDataStorageValue::GetAs

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 141 · function

```
FConstSharedStruct FPCGSourceDataStorageValue::GetAs() const
```

AST · строки 141–153

```
143 Ветка препроцессора — #if WITH_EDITOR
144   Если (!(Data.GetPtr<T>() || !Data.IsValid()))
146     Объявляет — const FString RequestedType = T::StaticStruct()->GetName();
147     Объявляет — const FString StoredType = Data.GetScriptStruct()->GetName();
148     Вызывает UE_LOGF(LogPCG, Error, "FPCGSourceDataStorageValue type mismatch: requested '%ls', stored '%ls'", *RequestedType, *StoredType)
149     Возвращает {}
152 Возвращает FConstSharedStruct(Data)
```

<a id="sym-578074"></a>

## FPCGSourceDataStorageValue::GetAsMutable

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 156 · function

```
FSharedStruct FPCGSourceDataStorageValue::GetAsMutable()
```

AST · строки 156–168

```
158 Ветка препроцессора — #if WITH_EDITOR
159   Если (!(Data.GetPtr<T>() || !Data.IsValid()))
161     Объявляет — const FString RequestedType = T::StaticStruct()->GetName();
162     Объявляет — const FString StoredType = Data.GetScriptStruct()->GetName();
163     Вызывает UE_LOGF(LogPCG, Error, "FPCGSourceDataStorageValue type mismatch: requested '%ls', stored '%ls'", *RequestedType, *StoredType)
164     Возвращает {}
167 Возвращает FSharedStruct(Data)
```

<a id="sym-578075"></a>

## FPCGSourceDataContainer::Store

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 172 · function

```
void FPCGSourceDataContainer::Store(const FPCGSourceDataStorageKey & DataKey,const T & Data)
```

AST · строки 172–183

```
174 Объявляет — PCG::TUniqueScopeLock Lock(DataStorageLock);
176 Объявляет — FPCGSourceDataStorageValue& Value = DataStorage.FindOrAdd(DataKey);
177 Записывает в Value.Data значение FSharedStruct::Make(Data)
179 Если (bAutoDirty)
181   Операция — ++DirtyGeneration
```

<a id="sym-578076"></a>

## FPCGSourceDataContainer::GetMutable

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 186 · function

```
FSharedStruct FPCGSourceDataContainer::GetMutable(const FPCGSourceDataStorageKey & DataKey)
```

AST · строки 186–196

```
188 Объявляет — PCG::TSharedScopeLock Lock(DataStorageLock);
190 Если (FPCGSourceDataStorageValue* StoredValue = DataStorage.Find(DataKey))
192   Возвращает StoredValue->GetAsMutable<T>()
195 Возвращает {}
```

<a id="sym-578077"></a>

## FPCGSourceDataContainer::Get

Plugins/PCG/Source/PCG/Public/Graph/PCGSourceDataContainer.h, строка 200 · function

```
FConstSharedStruct FPCGSourceDataContainer::Get(const FPCGSourceDataStorageKey & DataKey) const
```

AST · строки 200–212

```
202 Ветка препроцессора — #if WITH_EDITOR
203   Объявляет — PCG::TSharedScopeLock Lock(DataStorageLock);
206 Если (const FPCGSourceDataStorageValue* Value = DataStorage.Find(DataKey))
208   Возвращает Value->GetAs<T>()
211 Возвращает {}
```

<a id="sym-578078"></a>

## FPCGStackFrame::FPCGStackFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 29 · prototype

```
FPCGStackFrame::FPCGStackFrame()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578079"></a>

## FPCGStackFrame::FPCGStackFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 31 · function

```
FPCGStackFrame::FPCGStackFrame(const UObject * InObject)
```

Передаёт управление SetObject с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает SetObject(InObject)
```

<a id="sym-578080"></a>

## FPCGStackFrame::FPCGStackFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 36 · function

```
FPCGStackFrame::FPCGStackFrame(int32 InLoopIndex)
```

Передаёт управление SetLoopIndex с аргументами InLoopIndex. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает SetLoopIndex(InLoopIndex)
```

<a id="sym-578081"></a>

## FPCGStackFrame::operator ==

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 41 · function

```
bool FPCGStackFrame::operator ==(const FPCGStackFrame & Other) const
```

AST · строки 41–41

```
41 Возвращает Object == Other.Object && LoopIndex == Other.LoopIndex
```

<a id="sym-578082"></a>

## FPCGStackFrame::operator !=

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 42 · function

```
bool FPCGStackFrame::operator !=(const FPCGStackFrame & Other) const
```

AST · строки 42–42

```
42 Возвращает !(*this == Other)
```

<a id="sym-578083"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 44 · function

```
uint32 GetTypeHash(const FPCGStackFrame & In)
```

AST · строки 44–44

```
44 Возвращает In.Hash
```

<a id="sym-578084"></a>

## FPCGStackFrame::IsValid

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 47 · function

```
bool FPCGStackFrame::IsValid() const
```

AST · строки 47–47

```
47 Возвращает LoopIndex != INDEX_NONE || Object.IsValid()
```

<a id="sym-578085"></a>

## FPCGStackFrame::IsLoopIndexFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 50 · function

```
bool FPCGStackFrame::IsLoopIndexFrame() const
```

Возвращает результат Object.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает Object.IsNull()
```

<a id="sym-578086"></a>

## FPCGStackFrame::SetObject

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 52 · function

```
void FPCGStackFrame::SetObject(const UObject * InObject)
```

AST · строки 52–57

```
54 Записывает в Object значение InObject
55 Записывает в LoopIndex значение INDEX_NONE
56 Вызывает ComputeHash()
```

<a id="sym-578087"></a>

## FPCGStackFrame::GetObject_AnyThread

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 60 · function

```
const T * FPCGStackFrame::GetObject_AnyThread() const
```

AST · строки 60–64

```
62 Объявляет — FGCScopeGuard Guard;
63 Возвращает Cast<T>(Object.Get())
```

<a id="sym-578088"></a>

## FPCGStackFrame::GetObject_NoGuard

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 67 · function

```
const T * FPCGStackFrame::GetObject_NoGuard() const
```

AST · строки 67–70

```
69 Возвращает Cast<T>(Object.Get())
```

<a id="sym-578089"></a>

## FPCGStackFrame::GetObject_GameThread

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 73 · function

```
const T * FPCGStackFrame::GetObject_GameThread() const
```

AST · строки 73–77

```
75 Вызывает check(IsInGameThread())
76 Возвращает Cast<T>(Object.Get())
```

<a id="sym-578090"></a>

## FPCGStackFrame::SetLoopIndex

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 79 · function

```
void FPCGStackFrame::SetLoopIndex(int32 InLoopIndex)
```

AST · строки 79–84

```
81 Записывает в Object значение nullptr
82 Записывает в LoopIndex значение InLoopIndex
83 Вызывает ComputeHash()
```

<a id="sym-578091"></a>

## FPCGStackFrame::PostSerialize

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 86 · prototype

```
UE_API void FPCGStackFrame::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0569.md#sym-568557)

<a id="sym-578092"></a>

## FPCGStackFrame::ComputeHash

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 98 · prototype

```
UE_API void FPCGStackFrame::ComputeHash()
```

[Разбор связанной реализации](symbols-0569.md#sym-568558)

<a id="sym-578093"></a>

## FPCGStack::FPCGStack

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 124 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGStack::FPCGStack()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578094"></a>

## FPCGStack::FPCGStack

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 125 · prototype

```
FPCGStack::FPCGStack(const FPCGStack &)
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578095"></a>

## FPCGStack::FPCGStack

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 126 · prototype

```
FPCGStack::FPCGStack(FPCGStack &&)
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578096"></a>

## FPCGStack::operator =

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 127 · prototype

```
FPCGStack & FPCGStack::operator =(const FPCGStack &)
```

Явное объявление · строки 127–127

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578097"></a>

## FPCGStack::operator =

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 128 · prototype

```
FPCGStack & FPCGStack::operator =(FPCGStack &&)
```

Явное объявление · строки 128–128

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578098"></a>

## FPCGStack::GetGraphExecutionTaskId

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 133 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPCGTaskId FPCGStack::GetGraphExecutionTaskId() const
```

AST · строки 133–133

```
133 Возвращает GraphExecutionTaskId
```

<a id="sym-578099"></a>

## FPCGStack::PushFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 136 · function

```
void FPCGStack::PushFrame(const FPCGStackFrame & Frame)
```

Передаёт управление StackFrames.Add с аргументами Frame. Сам вызов записан как отдельная инструкция.

AST · строки 136–136

```
136 Вызывает StackFrames.Add(Frame)
```

<a id="sym-578100"></a>

## FPCGStack::PushFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 137 · function

```
void FPCGStack::PushFrame(const UObject * InFrameObject)
```

Передаёт управление StackFrames.Emplace с аргументами InFrameObject. Сам вызов записан как отдельная инструкция.

AST · строки 137–137

```
137 Вызывает StackFrames.Emplace(InFrameObject)
```

<a id="sym-578101"></a>

## FPCGStack::PushFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 138 · function

```
void FPCGStack::PushFrame(int32 FrameLoopIndex)
```

Передаёт управление StackFrames.Emplace с аргументами FrameLoopIndex. Сам вызов записан как отдельная инструкция.

AST · строки 138–138

```
138 Вызывает StackFrames.Emplace(FrameLoopIndex)
```

<a id="sym-578102"></a>

## FPCGStack::PopFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 141 · prototype

```
UE_API void FPCGStack::PopFrame()
```

[Разбор связанной реализации](symbols-0569.md#sym-568560)

Комментарий исходника

```
Pop frame from the stack.
```

<a id="sym-578103"></a>

## FPCGStack::CreateStackFramePath

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 144 · prototype

```
UE_API bool FPCGStack::CreateStackFramePath(FString & OutString,const UPCGNode * InNode=nullptr,const UPCGPin * InPin=nullptr) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568561)

Комментарий исходника

```
Construct a string version of this stack. Postfixed by optional node/pin if provided.
```

<a id="sym-578104"></a>

## FPCGStack::GetNumGraphLevels

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 147 · prototype

```
UE_API uint32 FPCGStack::GetNumGraphLevels() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568563)

Комментарий исходника

```
Returns how many graphs the stack contains (top level graph stacks will return 1).
```

<a id="sym-578105"></a>

## FPCGStack::BeginsWith

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 150 · prototype

```
UE_API bool FPCGStack::BeginsWith(const FPCGStack & Other) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568564)

Комментарий исходника

```
Returns true if given stack is a prefix of this stack.
```

<a id="sym-578106"></a>

## FPCGStack::GetStackFrames

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 152 · function

```
const TArray<FPCGStackFrame> & FPCGStack::GetStackFrames() const
```

Границы Ctags · строки 152–152

```
152 Возвращает StackFrames
```

<a id="sym-578107"></a>

## FPCGStack::GetStackFramesMutable

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 153 · function

```
TArray<FPCGStackFrame> & FPCGStack::GetStackFramesMutable()
```

Границы Ctags · строки 153–153

```
153 Возвращает StackFrames
```

<a id="sym-578108"></a>

## FPCGStack::GetRootComponent

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 157 · prototype

```
UE_API const UPCGComponent * FPCGStack::GetRootComponent() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568565)

Комментарий исходника

```
Component given by first stack frame.
```

<a id="sym-578109"></a>

## FPCGStack::GetRootSource

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 160 · prototype

```
UE_API const IPCGGraphExecutionSource * FPCGStack::GetRootSource() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568566)

Комментарий исходника

```
Execution source given by first stack frame.
```

<a id="sym-578110"></a>

## FPCGStack::GetRootGraph

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 163 · prototype

```
UE_API const UPCGGraph * FPCGStack::GetRootGraph(int32 * OutRootFrameIndex=nullptr) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568567)

Комментарий исходника

```
First (top) graph frame in stack (or null if no graph frames present).
```

<a id="sym-578111"></a>

## FPCGStack::IsCurrentFrameInRootGraph

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 166 · function

```
bool FPCGStack::IsCurrentFrameInRootGraph() const
```

AST · строки 166–166

```
166 Возвращает GetNumGraphLevels() == 1
```

<a id="sym-578112"></a>

## FPCGStack::GetGraphForCurrentFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 169 · prototype

```
UE_API const UPCGGraph * FPCGStack::GetGraphForCurrentFrame() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568568)

Комментарий исходника

```
Gets the graph from the graph frame closest to the top of the stack (most recent), or null if no such graph present.
```

<a id="sym-578113"></a>

## FPCGStack::GetNearestDynamicSubgraphForCurrentFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 172 · prototype

```
UE_API const UPCGGraph * FPCGStack::GetNearestDynamicSubgraphForCurrentFrame() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568569)

Комментарий исходника

```
Walks up the stack to find nearest dynamic subgraph frame and if found returns the graph.
```

<a id="sym-578114"></a>

## FPCGStack::GetNearestNonInlinedGraphForCurrentFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 175 · prototype

```
UE_API const UPCGGraph * FPCGStack::GetNearestNonInlinedGraphForCurrentFrame() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568570)

Комментарий исходника

```
Walks up the stack to find the nearest non-inlined graph (either dynamic subgraph or the top graph).
```

<a id="sym-578115"></a>

## FPCGStack::GetCurrentFrameNode

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 178 · prototype

```
UE_API const UPCGNode * FPCGStack::GetCurrentFrameNode() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568571)

Комментарий исходника

```
If current frame (top of stack) corresponds to a node returns that node, otherwise returns null.
```

<a id="sym-578116"></a>

## FPCGStack::GetNodeForCurrentFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 181 · prototype

```
UE_API const UPCGNode * FPCGStack::GetNodeForCurrentFrame() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568572)

Комментарий исходника

```
Gets the node from the node frame closest to the top of the stack (most recent), or null if no such node present.
```

<a id="sym-578117"></a>

## FPCGStack::HasObject

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 184 · prototype

```
UE_API bool FPCGStack::HasObject(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568573)

Комментарий исходника

```
Stack has a frame corresponding to the given object.
```

<a id="sym-578118"></a>

## FPCGStack::ReplaceRoot

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 187 · function

```
bool FPCGStack::ReplaceRoot(const TMap<UObject *,UObject * > & ReplacementMap)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 187–187

```
187 Возвращает false
```

<a id="sym-578119"></a>

## FPCGStack::operator ==

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 189 · prototype

```
UE_API bool FPCGStack::operator ==(const FPCGStack & Other) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568575)

<a id="sym-578120"></a>

## FPCGStack::operator !=

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 190 · function

```
bool FPCGStack::operator !=(const FPCGStack & Other) const
```

AST · строки 190–190

```
190 Возвращает !(*this == Other)
```

<a id="sym-578121"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 192 · function

```
uint32 GetTypeHash(const FPCGStack & In)
```

AST · строки 192–202

```
194 Объявляет — uint32 Hash = 0;
196 Перебор — for (const FPCGStackFrame& Frame : In.StackFrames)
198   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Frame))
201 Возвращает Hash
```

<a id="sym-578122"></a>

## FPCGStack::GetCrc

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 204 · prototype

```
UE_API FPCGCrc FPCGStack::GetCrc() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568576)

<a id="sym-578123"></a>

## FPCGStackSharedPtr::FPCGStackSharedPtr

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 227 · prototype

```
FPCGStackSharedPtr::FPCGStackSharedPtr()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578124"></a>

## FPCGStackSharedPtr::FPCGStackSharedPtr

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 228 · function

```
FPCGStackSharedPtr::FPCGStackSharedPtr(TSharedPtr<FPCGStack> && Other)
```

AST · строки 228–228

```
228 Инициализирует — : Super(Other)
228 Пустое тело функции.
```

<a id="sym-578125"></a>

## FPCGStackSharedPtr::operator ==

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 230 · function

```
bool FPCGStackSharedPtr::operator ==(const FPCGStackSharedPtr & Other) const
```

AST · строки 230–240

```
232 Если (IsValid() && Other.IsValid())
234   Возвращает *Get() == *Other.Get()
236 Иначе
238   Возвращает IsValid() == Other.IsValid()
```

<a id="sym-578126"></a>

## FPCGStackSharedPtr::operator !=

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 242 · function

```
bool FPCGStackSharedPtr::operator !=(const FPCGStackSharedPtr & Other) const
```

AST · строки 242–242

```
242 Возвращает !operator==(Other)
```

<a id="sym-578127"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 244 · function

```
uint32 GetTypeHash(const FPCGStackSharedPtr & In)
```

AST · строки 244–254

```
246 Если (In)
248   Возвращает GetTypeHash(*In)
250 Иначе
252   Возвращает 0
```

<a id="sym-578128"></a>

## FPCGStackContext::FPCGStackContext

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 266 · prototype

```
FPCGStackContext::FPCGStackContext()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578129"></a>

## FPCGStackContext::FPCGStackContext

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 268 · prototype

```
UE_API FPCGStackContext::FPCGStackContext(const FPCGStackContext & InStackContext,const FPCGStack & InCommonParentStack)
```

[Разбор связанной реализации](symbols-0569.md#sym-568577)

Комментарий исходника

```
Builds a stack context by prepending the stack context by the common parent stack.
```

<a id="sym-578130"></a>

## FPCGStackContext::GetNumStacks

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 270 · function

```
int32 FPCGStackContext::GetNumStacks() const
```

Возвращает результат Stacks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает Stacks.Num()
```

<a id="sym-578131"></a>

## FPCGStackContext::GetCurrentStackIndex

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 271 · function

```
int32 FPCGStackContext::GetCurrentStackIndex() const
```

AST · строки 271–271

```
271 Возвращает CurrentStackIndex
```

<a id="sym-578132"></a>

## FPCGStackContext::GetStack

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 272 · prototype

```
UE_API const FPCGStack * FPCGStackContext::GetStack(int32 InStackIndex) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568559)

<a id="sym-578133"></a>

## FPCGStackContext::GetStacks

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 273 · function

```
const TArray<FPCGStack> & FPCGStackContext::GetStacks() const
```

Границы Ctags · строки 273–273

```
273 Возвращает Stacks
```

<a id="sym-578134"></a>

## FPCGStackContext::PushFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 276 · prototype

```
UE_API int32 FPCGStackContext::PushFrame(const UObject * InFrameObject)
```

[Разбор связанной реализации](symbols-0569.md#sym-568578)

Комментарий исходника

```
Create a new stack and create a frame from the provided object (typically graph or node pointer). Returns index of newly added stack.
```

<a id="sym-578135"></a>

## FPCGStackContext::PopFrame

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 279 · prototype

```
UE_API int32 FPCGStackContext::PopFrame()
```

[Разбор связанной реализации](symbols-0569.md#sym-568579)

Комментарий исходника

```
Remove a frame from the current stack. Returns current stack index.
```

<a id="sym-578136"></a>

## FPCGStackContext::AppendStacks

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 282 · prototype

```
UE_API void FPCGStackContext::AppendStacks(const FPCGStackContext & InStacks)
```

[Разбор связанной реализации](symbols-0569.md#sym-568581)

Комментарий исходника

```
Takes the current stack and appends each of the stacks in InStacks. Called during compilation when inlining a static subgraph.
```

<a id="sym-578137"></a>

## FPCGStackContext::PrependParentStack

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 285 · prototype

```
UE_API void FPCGStackContext::PrependParentStack(const FPCGStack * InParentStack)
```

[Разбор связанной реализации](symbols-0569.md#sym-568582)

Комментарий исходника

```
Called during execution when invoking a dynamic subgraph, to prepend the caller stack to form the complete callstacks.
```

<a id="sym-578138"></a>

## FPCGStackContext::GetStacksMutable

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 287 · function

```
TArray<FPCGStack> & FPCGStackContext::GetStacksMutable()
```

Границы Ctags · строки 287–287

```
287 Возвращает Stacks
```

<a id="sym-578139"></a>

## FPCGStackContext::operator ==

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 289 · prototype

```
UE_API bool FPCGStackContext::operator ==(const FPCGStackContext & Other) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568583)

<a id="sym-578140"></a>

## FPCGStackContext::GetGraphExecutionTaskId

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 291 · function

```
FPCGTaskId FPCGStackContext::GetGraphExecutionTaskId() const
```

AST · строки 291–291

```
291 Возвращает GraphExecutionTaskId
```

<a id="sym-578141"></a>

## FPCGStackContext::SetGraphExecutionTaskId

Plugins/PCG/Source/PCG/Public/Graph/PCGStackContext.h, строка 294 · prototype

```
UE_API void FPCGStackContext::SetGraphExecutionTaskId(FPCGTaskId InGraphExecutionTaskId)
```

[Разбор связанной реализации](symbols-0569.md#sym-568584)

<a id="sym-578142"></a>

## FPCGGridDescriptor::SetGridSize

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 49 · function

```
FPCGGridDescriptor & FPCGGridDescriptor::SetGridSize(uint32 InGridSize)
```

Границы Ctags · строки 49–49

```
49 Вызывает check(!Hash.IsSet())
49 Записывает в GridSize значение InGridSize
49 Возвращает *this
```

<a id="sym-578143"></a>

## FPCGGridDescriptor::GetGridSize

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 50 · function

```
uint32 FPCGGridDescriptor::GetGridSize() const
```

AST · строки 50–50

```
50 Возвращает GridSize
```

<a id="sym-578144"></a>

## FPCGGridDescriptor::IsUnboundedGrid

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 52 · function

```
bool FPCGGridDescriptor::IsUnboundedGrid() const
```

AST · строки 52–52

```
52 Возвращает GetGridSize() == PCGHiGenGrid::UnboundedGridSize()
```

<a id="sym-578145"></a>

## FPCGGridDescriptor::SetIs2DGrid

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 54 · function

```
FPCGGridDescriptor & FPCGGridDescriptor::SetIs2DGrid(bool bInIs2DGrid)
```

Границы Ctags · строки 54–54

```
54 Вызывает check(!Hash.IsSet())
54 Записывает в bIs2DGrid значение bInIs2DGrid
54 Возвращает *this
```

<a id="sym-578146"></a>

## FPCGGridDescriptor::Is2DGrid

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 55 · function

```
bool FPCGGridDescriptor::Is2DGrid() const
```

AST · строки 55–55

```
55 Возвращает bIs2DGrid
```

<a id="sym-578147"></a>

## FPCGGridDescriptor::SetIsRuntime

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 57 · function

```
FPCGGridDescriptor & FPCGGridDescriptor::SetIsRuntime(bool bInIsRuntime)
```

Границы Ctags · строки 57–57

```
57 Вызывает check(!Hash.IsSet())
57 Записывает в bIsRuntime значение bInIsRuntime
57 Возвращает *this
```

<a id="sym-578148"></a>

## FPCGGridDescriptor::IsRuntime

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 58 · function

```
bool FPCGGridDescriptor::IsRuntime() const
```

AST · строки 58–58

```
58 Возвращает bIsRuntime
```

<a id="sym-578149"></a>

## FPCGGridDescriptor::SetRuntimeHash

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 60 · function

```
FPCGGridDescriptor & FPCGGridDescriptor::SetRuntimeHash(uint32 InRuntimeHash)
```

Границы Ctags · строки 60–60

```
60 Вызывает check(!Hash.IsSet())
60 Записывает в RuntimeHash значение InRuntimeHash
60 Возвращает *this
```

<a id="sym-578150"></a>

## FPCGGridDescriptor::GetRuntimeHash

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 62 · prototype

```
uint32 FPCGGridDescriptor::GetRuntimeHash() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568600)

<a id="sym-578151"></a>

## FPCGGridDescriptor::SetDataLayerAssets

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 64 · prototype

```
FPCGGridDescriptor & FPCGGridDescriptor::SetDataLayerAssets(const TArray<TSoftObjectPtr<UDataLayerAsset>> & InDataLayerAssets)
```

[Разбор связанной реализации](symbols-0569.md#sym-568601)

<a id="sym-578152"></a>

## FPCGGridDescriptor::SetDataLayerAssets

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 65 · prototype

```
FPCGGridDescriptor & FPCGGridDescriptor::SetDataLayerAssets(const TArray<const UDataLayerAsset * > & InDataLayerAssets)
```

[Разбор связанной реализации](symbols-0569.md#sym-568603)

<a id="sym-578153"></a>

## FPCGGridDescriptor::GetDataLayerAssets

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 66 · function

```
const TArray<TSoftObjectPtr<UDataLayerAsset>> & FPCGGridDescriptor::GetDataLayerAssets() const
```

Границы Ctags · строки 66–66

```
66 Возвращает DataLayerAssets
```

<a id="sym-578154"></a>

## FPCGGridDescriptor::GetDataLayerAssets

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 68 · prototype

```
void FPCGGridDescriptor::GetDataLayerAssets(TArray<TSoftObjectPtr<UDataLayerAsset>> & OutDataLayerAssets,const UExternalDataLayerAsset * & OutExternalDataLayerAsset) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568605)

<a id="sym-578155"></a>

## FPCGGridDescriptor::SetHLODLayer

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 70 · function

```
FPCGGridDescriptor & FPCGGridDescriptor::SetHLODLayer(const TSoftObjectPtr<UHLODLayer> & InHLODLayer)
```

Границы Ctags · строки 70–70

```
70 Вызывает check(!Hash.IsSet())
70 Записывает в HLODLayer значение InHLODLayer
70 Возвращает *this
```

<a id="sym-578156"></a>

## FPCGGridDescriptor::GetHLODLayer

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 71 · function

```
const TSoftObjectPtr<UHLODLayer> & FPCGGridDescriptor::GetHLODLayer() const
```

Границы Ctags · строки 71–71

```
71 Возвращает HLODLayer
```

<a id="sym-578157"></a>

## FPCGGridDescriptor::operator ==

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 74 · prototype

```
bool FPCGGridDescriptor::operator ==(const FPCGGridDescriptor & Other) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568598)

<a id="sym-578158"></a>

## FPCGGridDescriptor::operator !=

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 75 · function

```
bool FPCGGridDescriptor::operator !=(const FPCGGridDescriptor & Other) const
```

AST · строки 75–75

```
75 Возвращает !(*this == Other)
```

<a id="sym-578159"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 77 · function

```
uint32 GetTypeHash(const FPCGGridDescriptor & Descriptor)
```

AST · строки 77–85

```
79 Если (!Descriptor.Hash.IsSet())
81   Записывает в Descriptor.Hash значение Descriptor.ComputeHash()
84 Возвращает Descriptor.Hash.GetValue()
```

<a id="sym-578160"></a>

## FPCGGridDescriptor::GetPartitionActorName

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 87 · prototype

```
FString FPCGGridDescriptor::GetPartitionActorName(const FIntVector & GridCoords) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568606)

<a id="sym-578161"></a>

## FPCGGridDescriptor::ComputeHash

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 90 · prototype

```
uint32 FPCGGridDescriptor::ComputeHash() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568599)

<a id="sym-578162"></a>

## FPCGGridDescriptor::GetHiGenGrid

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 97 · function

```
EPCGHiGenGrid FPCGGridDescriptor::GetHiGenGrid() const
```

AST · строки 97–97

```
97 Возвращает PCGHiGenGrid::GridSizeToGrid(GetGridSize())
```

<a id="sym-578163"></a>

## FPCGGridCellDescriptor::FPCGGridCellDescriptor

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 108 · prototype

```
FPCGGridCellDescriptor::FPCGGridCellDescriptor()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578164"></a>

## FPCGGridCellDescriptor::FPCGGridCellDescriptor

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 109 · function

```
FPCGGridCellDescriptor::FPCGGridCellDescriptor(const FPCGGridDescriptor & InDescriptor,const FIntVector & InGridCoords)
```

AST · строки 109–111

```
110 Инициализирует — : Descriptor(InDescriptor), GridCoords(InGridCoords)
111 Пустое тело функции.
```

<a id="sym-578165"></a>

## FPCGGridCellDescriptor::operator ==

Plugins/PCG/Source/PCG/Public/Grid/PCGGridDescriptor.h, строка 120 · prototype

```
bool FPCGGridCellDescriptor::operator ==(const FPCGGridCellDescriptor & InOther) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568607)

<a id="sym-578166"></a>

## PCGLandscapeCache::CalcSafeIndices

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 66 · prototype

```
FSafeIndices PCGLandscapeCache::CalcSafeIndices(FVector2D LocalPosition,int32 Stride)
```

[Разбор связанной реализации](symbols-0569.md#sym-568609)

Комментарий исходника

```
this will ensure all indicies are valid in a Stride*Stride sized array
```

<a id="sym-578167"></a>

## FPCGLandscapeCacheEntry::GetPoint

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 74 · prototype

```
void FPCGLandscapeCacheEntry::GetPoint(int32 PointIndex,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568612)

<a id="sym-578168"></a>

## FPCGLandscapeCacheEntry::GetPointHeightOnly

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 75 · prototype

```
void FPCGLandscapeCacheEntry::GetPointHeightOnly(int32 PointIndex,FPCGPoint & OutPoint) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568613)

<a id="sym-578169"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPoint

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 76 · prototype

```
void FPCGLandscapeCacheEntry::GetInterpolatedPoint(const FVector2D & LocalPoint,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568617)

<a id="sym-578170"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPointMetadataOnly

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 77 · prototype

```
void FPCGLandscapeCacheEntry::GetInterpolatedPointMetadataOnly(const FVector2D & LocalPoint,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568618)

<a id="sym-578171"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPointHeightOnly

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 78 · prototype

```
void FPCGLandscapeCacheEntry::GetInterpolatedPointHeightOnly(const FVector2D & LocalPoint,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568619)

<a id="sym-578172"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedLayerWeights

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 79 · prototype

```
void FPCGLandscapeCacheEntry::GetInterpolatedLayerWeights(const FVector2D & LocalPoint,TArray<FPCGLandscapeLayerWeight> & OutLayerWeights) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568614)

<a id="sym-578173"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPointInternal

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 83 · prototype

```
void FPCGLandscapeCacheEntry::GetInterpolatedPointInternal(const PCGLandscapeCache::FSafeIndices & Indices,FPCGPoint & OutPoint,bool bHeightOnly=false) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568615)

Комментарий исходника

```
Private API to remove boilerplate
```

<a id="sym-578174"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPointMetadataInternal

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 84 · prototype

```
void FPCGLandscapeCacheEntry::GetInterpolatedPointMetadataInternal(const PCGLandscapeCache::FSafeIndices & Indices,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568616)

<a id="sym-578175"></a>

## FPCGLandscapeCacheEntry::TouchAndLoad

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 87 · prototype

```
bool FPCGLandscapeCacheEntry::TouchAndLoad(int32 Touch) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568620)

Комментарий исходника

```
Private API for UPCGLandscapeCache usage
```

<a id="sym-578176"></a>

## FPCGLandscapeCacheEntry::Unload

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 88 · prototype

```
void FPCGLandscapeCacheEntry::Unload()
```

[Разбор связанной реализации](symbols-0569.md#sym-568621)

<a id="sym-578177"></a>

## FPCGLandscapeCacheEntry::GetMemorySize

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 89 · prototype

```
int32 FPCGLandscapeCacheEntry::GetMemorySize() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568622)

<a id="sym-578178"></a>

## FPCGLandscapeCacheEntry::CreateCacheEntry

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 92 · prototype

```
TSharedPtr<FPCGLandscapeCacheEntry> FPCGLandscapeCacheEntry::CreateCacheEntry(ULandscapeInfo * LandscapeInfo,ULandscapeComponent * InComponent)
```

[Разбор связанной реализации](symbols-0569.md#sym-568611)

<a id="sym-578179"></a>

## FPCGLandscapeCacheEntry::Serialize

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 96 · prototype

```
void FPCGLandscapeCacheEntry::Serialize(FArchive & Ar,UObject * Owner,int32 BulkIndex,EPCGLandscapeCacheSerializationContents SerializationContents)
```

[Разбор связанной реализации](symbols-0569.md#sym-568625)

Комментарий исходника

```
Serialize called from the landscape cache
```

<a id="sym-578180"></a>

## FPCGLandscapeCacheEntry::SerializeToBulkData

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 99 · prototype

```
void FPCGLandscapeCacheEntry::SerializeToBulkData(EPCGLandscapeCacheSerializationContents SerializationContents)
```

[Разбор связанной реализации](symbols-0569.md#sym-568623)

Комментарий исходника

```
Internal usage methods
```

<a id="sym-578181"></a>

## FPCGLandscapeCacheEntry::SerializeFromBulkData

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 100 · prototype

```
bool FPCGLandscapeCacheEntry::SerializeFromBulkData() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568624)

<a id="sym-578182"></a>

## UPCGLandscapeCache::BeginDestroy

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 127 · prototype

```
void UPCGLandscapeCache::BeginDestroy()
```

[Разбор связанной реализации](symbols-0569.md#sym-568626)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-578183"></a>

## UPCGLandscapeCache::Serialize

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 128 · prototype

```
void UPCGLandscapeCache::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0569.md#sym-568628)

<a id="sym-578184"></a>

## UPCGLandscapeCache::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 130 · prototype

```
void UPCGLandscapeCache::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0569.md#sym-568627)

<a id="sym-578185"></a>

## UPCGLandscapeCache::Initialize

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 135 · prototype

```
void UPCGLandscapeCache::Initialize()
```

[Разбор связанной реализации](symbols-0569.md#sym-568629)

Комментарий исходника

```
Initialize cache. Can be safely called multiple times.
```

<a id="sym-578186"></a>

## UPCGLandscapeCache::PrimeCache

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 138 · prototype

```
void UPCGLandscapeCache::PrimeCache()
```

[Разбор связанной реализации](symbols-0569.md#sym-568633)

<a id="sym-578187"></a>

## UPCGLandscapeCache::ClearCache

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 141 · prototype

```
void UPCGLandscapeCache::ClearCache()
```

[Разбор связанной реализации](symbols-0569.md#sym-568636)

<a id="sym-578188"></a>

## UPCGLandscapeCache::TakeOwnership

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 143 · prototype

```
void UPCGLandscapeCache::TakeOwnership(UPCGLandscapeCache * InLandscapeCache)
```

[Разбор связанной реализации](symbols-0569.md#sym-568637)

<a id="sym-578189"></a>

## UPCGLandscapeCache::Tick

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 145 · prototype

```
void UPCGLandscapeCache::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0569.md#sym-568631)

<a id="sym-578190"></a>

## UPCGLandscapeCache::AreCacheEntriesReady

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 147 · prototype

```
bool UPCGLandscapeCache::AreCacheEntriesReady(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InMinComponentKey,const FIntPoint & InMaxComponentKey)
```

[Разбор связанной реализации](symbols-0569.md#sym-568638)

<a id="sym-578191"></a>

## UPCGLandscapeCache::GetCacheEntry

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 150 · prototype

```
TSharedPtr<const FPCGLandscapeCacheEntry> UPCGLandscapeCache::GetCacheEntry(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InComponentKey,ALandscapeProxy * InLandscapeProxy=nullptr,bool bInAllowLoadOrCreate=true)
```

[Разбор связанной реализации](symbols-0569.md#sym-568640)

Комментарий исходника

```
Gets landscape cache entry for specified component key
```

<a id="sym-578192"></a>

## UPCGLandscapeCache::PrimeCache

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 153 · prototype

```
void UPCGLandscapeCache::PrimeCache(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InMinComponentKey,const FIntPoint & InMaxComponentKey)
```

[Разбор связанной реализации](symbols-0569.md#sym-568639)

Комментарий исходника

```
Load/Create cache entries between Min/Max component key inclusively
```

<a id="sym-578193"></a>

## UPCGLandscapeCache::GetLayerNames

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 155 · prototype

```
TArray<FName> UPCGLandscapeCache::GetLayerNames(ALandscapeProxy * Landscape)
```

[Разбор связанной реализации](symbols-0569.md#sym-568644)

<a id="sym-578194"></a>

## UPCGLandscapeCache::SampleMetadataOnPoint

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 158 · prototype

```
void UPCGLandscapeCache::SampleMetadataOnPoint(ALandscapeProxy * Landscape,const FTransform & InTransform,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata)
```

[Разбор связанной реализации](symbols-0569.md#sym-568645)

Комментарий исходника

```
Convenience method to get metadata from the landscape for a given pair of landscape and position
```

<a id="sym-578195"></a>

## UPCGLandscapeCache::SetupLandscapeCallbacks

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 173 · prototype

```
void UPCGLandscapeCache::SetupLandscapeCallbacks()
```

[Разбор связанной реализации](symbols-0569.md#sym-568646)

<a id="sym-578196"></a>

## UPCGLandscapeCache::TeardownLandscapeCallbacks

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 174 · prototype

```
void UPCGLandscapeCache::TeardownLandscapeCallbacks()
```

[Разбор связанной реализации](symbols-0569.md#sym-568647)

<a id="sym-578197"></a>

## UPCGLandscapeCache::OnLandscapeChanged

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 175 · prototype

```
void UPCGLandscapeCache::OnLandscapeChanged(ALandscapeProxy * InLandscape,const FLandscapeProxyComponentDataChangedParams & InChangeParams)
```

[Разбор связанной реализации](symbols-0569.md#sym-568648)

<a id="sym-578198"></a>

## UPCGLandscapeCache::OnLandscapeMoved

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 176 · prototype

```
void UPCGLandscapeCache::OnLandscapeMoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-0569.md#sym-568650)

<a id="sym-578199"></a>

## UPCGLandscapeCache::OnLandscapeAdded

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 177 · prototype

```
void UPCGLandscapeCache::OnLandscapeAdded(AActor * Actor)
```

[Разбор связанной реализации](symbols-0569.md#sym-568653)

<a id="sym-578200"></a>

## UPCGLandscapeCache::OnLandscapeDeleted

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 178 · prototype

```
void UPCGLandscapeCache::OnLandscapeDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0569.md#sym-568651)

<a id="sym-578201"></a>

## UPCGLandscapeCache::OnLandscapeLoaded

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 179 · prototype

```
void UPCGLandscapeCache::OnLandscapeLoaded(AActor & Actor)
```

[Разбор связанной реализации](symbols-0569.md#sym-568652)

<a id="sym-578202"></a>

## UPCGLandscapeCache::CacheLayerNames

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 180 · prototype

```
void UPCGLandscapeCache::CacheLayerNames(ALandscapeProxy * InLandscape)
```

[Разбор связанной реализации](symbols-0569.md#sym-568657)

<a id="sym-578203"></a>

## UPCGLandscapeCache::CacheLayerNames

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 181 · prototype

```
void UPCGLandscapeCache::CacheLayerNames()
```

[Разбор связанной реализации](symbols-0569.md#sym-568654)

<a id="sym-578204"></a>

## UPCGLandscapeCache::RemoveComponentFromCache_Unsafe

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 182 · prototype

```
void UPCGLandscapeCache::RemoveComponentFromCache_Unsafe(const ALandscapeProxy * LandscapeProxy)
```

[Разбор связанной реализации](symbols-0569.md#sym-568655)

<a id="sym-578205"></a>

## UPCGLandscapeCache::GetOrCreateCacheEntryInternal

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 185 · prototype

```
TSharedPtr<const FPCGLandscapeCacheEntry> UPCGLandscapeCache::GetOrCreateCacheEntryInternal(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InComponentKey,bool bInAllowLoadOrCreate,bool & bOutValidEntry)
```

[Разбор связанной реализации](symbols-0569.md#sym-568642)

Комментарий исходника

```
Gets (and creates if needed) the cache entry - available only in Editor
```

<a id="sym-578206"></a>

## UPCGLandscapeCache::GetCacheEntryInternal

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 188 · prototype

```
TSharedPtr<const FPCGLandscapeCacheEntry> UPCGLandscapeCache::GetCacheEntryInternal(AActor * InHintActor,const FGuid & InLandscapeGuid,const FIntPoint & InComponentKey,bool bInAllowLoad)
```

[Разбор связанной реализации](symbols-0569.md#sym-568643)

Комментарий исходника

```
Gets landscape cache entry, works both in editor (but does not create) but works in game mode too.
```

<a id="sym-578207"></a>

## UPCGLandscapeCache::GetCacheEntryInternal

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 189 · prototype

```
TSharedPtr<const FPCGLandscapeCacheEntry> UPCGLandscapeCache::GetCacheEntryInternal(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InComponentKey,ALandscapeProxy * InLandscapeProxy,bool bInAllowLoadOrCreate,bool & bOutValidEntry)
```

[Разбор связанной реализации](symbols-0569.md#sym-568641)

<a id="sym-578208"></a>

## UPCGLandscapeCache::CacheMapKey::CacheMapKey

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 198 · function

```
UPCGLandscapeCache::CacheMapKey::CacheMapKey(const FGuid & InLandscapeGuid,const FIntPoint & InCoordinate,const FObjectKey & InWorldKey)
```

AST · строки 198–200

```
199 Инициализирует — : LandscapeGuid(InLandscapeGuid), Coordinate(InCoordinate), WorldKey(InWorldKey)
200 Пустое тело функции.
```

<a id="sym-578209"></a>

## UPCGLandscapeCache::CacheMapKey::CacheMapKey

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 202 · function

```
UPCGLandscapeCache::CacheMapKey::CacheMapKey(const FGuid & InLandscapeGuid,const FIntPoint & InCoordinate,const AActor * InHintActor)
```

AST · строки 202–216

```
203 Инициализирует — : LandscapeGuid(InLandscapeGuid), Coordinate(InCoordinate)
205 Если (InHintActor && InHintActor->GetLevel())
207   Если (InHintActor->GetLevel()->GetWorldPartitionRuntimeCell())
209     Записывает в WorldKey значение FObjectKey(InHintActor->GetLevel()->GetWorldPartitionRuntimeCell()->GetOuterWorld())
211   Иначе
213     Записывает в WorldKey значение FObjectKey(InHintActor->GetTypedOuter<UWorld>())
```

<a id="sym-578210"></a>

## UPCGLandscapeCache::GetTypeHash

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 218 · function

```
uint32 UPCGLandscapeCache::GetTypeHash(const CacheMapKey & Key)
```

AST · строки 218–221

```
220 Возвращает HashCombine(HashCombine(GetTypeHash(Key.LandscapeGuid), GetTypeHash(Key.Coordinate)), GetTypeHash(Key.WorldKey))
```

<a id="sym-578211"></a>

## UPCGLandscapeCache::CacheMapKey::operator ==

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 223 · function

```
bool UPCGLandscapeCache::CacheMapKey::operator ==(const CacheMapKey & Rhs) const
```

AST · строки 223–223

```
223 Возвращает LandscapeGuid == Rhs.LandscapeGuid && Coordinate == Rhs.Coordinate && WorldKey == Rhs.WorldKey
```

<a id="sym-578212"></a>

## UPCGLandscapeCache::UpdateCacheWorldKeys

Plugins/PCG/Source/PCG/Public/Grid/PCGLandscapeCache.h, строка 226 · prototype

```
void UPCGLandscapeCache::UpdateCacheWorldKeys()
```

[Разбор связанной реализации](symbols-0569.md#sym-568630)

<a id="sym-578213"></a>

## APCGPartitionActor::APCGPartitionActor

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 30 · prototype

```
UE_API APCGPartitionActor::APCGPartitionActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0569.md#sym-568658)

<a id="sym-578214"></a>

## APCGPartitionActor::PostLoad

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 33 · prototype

```
UE_API void APCGPartitionActor::PostLoad()
```

[Разбор связанной реализации](symbols-0569.md#sym-568659)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-578215"></a>

## APCGPartitionActor::BeginDestroy

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 34 · prototype

```
UE_API void APCGPartitionActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0569.md#sym-568660)

<a id="sym-578216"></a>

## APCGPartitionActor::Serialize

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 35 · prototype

```
UE_API void APCGPartitionActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0569.md#sym-568661)

<a id="sym-578217"></a>

## APCGPartitionActor::BeginPlay

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 39 · prototype

```
UE_API void APCGPartitionActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0569.md#sym-568665)

Комментарий исходника

```
~Begin AActor Interface
```

<a id="sym-578218"></a>

## APCGPartitionActor::EndPlay

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 40 · prototype

```
UE_API void APCGPartitionActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0569.md#sym-568666)

<a id="sym-578219"></a>

## APCGPartitionActor::GetActorBounds

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 41 · prototype

```
UE_API void APCGPartitionActor::GetActorBounds(bool bOnlyCollidingComponents,FVector & Origin,FVector & BoxExtent,bool bIncludeFromChildActors) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568679)

<a id="sym-578220"></a>

## APCGPartitionActor::PostRegisterAllComponents

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 42 · prototype

```
UE_API void APCGPartitionActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0569.md#sym-568662)

<a id="sym-578221"></a>

## APCGPartitionActor::PostUnregisterAllComponents

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 43 · prototype

```
UE_API void APCGPartitionActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0569.md#sym-568664)

<a id="sym-578222"></a>

## APCGPartitionActor::GetSceneOutlinerParent

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 45 · prototype

```
UE_API AActor * APCGPartitionActor::GetSceneOutlinerParent() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568690)

<a id="sym-578223"></a>

## APCGPartitionActor::ShouldExport

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 46 · function

```
bool APCGPartitionActor::ShouldExport()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-578224"></a>

## APCGPartitionActor::ShouldImport

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 47 · function

```
bool APCGPartitionActor::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-578225"></a>

## APCGPartitionActor::CanEditChange

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 48 · prototype

```
UE_API bool APCGPartitionActor::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568691)

<a id="sym-578226"></a>

## APCGPartitionActor::IsSelectable

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 49 · prototype

```
UE_API bool APCGPartitionActor::IsSelectable() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568692)

<a id="sym-578227"></a>

## APCGPartitionActor::GetDefaultGridSize

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 55 · prototype

```
UE_API uint32 APCGPartitionActor::GetDefaultGridSize(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568667)

Комментарий исходника

```
~Begin APartitionActor Interface
```

<a id="sym-578228"></a>

## APCGPartitionActor::ShouldIncludeGridSizeInLabel

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 56 · function

```
bool APCGPartitionActor::ShouldIncludeGridSizeInLabel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-578229"></a>

## APCGPartitionActor::CreateClassActorDesc

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 57 · prototype

```
UE_API TUniquePtr<class FWorldPartitionActorDesc> APCGPartitionActor::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568668)

<a id="sym-578230"></a>

## APCGPartitionActor::IsUserManaged

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 58 · prototype

```
UE_API bool APCGPartitionActor::IsUserManaged() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568669)

<a id="sym-578231"></a>

## APCGPartitionActor::UpdateUse2DGridIfNeeded

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 62 · prototype

```
UE_API void APCGPartitionActor::UpdateUse2DGridIfNeeded(bool bInUse2DGrid)
```

[Разбор связанной реализации](symbols-0569.md#sym-568670)

Комментарий исходника

```
Called from PCGActorAndComponentMapping in case we are dealing with an older PCGPartitionActor
```

<a id="sym-578232"></a>

## APCGPartitionActor::GetFixedBounds

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 65 · prototype

```
UE_API FBox APCGPartitionActor::GetFixedBounds() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568673)

<a id="sym-578233"></a>

## APCGPartitionActor::GetGridCoord

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 66 · prototype

```
UE_API FIntVector APCGPartitionActor::GetGridCoord() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568674)

<a id="sym-578234"></a>

## APCGPartitionActor::BP_GetPCGGridSize

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 69 · function

```
int64 APCGPartitionActor::BP_GetPCGGridSize() const
```

AST · строки 69–69

```
69 Возвращает (int64)GetPCGGridSize()
```

<a id="sym-578235"></a>

## APCGPartitionActor::GetPCGGridSize

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 71 · function

```
uint32 APCGPartitionActor::GetPCGGridSize() const
```

AST · строки 71–71

```
71 Возвращает PCGGridSize
```

<a id="sym-578236"></a>

## APCGPartitionActor::GetGridDescriptor

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 72 · prototype

```
UE_API FPCGGridDescriptor APCGPartitionActor::GetGridDescriptor() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568675)

<a id="sym-578237"></a>

## APCGPartitionActor::IsUsing2DGrid

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 74 · function

```
bool APCGPartitionActor::IsUsing2DGrid() const
```

AST · строки 74–74

```
74 Возвращает bUse2DGrid
```

<a id="sym-578238"></a>

## APCGPartitionActor::SetToRuntimeGenerated

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 77 · function

```
void APCGPartitionActor::SetToRuntimeGenerated()
```

Выполняет присваивание bIsRuntimeGenerated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в bIsRuntimeGenerated значение true
```

<a id="sym-578239"></a>

## APCGPartitionActor::IsRuntimeGenerated

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 78 · function

```
bool APCGPartitionActor::IsRuntimeGenerated() const
```

AST · строки 78–78

```
78 Возвращает bIsRuntimeGenerated
```

<a id="sym-578240"></a>

## APCGPartitionActor::Teleport

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 81 · prototype

```
UE_API bool APCGPartitionActor::Teleport(const FVector & NewLocation)
```

[Разбор связанной реализации](symbols-0569.md#sym-568676)

Комментарий исходника

```
Forces the actor location to change even if its mobility is static.
```

<a id="sym-578241"></a>

## APCGPartitionActor::RegisterPCG

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 84 · prototype

```
UE_API void APCGPartitionActor::RegisterPCG()
```

[Разбор связанной реализации](symbols-0569.md#sym-568677)

Комментарий исходника

```
Register with the PCG Subsystem.
```

<a id="sym-578242"></a>

## APCGPartitionActor::UnregisterPCG

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 87 · prototype

```
UE_API void APCGPartitionActor::UnregisterPCG()
```

[Разбор связанной реализации](symbols-0569.md#sym-568678)

Комментарий исходника

```
Unregister with the PCG Subsystem.
```

<a id="sym-578243"></a>

## APCGPartitionActor::AddGraphInstance

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 89 · prototype

```
UE_API void APCGPartitionActor::AddGraphInstance(UPCGComponent * OriginalComponent)
```

[Разбор связанной реализации](symbols-0569.md#sym-568685)

<a id="sym-578244"></a>

## APCGPartitionActor::RemapGraphInstance

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 90 · prototype

```
UE_API void APCGPartitionActor::RemapGraphInstance(const UPCGComponent * OldOriginalComponent,UPCGComponent * NewOriginalComponent)
```

[Разбор связанной реализации](symbols-0569.md#sym-568686)

<a id="sym-578245"></a>

## APCGPartitionActor::RemoveGraphInstance

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 91 · prototype

```
UE_API bool APCGPartitionActor::RemoveGraphInstance(UPCGComponent * OriginalComponent)
```

[Разбор связанной реализации](symbols-0569.md#sym-568688)

<a id="sym-578246"></a>

## APCGPartitionActor::RemapLocalComponent

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 94 · prototype

```
void APCGPartitionActor::RemapLocalComponent(UPCGComponent * OldLocalComponent,UPCGComponent * NewLocalComponent)
```

[Разбор связанной реализации](symbols-0569.md#sym-568687)

Комментарий исходника

```
Repoint the local-component mappings when a local component is reinstanced (e.g. OnObjectsReplaced).
```

<a id="sym-578247"></a>

## APCGPartitionActor::CleanupDeadGraphInstances

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 97 · prototype

```
UE_API void APCGPartitionActor::CleanupDeadGraphInstances(bool bRemoveNonNullOnly=false)
```

[Разбор связанной реализации](symbols-0569.md#sym-568683)

<a id="sym-578248"></a>

## APCGPartitionActor::RemoveLocalComponent

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 100 · prototype

```
UE_API void APCGPartitionActor::RemoveLocalComponent(UPCGComponent * LocalComponent)
```

[Разбор связанной реализации](symbols-0569.md#sym-568689)

Комментарий исходника

```
When a local component is destroyed. It calls this function. We make sure we don't keep mappings that are dead.
```

<a id="sym-578249"></a>

## APCGPartitionActor::PostCreation

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 104 · function

```
void APCGPartitionActor::PostCreation(const FGuid & InGridGUID,uint32 InGridSize)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-578250"></a>

## APCGPartitionActor::PostCreation

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 106 · prototype

```
UE_API void APCGPartitionActor::PostCreation(const FPCGGridDescriptor & GridDescriptor)
```

[Разбор связанной реализации](symbols-0569.md#sym-568693)

<a id="sym-578251"></a>

## APCGPartitionActor::IsSafeForDeletion

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 109 · prototype

```
UE_API bool APCGPartitionActor::IsSafeForDeletion() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568694)

Комментарий исходника

```
[Game thread only] Return if the actor is safe for deletion, meaning no generation is currently running on all original components.
```

<a id="sym-578252"></a>

## APCGPartitionActor::HasLocalPCGComponents

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 112 · prototype

```
UE_API bool APCGPartitionActor::HasLocalPCGComponents() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568695)

Комментарий исходника

```
Whether there are any local PCGCompnents on this actor.
```

<a id="sym-578253"></a>

## APCGPartitionActor::GetAllLocalPCGComponents

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 115 · prototype

```
UE_API TSet<TObjectPtr<UPCGComponent>> APCGPartitionActor::GetAllLocalPCGComponents() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568696)

Комментарий исходника

```
Return an array of all the PCGComponents on this actor
```

<a id="sym-578254"></a>

## APCGPartitionActor::GetAllOriginalPCGComponents

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 118 · prototype

```
UE_API TSet<TObjectPtr<UPCGComponent>> APCGPartitionActor::GetAllOriginalPCGComponents() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568697)

Комментарий исходника

```
Return a set of all the PCGComponents linked to this actor
```

<a id="sym-578255"></a>

## APCGPartitionActor::HasGraphInstances

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 121 · function

```
bool APCGPartitionActor::HasGraphInstances() const
```

AST · строки 121–121

```
121 Возвращает LocalToOriginal.Num() > 0
```

<a id="sym-578256"></a>

## APCGPartitionActor::ChangeTransientState

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 124 · prototype

```
UE_API bool APCGPartitionActor::ChangeTransientState(UPCGComponent * OriginalComponent,EPCGEditorDirtyMode EditingMode)
```

[Разбор связанной реализации](symbols-0569.md#sym-568699)

Комментарий исходника

```
Changes transient state for the local component matching the given original component. Returns true if PA becomes empty
```

<a id="sym-578257"></a>

## APCGPartitionActor::GetLocalComponent

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 129 · prototype

```
UE_API UPCGComponent * APCGPartitionActor::GetLocalComponent(const UPCGComponent * OriginalComponent) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568680)

Комментарий исходника

```
TODO: Make this in-editor only; during runtime, we should keep a map of component to bounds/volume only
and preferably precompute the intersection, so this would make it easier/possible to not have the original actor in game version.
```

<a id="sym-578258"></a>

## APCGPartitionActor::GetOriginalComponent

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 132 · prototype

```
UE_API UPCGComponent * APCGPartitionActor::GetOriginalComponent(const UPCGComponent * LocalComponent) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568682)

<a id="sym-578259"></a>

## APCGPartitionActor::CleanupDeadGraphInstancesInternal

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 146 · prototype

```
UE_API bool APCGPartitionActor::CleanupDeadGraphInstancesInternal(bool bCleanupTest=false,TArray<UPCGComponent * > * OutRemovedLocalComponents=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568684)

Комментарий исходника

```
Cleanup graph instances if Original or Local components are invalid. *

@param bCleanupTest					If true, we only test that there are some components to cleanup.
@param OutRemovedLocalComponents		Returns the local components to cleanup if non-null and bCleanupTest is true.
@return True if there are some components to cleanup (when bCleanupTest is true) or if actual cleanup happened (when bCleanupTest is false)
```

<a id="sym-578260"></a>

## APCGPartitionActor::GetSubsystem

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 148 · prototype

```
UE_API UPCGSubsystem * APCGPartitionActor::GetSubsystem() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568698)

<a id="sym-578261"></a>

## APCGPartitionActor::UpdateBoundsComponentExtents

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 152 · prototype

```
UE_API void APCGPartitionActor::UpdateBoundsComponentExtents()
```

[Разбор связанной реализации](symbols-0569.md#sym-568700)

<a id="sym-578262"></a>

## APCGPartitionActor::SetInvalidForPCG

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 153 · prototype

```
UE_API void APCGPartitionActor::SetInvalidForPCG()
```

[Разбор связанной реализации](symbols-0569.md#sym-568671)

<a id="sym-578263"></a>

## APCGPartitionActor::GetOriginalComponentSoftObjectPtr

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 156 · prototype

```
UE_API TSoftObjectPtr<UPCGComponent> APCGPartitionActor::GetOriginalComponentSoftObjectPtr(UPCGComponent * LocalComponent) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568672)

<a id="sym-578264"></a>

## APCGPartitionActor::RebuildOriginalToLocal

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 159 · prototype

```
UE_API void APCGPartitionActor::RebuildOriginalToLocal()
```

[Разбор связанной реализации](symbols-0569.md#sym-568663)

<a id="sym-578265"></a>

## APCGPartitionActor::GetLocalComponent

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 160 · prototype

```
UE_API UPCGComponent * APCGPartitionActor::GetLocalComponent(const UPCGComponent * OriginalComponent,bool bRebuildMappingOnNullEntries) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568681)

<a id="sym-578266"></a>

## APCGPartitionActor::GetPCGPartitionActorName

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 209 · prototype

```
UE_API FString APCGPartitionActor::GetPCGPartitionActorName(uint32 GridSize,const FIntVector & GridCoords,bool bRuntimeGenerated)
```

[Разбор связанной реализации](symbols-0569.md#sym-568701)

Комментарий исходника

```
Gets the name this partition actor should have.
This does not respect traditional PA name contents like GridGuid, ShouldIncludeGridSizeInName, or ContextHash.
```

<a id="sym-578267"></a>

## APCGPartitionActor::GetPCGPartitionActorName

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 211 · prototype

```
UE_API FString APCGPartitionActor::GetPCGPartitionActorName(const FPCGGridDescriptor & GridDescriptor,const FIntVector & GridCoords)
```

[Разбор связанной реализации](symbols-0569.md#sym-568702)

<a id="sym-578268"></a>

## APCGPartitionActor::IsInvalidForPCG

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 214 · function

```
bool APCGPartitionActor::IsInvalidForPCG() const
```

AST · строки 214–214

```
214 Возвращает bIsInvalidForPCG
```

<a id="sym-578269"></a>

## DEFINE_ACTORDESC_TYPE

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActor.h, строка 218 · prototype

```
DEFINE_ACTORDESC_TYPE(APCGPartitionActor,FPCGPartitionActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-578270"></a>

## FPCGPartitionActorDesc::FPCGPartitionActorDesc

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActorDesc.h, строка 17 · prototype

```
FPCGPartitionActorDesc::FPCGPartitionActorDesc()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578271"></a>

## FPCGPartitionActorDesc::GetGridDescriptor

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActorDesc.h, строка 19 · prototype

```
FPCGGridDescriptor FPCGPartitionActorDesc::GetGridDescriptor(const FWorldPartitionActorDescInstance * ActorDescInstance) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568704)

<a id="sym-578272"></a>

## FPCGPartitionActorDesc::GetGridCoord

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActorDesc.h, строка 20 · prototype

```
FIntVector FPCGPartitionActorDesc::GetGridCoord() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568706)

<a id="sym-578273"></a>

## FPCGPartitionActorDesc::Init

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActorDesc.h, строка 22 · prototype

```
void FPCGPartitionActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0569.md#sym-568703)

<a id="sym-578274"></a>

## FPCGPartitionActorDesc::GetSizeOf

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActorDesc.h, строка 23 · function

```
uint32 FPCGPartitionActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FPCGPartitionActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает sizeof(FPCGPartitionActorDesc)
```

<a id="sym-578275"></a>

## FPCGPartitionActorDesc::Serialize

Plugins/PCG/Source/PCG/Public/Grid/PCGPartitionActorDesc.h, строка 24 · prototype

```
void FPCGPartitionActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0569.md#sym-568707)

<a id="sym-578276"></a>

## FPCGGraphHashContext::FPCGGraphHashContext

Plugins/PCG/Source/PCG/Public/Hash/PCGGraphHashContext.h, строка 15 · prototype

```
FPCGGraphHashContext::FPCGGraphHashContext(UPCGGraphInterface * InGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568708)

<a id="sym-578277"></a>

## FPCGGraphHashContext::~FPCGGraphHashContext

Plugins/PCG/Source/PCG/Public/Hash/PCGGraphHashContext.h, строка 16 · prototype

```
FPCGGraphHashContext::~FPCGGraphHashContext()
```

[Разбор связанной реализации](symbols-0569.md#sym-568709)

<a id="sym-578278"></a>

## FPCGGraphHashContext::MakeInstance

Plugins/PCG/Source/PCG/Public/Hash/PCGGraphHashContext.h, строка 18 · prototype

```
FPCGObjectHashContext * FPCGGraphHashContext::MakeInstance(UObject * InObject)
```

[Разбор связанной реализации](symbols-0569.md#sym-568711)

<a id="sym-578279"></a>

## FPCGGraphHashContext::OnGraphChanged

Plugins/PCG/Source/PCG/Public/Hash/PCGGraphHashContext.h, строка 21 · prototype

```
void FPCGGraphHashContext::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0569.md#sym-568710)

<a id="sym-578280"></a>

## DECLARE_DELEGATE

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 12 · prototype

```
DECLARE_DELEGATE(FPCGObjectHashContextChanged)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FPCGObjectHashContextChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-578281"></a>

## IPCGObjectHashPolicy::~IPCGObjectHashPolicy

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 20 · prototype

```
IPCGObjectHashPolicy::~IPCGObjectHashPolicy()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578282"></a>

## IPCGObjectHashPolicy::ShouldHashProperty

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 22 · prototype

```
bool IPCGObjectHashPolicy::ShouldHashProperty(const UObject * InObject,const FProperty * InProperty) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-578283"></a>

## FPCGObjectHashContext::FPCGObjectHashContext

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 33 · prototype

```
FPCGObjectHashContext::FPCGObjectHashContext(UObject * InObject)
```

[Разбор связанной реализации](symbols-0569.md#sym-568726)

<a id="sym-578284"></a>

## FPCGObjectHashContext::~FPCGObjectHashContext

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 34 · prototype

```
FPCGObjectHashContext::~FPCGObjectHashContext()
```

[Разбор связанной реализации](symbols-0569.md#sym-568727)

<a id="sym-578285"></a>

## FPCGObjectHashContext::ShouldHashProperty

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 36 · prototype

```
bool FPCGObjectHashContext::ShouldHashProperty(const UObject * InObject,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568728)

<a id="sym-578286"></a>

## FPCGObjectHashContext::ShouldHashSubObject

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 37 · prototype

```
bool FPCGObjectHashContext::ShouldHashSubObject(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568729)

<a id="sym-578287"></a>

## FPCGObjectHashContext::GetObject

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 40 · function

```
T * FPCGObjectHashContext::GetObject() const
```

AST · строки 40–40

```
40 Возвращает Cast<T>(Object.Get())
```

<a id="sym-578288"></a>

## FPCGObjectHashContext::IsValid

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 42 · function

```
bool FPCGObjectHashContext::IsValid() const
```

AST · строки 42–42

```
42 Возвращает !!GetObject()
```

<a id="sym-578289"></a>

## FPCGObjectHashContext::OnChanged

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 44 · function

```
FPCGObjectHashContextChanged & FPCGObjectHashContext::OnChanged()
```

Границы Ctags · строки 44–44

```
44 Возвращает Changed
```

<a id="sym-578290"></a>

## FPCGObjectHashContext::ShouldHashPropertyInternal

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 47 · function

```
bool FPCGObjectHashContext::ShouldHashPropertyInternal(const UObject * InObject,const FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-578291"></a>

## FPCGObjectHashContext::ShouldHashSubObjectInternal

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 48 · function

```
bool FPCGObjectHashContext::ShouldHashSubObjectInternal(const UObject * InObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-578292"></a>

## FPCGObjectHashContext::AddHashPolicy

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 50 · function

```
void FPCGObjectHashContext::AddHashPolicy(const IPCGObjectHashPolicy * InPolicy)
```

Передаёт управление HashPolicies.Add с аргументами InPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает HashPolicies.Add(InPolicy)
```

<a id="sym-578293"></a>

## FPCGObjectHashContext::ShouldHashTransientProperties

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 51 · function

```
bool FPCGObjectHashContext::ShouldHashTransientProperties() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-578294"></a>

## FPCGObjectHashPolicyPropertyMetaDataFilter::FPCGObjectHashPolicyPropertyMetaDataFilter

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 65 · function

```
FPCGObjectHashPolicyPropertyMetaDataFilter::FPCGObjectHashPolicyPropertyMetaDataFilter(const FString & InMetaData,bool bInInclusionFilter)
```

AST · строки 65–68

```
66 Инициализирует — : MetaData(InMetaData), bInclusionFilter(bInInclusionFilter)
67 Пустое тело функции.
```

<a id="sym-578295"></a>

## FPCGObjectHashPolicyPropertyMetaDataFilter::ShouldHashProperty

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 70 · prototype

```
bool FPCGObjectHashPolicyPropertyMetaDataFilter::ShouldHashProperty(const UObject * InObject,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568730)

<a id="sym-578296"></a>

## FPCGObjectHashPolicyPCGNoHash::FPCGObjectHashPolicyPCGNoHash

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 83 · function

```
FPCGObjectHashPolicyPCGNoHash::FPCGObjectHashPolicyPCGNoHash()
```

AST · строки 83–86

```
84 Инициализирует — : FPCGObjectHashPolicyPropertyMetaDataFilter(TEXT("PCGNoHash"), /*bInInclusionFilter=*/false)
85 Пустое тело функции.
```

<a id="sym-578297"></a>

## FPCGObjectHash::FPCGObjectHash

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 97 · prototype

```
FPCGObjectHash::FPCGObjectHash(FPCGObjectHashContext * InContext)
```

[Разбор связанной реализации](symbols-0569.md#sym-568731)

<a id="sym-578298"></a>

## FPCGObjectHash::~FPCGObjectHash

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 98 · prototype

```
FPCGObjectHash::~FPCGObjectHash()
```

[Разбор связанной реализации](symbols-0569.md#sym-568732)

<a id="sym-578299"></a>

## FPCGObjectHash::GetHash

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 100 · prototype

```
FHash FPCGObjectHash::GetHash(bool bVerbose=false) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568733)

<a id="sym-578300"></a>

## FPCGObjectHash::GetHashInternal

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 103 · prototype

```
FHash FPCGObjectHash::GetHashInternal(bool bVerbose,uint32 Level) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568734)

<a id="sym-578301"></a>

## FPCGObjectHash::InvalidateHash

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 104 · function

```
void FPCGObjectHash::InvalidateHash()
```

Передаёт управление LocalHash.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает LocalHash.Reset()
```

<a id="sym-578302"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 115 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FPCGObjectHashContext *,FPCGOnCreateObjectHashContext,UObject *)
```

Явное объявление · строки 115–115

```
Объявляет одноадресный делегат. Аргументы объявления — (FPCGObjectHashContext *,FPCGOnCreateObjectHashContext,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-578303"></a>

## FPCGObjectHashFactory::RegisterObjectHashContextFactory

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 123 · prototype

```
void FPCGObjectHashFactory::RegisterObjectHashContextFactory(UClass * InClass,FPCGOnCreateObjectHashContext InCreatePCGObjectHashContext)
```

[Разбор связанной реализации](symbols-0569.md#sym-568737)

<a id="sym-578304"></a>

## FPCGObjectHashFactory::GetOrCreateObjectHash

Plugins/PCG/Source/PCG/Public/Hash/PCGObjectHash.h, строка 124 · prototype

```
FPCGObjectHash * FPCGObjectHashFactory::GetOrCreateObjectHash(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568738)

<a id="sym-578305"></a>

## FPCGSettingsHashContext::FPCGSettingsHashContext

Plugins/PCG/Source/PCG/Public/Hash/PCGSettingsHashContext.h, строка 16 · prototype

```
FPCGSettingsHashContext::FPCGSettingsHashContext(UPCGSettingsInterface * InSettings)
```

[Разбор связанной реализации](symbols-0569.md#sym-568739)

<a id="sym-578306"></a>

## FPCGSettingsHashContext::~FPCGSettingsHashContext

Plugins/PCG/Source/PCG/Public/Hash/PCGSettingsHashContext.h, строка 17 · prototype

```
FPCGSettingsHashContext::~FPCGSettingsHashContext()
```

[Разбор связанной реализации](symbols-0569.md#sym-568740)

<a id="sym-578307"></a>

## FPCGSettingsHashContext::MakeInstance

Plugins/PCG/Source/PCG/Public/Hash/PCGSettingsHashContext.h, строка 19 · prototype

```
FPCGObjectHashContext * FPCGSettingsHashContext::MakeInstance(UObject * InObject)
```

[Разбор связанной реализации](symbols-0569.md#sym-568741)

<a id="sym-578308"></a>

## FPCGSettingsHashContext::OnSettingsChanged

Plugins/PCG/Source/PCG/Public/Hash/PCGSettingsHashContext.h, строка 22 · prototype

```
void FPCGSettingsHashContext::OnSettingsChanged(UPCGSettings * InSettings,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0569.md#sym-568742)

<a id="sym-578309"></a>

## FPCGSettingsHashPolicy::FPCGSettingsHashPolicy

Plugins/PCG/Source/PCG/Public/Hash/PCGSettingsHashContext.h, строка 30 · prototype

```
FPCGSettingsHashPolicy::FPCGSettingsHashPolicy()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578310"></a>

## FPCGSettingsHashPolicy::ShouldHashProperty

Plugins/PCG/Source/PCG/Public/Hash/PCGSettingsHashContext.h, строка 32 · prototype

```
bool FPCGSettingsHashPolicy::ShouldHashProperty(const UObject * InObject,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568743)

<a id="sym-578311"></a>

## PCG::IO::Constants::FCustomExportVersion::GetFriendlyName

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGIOHelpers.h, строка 25 · function

```
FName PCG::IO::Constants::FCustomExportVersion::GetFriendlyName()
```

AST · строки 25–25

```
25 Возвращает FName(TEXT("PCG::IO::AttributeExport"))
```

<a id="sym-578312"></a>

## PCG::IO::Helpers::String::ToPrecisionString

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGIOHelpers.h, строка 42 · prototype

```
void PCG::IO::Helpers::String::ToPrecisionString(const double Value,const int32 Precision,FString & OutString)
```

[Разбор связанной реализации](symbols-0569.md#sym-568744)

<a id="sym-578313"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 32 · function

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const T & Value)
```

AST · строки 32–35

```
34 Возвращает MakeShared<FJsonValueNumber>(static_cast<double>(Value))
```

<a id="sym-578314"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 37 · prototype

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568754)

<a id="sym-578315"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 38 · prototype

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FVector & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568755)

<a id="sym-578316"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 39 · prototype

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FVector4 & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568756)

<a id="sym-578317"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 40 · prototype

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FQuat & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568757)

<a id="sym-578318"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 41 · prototype

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FRotator & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568758)

<a id="sym-578319"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 42 · prototype

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FTransform & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568759)

<a id="sym-578320"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 45 · function

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const T &)
```

AST · строки 45–49

```
47 Операция — static_assert(!std::is_same_v<T, T>, "Unsupported type");
48 Возвращает nullptr
```

<a id="sym-578321"></a>

## PCG::IO::Json::Helpers::SetValue

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 53 · function

```
void PCG::IO::Json::Helpers::SetValue(TSharedPtr<FJsonObject> & InOutJsonObject,FString && ValueName,const T & Value)
```

AST · строки 53–76

```
55 Вызывает check(InOutJsonObject)
56 Если (std::is_same_v<T, bool>)
58   Вызывает InOutJsonObject->SetBoolField(std::forward<FString>(ValueName), Value)
60 Иначе
60   Если (std::is_unsigned_v<std::remove_cv_t<T>> || std::is_signed_v<std::remove_cv_t<T>>)
62     Вызывает InOutJsonObject->SetNumberField(std::forward<FString>(ValueName), Value)
64   Иначе
64     Если (Private::MetadataTraits<T>::IsFloatingPoint)
66       Вызывает InOutJsonObject->SetField(std::forward<FString>(ValueName), ConvertFloatingPointType(Value))
68     Иначе
68       Если (std::is_same_v<T, FString>)
70         Вызывает InOutJsonObject->SetStringField(std::forward<FString>(ValueName), Value)
72       Иначе
74         Вызывает InOutJsonObject->SetStringField(std::forward<FString>(ValueName), Private::MetadataTraits<T>::ToString(Value))
```

<a id="sym-578322"></a>

## PCG::IO::Json::Helpers::AppendHeader

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 79 · prototype

```
void PCG::IO::Json::Helpers::AppendHeader(const TSharedPtr<FJsonObject> & InOutJsonObject,int32 DataVersion,int32 CustomDataVersion=-1)
```

[Разбор связанной реализации](symbols-0569.md#sym-568760)

<a id="sym-578323"></a>

## PCG::IO::Json::Helpers::AppendVersionToHeader

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 82 · prototype

```
void PCG::IO::Json::Helpers::AppendVersionToHeader(const TSharedPtr<FJsonObject> & InOutJsonObject,int32 DataVersion)
```

[Разбор связанной реализации](symbols-0569.md#sym-568761)

Комментарий исходника

```
Append PCG Json data version header object to a Json object
```

<a id="sym-578324"></a>

## PCG::IO::Json::Helpers::AppendSelectionByAttribute

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 85 · prototype

```
void PCG::IO::Json::Helpers::AppendSelectionByAttribute(TSharedPtr<FJsonObject> & InOutJsonObject,const UPCGData * InData,const TArray<FPCGAttributePropertySelector> & Selectors,const FPCGContext * InOptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568762)

Комментарий исходника

```
Append the selected properties/attributes to the provided Json object on an attribute-wise axis.
```

<a id="sym-578325"></a>

## PCG::IO::Json::Helpers::AppendSelectionByElement

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 88 · prototype

```
void PCG::IO::Json::Helpers::AppendSelectionByElement(TSharedPtr<FJsonObject> & InOutJsonObject,const UPCGData * InData,const TArray<FPCGAttributePropertySelector> & Selectors,const FPCGContext * InOptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568763)

Комментарий исходника

```
Append the selected properties/attributes to the provided Json object on an element-wise axis.
```

<a id="sym-578326"></a>

## PCG::IO::Json::Helpers::ToJsonString

Plugins/PCG/Source/PCG/Public/Helpers/IO/PCGJsonHelpers.h, строка 91 · prototype

```
FString PCG::IO::Json::Helpers::ToJsonString(const TSharedPtr<FJsonObject> & JsonObject,bool bPrettyJson=false)
```

[Разбор связанной реализации](symbols-0569.md#sym-568765)

Комментарий исходника

```
Helper to convert a Json object into a string
```

<a id="sym-578327"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 48 · function

```
uint32 GetTypeHash(const FPCGISMCBuilderParameters & Key)
```

AST · строки 48–51

```
50 Возвращает HashCombine(GetTypeHash(Key.Descriptor), 1 + Key.NumCustomDataFloats)
```

<a id="sym-578328"></a>

## FPCGISMCBuilderParameters::operator ==

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 53 · function

```
bool FPCGISMCBuilderParameters::operator ==(const FPCGISMCBuilderParameters & Other) const
```

AST · строки 53–53

```
53 Возвращает Descriptor == Other.Descriptor && NumCustomDataFloats == Other.NumCustomDataFloats && bAllowDescriptorChanges == Other.bAllowDescriptorChanges
```

<a id="sym-578329"></a>

## FPCGISMComponentBuilderParams::FPCGISMComponentBuilderParams

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 58 · prototype

```
FPCGISMComponentBuilderParams::FPCGISMComponentBuilderParams()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578330"></a>

## FPCGISMComponentBuilderParams::FPCGISMComponentBuilderParams

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 69 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGISMComponentBuilderParams::FPCGISMComponentBuilderParams(const FPCGISMCBuilderParameters & Params)
```

AST · строки 69–72

```
70 Инициализирует — : Descriptor(Params.Descriptor), NumCustomDataFloats(Params.NumCustomDataFloats), bAllowDescriptorChanges(Params.bAllowDescriptorChanges)
71 Пустое тело функции.
```

<a id="sym-578331"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 75 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS uint32 GetTypeHash(const FPCGISMComponentBuilderParams & Key)
```

AST · строки 75–83

```
77 Объявляет — uint32 Result = GetTypeHash(Key.Descriptor);
78 Записывает в Result значение HashCombine(Result, 1 + Key.NumCustomDataFloats)
79 Записывает в Result значение HashCombine(Result, (Key.bAllowDescriptorChanges ? 2 : 1))
80 Записывает в Result значение GetArrayHash(Key.CustomPrimitiveData.GetData(), Key.CustomPrimitiveData.Num(), Result)
82 Возвращает Result
```

<a id="sym-578332"></a>

## FPCGISMComponentBuilderParams::operator ==

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 85 · function

```
bool FPCGISMComponentBuilderParams::operator ==(const FPCGISMComponentBuilderParams & Other) const
```

AST · строки 85–91

```
87 Возвращает Descriptor == Other.Descriptor && NumCustomDataFloats == Other.NumCustomDataFloats && bAllowDescriptorChanges == Other.bAllowDescriptorChanges && Algo::Compare(CustomPrimitiveData, Other.CustomPrimitiveData)
```

<a id="sym-578333"></a>

## FPCGSkinnedMeshComponentBuilderParams::FPCGSkinnedMeshComponentBuilderParams

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 96 · prototype

```
FPCGSkinnedMeshComponentBuilderParams::FPCGSkinnedMeshComponentBuilderParams()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578334"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 103 · function

```
uint32 GetTypeHash(const FPCGSkinnedMeshComponentBuilderParams & Key)
```

AST · строки 103–106

```
105 Возвращает HashCombine(GetTypeHash(Key.Descriptor), 1 + Key.NumCustomDataFloats)
```

<a id="sym-578335"></a>

## FPCGSkinnedMeshComponentBuilderParams::operator ==

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 108 · function

```
bool FPCGSkinnedMeshComponentBuilderParams::operator ==(const FPCGSkinnedMeshComponentBuilderParams & Other) const
```

AST · строки 108–108

```
108 Возвращает Descriptor == Other.Descriptor && NumCustomDataFloats == Other.NumCustomDataFloats
```

<a id="sym-578336"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 117 · function

```
uint32 GetTypeHash(const FPCGSplineMeshComponentBuilderParameters & Key)
```

AST · строки 117–120

```
119 Возвращает HashCombine(GetTypeHash(Key.Descriptor), GetTypeHash(Key.SplineMeshParams))
```

<a id="sym-578337"></a>

## FPCGSplineMeshComponentBuilderParameters::operator ==

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 122 · function

```
bool FPCGSplineMeshComponentBuilderParameters::operator ==(const FPCGSplineMeshComponentBuilderParameters & Other) const
```

AST · строки 122–122

```
122 Возвращает Descriptor == Other.Descriptor && SplineMeshParams == Other.SplineMeshParams
```

<a id="sym-578338"></a>

## UPCGActorHelpers::GetOrCreateISMC

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 132 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UInstancedStaticMeshComponent * UPCGActorHelpers::GetOrCreateISMC(AActor * InTargetActor,UPCGComponent * SourceComponent,uint64 SettingsUID,const FPCGISMCBuilderParameters & Params)
```

[Разбор связанной реализации](symbols-0569.md#sym-568766)

<a id="sym-578339"></a>

## UPCGActorHelpers::GetOrCreateManagedISMC

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 133 · prototype

```
UPCGManagedISMComponent * UPCGActorHelpers::GetOrCreateManagedISMC(AActor * InTargetActor,UPCGComponent * SourceComponent,uint64 SettingsUID,const FPCGISMCBuilderParameters & Params)
```

[Разбор связанной реализации](symbols-0569.md#sym-568767)

<a id="sym-578340"></a>

## UPCGActorHelpers::GetOrCreateISMC

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 137 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UInstancedStaticMeshComponent * UPCGActorHelpers::GetOrCreateISMC(AActor * InTargetActor,UPCGComponent * SourceComponent,uint64 SettingsUID,const FPCGISMComponentBuilderParams & Params)
```

[Разбор связанной реализации](symbols-0569.md#sym-568768)

<a id="sym-578341"></a>

## UPCGActorHelpers::GetOrCreateManagedISMC

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 139 · prototype

```
UPCGManagedISMComponent * UPCGActorHelpers::GetOrCreateManagedISMC(AActor * InTargetActor,UPCGComponent * SourceComponent,uint64 SettingsUID,const FPCGISMComponentBuilderParams & Params)
```

[Разбор связанной реализации](symbols-0569.md#sym-568769)

<a id="sym-578342"></a>

## UPCGActorHelpers::GetOrCreateSplineMeshComponent

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 141 · prototype

```
USplineMeshComponent * UPCGActorHelpers::GetOrCreateSplineMeshComponent(AActor * InTargetActor,UPCGComponent * SourceComponent,uint64 SettingsUID,const FPCGSplineMeshComponentBuilderParameters & Params)
```

[Разбор связанной реализации](symbols-0569.md#sym-568778)

<a id="sym-578343"></a>

## UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 143 · prototype

```
UPCGManagedSplineMeshComponent * UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent(AActor * InTargetActor,UPCGComponent * SourceComponent,uint64 SettingsUID,const FPCGSplineMeshComponentBuilderParameters & Params)
```

[Разбор связанной реализации](symbols-0569.md#sym-568779)

<a id="sym-578344"></a>

## UPCGActorHelpers::GetOrCreateISMC

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 145 · prototype

```
UInstancedStaticMeshComponent * UPCGActorHelpers::GetOrCreateISMC(AActor * InTargetActor,IPCGGraphExecutionSource * ExecutionSource,const FPCGISMComponentBuilderParams & Params,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568770)

<a id="sym-578345"></a>

## UPCGActorHelpers::GetOrCreateManagedISMC

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 146 · prototype

```
UPCGManagedISMComponent * UPCGActorHelpers::GetOrCreateManagedISMC(AActor * InTargetActor,IPCGGraphExecutionSource * ExecutionSource,const FPCGISMComponentBuilderParams & Params,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568771)

<a id="sym-578346"></a>

## UPCGActorHelpers::GetOrCreateManagedABMC

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 147 · prototype

```
UPCGManagedISKMComponent * UPCGActorHelpers::GetOrCreateManagedABMC(AActor * InTargetActor,IPCGGraphExecutionSource * ExecutionSource,const FPCGSkinnedMeshComponentBuilderParams & Params,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568775)

<a id="sym-578347"></a>

## UPCGActorHelpers::GetOrCreateSplineMeshComponent

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 148 · prototype

```
USplineMeshComponent * UPCGActorHelpers::GetOrCreateSplineMeshComponent(AActor * InTargetActor,IPCGGraphExecutionSource * ExecutionSource,const FPCGSplineMeshComponentBuilderParameters & Params,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568780)

<a id="sym-578348"></a>

## UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 149 · prototype

```
UPCGManagedSplineMeshComponent * UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent(AActor * InTargetActor,IPCGGraphExecutionSource * ExecutionSource,const FPCGSplineMeshComponentBuilderParameters & Params,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568781)

<a id="sym-578349"></a>

## UPCGActorHelpers::DeleteActors

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 151 · prototype

```
bool UPCGActorHelpers::DeleteActors(UWorld * World,const TArray<TSoftObjectPtr<AActor>> & ActorsToDelete)
```

[Разбор связанной реализации](symbols-0569.md#sym-568784)

<a id="sym-578350"></a>

## UPCGActorHelpers::ForEachActorInLevel

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 154 · function

```
void UPCGActorHelpers::ForEachActorInLevel(ULevel * Level,TFunctionRef<bool (AActor *)> Callback)
```

AST · строки 154–157

```
156 Возвращает ForEachActorInLevel(Level, T::StaticClass(), Callback)
```

<a id="sym-578351"></a>

## UPCGActorHelpers::ForEachActorInLevel

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 165 · prototype

```
void UPCGActorHelpers::ForEachActorInLevel(ULevel * Level,TSubclassOf<AActor> ActorClass,TFunctionRef<bool (AActor *)> Callback)
```

[Разбор связанной реализации](symbols-0569.md#sym-568785)

Комментарий исходника

```
Iterate over all actors in the level, from the given class, and pass them to a callback
@param Level The level
@param ActorClass class of AActor to pass to the callback
@param Callback Function to call with the found actor. Needs to return a bool, to indicate if it needs to continue (true = yes)
```

<a id="sym-578352"></a>

## UPCGActorHelpers::ForEachActorInWorld

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 168 · function

```
void UPCGActorHelpers::ForEachActorInWorld(UWorld * World,TFunctionRef<bool (AActor *)> Callback)
```

AST · строки 168–171

```
170 Возвращает ForEachActorInWorld(World, T::StaticClass(), Callback)
```

<a id="sym-578353"></a>

## UPCGActorHelpers::ForEachActorInWorld

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 179 · prototype

```
void UPCGActorHelpers::ForEachActorInWorld(UWorld * World,TSubclassOf<AActor> ActorClass,TFunctionRef<bool (AActor *)> Callback)
```

[Разбор связанной реализации](symbols-0569.md#sym-568786)

Комментарий исходника

```
Iterate over all actors in the world, from the given class, and pass them to a callback
@param World The world
@param ActorClass class of AActor to pass to the callback
@param Callback Function to call with the found actor. Needs to return a bool, to indicate if it needs to continue (true = yes)
```

<a id="sym-578354"></a>

## UPCGActorHelpers::SpawnDefaultActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 190 · function

```
AActor * UPCGActorHelpers::SpawnDefaultActor(UWorld * World,ULevel * Level,FName BaseName,const FTransform & Transform,AActor * Parent=nullptr)
```

AST · строки 190–193

```
192 Возвращает SpawnDefaultActor(World, Level, T::StaticClass(), BaseName, Transform, Parent)
```

<a id="sym-578355"></a>

## UPCGActorHelpers::SpawnDefaultActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 204 · prototype

```
AActor * UPCGActorHelpers::SpawnDefaultActor(UWorld * World,ULevel * Level,TSubclassOf<AActor> ActorClass,FName BaseName,const FTransform & Transform,AActor * Parent=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568787)

Комментарий исходника

```
Spawn a new actor and attach it to the parent (if not null)
@param World The world
@param Level The level to spawn into
@param ActorClass Class of the actor to spawn
@param BaseName Base name for the actor, will have a unique name
@param Transform The transform for the new actor
@param Parent Optional parent to attach to.
```

<a id="sym-578356"></a>

## UPCGActorHelpers::SpawnDefaultActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 215 · prototype

```
AActor * UPCGActorHelpers::SpawnDefaultActor(UWorld * World,ULevel * Level,TSubclassOf<AActor> ActorClass,const FTransform & Transform,const FActorSpawnParameters & SpawnParams,AActor * Parent=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568788)

Комментарий исходника

```
Spawn a new actor and attach it to the parent (if not null)
@param World The world
@param Level The level to spawn into
@param ActorClass Class of the actor to spawn
@param Transform The transform for the new actor
@param SpawnParams The spawn parameters
@param Parent Optional parent to attach to.
```

<a id="sym-578357"></a>

## UPCGActorHelpers::FSpawnDefaultActorParams::FSpawnDefaultActorParams

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 222 · function

```
UPCGActorHelpers::FSpawnDefaultActorParams::FSpawnDefaultActorParams(UWorld * InWorld,TSubclassOf<AActor> InActorClass,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 222–225

```
223 Инициализирует — : World(InWorld), ActorClass(InActorClass), Transform(InTransform), SpawnParams(InSpawnParams)
224 Пустое тело функции.
```

<a id="sym-578358"></a>

## UPCGActorHelpers::SpawnDefaultActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 245 · prototype

```
AActor * UPCGActorHelpers::SpawnDefaultActor(const FSpawnDefaultActorParams & Params)
```

[Разбор связанной реализации](symbols-0569.md#sym-568789)

Комментарий исходника

```
Spawn a new actor
@param Params struct containing all the parameters needed to spawn the actor
```

<a id="sym-578359"></a>

## UPCGActorHelpers::GetCellCoord

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 250 · prototype

```
FIntVector UPCGActorHelpers::GetCellCoord(FVector InPosition,uint32 InGridSize,bool bUse2DGrid)
```

[Разбор связанной реализации](symbols-0569.md#sym-568791)

Комментарий исходника

```
Return the grid cell coordinates on the PCG partition grid given a position and the grid size.
```

<a id="sym-578360"></a>

## UPCGActorHelpers::GetCellCenter

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 255 · prototype

```
FVector UPCGActorHelpers::GetCellCenter(const FVector & InPosition,uint32 InGridSize,bool bUse2DGrid)
```

[Разбор связанной реализации](symbols-0569.md#sym-568792)

Комментарий исходника

```
Return the center of the PCG partition grid cell given a position and the grid size.
```

<a id="sym-578361"></a>

## UPCGActorHelpers::ComputeHashFromActorTagsAndReference

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 258 · prototype

```
int UPCGActorHelpers::ComputeHashFromActorTagsAndReference(const AActor * InActor,const bool bIncludeTags,const bool bIncludeActorReference)
```

[Разбор связанной реализации](symbols-0569.md#sym-568793)

Комментарий исходника

```
Extract the tags and the actor reference of the given actor and hash it. Useful for CRC dependencies that depends on the tags or the instance of the actor.
```

<a id="sym-578362"></a>

## UPCGActorHelpers::CreatePreviewPackage

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 261 · prototype

```
UPackage * UPCGActorHelpers::CreatePreviewPackage(ULevel * InLevel,const FString & InActorName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568790)

<a id="sym-578363"></a>

## UPCGActorHelpers::GetIsolatedActorsOriginatingFrom

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 265 · prototype

```
TArray<APCGIsolatedActor * > UPCGActorHelpers::GetIsolatedActorsOriginatingFrom(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0569.md#sym-568794)

Комментарий исходника

```
Returns all isolated actors that originate from the given actor.
```

<a id="sym-578364"></a>

## UPCGActorHelpers::IsolateFromActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 268 · prototype

```
AActor * UPCGActorHelpers::IsolateFromActor(AActor * Actor,const TArray<FName> & RequiredTags)
```

[Разбор связанной реализации](symbols-0569.md#sym-568796)

Комментарий исходника

```
Extracts (like Clear PCG Link) content from the actor, assuming it has a PCG component, into a PCG Isolated Actor.
```

<a id="sym-578365"></a>

## UPCGActorHelpers::IsolateFromActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 271 · prototype

```
AActor * UPCGActorHelpers::IsolateFromActor(AActor * Actor,const FPCGMoveResourceParams & Params)
```

[Разбор связанной реализации](symbols-0569.md#sym-568797)

Комментарий исходника

```
Extracts (like Clear PCG Link) content from the actor, assuming it has a PCG component, into a provided target actor or a PCG Isolated Actor created by this call.
```

<a id="sym-578366"></a>

## UPCGActorHelpers::GetExecutionSourcesFromSelectionKey

Plugins/PCG/Source/PCG/Public/Helpers/PCGActorHelpers.h, строка 274 · prototype

```
TArray<IPCGGraphExecutionSource * > UPCGActorHelpers::GetExecutionSourcesFromSelectionKey(const FPCGGetExecutionSourcesFromSelectionKeyParams & InParams)
```

[Разбор связанной реализации](symbols-0569.md#sym-568801)

Комментарий исходника

```
Finds all execution sources using the passed in param as context for search.
```

<a id="sym-578367"></a>

## FPCGAssetHelpers::GetGraphAssetRegistryData

Plugins/PCG/Source/PCG/Public/Helpers/PCGAssetHelpers.h, строка 59 · prototype

```
bool FPCGAssetHelpers::GetGraphAssetRegistryData(const FAssetData & AssetData,FGraphAssetOutput & Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-578368"></a>

## FPCGAssetHelpers::GetBlueprintAssetRegistryData

Plugins/PCG/Source/PCG/Public/Helpers/PCGAssetHelpers.h, строка 60 · prototype

```
bool FPCGAssetHelpers::GetBlueprintAssetRegistryData(const FAssetData & AssetData,FBlueprintAssetOutput & Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-578369"></a>

## FPCGAssetHelpers::GetSettingsAssetRegistryData

Plugins/PCG/Source/PCG/Public/Helpers/PCGAssetHelpers.h, строка 61 · prototype

```
bool FPCGAssetHelpers::GetSettingsAssetRegistryData(const FAssetData & AssetData,FSettingsAssetOutput & Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-578370"></a>

## FPCGAsync::AsyncPointProcessing

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 36 · prototype

```
void FPCGAsync::AsyncPointProcessing(FPCGContext * Context,int32 NumIterations,TArray<FPCGPoint> & OutPoints,const TFunction<bool (int32,FPCGPoint &)> & PointFunc)
```

[Разбор связанной реализации](symbols-0569.md#sym-568820)

Комментарий исходника

```
Helper to do simple point processing loops
@param Context - The context containing the information about how many tasks to launch
@param NumIterations - The number of calls that will be done to the provided function, also an upper bound on the number of points generated
@param OutPoints - The array in which the results will be written to. Note that the array will be cleared before execution
@param PointFunc - A function that has the index [0; NumIterations] and has to write to the point & return true when the current call generates a point
```

<a id="sym-578371"></a>

## FPCGAsync::AsyncPointProcessing

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 45 · prototype

```
void FPCGAsync::AsyncPointProcessing(FPCGContext * Context,const TArray<FPCGPoint> & InPoints,TArray<FPCGPoint> & OutPoints,const TFunction<bool (const FPCGPoint &,FPCGPoint &)> & PointFunc)
```

[Разбор связанной реализации](symbols-0569.md#sym-568821)

Комментарий исходника

```
Helper to do simple point processing loops
@param Context - The context containing the information about how many tasks to launch
@param InPoints - The array in which the source points will be read from
@param OutPoints - The array in which the results will be written to. Note that the array will be cleared before execution
@param PointFunc - A function that has the input point and has to write to the output point & return true when the current call generates a point
```

<a id="sym-578372"></a>

## FPCGAsync::AsyncPointFilterProcessing

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 55 · prototype

```
void FPCGAsync::AsyncPointFilterProcessing(FPCGContext * Context,int32 NumIterations,TArray<FPCGPoint> & InFilterPoints,TArray<FPCGPoint> & OutFilterPoints,const TFunction<bool (int32,FPCGPoint &,FPCGPoint &)> & PointFunc)
```

[Разбор связанной реализации](symbols-0569.md#sym-568823)

Комментарий исходника

```
Helper to do simple point filtering loops
@param Context - The context containing the information about how many tasks to launch
@param NumIterations - The number of calls that will be done to the provided function, also an upper bound on the number of points generated
@param InFilterPoints - The array in which the in-filter results will be written to. Note that the array will be cleared before execution
@param OutFilterPoints - The array in which the out-filter results will be written to. Note that the array will be cleared before execution
@param PointFunc - A function that has the index [0; NumIterations] and has to write to the point & return true when the current call generates a point
```

<a id="sym-578373"></a>

## FPCGAsync::AsyncMultiPointProcessing

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 64 · prototype

```
void FPCGAsync::AsyncMultiPointProcessing(FPCGContext * Context,int32 NumIterations,TArray<FPCGPoint> & OutPoints,const TFunction<TArray<FPCGPoint> (int32)> & PointFunc)
```

[Разбор связанной реализации](symbols-0569.md#sym-568824)

Комментарий исходника

```
Helper to do simple 1:N point processing loops
@param Context - The context containing the information about how many tasks to launch
@param NumIterations - The number of calls that will be done to the provided function, also an upper bound on the number of points generated
@param OutPoints - The array in which the results will be written to. Note that the array will be cleared before execution
@param PointFunc - A function that has the index [0; NumIterations] and has to write to the point & return true when the current call generates a point
```

<a id="sym-578374"></a>

## FPCGAsync::Private::AsyncProcessing

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 68 · prototype

```
bool FPCGAsync::Private::AsyncProcessing(FPCGAsyncState & AsyncState,int32 NumIterations,TFunctionRef<void (void)> Initialize,TFunctionRef<int32 (int32,int32,int32)> IterationInnerLoop,TFunctionRef<void (int32,int32,int32)> MoveDataRange,TFunctionRef<void (int32)> Finished,const bool bInEnableTimeSlicing,const int32 InChunkSize,const bool bAllowChunkSizeOverride)
```

[Разбор связанной реализации](symbols-0569.md#sym-568825)

<a id="sym-578375"></a>

## FPCGAsync::AsyncProcessingRangeEx

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 94 · function

```
bool FPCGAsync::AsyncProcessingRangeEx(FPCGAsyncState * AsyncState,int32 NumIterations,InitializeFunc && Initialize,ProcessRangeFunc && ProcessRange,MoveDataRangeFunc && MoveDataRange,FinishedFunc && Finished,const bool bEnableTimeSlicing,const int32 ChunkSize=64,const bool bAllowChunkSizeOverride=true)
```

AST · строки 94–112

```
96 Если (AsyncState && !AsyncState->bIsRunningAsyncCall)
98   Записывает в AsyncState->bIsRunningAsyncCall значение true
99   Объявляет — const bool bIsDone = Private::AsyncProcessing(*AsyncState, NumIterations, Initialize, ProcessRange, MoveDataRange, Finished, bEnableTimeSlicing, ChunkSize, bAllowChunkSizeOverride);
100   Записывает в AsyncState->bIsRunningAsyncCall значение false
101   Возвращает bIsDone
103 Иначе
107   Объявляет — FPCGAsyncState DummyState;
108   Записывает в DummyState.NumAvailableTasks значение 1
109   Записывает в DummyState.bIsRunningAsyncCall значение true
110   Возвращает Private::AsyncProcessing(DummyState, NumIterations, Initialize, ProcessRange, MoveDataRange, Finished, /*bEnableTimeSlicing=*/false, ChunkSize, bAllowChunkSizeOverride)
```

<a id="sym-578376"></a>

## FPCGAsync::AsyncProcessingOneToOneRangeEx

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 138 · function

```
bool FPCGAsync::AsyncProcessingOneToOneRangeEx(FPCGAsyncState * AsyncState,int32 NumIterations,InitializeFunc && Initialize,ProcessRangeFunc && ProcessRange,const bool bEnableTimeSlicing,const int32 ChunkSize=64,const bool bAllowChunkSizeOverride=true)
```

AST · строки 138–159

```
140 Объявляет — auto MoveDataRange = [](int32, int32, int32) { ensure(false); };
141 Объявляет — auto Finished = [NumIterations](int32 Count) { ensure(NumIterations == Count); };
143 Если (AsyncState && !AsyncState->bIsRunningAsyncCall)
145   Записывает в AsyncState->bIsRunningAsyncCall значение true
146   Объявляет — const bool bIsDone = Private::AsyncProcessing(*AsyncState, NumIterations, Initialize, ProcessRange, MoveDataRange, Finished, bEnableTimeSlicing, ChunkSize, bAllowChunkSizeOverride);
147   Записывает в AsyncState->bIsRunningAsyncCall значение false
148   Возвращает bIsDone
150 Иначе
154   Объявляет — FPCGAsyncState DummyState;
155   Записывает в DummyState.NumAvailableTasks значение 1
156   Записывает в DummyState.bIsRunningAsyncCall значение true
157   Возвращает Private::AsyncProcessing(DummyState, NumIterations, Initialize, ProcessRange, MoveDataRange, Finished, /*bEnableTimeSlicing=*/false, ChunkSize, bAllowChunkSizeOverride)
```

<a id="sym-578377"></a>

## FPCGAsync::AsyncProcessingOneToOneRangeEx::__anon5600aa060102

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 140 · function

```
FPCGAsync::AsyncProcessingOneToOneRangeEx::__anon5600aa060102(int32, int32, int32)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — []
140 Вызывает ensure(false)
```

<a id="sym-578378"></a>

## FPCGAsync::AsyncProcessingOneToOneRangeEx::__anon5600aa060202

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 141 · function

```
FPCGAsync::AsyncProcessingOneToOneRangeEx::__anon5600aa060202(int32 Count)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [NumIterations]
141 Вызывает ensure(NumIterations == Count)
```

<a id="sym-578379"></a>

## FPCGAsync::AsyncProcessingEx

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 184 · function

```
bool FPCGAsync::AsyncProcessingEx(FPCGAsyncState * AsyncState,int32 NumIterations,InitializeFunc && Initialize,ProcessElementFunc && ProcessElement,MoveFunc && MoveData,FinishedFunc && Finished,const bool bEnableTimeSlicing,const int32 ChunkSize=64,const bool bAllowChunkSizeOverride=true)
```

AST · строки 184–210

```
186 Объявляет — auto IterationInnerLoop = [Func = MoveTemp(ProcessElement)](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) -> int32 { int32 NumPointsWritten = 0; for (int32 i = 0; i < Count; ++i) { if (Func(StartReadIndex + i, StartWriteIndex + NumPointsWritten)) { ++NumPointsWritten; } } return NumPointsWritten; };
201 Объявляет — auto MoveDataRange = [Func = MoveTemp(MoveData)](int32 ReadIndex, int32 WriteIndex, int32 Count) { for (int Index = 0; Index < Count; ++Index) { Func(ReadIndex + Index, WriteIndex + Index); } };
209 Возвращает AsyncProcessingRangeEx(AsyncState, NumIterations, Initialize, IterationInnerLoop, MoveDataRange, Finished, bEnableTimeSlicing, ChunkSize, bAllowChunkSizeOverride)
```

<a id="sym-578380"></a>

## FPCGAsync::AsyncProcessingEx::__anon5600aa060302

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 187 · function

```
int32 FPCGAsync::AsyncProcessingEx::__anon5600aa060302(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 187–199

```
186 Захват лямбды — [Func = MoveTemp(ProcessElement)]
188 Объявляет — int32 NumPointsWritten = 0;
190 Цикл — for (int32 i = 0; i < Count; ++i)
192   Если (Func(StartReadIndex + i, StartWriteIndex + NumPointsWritten))
194     Операция — ++NumPointsWritten
198 Возвращает NumPointsWritten
```

<a id="sym-578381"></a>

## FPCGAsync::AsyncProcessingEx::__anon5600aa060402

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 202 · function

```
FPCGAsync::AsyncProcessingEx::__anon5600aa060402(int32 ReadIndex, int32 WriteIndex, int32 Count)
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — [Func = MoveTemp(MoveData)]
203 Цикл — for (int Index = 0; Index < Count; ++Index)
205   Вызывает Func(ReadIndex + Index, WriteIndex + Index)
```

<a id="sym-578382"></a>

## FPCGAsync::AsyncProcessingOneToOneEx

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 236 · function

```
bool FPCGAsync::AsyncProcessingOneToOneEx(FPCGAsyncState * AsyncState,int32 NumIterations,InitializeFunc && Initialize,ProcessElementFunc && ProcessElement,const bool bEnableTimeSlicing,const int32 ChunkSize=64,const bool bAllowChunkSizeOverride=true)
```

AST · строки 236–267

```
238 Объявляет — auto IterationInnerLoop = [Func = MoveTemp(ProcessElement)](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) -> int32 { for (int32 i = 0; i < Count; ++i) { Func(StartReadIndex + i, StartWriteIndex + i); } return Count; };
248 Объявляет — auto MoveDataRange = [](int32, int32, int32) { ensure(false); };
249 Объявляет — auto Finished = [NumIterations](int32 Count) { ensure(NumIterations == Count); };
251 Если (AsyncState && !AsyncState->bIsRunningAsyncCall)
253   Записывает в AsyncState->bIsRunningAsyncCall значение true
254   Объявляет — const bool bIsDone = Private::AsyncProcessing(*AsyncState, NumIterations, Initialize, IterationInnerLoop, MoveDataRange, Finished, bEnableTimeSlicing, ChunkSize, bAllowChunkSizeOverride);
255   Записывает в AsyncState->bIsRunningAsyncCall значение false
256   Возвращает bIsDone
258 Иначе
262   Объявляет — FPCGAsyncState DummyState;
263   Записывает в DummyState.NumAvailableTasks значение 1
264   Записывает в DummyState.bIsRunningAsyncCall значение true
265   Возвращает Private::AsyncProcessing(DummyState, NumIterations, Initialize, IterationInnerLoop, MoveDataRange, Finished, /*bEnableTimeSlicing=*/false, ChunkSize, bAllowChunkSizeOverride)
```

<a id="sym-578383"></a>

## FPCGAsync::AsyncProcessingOneToOneEx::__anon5600aa060502

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 239 · function

```
int32 FPCGAsync::AsyncProcessingOneToOneEx::__anon5600aa060502(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 239–246

```
238 Захват лямбды — [Func = MoveTemp(ProcessElement)]
240 Цикл — for (int32 i = 0; i < Count; ++i)
242   Вызывает Func(StartReadIndex + i, StartWriteIndex + i)
245 Возвращает Count
```

<a id="sym-578384"></a>

## FPCGAsync::AsyncProcessingOneToOneEx::__anon5600aa060602

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 248 · function

```
FPCGAsync::AsyncProcessingOneToOneEx::__anon5600aa060602(int32, int32, int32)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — []
248 Вызывает ensure(false)
```

<a id="sym-578385"></a>

## FPCGAsync::AsyncProcessingOneToOneEx::__anon5600aa060702

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 249 · function

```
FPCGAsync::AsyncProcessingOneToOneEx::__anon5600aa060702(int32 Count)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [NumIterations]
249 Вызывает ensure(NumIterations == Count)
```

<a id="sym-578386"></a>

## FPCGAsync::AsyncProcessing

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 290 · function

```
bool FPCGAsync::AsyncProcessing(FPCGAsyncState * AsyncState,int32 NumIterations,TArray<OutputType,AllocatorType> & OutData,Func && InFunc,const bool bEnableTimeSlicing,const int32 ChunkSize=64,bool bAllowChunkSizeOverride=true)
```

AST · строки 290–316

```
292 Объявляет — auto Initialize = [&OutData, NumIterations]() { // Array will be shrunk at the end of the processing. OutData.SetNumUninitialized(NumIterations, EAllowShrinking::No); };
298 Объявляет — auto IterationInnerLoop = [Func = MoveTemp(InFunc), &OutData](int32 ReadIndex, int32 WriteIndex) -> int32 { return Func(ReadIndex, OutData[WriteIndex]); };
303 Объявляет — auto MoveData = [&OutData](int32 ReadIndex, int32 WriteIndex) { OutData[WriteIndex] = std::move(OutData[ReadIndex]); };
308 Объявляет — auto Finished = [&OutData](int32 Count) { // Shrinking can have a big impact on the performance, but without it, we can also hold a big chunk of wasted memory. // Might revisit later if the performance impact is too big. OutData.SetNum(Count); };
315 Возвращает AsyncProcessingEx(AsyncState, NumIterations, Initialize, IterationInnerLoop, MoveData, Finished, bEnableTimeSlicing, ChunkSize, bAllowChunkSizeOverride)
```

<a id="sym-578387"></a>

## FPCGAsync::AsyncProcessing::__anon5600aa060802

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 293 · function

```
FPCGAsync::AsyncProcessing::__anon5600aa060802()
```

Лямбда AST · строки 293–296

```
292 Захват лямбды — [&OutData, NumIterations]
295 Вызывает OutData.SetNumUninitialized(NumIterations, EAllowShrinking::No)
```

<a id="sym-578388"></a>

## FPCGAsync::AsyncProcessing::__anon5600aa060902

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 299 · function

```
int32 FPCGAsync::AsyncProcessing::__anon5600aa060902(int32 ReadIndex, int32 WriteIndex)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [Func = MoveTemp(InFunc), &OutData]
300 Возвращает Func(ReadIndex, OutData[WriteIndex])
```

<a id="sym-578389"></a>

## FPCGAsync::AsyncProcessing::__anon5600aa060a02

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 304 · function

```
FPCGAsync::AsyncProcessing::__anon5600aa060a02(int32 ReadIndex, int32 WriteIndex)
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [&OutData]
305 Записывает в OutData[WriteIndex] значение std::move(OutData[ReadIndex])
```

<a id="sym-578390"></a>

## FPCGAsync::AsyncProcessing::__anon5600aa060b02

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsync.h, строка 309 · function

```
FPCGAsync::AsyncProcessing::__anon5600aa060b02(int32 Count)
```

Лямбда AST · строки 309–313

```
308 Захват лямбды — [&OutData]
312 Вызывает OutData.SetNum(Count)
```

<a id="sym-578391"></a>

## FPCGAsyncState::FPCGAsyncState

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsyncState.h, строка 16 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGAsyncState::FPCGAsyncState()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578392"></a>

## FPCGAsyncState::~FPCGAsyncState

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsyncState.h, строка 17 · prototype

```
FPCGAsyncState::~FPCGAsyncState()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578393"></a>

## FPCGAsyncState::FPCGAsyncState

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsyncState.h, строка 19 · prototype

```
FPCGAsyncState::FPCGAsyncState(const FPCGAsyncState &)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578394"></a>

## FPCGAsyncState::FPCGAsyncState

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsyncState.h, строка 20 · prototype

```
FPCGAsyncState::FPCGAsyncState(FPCGAsyncState &&)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578395"></a>

## FPCGAsyncState::operator =

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsyncState.h, строка 22 · prototype

```
FPCGAsyncState & FPCGAsyncState::operator =(const FPCGAsyncState &)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578396"></a>

## FPCGAsyncState::operator =

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsyncState.h, строка 23 · prototype

```
FPCGAsyncState & FPCGAsyncState::operator =(FPCGAsyncState &&)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578397"></a>

## FPCGAsyncState::ShouldStop

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsyncState.h, строка 69 · prototype

```
bool FPCGAsyncState::ShouldStop() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568830)

Комментарий исходника

```
Returns true if we reached end time.
```

<a id="sym-578398"></a>

## FPCGAsyncState::Reset

Plugins/PCG/Source/PCG/Public/Helpers/PCGAsyncState.h, строка 72 · prototype

```
void FPCGAsyncState::Reset()
```

[Разбор связанной реализации](symbols-0569.md#sym-568831)

Комментарий исходника

```
To be called at the end of an async processing.
```

<a id="sym-578399"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 27 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPCGOnGenerateGraphAsyncCompleted,EPCGGenerationStatus,Status)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGOnGenerateGraphAsyncCompleted,EPCGGenerationStatus,Status). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-578400"></a>

## UPCGGenerateGraphAsync::GenerateGraphAsync

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 41 · prototype

```
UPCGGenerateGraphAsync * UPCGGenerateGraphAsync::GenerateGraphAsync(UPCGGraphInterface * Graph,int32 Seed=42)
```

[Разбор связанной реализации](symbols-0569.md#sym-568832)

Комментарий исходника

```
Triggers async generation of a PCG Standalone Graph.

@param Graph Graph to generate.
@param Seed Seed used to generate graph.
```

<a id="sym-578401"></a>

## UPCGGenerateGraphAsync::Activate

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 49 · prototype

```
void UPCGGenerateGraphAsync::Activate()
```

[Разбор связанной реализации](symbols-0569.md#sym-568833)

<a id="sym-578402"></a>

## UPCGGenerateGraphAsync::OnGenerationDone

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 52 · prototype

```
void UPCGGenerateGraphAsync::OnGenerationDone(IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InStatus)
```

[Разбор связанной реализации](symbols-0569.md#sym-568834)

<a id="sym-578403"></a>

## UPCGBlueprintHelpers::ThrowBlueprintException

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 67 · prototype

```
void UPCGBlueprintHelpers::ThrowBlueprintException(const FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0569.md#sym-568835)

<a id="sym-578404"></a>

## UPCGBlueprintHelpers::ComputeSeedFromPosition

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 70 · prototype

```
int UPCGBlueprintHelpers::ComputeSeedFromPosition(const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0569.md#sym-568836)

<a id="sym-578405"></a>

## UPCGBlueprintHelpers::SetSeedFromPosition

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 73 · prototype

```
void UPCGBlueprintHelpers::SetSeedFromPosition(FPCGPoint & InPoint)
```

[Разбор связанной реализации](symbols-0569.md#sym-568837)

<a id="sym-578406"></a>

## UPCGBlueprintHelpers::GetRandomStreamFromPoint

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 77 · prototype

```
FRandomStream UPCGBlueprintHelpers::GetRandomStreamFromPoint(const FPCGPoint & InPoint,const UPCGSettings * OptionalSettings=nullptr,const UPCGComponent * OptionalComponent=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568838)

Комментарий исходника

```
Creates a random stream from a point's seed and settings/component's seed (optional)
```

<a id="sym-578407"></a>

## UPCGBlueprintHelpers::GetRandomStreamFromTwoPoints

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 81 · prototype

```
FRandomStream UPCGBlueprintHelpers::GetRandomStreamFromTwoPoints(const FPCGPoint & InPointA,const FPCGPoint & InPointB,const UPCGSettings * OptionalSettings=nullptr,const UPCGComponent * OptionalComponent=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568839)

Комментарий исходника

```
Creates a random stream from using the random seeds from two points, as well as settings/component's seed (optional)
```

<a id="sym-578408"></a>

## UPCGBlueprintHelpers::GetSettings

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 85 · prototype

```
const UPCGSettings * UPCGBlueprintHelpers::GetSettings(FPCGContext & Context)
```

[Разбор связанной реализации](symbols-0569.md#sym-568840)

Комментарий исходника

```
Prefer using GetSettingsWithContext
```

<a id="sym-578409"></a>

## UPCGBlueprintHelpers::GetSettingsWithContext

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 88 · prototype

```
const UPCGSettings * UPCGBlueprintHelpers::GetSettingsWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

[Разбор связанной реализации](symbols-0569.md#sym-568841)

<a id="sym-578410"></a>

## UPCGBlueprintHelpers::GetActorData

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 92 · prototype

```
UPCGData * UPCGBlueprintHelpers::GetActorData(FPCGContext & Context)
```

[Разбор связанной реализации](symbols-0569.md#sym-568842)

Комментарий исходника

```
Prefer using GetActorDataWithContext
```

<a id="sym-578411"></a>

## UPCGBlueprintHelpers::GetActorDataWithContext

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 95 · prototype

```
UPCGData * UPCGBlueprintHelpers::GetActorDataWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

[Разбор связанной реализации](symbols-0569.md#sym-568843)

<a id="sym-578412"></a>

## UPCGBlueprintHelpers::GetInputData

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 99 · prototype

```
UPCGData * UPCGBlueprintHelpers::GetInputData(FPCGContext & Context)
```

[Разбор связанной реализации](symbols-0569.md#sym-568844)

Комментарий исходника

```
Prefer using GetInputDataWithContext
```

<a id="sym-578413"></a>

## UPCGBlueprintHelpers::GetInputDataWithContext

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 102 · prototype

```
UPCGData * UPCGBlueprintHelpers::GetInputDataWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

[Разбор связанной реализации](symbols-0569.md#sym-568845)

<a id="sym-578414"></a>

## UPCGBlueprintHelpers::GetComponent

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 106 · prototype

```
UPCGComponent * UPCGBlueprintHelpers::GetComponent(FPCGContext & Context)
```

[Разбор связанной реализации](symbols-0569.md#sym-568846)

Комментарий исходника

```
Prefer using GetComponentWithContext
```

<a id="sym-578415"></a>

## UPCGBlueprintHelpers::GetComponentWithContext

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 109 · prototype

```
UPCGComponent * UPCGBlueprintHelpers::GetComponentWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

[Разбор связанной реализации](symbols-0569.md#sym-568847)

<a id="sym-578416"></a>

## UPCGBlueprintHelpers::GetOriginalComponent

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 113 · prototype

```
UPCGComponent * UPCGBlueprintHelpers::GetOriginalComponent(FPCGContext & Context)
```

[Разбор связанной реализации](symbols-0569.md#sym-568848)

Комментарий исходника

```
Prefer using GetOriginalComponentWithContext
```

<a id="sym-578417"></a>

## UPCGBlueprintHelpers::GetOriginalComponentWithContext

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 116 · prototype

```
UPCGComponent * UPCGBlueprintHelpers::GetOriginalComponentWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

[Разбор связанной реализации](symbols-0569.md#sym-568849)

<a id="sym-578418"></a>

## UPCGBlueprintHelpers::GetTargetActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 120 · prototype

```
AActor * UPCGBlueprintHelpers::GetTargetActor(FPCGContext & Context,UPCGSpatialData * SpatialData)
```

[Разбор связанной реализации](symbols-0569.md#sym-568850)

Комментарий исходника

```
Prefer using GetTargetActorWithContext
```

<a id="sym-578419"></a>

## UPCGBlueprintHelpers::GetTargetActorWithContext

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 123 · prototype

```
AActor * UPCGBlueprintHelpers::GetTargetActorWithContext(const FPCGBlueprintContextHandle & ContextHandle,UPCGSpatialData * SpatialData)
```

[Разбор связанной реализации](symbols-0569.md#sym-568851)

<a id="sym-578420"></a>

## UPCGBlueprintHelpers::SetExtents

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 126 · prototype

```
void UPCGBlueprintHelpers::SetExtents(FPCGPoint & InPoint,const FVector & InExtents)
```

[Разбор связанной реализации](symbols-0569.md#sym-568852)

<a id="sym-578421"></a>

## UPCGBlueprintHelpers::GetExtents

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 129 · prototype

```
FVector UPCGBlueprintHelpers::GetExtents(const FPCGPoint & InPoint)
```

[Разбор связанной реализации](symbols-0569.md#sym-568853)

<a id="sym-578422"></a>

## UPCGBlueprintHelpers::SetLocalCenter

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 132 · prototype

```
void UPCGBlueprintHelpers::SetLocalCenter(FPCGPoint & InPoint,const FVector & InLocalCenter)
```

[Разбор связанной реализации](symbols-0569.md#sym-568854)

<a id="sym-578423"></a>

## UPCGBlueprintHelpers::GetLocalCenter

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 135 · prototype

```
FVector UPCGBlueprintHelpers::GetLocalCenter(const FPCGPoint & InPoint)
```

[Разбор связанной реализации](symbols-0569.md#sym-568855)

<a id="sym-578424"></a>

## UPCGBlueprintHelpers::GetTransformedBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 138 · prototype

```
FBox UPCGBlueprintHelpers::GetTransformedBounds(const FPCGPoint & InPoint)
```

[Разбор связанной реализации](symbols-0569.md#sym-568856)

<a id="sym-578425"></a>

## UPCGBlueprintHelpers::GetActorBoundsPCG

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 141 · prototype

```
FBox UPCGBlueprintHelpers::GetActorBoundsPCG(AActor * InActor,bool bIgnorePCGCreatedComponents=true)
```

[Разбор связанной реализации](symbols-0569.md#sym-568857)

<a id="sym-578426"></a>

## UPCGBlueprintHelpers::GetActorLocalBoundsPCG

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 144 · prototype

```
FBox UPCGBlueprintHelpers::GetActorLocalBoundsPCG(AActor * InActor,bool bIgnorePCGCreatedComponents=true)
```

[Разбор связанной реализации](symbols-0569.md#sym-568858)

<a id="sym-578427"></a>

## UPCGBlueprintHelpers::CreatePCGDataFromActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 147 · prototype

```
UPCGData * UPCGBlueprintHelpers::CreatePCGDataFromActor(AActor * InActor,bool bParseActor=true)
```

[Разбор связанной реализации](symbols-0569.md#sym-568859)

<a id="sym-578428"></a>

## UPCGBlueprintHelpers::GetInterpolatedPCGLandscapeLayerWeights

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 150 · prototype

```
TArray<FPCGLandscapeLayerWeight> UPCGBlueprintHelpers::GetInterpolatedPCGLandscapeLayerWeights(UObject * WorldContextObject,const FVector & Location)
```

[Разбор связанной реализации](symbols-0569.md#sym-568860)

<a id="sym-578429"></a>

## UPCGBlueprintHelpers::GetTaskId

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 154 · prototype

```
int64 UPCGBlueprintHelpers::GetTaskId(FPCGContext & Context)
```

[Разбор связанной реализации](symbols-0569.md#sym-568862)

Комментарий исходника

```
Prefer using GetTaskIdWithContext
```

<a id="sym-578430"></a>

## UPCGBlueprintHelpers::GetTaskIdWithContext

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 157 · prototype

```
int64 UPCGBlueprintHelpers::GetTaskIdWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

[Разбор связанной реализации](symbols-0569.md#sym-568863)

<a id="sym-578431"></a>

## UPCGBlueprintHelpers::FlushPCGCache

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 161 · prototype

```
bool UPCGBlueprintHelpers::FlushPCGCache()
```

[Разбор связанной реализации](symbols-0569.md#sym-568864)

Комментарий исходника

```
Flush the cache, to be used if you have changed something PCG depends on at runtime. Same as `pcg.FlushCache` command. Returns true if it succeeded.
```

<a id="sym-578432"></a>

## UPCGBlueprintHelpers::RefreshPCGRuntimeComponent

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 165 · prototype

```
void UPCGBlueprintHelpers::RefreshPCGRuntimeComponent(UPCGComponent * InComponent,const bool bFlushCache=false)
```

[Разбор связанной реализации](symbols-0569.md#sym-568865)

Комментарий исходника

```
Refresh a component set to Generate At Runtime, if some parameters changed. Can also flush the cache.
```

<a id="sym-578433"></a>

## UPCGBlueprintHelpers::DuplicateData

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 169 · prototype

```
UPCGData * UPCGBlueprintHelpers::DuplicateData(const UPCGData * InData,FPCGContext & Context,bool bInitializeMetadata=true)
```

[Разбор связанной реализации](symbols-0569.md#sym-568866)

Комментарий исходника

```
Prefer using DuplicateDataWithContext
```

<a id="sym-578434"></a>

## UPCGBlueprintHelpers::DuplicateDataWithContext

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 174 · prototype

```
UPCGData * UPCGBlueprintHelpers::DuplicateDataWithContext(const UPCGData * InData,const FPCGBlueprintContextHandle & ContextHandle,bool bInitializeMetadata=true)
```

[Разбор связанной реализации](symbols-0569.md#sym-568867)

Комментарий исходника

```
Return a copy of the data, with Metadata inheritance for spatial data.
```

<a id="sym-578435"></a>

## UPCGBlueprintHelpers::ExtractStructureAsAttributeSet

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 190 · prototype

```
UPCGParamData * UPCGBlueprintHelpers::ExtractStructureAsAttributeSet(const int32 & Struct,const FName PropertyPath=NAME_None,const FName OutputAttributeName="@Source",const bool bExtract=true,const bool bStrictlySanitizeNames=true)
```

Комментарий исходника

```
Extract a given property from a structure into an Attribute Set. If the Property is None, will extract the full structure. Only works with a structure as input.
@param Struct Structure to extract
@param PropertyPath Path to the property in the structure to extract. Must be a valid property. If None, will extract the structure as input.
@param OutputAttributeName If the property to extract is not a struct/object, can provide an override to the output attribute name. Use @Source to use the PropertyName.
@param bExtract If the property path is not None and reference an object/struct, give the possibility to extract all its members in one go.
@param bStrictlySanitizeNames Output attribute name are already sanitized by default but it keeps some characters like spaces.
This is a stricter option and if the name is not following the object name rule (pretty much only alphanumerical and "_"), it will be sanitized.
Necessary if we have cases with spaces, which doesn't play nicely with PCG attributes.
@return Extracted param data. Can be null if something went wrong.
```

<a id="sym-578436"></a>

## UPCGBlueprintHelpers::DECLARE_FUNCTION

Plugins/PCG/Source/PCG/Public/Helpers/PCGBlueprintHelpers.h, строка 191 · prototype

```
UPCGBlueprintHelpers::DECLARE_FUNCTION(execExtractStructureAsAttributeSet)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-578437"></a>

## PCG::Concepts::TBaseStructure::Get

Plugins/PCG/Source/PCG/Public/Helpers/PCGConcepts.h, строка 34 · prototype

```
PCG::Concepts::TBaseStructure::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-578438"></a>

## PCGDataLayerHelpers::GetDataLayerAssetsFromInput

Plugins/PCG/Source/PCG/Public/Helpers/PCGDataLayerHelpers.h, строка 34 · prototype

```
TArray<TSoftObjectPtr<UDataLayerAsset>> PCGDataLayerHelpers::GetDataLayerAssetsFromInput(FPCGContext * Context,FName InputPinName,const FPCGDataLayerReferenceSelector & DataLayerSelector)
```

[Разбор связанной реализации](symbols-0569.md#sym-568941)

<a id="sym-578439"></a>

## PCGDataLayerHelpers::GetDataLayerAssetsFromInput

Plugins/PCG/Source/PCG/Public/Helpers/PCGDataLayerHelpers.h, строка 35 · prototype

```
TArray<TSoftObjectPtr<UDataLayerAsset>> PCGDataLayerHelpers::GetDataLayerAssetsFromInput(FPCGContext * Context,FName InputPinName,const FPCGAttributePropertyInputSelector & InputSelector)
```

[Разбор связанной реализации](symbols-0569.md#sym-568939)

<a id="sym-578440"></a>

## PCGDataLayerHelpers::GetDataLayerAssetsFromActorReferences

Plugins/PCG/Source/PCG/Public/Helpers/PCGDataLayerHelpers.h, строка 36 · prototype

```
TArray<FSoftObjectPath> PCGDataLayerHelpers::GetDataLayerAssetsFromActorReferences(FPCGContext * Context,const UPCGData * ParamData,const FPCGAttributePropertyInputSelector & ActorReferenceAttribute)
```

[Разбор связанной реализации](symbols-0569.md#sym-568942)

<a id="sym-578441"></a>

## PCGDataLayerHelpers::GetDataLayerInstancesAndCrc

Plugins/PCG/Source/PCG/Public/Helpers/PCGDataLayerHelpers.h, строка 37 · prototype

```
TArray<const UDataLayerInstance * > PCGDataLayerHelpers::GetDataLayerInstancesAndCrc(FPCGContext * Context,const FPCGDataLayerSettings & DataLayerSettings,AActor * DefaulDataLayerSource,int32 & OutCrc)
```

[Разбор связанной реализации](symbols-0569.md#sym-568945)

<a id="sym-578442"></a>

## PCGDataLayerHelpers::GetDatalayerAssetsForActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGDataLayerHelpers.h, строка 38 · prototype

```
TArray<const UDataLayerAsset * > PCGDataLayerHelpers::GetDatalayerAssetsForActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0569.md#sym-568947)

<a id="sym-578443"></a>

## FPCGDataLayerSettings::FPCGDataLayerSettings

Plugins/PCG/Source/PCG/Public/Helpers/PCGDataLayerHelpers.h, строка 71 · prototype

```
FPCGDataLayerSettings::FPCGDataLayerSettings()
```

[Разбор связанной реализации](symbols-0569.md#sym-568948)

<a id="sym-578444"></a>

## FPCGDataLayerSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Helpers/PCGDataLayerHelpers.h, строка 92 · prototype

```
TArray<FPCGPinProperties> FPCGDataLayerSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568949)

<a id="sym-578445"></a>

## FPCGDataLayerSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Helpers/PCGDataLayerHelpers.h, строка 95 · prototype

```
EPCGChangeType FPCGDataLayerSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568950)

<a id="sym-578446"></a>

## FPCGDefaultValueContainer::CreateNewProperty

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 21 · prototype

```
const FProperty * FPCGDefaultValueContainer::CreateNewProperty(FName PropertyName,EPCGMetadataTypes Type)
```

[Разбор связанной реализации](symbols-0569.md#sym-568951)

Комментарий исходника

```
Creates a new FProperty with the specified type. Will overwrite if it already exists. Returns nullptr if the type is invalid.
```

<a id="sym-578447"></a>

## FPCGDefaultValueContainer::FindProperty

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 24 · prototype

```
const FProperty * FPCGDefaultValueContainer::FindProperty(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568952)

Комментарий исходника

```
Finds an FProperty in the property bag. Returns nullptr if it does not exist.
```

<a id="sym-578448"></a>

## FPCGDefaultValueContainer::RemoveProperty

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 27 · prototype

```
void FPCGDefaultValueContainer::RemoveProperty(FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568953)

Комментарий исходника

```
Removes the property in the property bag, if it exists.
```

<a id="sym-578449"></a>

## FPCGDefaultValueContainer::GetCurrentPropertyType

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 30 · prototype

```
EPCGMetadataTypes FPCGDefaultValueContainer::GetCurrentPropertyType(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568954)

Комментарий исходника

```
Find the current metadata subtype of the specified FProperty.
```

<a id="sym-578450"></a>

## FPCGDefaultValueContainer::GetPropertyValueAsString

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 33 · prototype

```
FString FPCGDefaultValueContainer::GetPropertyValueAsString(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568955)

Комментарий исходника

```
Get the current value of the property as a string.
```

<a id="sym-578451"></a>

## FPCGDefaultValueContainer::SerializeCrc

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 36 · prototype

```
void FPCGDefaultValueContainer::SerializeCrc(FArchiveCrc32 & Crc32) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568957)

Комментарий исходника

```
Serialize the properties into a Crc32 to be used for caching purposes.
```

<a id="sym-578452"></a>

## FPCGDefaultValueContainer::CreateParamData

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 39 · prototype

```
const UPCGParamData * FPCGDefaultValueContainer::CreateParamData(FPCGContext * Context,FName PropertyKey,FName AttributeName=NAME_None) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568956)

Комментарий исходника

```
Helper that creates a Param Data with the typed property as an attribute attached to the metadata.
```

<a id="sym-578453"></a>

## FPCGDefaultValueContainer::IsPropertyActivated

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 42 · prototype

```
bool FPCGDefaultValueContainer::IsPropertyActivated(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568958)

Комментарий исходника

```
The property exists and is set to active.
```

<a id="sym-578454"></a>

## FPCGDefaultValueContainer::ConvertPropertyType

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 46 · prototype

```
const FProperty * FPCGDefaultValueContainer::ConvertPropertyType(FName PropertyName,EPCGMetadataTypes Type)
```

[Разбор связанной реализации](symbols-0569.md#sym-568959)

Комментарий исходника

```
Change the metadata subtype for the specified FProperty. Will overwrite.
```

<a id="sym-578455"></a>

## FPCGDefaultValueContainer::SetPropertyValueFromString

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 49 · prototype

```
bool FPCGDefaultValueContainer::SetPropertyValueFromString(FName PropertyName,const FString & ValueString)
```

[Разбор связанной реализации](symbols-0569.md#sym-568960)

Комментарий исходника

```
Sets the FProperty's value directly with a string input. Returns true if successful.
```

<a id="sym-578456"></a>

## FPCGDefaultValueContainer::SetPropertyActivated

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 52 · prototype

```
bool FPCGDefaultValueContainer::SetPropertyActivated(FName PropertyName,bool bIsActivated)
```

[Разбор связанной реализации](symbols-0569.md#sym-568961)

Комментарий исходника

```
Sets the property as currently active or inactive. Returns true if a change was made.
```

<a id="sym-578457"></a>

## FPCGDefaultValueContainer::Reset

Plugins/PCG/Source/PCG/Public/Helpers/PCGDefaultValueContainer.h, строка 55 · prototype

```
void FPCGDefaultValueContainer::Reset()
```

[Разбор связанной реализации](symbols-0569.md#sym-568962)

Комментарий исходника

```
Reset the container to empty.
```

<a id="sym-578458"></a>

## FPCGDynamicTrackingHelper::EnableAndInitialize

Plugins/PCG/Source/PCG/Public/Helpers/PCGDynamicTrackingHelpers.h, строка 22 · prototype

```
void FPCGDynamicTrackingHelper::EnableAndInitialize(const FPCGContext * InContext,int32 OptionalNumElements=0)
```

[Разбор связанной реализации](symbols-0569.md#sym-568963)

Комментарий исходника

```
Enable dynamic tracking, will cache the weak ptr of the component and optionally resize the array for keys.
```

<a id="sym-578459"></a>

## FPCGDynamicTrackingHelper::AddToTracking

Plugins/PCG/Source/PCG/Public/Helpers/PCGDynamicTrackingHelpers.h, строка 25 · prototype

```
void FPCGDynamicTrackingHelper::AddToTracking(FPCGSelectionKey && InKey,bool bIsCulled)
```

[Разбор связанной реализации](symbols-0569.md#sym-568964)

Комментарий исходника

```
Add the key to the tracking, will be uniquely added to the array.
```

<a id="sym-578460"></a>

## FPCGDynamicTrackingHelper::Finalize

Plugins/PCG/Source/PCG/Public/Helpers/PCGDynamicTrackingHelpers.h, строка 28 · prototype

```
void FPCGDynamicTrackingHelper::Finalize(const FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0569.md#sym-568965)

Комментарий исходника

```
Push all the tracked keys to the ceched component if still valid and the same as the context.
```

<a id="sym-578461"></a>

## FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey

Plugins/PCG/Source/PCG/Public/Helpers/PCGDynamicTrackingHelpers.h, строка 31 · prototype

```
void FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(FPCGContext * InContext,FPCGSelectionKey && InKey,bool bIsCulled)
```

[Разбор связанной реализации](symbols-0569.md#sym-568966)

Комментарий исходника

```
Convenient function to push just a single tracking key to the component.
```

<a id="sym-578462"></a>

## FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey

Plugins/PCG/Source/PCG/Public/Helpers/PCGDynamicTrackingHelpers.h, строка 34 · prototype

```
void FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(FPCGContext * InContext,const FPCGActorSelectorSettings & InSelector)
```

[Разбор связанной реализации](symbols-0569.md#sym-568967)

Комментарий исходника

```
Convenience function to push just a single selector as a tracking key to the component.
```

<a id="sym-578463"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 17 · function

```
TValueOrError<T,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 17–17

```
17 Операция — static_assert(StaticFail<T>, "Invalid graph parameter type");
17 Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
```

<a id="sym-578464"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 19 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const T & Value)
```

AST · строки 19–19

```
19 Операция — static_assert(StaticFail<T>, "Invalid graph parameter type");
19 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-578465"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 22 · prototype

```
UE_API TValueOrError<uint64,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0569.md#sym-568988)

Комментарий исходника

```
Enum Objects are a special signature
```

<a id="sym-578466"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 23 · prototype

```
UE_API EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const uint64 & Value,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0570.md#sym-569009)

<a id="sym-578467"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 27 · prototype

```
TValueOrError<float,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568968)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578468"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 28 · prototype

```
TValueOrError<double,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568969)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578469"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 29 · prototype

```
TValueOrError<bool,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568970)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578470"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 30 · prototype

```
TValueOrError<uint8,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568971)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578471"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 31 · prototype

```
TValueOrError<int32,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568972)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578472"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 32 · prototype

```
TValueOrError<int64,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568973)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578473"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 33 · prototype

```
TValueOrError<FName,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568974)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578474"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 34 · prototype

```
TValueOrError<FString,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568975)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578475"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 35 · prototype

```
TValueOrError<FSoftObjectPath,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568976)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578476"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 36 · prototype

```
TValueOrError<FSoftClassPath,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568977)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578477"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 37 · prototype

```
TValueOrError<TSoftObjectPtr<UObject>,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568978)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578478"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 38 · prototype

```
TValueOrError<TSoftClassPtr<UObject>,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568979)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578479"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 39 · prototype

```
TValueOrError<UObject *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568980)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578480"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 40 · prototype

```
TValueOrError<UClass *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568981)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578481"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 41 · prototype

```
TValueOrError<FVector *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568982)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578482"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 42 · prototype

```
TValueOrError<FRotator *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568983)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578483"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 43 · prototype

```
TValueOrError<FTransform *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568984)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578484"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 44 · prototype

```
TValueOrError<FVector4 *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568985)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578485"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 45 · prototype

```
TValueOrError<FVector2D *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568986)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578486"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 46 · prototype

```
TValueOrError<FQuat *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0569.md#sym-568987)

Комментарий исходника

```
Template declarations necessary for DLL API
```

<a id="sym-578487"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 48 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const float & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568989)

<a id="sym-578488"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 49 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const double & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568990)

<a id="sym-578489"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 50 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const bool & bValue)
```

[Разбор связанной реализации](symbols-0569.md#sym-568991)

<a id="sym-578490"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 51 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const uint8 & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568992)

<a id="sym-578491"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 52 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const int32 & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568993)

<a id="sym-578492"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 53 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const int64 & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568994)

<a id="sym-578493"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 54 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FName & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568995)

<a id="sym-578494"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 55 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FString & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568996)

<a id="sym-578495"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 56 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568997)

<a id="sym-578496"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 57 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FSoftClassPath & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568998)

<a id="sym-578497"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 58 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const TSoftObjectPtr<UObject> & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-568999)

<a id="sym-578498"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 59 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const TSoftClassPtr<UObject> & Value)
```

[Разбор связанной реализации](symbols-0569.md#sym-569000)

<a id="sym-578499"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 60 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,UObject * const & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569001)

<a id="sym-578500"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 61 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,UClass * const & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569002)

<a id="sym-578501"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 62 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FVector & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569003)

<a id="sym-578502"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 63 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FRotator & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569004)

<a id="sym-578503"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 64 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FTransform & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569005)

<a id="sym-578504"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 65 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FVector4 & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569006)

<a id="sym-578505"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 66 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569007)

<a id="sym-578506"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 67 · prototype

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FQuat & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569008)

<a id="sym-578507"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 72 · prototype

```
TValueOrError<FSoftObjectPath *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569010)

<a id="sym-578508"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParameterExtension.h, строка 76 · prototype

```
TValueOrError<FSoftClassPath *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569011)

<a id="sym-578509"></a>

## PCGGraphParameter::Helpers::GenerateUniqueName

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 18 · prototype

```
bool PCGGraphParameter::Helpers::GenerateUniqueName(const UPCGGraphInterface * InGraph,FName & InOutName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569017)

<a id="sym-578510"></a>

## PCGGraphParameter::Helpers::LogGraphParamNamingErrors

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 20 · prototype

```
void PCGGraphParameter::Helpers::LogGraphParamNamingErrors(FName IntendedName,const EPropertyBagAlterationResult Result,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569018)

<a id="sym-578511"></a>

## UPCGGraphParametersHelpers::IsOverridden

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 33 · prototype

```
UE_API bool UPCGGraphParametersHelpers::IsOverridden(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569019)

<a id="sym-578512"></a>

## UPCGGraphParametersHelpers::GetFloatParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 40 · prototype

```
UE_API float UPCGGraphParametersHelpers::GetFloatParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569020)

<a id="sym-578513"></a>

## UPCGGraphParametersHelpers::GetDoubleParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 43 · prototype

```
UE_API double UPCGGraphParametersHelpers::GetDoubleParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569021)

<a id="sym-578514"></a>

## UPCGGraphParametersHelpers::GetBoolParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 46 · prototype

```
UE_API bool UPCGGraphParametersHelpers::GetBoolParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569022)

<a id="sym-578515"></a>

## UPCGGraphParametersHelpers::GetByteParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 49 · prototype

```
UE_API uint8 UPCGGraphParametersHelpers::GetByteParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569023)

<a id="sym-578516"></a>

## UPCGGraphParametersHelpers::GetInt32Parameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 52 · prototype

```
UE_API int32 UPCGGraphParametersHelpers::GetInt32Parameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569024)

<a id="sym-578517"></a>

## UPCGGraphParametersHelpers::GetInt64Parameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 55 · prototype

```
UE_API int64 UPCGGraphParametersHelpers::GetInt64Parameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569025)

<a id="sym-578518"></a>

## UPCGGraphParametersHelpers::GetNameParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 58 · prototype

```
UE_API FName UPCGGraphParametersHelpers::GetNameParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569026)

<a id="sym-578519"></a>

## UPCGGraphParametersHelpers::GetStringParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 61 · prototype

```
UE_API FString UPCGGraphParametersHelpers::GetStringParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569027)

<a id="sym-578520"></a>

## UPCGGraphParametersHelpers::GetEnumParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 64 · prototype

```
UE_API uint8 UPCGGraphParametersHelpers::GetEnumParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569028)

<a id="sym-578521"></a>

## UPCGGraphParametersHelpers::GetSoftObjectPathParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 67 · prototype

```
UE_API FSoftObjectPath UPCGGraphParametersHelpers::GetSoftObjectPathParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569029)

<a id="sym-578522"></a>

## UPCGGraphParametersHelpers::GetSoftObjectParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 70 · prototype

```
UE_API TSoftObjectPtr<UObject> UPCGGraphParametersHelpers::GetSoftObjectParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569030)

<a id="sym-578523"></a>

## UPCGGraphParametersHelpers::GetSoftClassParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 73 · prototype

```
UE_API TSoftClassPtr<UObject> UPCGGraphParametersHelpers::GetSoftClassParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569031)

<a id="sym-578524"></a>

## UPCGGraphParametersHelpers::GetObjectParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 76 · prototype

```
UE_API UObject * UPCGGraphParametersHelpers::GetObjectParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569032)

<a id="sym-578525"></a>

## UPCGGraphParametersHelpers::GetClassParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 79 · prototype

```
UE_API UClass * UPCGGraphParametersHelpers::GetClassParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569033)

<a id="sym-578526"></a>

## UPCGGraphParametersHelpers::GetVectorParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 82 · prototype

```
UE_API FVector UPCGGraphParametersHelpers::GetVectorParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569034)

<a id="sym-578527"></a>

## UPCGGraphParametersHelpers::GetRotatorParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 85 · prototype

```
UE_API FRotator UPCGGraphParametersHelpers::GetRotatorParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569035)

<a id="sym-578528"></a>

## UPCGGraphParametersHelpers::GetTransformParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 88 · prototype

```
UE_API FTransform UPCGGraphParametersHelpers::GetTransformParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569036)

<a id="sym-578529"></a>

## UPCGGraphParametersHelpers::GetVector4Parameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 91 · prototype

```
UE_API FVector4 UPCGGraphParametersHelpers::GetVector4Parameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569037)

<a id="sym-578530"></a>

## UPCGGraphParametersHelpers::GetVector2DParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 94 · prototype

```
UE_API FVector2D UPCGGraphParametersHelpers::GetVector2DParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569038)

<a id="sym-578531"></a>

## UPCGGraphParametersHelpers::GetQuaternionParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 97 · prototype

```
UE_API FQuat UPCGGraphParametersHelpers::GetQuaternionParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

[Разбор связанной реализации](symbols-0570.md#sym-569039)

<a id="sym-578532"></a>

## UPCGGraphParametersHelpers::SetFloatParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 104 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetFloatParameter(UPCGGraphInterface * GraphInterface,const FName Name,const float Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569040)

<a id="sym-578533"></a>

## UPCGGraphParametersHelpers::SetDoubleParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 107 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetDoubleParameter(UPCGGraphInterface * GraphInterface,const FName Name,const double Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569041)

<a id="sym-578534"></a>

## UPCGGraphParametersHelpers::SetBoolParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 110 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetBoolParameter(UPCGGraphInterface * GraphInterface,const FName Name,const bool bValue)
```

[Разбор связанной реализации](symbols-0570.md#sym-569042)

<a id="sym-578535"></a>

## UPCGGraphParametersHelpers::SetByteParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 113 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetByteParameter(UPCGGraphInterface * GraphInterface,const FName Name,const uint8 Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569043)

<a id="sym-578536"></a>

## UPCGGraphParametersHelpers::SetInt32Parameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 116 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetInt32Parameter(UPCGGraphInterface * GraphInterface,const FName Name,const int32 Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569044)

<a id="sym-578537"></a>

## UPCGGraphParametersHelpers::SetInt64Parameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 119 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetInt64Parameter(UPCGGraphInterface * GraphInterface,const FName Name,const int64 Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569045)

<a id="sym-578538"></a>

## UPCGGraphParametersHelpers::SetNameParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 122 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetNameParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FName Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569046)

<a id="sym-578539"></a>

## UPCGGraphParametersHelpers::SetStringParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 125 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetStringParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FString Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569047)

<a id="sym-578540"></a>

## UPCGGraphParametersHelpers::SetEnumParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 128 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetEnumParameter(UPCGGraphInterface * GraphInterface,const FName Name,const uint8 Value,const UEnum * Enum=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569048)

<a id="sym-578541"></a>

## UPCGGraphParametersHelpers::SetSoftObjectPathParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 131 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetSoftObjectPathParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569049)

<a id="sym-578542"></a>

## UPCGGraphParametersHelpers::SetSoftObjectParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 134 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetSoftObjectParameter(UPCGGraphInterface * GraphInterface,const FName Name,const TSoftObjectPtr<UObject> & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569050)

<a id="sym-578543"></a>

## UPCGGraphParametersHelpers::SetSoftClassParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 137 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetSoftClassParameter(UPCGGraphInterface * GraphInterface,const FName Name,const TSoftClassPtr<UObject> & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569051)

<a id="sym-578544"></a>

## UPCGGraphParametersHelpers::SetObjectParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 140 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetObjectParameter(UPCGGraphInterface * GraphInterface,const FName Name,UObject * Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569052)

<a id="sym-578545"></a>

## UPCGGraphParametersHelpers::SetClassParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 143 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetClassParameter(UPCGGraphInterface * GraphInterface,const FName Name,UClass * Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569053)

<a id="sym-578546"></a>

## UPCGGraphParametersHelpers::SetVectorParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 146 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetVectorParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FVector & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569054)

<a id="sym-578547"></a>

## UPCGGraphParametersHelpers::SetRotatorParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 149 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetRotatorParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FRotator & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569055)

<a id="sym-578548"></a>

## UPCGGraphParametersHelpers::SetTransformParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 152 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetTransformParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FTransform & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569056)

<a id="sym-578549"></a>

## UPCGGraphParametersHelpers::SetVector4Parameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 155 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetVector4Parameter(UPCGGraphInterface * GraphInterface,const FName Name,const FVector4 & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569057)

<a id="sym-578550"></a>

## UPCGGraphParametersHelpers::SetVector2DParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 158 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetVector2DParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FVector2D & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569058)

<a id="sym-578551"></a>

## UPCGGraphParametersHelpers::SetQuaternionParameter

Plugins/PCG/Source/PCG/Public/Helpers/PCGGraphParametersHelpers.h, строка 161 · prototype

```
UE_API void UPCGGraphParametersHelpers::SetQuaternionParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FQuat & Value)
```

[Разбор связанной реализации](symbols-0570.md#sym-569059)

<a id="sym-578552"></a>

## PCGHLODHelpers::GetHLODLayerAndCrc

Plugins/PCG/Source/PCG/Public/Helpers/PCGHLODHelpers.h, строка 24 · prototype

```
UHLODLayer * PCGHLODHelpers::GetHLODLayerAndCrc(FPCGContext * Context,const FPCGHLODSettings & HLODSettings,AActor * DefaultHLODLayerSource,AActor * TemplateActor,int32 & OutCrc)
```

[Разбор связанной реализации](symbols-0570.md#sym-569060)

<a id="sym-578553"></a>

## PCGHelpers::ComputeSeed

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 40 · prototype

```
int PCGHelpers::ComputeSeed(int A)
```

[Разбор связанной реализации](symbols-0570.md#sym-569061)

<a id="sym-578554"></a>

## PCGHelpers::ComputeSeed

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 41 · prototype

```
int PCGHelpers::ComputeSeed(int A,int B)
```

[Разбор связанной реализации](symbols-0570.md#sym-569062)

<a id="sym-578555"></a>

## PCGHelpers::ComputeSeed

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 42 · prototype

```
int PCGHelpers::ComputeSeed(int A,int B,int C)
```

[Разбор связанной реализации](symbols-0570.md#sym-569063)

<a id="sym-578556"></a>

## PCGHelpers::ComputeSeedFromPosition

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 43 · prototype

```
int PCGHelpers::ComputeSeedFromPosition(const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0570.md#sym-569064)

<a id="sym-578557"></a>

## PCGHelpers::GetRandomStreamFromSeed

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 44 · prototype

```
FRandomStream PCGHelpers::GetRandomStreamFromSeed(int32 Seed,const UPCGSettings * OptionalSettings=nullptr,const IPCGGraphExecutionSource * OptionalExecutionSource=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569065)

<a id="sym-578558"></a>

## PCGHelpers::GetRandomStreamFromTwoSeeds

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 45 · prototype

```
FRandomStream PCGHelpers::GetRandomStreamFromTwoSeeds(int32 SeedA,int32 SeedB,const UPCGSettings * OptionalSettings=nullptr,const IPCGGraphExecutionSource * OptionalExecutionSource=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569066)

<a id="sym-578559"></a>

## PCGHelpers::IsInsideBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 47 · prototype

```
bool PCGHelpers::IsInsideBounds(const FBox & InBox,const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0570.md#sym-569067)

<a id="sym-578560"></a>

## PCGHelpers::IsInsideBoundsXY

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 48 · prototype

```
bool PCGHelpers::IsInsideBoundsXY(const FBox & InBox,const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0570.md#sym-569068)

<a id="sym-578561"></a>

## PCGHelpers::OverlapBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 50 · prototype

```
FBox PCGHelpers::OverlapBounds(const FBox & InBoxA,const FBox & InBoxB)
```

[Разбор связанной реализации](symbols-0570.md#sym-569069)

<a id="sym-578562"></a>

## PCGHelpers::GetGridBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 53 · prototype

```
FBox PCGHelpers::GetGridBounds(const AActor * InActor,const IPCGGraphExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0570.md#sym-569070)

Комментарий исходника

```
Returns the bounds of InActor, intersected with the execution source if InActor is a partition actor
```

<a id="sym-578563"></a>

## PCGHelpers::GetActorBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 55 · prototype

```
FBox PCGHelpers::GetActorBounds(const AActor * InActor,bool bIgnorePCGCreatedComponents=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569071)

<a id="sym-578564"></a>

## PCGHelpers::GetActorLocalBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 56 · prototype

```
FBox PCGHelpers::GetActorLocalBounds(const AActor * InActor,bool bIgnorePCGCreatedComponents=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569073)

<a id="sym-578565"></a>

## PCGHelpers::GetLandscapeBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 57 · prototype

```
FBox PCGHelpers::GetLandscapeBounds(const ALandscapeProxy * InLandscape)
```

[Разбор связанной реализации](symbols-0570.md#sym-569076)

<a id="sym-578566"></a>

## PCGHelpers::GetLandscape

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 59 · prototype

```
ALandscape * PCGHelpers::GetLandscape(UWorld * InWorld,const FBox & InActorBounds)
```

[Разбор связанной реализации](symbols-0570.md#sym-569078)

<a id="sym-578567"></a>

## PCGHelpers::GetLandscapeProxies

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 60 · prototype

```
TArray<TWeakObjectPtr<ALandscapeProxy>> PCGHelpers::GetLandscapeProxies(UWorld * InWorld,const FBox & InActorBounds)
```

[Разбор связанной реализации](symbols-0570.md#sym-569079)

<a id="sym-578568"></a>

## PCGHelpers::GetAllLandscapeProxies

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 61 · prototype

```
TArray<TWeakObjectPtr<ALandscapeProxy>> PCGHelpers::GetAllLandscapeProxies(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0570.md#sym-569077)

<a id="sym-578569"></a>

## PCGHelpers::IsRuntimeOrPIE

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 63 · prototype

```
bool PCGHelpers::IsRuntimeOrPIE()
```

[Разбор связанной реализации](symbols-0570.md#sym-569075)

<a id="sym-578570"></a>

## PCGHelpers::GetPCGWorldActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 65 · prototype

```
APCGWorldActor * PCGHelpers::GetPCGWorldActor(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0570.md#sym-569080)

<a id="sym-578571"></a>

## PCGHelpers::FindPCGWorldActor

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 66 · prototype

```
APCGWorldActor * PCGHelpers::FindPCGWorldActor(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0570.md#sym-569081)

<a id="sym-578572"></a>

## PCGHelpers::GetStringArrayFromCommaSeparatedString

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 69 · prototype

```
TArray<FString> PCGHelpers::GetStringArrayFromCommaSeparatedString(const FString & InCommaSeparatedString,const FPCGContext * InOptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569082)

<a id="sym-578573"></a>

## PCGHelpers::GetStringArrayFromCommaSeparatedList

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 70 · prototype

```
TArray<FString> PCGHelpers::GetStringArrayFromCommaSeparatedList(const FString & InCommaSeparatedString)
```

[Разбор связанной реализации](symbols-0570.md#sym-569083)

<a id="sym-578574"></a>

## PCGHelpers::GatherDependencies

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 73 · prototype

```
void PCGHelpers::GatherDependencies(UObject * Object,TSet<TObjectPtr<UObject>> & OutDependencies,int32 MaxDepth=-1,const TArray<UClass * > & InExcludedClasses={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569085)

<a id="sym-578575"></a>

## PCGHelpers::GatherDependencies

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 74 · prototype

```
void PCGHelpers::GatherDependencies(FProperty * Property,const void * InContainer,TSet<TObjectPtr<UObject>> & OutDependencies,int32 MaxDepth,const TArray<UClass * > & InExcludedClasses={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569086)

<a id="sym-578576"></a>

## PCGHelpers::IsInWorldPartitionBuilderCommandletContext

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 77 · prototype

```
bool PCGHelpers::IsInWorldPartitionBuilderCommandletContext()
```

[Разбор связанной реализации](symbols-0570.md#sym-569089)

Комментарий исходника

```
Returns true if it's running a World Partition builder commandlet.
```

<a id="sym-578577"></a>

## PCGHelpers::IsNewObjectAndNotDefault

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 86 · prototype

```
bool PCGHelpers::IsNewObjectAndNotDefault(const UObject * InObject,bool bCheckHierarchy=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569090)

Комментарий исходника

```
Check if an object is a new object and not the CDO.

Some objects might not have the appropriate flags if they are embedded inside of other objects. 
Use the bCheckHierarchy flag to true to go up the object hierarchy if you want to check for this situation.
```

<a id="sym-578578"></a>

## PCGHelpers::GetGenerationGridSizes

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 89 · prototype

```
bool PCGHelpers::GetGenerationGridSizes(const UPCGGraph * InGraph,const APCGWorldActor * InWorldActor,PCGHiGenGrid::FSizeArray & OutGridSizes,bool & bOutHasUnbounded)
```

[Разбор связанной реализации](symbols-0570.md#sym-569091)

Комментарий исходника

```
If hierarchical generation is enabled, returns all relevant grid sizes for the graph, otherwise returns partition grid size from world actor.
```

<a id="sym-578579"></a>

## PCGHelpers::GetGenerationGridSize

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 91 · prototype

```
int32 PCGHelpers::GetGenerationGridSize(const IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0570.md#sym-569092)

<a id="sym-578580"></a>

## PCGHelpers::IsRuntimeGeneration

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 92 · prototype

```
bool PCGHelpers::IsRuntimeGeneration(const IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0570.md#sym-569093)

<a id="sym-578581"></a>

## PCGHelpers::GetGeneratedActorsFolderPath

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 95 · prototype

```
void PCGHelpers::GetGeneratedActorsFolderPath(const AActor * InTargetActor,FString & OutFolderPath)
```

[Разбор связанной реализации](symbols-0570.md#sym-569094)

<a id="sym-578582"></a>

## PCGHelpers::GetGeneratedActorsFolderPath

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 96 · prototype

```
void PCGHelpers::GetGeneratedActorsFolderPath(const AActor * InTargetActor,const FPCGContext * InContext,EPCGAttachOptions AttachOptions,FString & OutFolderPath)
```

[Разбор связанной реализации](symbols-0570.md#sym-569095)

<a id="sym-578583"></a>

## PCGHelpers::AttachToParent

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 100 · prototype

```
void PCGHelpers::AttachToParent(AActor * InActorToAttach,AActor * InParent,EPCGAttachOptions AttachOptions,const FString & GeneratedPath=FString ())
```

[Разбор связанной реализации](symbols-0570.md#sym-569096)

<a id="sym-578584"></a>

## PCGHelpers::AttachToParent

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 102 · prototype

```
void PCGHelpers::AttachToParent(AActor * InActorToAttach,AActor * InParent,EPCGAttachOptions AttachOptions,const FPCGContext * InContext,const FString & GeneratedPath=FString ())
```

[Разбор связанной реализации](symbols-0570.md#sym-569097)

<a id="sym-578585"></a>

## PCGHelpers::FindUserFunctions

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 108 · prototype

```
TArray<UFunction * > PCGHelpers::FindUserFunctions(TSubclassOf<UObject> ActorClass,const TArray<FName> & FunctionNames,const TArray<const UFunction * > & FunctionPrototypes,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569098)

Комментарий исходника

```
Finds functions on the actor matching the provided function names. Functions must be marked as CallInEditor
and have parameters matching one of the provided prototypes. Some prototypes are provided in UPCGFunctionPrototypes.
```

<a id="sym-578586"></a>

## PCGHelpers::GetDensityMergeFunction

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 110 · prototype

```
TFunction<float (float,float)> PCGHelpers::GetDensityMergeFunction(EPCGDensityMergeOperation InOperation)
```

[Разбор связанной реализации](symbols-0570.md#sym-569099)

<a id="sym-578587"></a>

## PCGHelpers::GetRandomIndices

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 113 · prototype

```
TArray<int32> PCGHelpers::GetRandomIndices(FRandomStream & RandomStream,const int32 ArraySize,const int32 NumSelections)
```

[Разбор связанной реализации](symbols-0570.md#sym-569109)

Комментарий исходника

```
Get an array of a randomized, uniformly distributed indices to a provided array view.
```

<a id="sym-578588"></a>

## PCGHelpers::IsServer

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 115 · prototype

```
bool PCGHelpers::IsServer(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0570.md#sym-569110)

<a id="sym-578589"></a>

## PCGHelpers::IsDedicatedServer

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 116 · prototype

```
bool PCGHelpers::IsDedicatedServer(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0570.md#sym-569111)

<a id="sym-578590"></a>

## PCGHelpers::IsListenServer

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 117 · prototype

```
bool PCGHelpers::IsListenServer(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0570.md#sym-569112)

<a id="sym-578591"></a>

## PCGHelpers::ShuffleArray

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 121 · function

```
void PCGHelpers::ShuffleArray(FRandomStream & RandomStream,TArray<T> & Array)
```

AST · строки 121–133

```
123 Объявляет — const int32 LastIndex = Array.Num() - 1;
124 Цикл — for (int32 i = 0; i < LastIndex; ++i)
126   Объявляет — const int32 Index = RandomStream.RandRange(i, LastIndex);
128   Если (i != Index)
130     Вызывает Array.Swap(i, Index)
```

<a id="sym-578592"></a>

## PCGHelpers::ShiftArrayElements

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 137 · function

```
void PCGHelpers::ShiftArrayElements(TArrayView<T> Array,int32 NumShifts=1)
```

AST · строки 137–176

```
139 Если (Array.Num() < 2 || NumShifts == 0)
141   Завершает вызов без значения
144 Объявляет — const int32 Count = Array.Num();
145 Обновляет NumShifts операцией %= с Count
146 Если (NumShifts < 0)
148   Обновляет NumShifts операцией += с Count
151 Объявляет — TArray<T> TempArray;
152 Если (std::is_trivially_copyable_v<T>)
154   Вызывает TempArray.SetNumUninitialized(Count)
156 Иначе
158   Вызывает TempArray.SetNum(Count)
161 Цикл — for (int32 i = 0; i < NumShifts; ++i)
163   Записывает в TempArray[i] значение std::move(Array[i + Count - NumShifts])
166 Цикл — for (int32 i = NumShifts; i < Count; ++i)
168   Записывает в TempArray[i] значение std::move(Array[i - NumShifts])
172 Цикл — for (int32 i = 0; i < Count; ++i)
174   Записывает в Array[i] значение std::move(TempArray[i])
```

<a id="sym-578593"></a>

## PCGHelpers::ExecuteOnGameThread

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 180 · function

```
void PCGHelpers::ExecuteOnGameThread(const TCHAR * DebugName,FunctorType && Functor)
```

AST · строки 180–190

```
182 Если (IsInGameThread())
184   Вызывает Functor()
186 Иначе
188   Вызывает ::ExecuteOnGameThread(DebugName, std::forward<FunctorType>(Functor))
```

<a id="sym-578594"></a>

## PCGHelpers::GetNumberOfElements

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 196 · prototype

```
int32 PCGHelpers::GetNumberOfElements(const UPCGData * InData,const FPCGMetadataDomainID & InDomainID=PCGMetadataDomainID::Elements)
```

[Разбор связанной реализации](symbols-0570.md#sym-569113)

Комментарий исходника

```
Create keys for a hypothetical attribute in the provided domain ('Elements' by default), get its count, and create
a const value accessor for retrieving it. Only available if the data supports the provided domain.
```

<a id="sym-578595"></a>

## PCGHelpers::DebugDrawGenerationVolume

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 199 · prototype

```
void PCGHelpers::DebugDrawGenerationVolume(FPCGContext * InContext,const FColor * InOverrideColor=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569114)

<a id="sym-578596"></a>

## UPCGFunctionPrototypes::GetPrototypeWithNoParams

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 210 · function

```
UFunction * UPCGFunctionPrototypes::GetPrototypeWithNoParams()
```

AST · строки 210–210

```
210 Объявляет — FGCScopeGuard Guard;
210 Возвращает FindObject<UFunction>(StaticClass(), TEXT("PrototypeWithNoParams"))
```

<a id="sym-578597"></a>

## UPCGFunctionPrototypes::GetPrototypeWithPointAndMetadata

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 211 · function

```
UFunction * UPCGFunctionPrototypes::GetPrototypeWithPointAndMetadata()
```

AST · строки 211–211

```
211 Объявляет — FGCScopeGuard Guard;
211 Возвращает FindObject<UFunction>(StaticClass(), TEXT("PrototypeWithPointAndMetadata"))
```

<a id="sym-578598"></a>

## UPCGFunctionPrototypes::PrototypeWithNoParams

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 215 · function

```
void UPCGFunctionPrototypes::PrototypeWithNoParams()
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-578599"></a>

## UPCGFunctionPrototypes::PrototypeWithPointAndMetadata

Plugins/PCG/Source/PCG/Public/Helpers/PCGHelpers.h, строка 218 · function

```
void UPCGFunctionPrototypes::PrototypeWithPointAndMetadata(FPCGPoint Point,const UPCGMetadata * Metadata)
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-578600"></a>

## PCGMetadataHelpers::HasSameRoot

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 21 · prototype

```
bool PCGMetadataHelpers::HasSameRoot(const UPCGMetadata * Metadata1,const UPCGMetadata * Metadata2)
```

[Разбор связанной реализации](symbols-0570.md#sym-569116)

<a id="sym-578601"></a>

## PCGMetadataHelpers::HasSameRoot

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 22 · prototype

```
bool PCGMetadataHelpers::HasSameRoot(const FPCGMetadataDomain * Metadata1,const FPCGMetadataDomain * Metadata2)
```

[Разбор связанной реализации](symbols-0570.md#sym-569117)

<a id="sym-578602"></a>

## PCGMetadataHelpers::GetParentMetadata

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 23 · prototype

```
const UPCGMetadata * PCGMetadataHelpers::GetParentMetadata(const UPCGMetadata * Metadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569119)

<a id="sym-578603"></a>

## PCGMetadataHelpers::GetParentMetadata

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 24 · prototype

```
const FPCGMetadataDomain * PCGMetadataHelpers::GetParentMetadata(const FPCGMetadataDomain * Metadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569120)

<a id="sym-578604"></a>

## PCGMetadataHelpers::InitializeMetadataWithDataDomainCopyAndElementsNoCopy

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 29 · prototype

```
void PCGMetadataHelpers::InitializeMetadataWithDataDomainCopyAndElementsNoCopy(const UPCGData * InData,UPCGData * OutData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569121)

Комментарий исходника

```
Useful for data that doesn't support metadata parenting (like ParamData), where we need to copy the data domain,
but only want to add the attributes for the elements domain, because we will copy the values manually.
```

<a id="sym-578605"></a>

## PCGMetadataHelpers::GetDefaultMetadataDomain

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 32 · prototype

```
FPCGMetadataDomain * PCGMetadataHelpers::GetDefaultMetadataDomain(UPCGMetadata * InMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569118)

Комментарий исходника

```
Utility function to break circular dependency for UPCGMetadata deprecation in PCGMetadataAttributeTpl.
```

<a id="sym-578606"></a>

## PCGMetadataHelpers::GetConstMetadata

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 35 · prototype

```
const UPCGMetadata * PCGMetadataHelpers::GetConstMetadata(const UPCGData * InData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569122)

Комментарий исходника

```
Helpers functions to cast in spatial/param and return metadata. Nullptr if data doesn't have metadata
```

<a id="sym-578607"></a>

## PCGMetadataHelpers::GetMutableMetadata

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 36 · prototype

```
UPCGMetadata * PCGMetadataHelpers::GetMutableMetadata(UPCGData * InData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569123)

<a id="sym-578608"></a>

## PCGMetadataHelpers::CreateObjectPathGetter

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 39 · prototype

```
bool PCGMetadataHelpers::CreateObjectPathGetter(const FPCGMetadataAttributeBase * InAttributeBase,TFunction<void (int64,FSoftObjectPath &)> & OutGetter)
```

[Разбор связанной реализации](symbols-0570.md#sym-569124)

Комментарий исходника

```
Create a lambda that will construct a soft object path from an underlying attribute of type FSoftObjectPath or FString. Returns true if successful.
```

<a id="sym-578609"></a>

## PCGMetadataHelpers::CreateObjectOrClassPathGetter

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 42 · prototype

```
bool PCGMetadataHelpers::CreateObjectOrClassPathGetter(const FPCGMetadataAttributeBase * InAttributeBase,TFunction<void (int64,FSoftObjectPath &)> & OutGetter)
```

[Разбор связанной реализации](symbols-0570.md#sym-569127)

Комментарий исходника

```
Create a lambda that will construct a soft object path from an underlying attribute of type FSoftObjectPath or FString. Returns true if successful.
```

<a id="sym-578610"></a>

## PCGMetadataHelpers::CopyAttribute

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 69 · prototype

```
bool PCGMetadataHelpers::CopyAttribute(const FPCGCopyAttributeParams & InParams)
```

[Разбор связанной реализации](symbols-0570.md#sym-569133)

Комментарий исходника

```
Copy the attribute coming from Source Data into Target Data.
```

<a id="sym-578611"></a>

## PCGMetadataHelpers::FPCGCopyAllAttributesParams::InitializeMappingFromDomainNames

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 89 · prototype

```
void PCGMetadataHelpers::FPCGCopyAllAttributesParams::InitializeMappingFromDomainNames(const TMap<FName,FName> & MetadataDomainsMapping)
```

[Разбор связанной реализации](symbols-0570.md#sym-569134)

Комментарий исходника

```
Will initialize DomainMapping using SourceData and TargetData to convert names into domain IDs. If the mapping is empty, will be default -> default.
```

<a id="sym-578612"></a>

## PCGMetadataHelpers::FPCGCopyAllAttributesParams::InitializeMappingForAllDomains

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 92 · prototype

```
void PCGMetadataHelpers::FPCGCopyAllAttributesParams::InitializeMappingForAllDomains()
```

[Разбор связанной реализации](symbols-0570.md#sym-569135)

Комментарий исходника

```
Will map all matching domains.
```

<a id="sym-578613"></a>

## PCGMetadataHelpers::CopyAllAttributes

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 96 · prototype

```
bool PCGMetadataHelpers::CopyAllAttributes(const UPCGData * SourceData,UPCGData * TargetData,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569136)

<a id="sym-578614"></a>

## PCGMetadataHelpers::CopyAllAttributes

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 99 · prototype

```
bool PCGMetadataHelpers::CopyAllAttributes(const FPCGCopyAllAttributesParams & InParams)
```

[Разбор связанной реализации](symbols-0570.md#sym-569137)

Комментарий исходника

```
Copy all the attributes coming from Source Data into Target Data.
```

<a id="sym-578615"></a>

## PCGMetadataHelpers::SetPointAttributes

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 101 · prototype

```
void PCGMetadataHelpers::SetPointAttributes(FPCGMetadataDomain * InOutMetadata,const TArrayView<const FPCGPoint> & InPoints,const FPCGMetadataDomain * InMetadata,const TArrayView<FPCGPoint> & OutPoints,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569139)

<a id="sym-578616"></a>

## PCGMetadataHelpers::ComputePointWeightedAttribute

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 103 · prototype

```
void PCGMetadataHelpers::ComputePointWeightedAttribute(FPCGMetadataDomain * InOutMetadata,FPCGPoint & OutPoint,const TArrayView<TPair<const FPCGPoint *,float>> & InWeightedPoints,const FPCGMetadataDomain * InMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569138)

<a id="sym-578617"></a>

## PCGMetadataHelpers::MetadataTypeSupportsDefaultValues

Plugins/PCG/Source/PCG/Public/Helpers/PCGMetadataHelpers.h, строка 107 · function

```
bool PCGMetadataHelpers::MetadataTypeSupportsDefaultValues(const EPCGMetadataTypes Type)
```

AST · строки 107–135

```
109 Выбор ветви — switch (Type)
111   Ветка EPCGMetadataTypes::Double
112   Ветка EPCGMetadataTypes::Integer32
113   Ветка EPCGMetadataTypes::Integer64
114   Ветка EPCGMetadataTypes::Vector
115   Ветка EPCGMetadataTypes::Vector2
116   Ветка EPCGMetadataTypes::Vector4
117   Ветка EPCGMetadataTypes::String
118   Ветка EPCGMetadataTypes::Name
119   Ветка EPCGMetadataTypes::Boolean
120   Ветка EPCGMetadataTypes::Rotator
121   Ветка EPCGMetadataTypes::Quaternion
122   Ветка EPCGMetadataTypes::Transform
123   Ветка EPCGMetadataTypes::SoftObjectPath
124   Ветка EPCGMetadataTypes::SoftObject
125   Ветка EPCGMetadataTypes::SoftClassPath
126   Ветка EPCGMetadataTypes::SoftClass
127     Возвращает true
129   Ветка EPCGMetadataTypes::Float
131   Ветка EPCGMetadataTypes::Unknown
132   Ветка default
133     Возвращает false
```

<a id="sym-578618"></a>

## FPCGDataPartitionBase::FPCGDataPartitionBase

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 32 · prototype

```
FPCGDataPartitionBase::FPCGDataPartitionBase()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578619"></a>

## FPCGDataPartitionBase::FPCGDataPartitionBase

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 33 · function

```
FPCGDataPartitionBase::FPCGDataPartitionBase(const TArrayView<KeyType> & InKeys)
```

AST · строки 33–39

```
35 Перебор — for (const KeyType& Key : InKeys)
37   Вызывает ElementMap.Emplace(Key, Element())
```

<a id="sym-578620"></a>

## FPCGDataPartitionBase::This

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 41 · function

```
Derived * FPCGDataPartitionBase::This()
```

AST · строки 41–41

```
41 Возвращает static_cast<Derived*>(this)
```

<a id="sym-578621"></a>

## FPCGDataPartitionBase::This

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 42 · function

```
const Derived * FPCGDataPartitionBase::This() const
```

AST · строки 42–42

```
42 Возвращает static_cast<const Derived*>(this)
```

<a id="sym-578622"></a>

## FPCGDataPartitionBase::Initialize

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 45 · function

```
bool FPCGDataPartitionBase::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-578623"></a>

## FPCGDataPartitionBase::InitializeForData

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 46 · function

```
bool FPCGDataPartitionBase::InitializeForData(const UPCGData * Data)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-578624"></a>

## FPCGDataPartitionBase::AddToPartitionData

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 47 · function

```
void FPCGDataPartitionBase::AddToPartitionData(Element * SelectedElement,const UPCGData * ParentData,int32 Index)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-578625"></a>

## FPCGDataPartitionBase::WriteToOutputData

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 48 · function

```
void FPCGDataPartitionBase::WriteToOutputData(const UPCGData * ParentData,UPCGData * OutData,Element * SelectedElement,int32 Index)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-578626"></a>

## FPCGDataPartitionBase::Finalize

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 49 · function

```
void FPCGDataPartitionBase::Finalize(const UPCGData * InData,UPCGData * OutData)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-578627"></a>

## FPCGDataPartitionBase::Select

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 50 · function

```
Element * FPCGDataPartitionBase::Select(int32 Index)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-578628"></a>

## FPCGDataPartitionBase::TimeSlicingCheckFrequency

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 51 · function

```
int32 FPCGDataPartitionBase::TimeSlicingCheckFrequency() const
```

AST · строки 51–51

```
51 Возвращает 1024
```

<a id="sym-578629"></a>

## FPCGDataPartitionBase::SelectMultiple

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 54 · prototype

```
bool FPCGDataPartitionBase::SelectMultiple(FPCGContext & Context,const UPCGData * InData,int32 & InCurrentIndex,int32 InMaxIndex,UPCGData * OutData)
```

[Разбор связанной реализации](symbols-0579.md#sym-578631)

Комментарий исходника

```
API
```

<a id="sym-578630"></a>

## FPCGDataPartitionBase::Reset

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 55 · function

```
void FPCGDataPartitionBase::Reset()
```

Передаёт управление ElementMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает ElementMap.Reset()
```

<a id="sym-578631"></a>

## FPCGDataPartitionBase::SelectMultiple

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointDataPartition.h, строка 62 · function

```
bool FPCGDataPartitionBase::SelectMultiple(FPCGContext & Context,const UPCGData * InData,int32 & InCurrentIndex,int32 InMaxIndex,UPCGData * OutData)
```

AST · строки 62–116

```
64 Если (!InData)
66   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, NSLOCTEXT("PCGDataPartition", "InputMissingData", "Missing input data"))
67   Возвращает true
70 Если (InCurrentIndex == 0)
72   Если (!This()->InitializeForData(InData, OutData))
74     Возвращает true
78 Объявляет — int32 CurrentIndex = InCurrentIndex;
79 Объявляет — int32 LastCheckpointIndex = InCurrentIndex;
80 Объявляет — const int32 TimeSlicingCheckFrequency = This()->TimeSlicingCheckFrequency();
82 Цикл с условием — while (CurrentIndex < InMaxIndex)
84   Объявляет — Element* SelectedElement = This()->Select(CurrentIndex);
85   Если (SelectedElement)
87     Вызывает SelectedElement->Indices.Add(CurrentIndex)
88     Вызывает This()->AddToPartitionData(SelectedElement, InData, CurrentIndex)
91   Вызывает This()->WriteToOutputData(InData, OutData, SelectedElement, CurrentIndex)
93   Операция — ++CurrentIndex
95   Если (CurrentIndex - LastCheckpointIndex >= TimeSlicingCheckFrequency)
97     Если (Context.ShouldStop())
99       Выходит из ближайшего цикла или switch — break;
101     Иначе
103       Записывает в LastCheckpointIndex значение CurrentIndex
108 Записывает в InCurrentIndex значение CurrentIndex
110 Если (CurrentIndex == InMaxIndex)
112   Вызывает This()->Finalize(InData, OutData)
115 Возвращает (CurrentIndex == InMaxIndex)
```

<a id="sym-578632"></a>

## PCGPointHelpers::GetLocalBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 12 · function

```
FBox PCGPointHelpers::GetLocalBounds(const FVector & InBoundsMin,const FVector & InBoundsMax)
```

Возвращает результат FBox с аргументами InBoundsMin, InBoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FBox(InBoundsMin, InBoundsMax)
```

<a id="sym-578633"></a>

## PCGPointHelpers::SetLocalBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 17 · function

```
void PCGPointHelpers::SetLocalBounds(const FBox & InBounds,FVector & OutBoundsMin,FVector & OutBoundsMax)
```

AST · строки 17–21

```
19 Записывает в OutBoundsMin значение InBounds.Min
20 Записывает в OutBoundsMax значение InBounds.Max
```

<a id="sym-578634"></a>

## PCGPointHelpers::GetLocalDensityBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 23 · function

```
FBox PCGPointHelpers::GetLocalDensityBounds(float InSteepness,const FVector & InBoundsMin,const FVector & InBoundsMax)
```

AST · строки 23–26

```
25 Возвращает FBox((2 - InSteepness) * InBoundsMin, (2 - InSteepness) * InBoundsMax)
```

<a id="sym-578635"></a>

## PCGPointHelpers::GetLocalCenter

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 28 · function

```
FVector PCGPointHelpers::GetLocalCenter(const FVector & InBoundsMin,const FVector & InBoundsMax)
```

AST · строки 28–31

```
30 Возвращает (InBoundsMax + InBoundsMin) / 2.0
```

<a id="sym-578636"></a>

## PCGPointHelpers::GetExtents

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 33 · function

```
FVector PCGPointHelpers::GetExtents(const FVector & InBoundsMin,const FVector & InBoundsMax)
```

AST · строки 33–36

```
35 Возвращает (InBoundsMax - InBoundsMin) / 2.0
```

<a id="sym-578637"></a>

## PCGPointHelpers::GetDensityBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 38 · function

```
FBoxSphereBounds PCGPointHelpers::GetDensityBounds(const FTransform & InTransform,float InSteepness,const FVector & InBoundsMin,const FVector & InBoundsMax)
```

AST · строки 38–50

```
40 Если (InTransform.IsRotationNormalized())
42   Возвращает FBoxSphereBounds(PCGPointHelpers::GetLocalDensityBounds(InSteepness, InBoundsMin, InBoundsMax).TransformBy(InTransform))
44 Иначе
46   Объявляет — FTransform TranslationAndScale = InTransform;
47   Вызывает TranslationAndScale.SetRotation(FQuat::Identity)
48   Возвращает FBoxSphereBounds(PCGPointHelpers::GetLocalDensityBounds(InSteepness, InBoundsMin, InBoundsMax).TransformBy(TranslationAndScale))
```

<a id="sym-578638"></a>

## PCGPointHelpers::SetExtents

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 52 · function

```
void PCGPointHelpers::SetExtents(const FVector & InExtents,FVector & InOutBoundsMin,FVector & InOutBoundsMax)
```

AST · строки 52–57

```
54 Объявляет — const FVector Center = PCGPointHelpers::GetLocalCenter(InOutBoundsMin, InOutBoundsMax);
55 Записывает в InOutBoundsMin значение Center - InExtents
56 Записывает в InOutBoundsMax значение Center + InExtents
```

<a id="sym-578639"></a>

## PCGPointHelpers::GetScaledExtents

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 59 · function

```
FVector PCGPointHelpers::GetScaledExtents(const FTransform & InTransform,const FVector & InBoundsMin,const FVector & InBoundsMax)
```

AST · строки 59–62

```
61 Возвращает PCGPointHelpers::GetExtents(InBoundsMin, InBoundsMax) * InTransform.GetScale3D()
```

<a id="sym-578640"></a>

## PCGPointHelpers::SetLocalCenter

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 64 · function

```
void PCGPointHelpers::SetLocalCenter(const FVector & InCenter,FVector & InOutBoundsMin,FVector & InOutBoundsMax)
```

AST · строки 64–69

```
66 Объявляет — const FVector Delta = InCenter - PCGPointHelpers::GetLocalCenter(InOutBoundsMin, InOutBoundsMax);
67 Обновляет InOutBoundsMin операцией += с Delta
68 Обновляет InOutBoundsMax операцией += с Delta
```

<a id="sym-578641"></a>

## PCGPointHelpers::GetLocalSize

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 71 · function

```
FVector PCGPointHelpers::GetLocalSize(const FVector & InBoundsMin,const FVector & InBoundsMax)
```

AST · строки 71–74

```
73 Возвращает InBoundsMax - InBoundsMin
```

<a id="sym-578642"></a>

## PCGPointHelpers::GetScaledLocalSize

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 76 · function

```
FVector PCGPointHelpers::GetScaledLocalSize(const FTransform & InTransform,const FVector & InBoundsMin,const FVector & InBoundsMax)
```

AST · строки 76–79

```
78 Возвращает PCGPointHelpers::GetLocalSize(InBoundsMin, InBoundsMax) * InTransform.GetScale3D()
```

<a id="sym-578643"></a>

## PCGPointHelpers::ApplyScaleToBounds

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 81 · function

```
void PCGPointHelpers::ApplyScaleToBounds(FTransform & InOutTransform,FVector & InOutBoundsMin,FVector & InOutBoundsMax)
```

AST · строки 81–87

```
83 Объявляет — const FVector PointScale = InOutTransform.GetScale3D();
84 Вызывает InOutTransform.SetScale3D(PointScale.GetSignVector())
85 Обновляет InOutBoundsMin операцией *= с PointScale.GetAbs()
86 Обновляет InOutBoundsMax операцией *= с PointScale.GetAbs()
```

<a id="sym-578644"></a>

## PCGPointHelpers::ResetPointCenter

Plugins/PCG/Source/PCG/Public/Helpers/PCGPointHelpers.h, строка 89 · function

```
void PCGPointHelpers::ResetPointCenter(const FVector & BoundsRatio,FTransform & InOutTransform,FVector & InOutBoundsMin,FVector & InOutBoundsMax)
```

AST · строки 89–97

```
91 Объявляет — const FVector NewCenterLocal = FMath::Lerp(InOutBoundsMin, InOutBoundsMax, BoundsRatio);
93 Обновляет InOutBoundsMin операцией -= с NewCenterLocal
94 Обновляет InOutBoundsMax операцией -= с NewCenterLocal
96 Вызывает InOutTransform.SetLocation(InOutTransform.GetLocation() + InOutTransform.TransformVector(NewCenterLocal))
```

<a id="sym-578645"></a>

## PCGPropertyHelpers::GetPropertyValueWithCallback

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 58 · prototype

```
decltype(auto) PCGPropertyHelpers::GetPropertyValueWithCallback(const ObjectType * InObject,const FProperty * InProperty,Func InFunc)
```

[Разбор связанной реализации](symbols-0579.md#sym-578664)

Комментарий исходника

```
Get a property value and pass it as a parameter to a callback function.
@param InObject - The object to read from
@param InProperty - The property to look for
@param InFunc - Callback function that can return anything, and should have a single templated argument, where the property will be.
@returns Forward the result of the callback.
```

<a id="sym-578646"></a>

## PCGPropertyHelpers::SetPropertyValueFromCallback

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 68 · prototype

```
bool PCGPropertyHelpers::SetPropertyValueFromCallback(ObjectType * InObject,const FProperty * InProperty,Func InFunc)
```

[Разбор связанной реализации](symbols-0579.md#sym-578666)

Комментарий исходника

```
Set a property value given by a callback function.
@param InObject - The object to write to
@param InProperty - The property to look for
@param InFunc - Callback function that take a reference to a templated type. It will set the property with this value. returns true if we should set, false otherwise.
@returns Forward the result of the callback
```

<a id="sym-578647"></a>

## PCGPropertyHelpers::GetMetadataTypeFromProperty

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 75 · prototype

```
EPCGMetadataTypes PCGPropertyHelpers::GetMetadataTypeFromProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0570.md#sym-569184)

Комментарий исходника

```
Conversion between property type and PCG type.
@param InProperty - The property to look for
@returns PCG type if the property is supported, Unknown otherwise.
```

<a id="sym-578648"></a>

## PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 83 · prototype

```
FPropertyBagPropertyDesc PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType(FName InPropertyName,EPCGMetadataTypes Type)
```

[Разбор связанной реализации](symbols-0570.md#sym-569185)

Комментарий исходника

```
Conversion between StructUtils' PropertyBag types and PCG type.
@param InPropertyName - The name of the property.
@param Type - The PCG metadata type.
@returns The property bag property type.
```

<a id="sym-578649"></a>

## PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 91 · prototype

```
FPropertyBagPropertyDesc PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType(FName InPropertyName,const FPCGMetadataAttributeDesc & AttributeDesc)
```

[Разбор связанной реализации](symbols-0570.md#sym-569186)

Комментарий исходника

```
Conversion between StructUtils' PropertyBag types and PCG Attribute Desc.
@param InPropertyName - The name of the property.
@param AttributeDesc - The PCG metadata attribute descriptor.
@returns The property bag property type.
```

<a id="sym-578650"></a>

## PCGPropertyHelpers::FExtractorParameters::FExtractorParameters

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 97 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PCGPropertyHelpers::FExtractorParameters::FExtractorParameters()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578651"></a>

## PCGPropertyHelpers::FExtractorParameters::FExtractorParameters

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 98 · prototype

```
PCGPropertyHelpers::FExtractorParameters::FExtractorParameters(const FExtractorParameters &)
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578652"></a>

## PCGPropertyHelpers::FExtractorParameters::FExtractorParameters

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 99 · prototype

```
PCGPropertyHelpers::FExtractorParameters::FExtractorParameters(FExtractorParameters &&)
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578653"></a>

## PCGPropertyHelpers::FExtractorParameters::operator =

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 100 · prototype

```
FExtractorParameters & PCGPropertyHelpers::FExtractorParameters::operator =(const FExtractorParameters &)
```

Явное объявление · строки 100–100

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578654"></a>

## PCGPropertyHelpers::FExtractorParameters::operator =

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 101 · prototype

```
FExtractorParameters & PCGPropertyHelpers::FExtractorParameters::operator =(FExtractorParameters &&)
```

Явное объявление · строки 101–101

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578655"></a>

## PCGPropertyHelpers::FExtractorParameters::FExtractorParameters

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 104 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PCGPropertyHelpers::FExtractorParameters::FExtractorParameters(const void * InContainer,const UStruct * InClass,const FPCGAttributePropertySelector & InPropertySelector,FName InOutputAttributeName,bool bInPropertyNeedsToBeVisible)
```

[Разбор связанной реализации](symbols-0570.md#sym-569181)

<a id="sym-578656"></a>

## PCGPropertyHelpers::FExtractorParameters::FExtractorParameters

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 105 · prototype

```
PCGPropertyHelpers::FExtractorParameters::FExtractorParameters(const void * InContainer,const UStruct * InClass,const TArray<FPCGAttributePropertySelector> & InPropertySelectors,FName InOutputAttributeName,bool bInPropertyNeedsToBeVisible)
```

[Разбор связанной реализации](symbols-0570.md#sym-569182)

<a id="sym-578657"></a>

## PCGPropertyHelpers::FExtractorParameters::FExtractorParameters

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 106 · prototype

```
PCGPropertyHelpers::FExtractorParameters::FExtractorParameters(const void * InContainer,const UStruct * InClass,const FString & InPropertySelectorString,FName InOutputAttributeName,bool bInPropertyNeedsToBeVisible)
```

[Разбор связанной реализации](symbols-0570.md#sym-569183)

<a id="sym-578658"></a>

## PCGPropertyHelpers::ExtractPropertyAsAttributeSet

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 150 · prototype

```
UPCGParamData * PCGPropertyHelpers::ExtractPropertyAsAttributeSet(const FExtractorParameters & Parameters,FPCGContext * OptionalContext=nullptr,TSet<FSoftObjectPath> * OptionalObjectTraversed=nullptr,bool bQuiet=false)
```

Комментарий исходника

```
Extract a given property in an Attribute Set.
@param Parameters - Parameters for extraction, cf above.
@param OptionalContext - Optional context if the extraction is done in a PCG Node, so errors are using the context to log.
@param OptionalObjectTraversed - Optional set to store all objects that we traversed, to be able to react to those objects changes.
```

<a id="sym-578659"></a>

## PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 159 · prototype

```
requires TModels_V<CStaticStructProvider,T> TArray<T> PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs(const UPCGParamData * InParamData,const TMap<FName,TTuple<FName,bool>> * OptionalNameMapping=nullptr,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0579.md#sym-578668)

Комментарий исходника

```
Extract an attribute set in a array of structures. T MUST be a UStruct. Also, it must only contain supported types (so no arrays nor other structures)
@param InParamData - Attribute set that contains the data.
@param OptionalNameMapping - Optional mapping for the name in the structure and the name in the attribute set. Can also say if this property is required, or not and should be defaulted. By default all are defaulted if not found.
@param OptionalContext - Optional context if the extraction is done in a PCG Node, so errors are using the context to log.
```

<a id="sym-578660"></a>

## PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 168 · prototype

```
TArray<FInstancedStruct> PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs(const UPCGParamData * InParamData,const UScriptStruct * InStruct,const TMap<FName,TTuple<FName,bool>> * OptionalNameMapping=nullptr,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569192)

Комментарий исходника

```
Extract an attribute set in a array of structures. Also, it must only contain supported types (so no arrays nor other structures)
@param InParamData - Attribute set that contains the data.
@param InStruct - Structure to extract the param to.
@param OptionalNameMapping - Optional mapping for the name in the structure and the name in the attribute set. Can also say if this property is required, or not and should be defaulted. By default all are defaulted if not found.
@param OptionalContext - Optional context if the extraction is done in a PCG Node, so errors are using the context to log.
```

<a id="sym-578661"></a>

## PCGPropertyHelpers::ExtractAttributeSetToContainers

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 178 · prototype

```
bool PCGPropertyHelpers::ExtractAttributeSetToContainers(const UPCGParamData * InParamData,const UStruct * InStruct,TArrayView<void * > InContainers,const TMap<FName,TTuple<FName,bool>> * OptionalNameMapping=nullptr,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569193)

Комментарий исходника

```
Extract an attribute set in a array of structures. Also, it must only contain supported types (so no arrays nor other structures)
@param InParamData - Attribute set that contains the data.
@param InStruct - Structure to extract the param to.
@param InContainers - Containers of the given structs. The number MUST match the number of entries in the ParamData.
@param OptionalNameMapping - Optional mapping for the name in the structure and the name in the attribute set. Can also say if this property is required, or not and should be defaulted. By default all are defaulted if not found.
@param OptionalContext - Optional context if the extraction is done in a PCG Node, so errors are using the context to log.
```

<a id="sym-578662"></a>

## PCGPropertyHelpers::FindPropertyByName

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 185 · prototype

```
const FProperty * PCGPropertyHelpers::FindPropertyByName(const UStruct * InStruct,const FName InName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569195)

Комментарий исходника

```
More permissive search for a property name if the InStruct is a UserDefinedStruct.
Since the names in editor and at runtime can be different for the properties defined in a UserDefinedStruct, the search will also look for sanitized version of the name if it is not a valid name.
Otherwise just return FindFProperty
```

<a id="sym-578663"></a>

## PCGPropertyHelpers::FindPropertyByNameEx

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 191 · prototype

```
const FProperty * PCGPropertyHelpers::FindPropertyByNameEx(const UStruct * InStruct,const FName InName)
```

[Разбор связанной реализации](symbols-0570.md#sym-569196)

Комментарий исходника

```
More permissive search for a property name in a UserDefinedStruct/UVerseClass.
Since the names in editor and at runtime can be different for the properties defined in a UserDefinedStruct/VerseClass, the search will also look for sanitized version of the name if it is not a valid name.
```

<a id="sym-578664"></a>

## PCGPropertyHelpers::GetPropertyValueWithCallback

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 206 · function

```
decltype(auto) PCGPropertyHelpers::GetPropertyValueWithCallback(const ObjectType * InObject,const FProperty * InProperty,Func InFunc)
```

AST · строки 206–245

```
208 Если (!InObject || !InProperty)
210   Возвращает false
213 Объявляет — TUniquePtr<IPCGAttributeAccessor> PropertyAccessor = PCGAttributeAccessorHelpers::CreatePropertyAccessor(InProperty);
215 Если (!PropertyAccessor.IsValid())
217   Возвращает false
220 Объявляет — auto Getter = [&PropertyAccessor, &InFunc, InObject](auto Dummy) { using Type = decltype(Dummy); Type Value{}; FPCGAttributeAccessorKeysSingleObjectPtr<ObjectType> Key(InObject); if (PropertyAccessor->Get<Type>(Value, Key)) { return InFunc(Value); } else { using ReturnType = decltype(InFunc(0.0)); if constexpr (std::is_same_v<ReturnType, void>) { return; } else { return ReturnType{}; } } };
244 Возвращает PCGMetadataAttribute::CallbackWithRightType(PropertyAccessor->GetUnderlyingType(), Getter)
```

<a id="sym-578665"></a>

## PCGPropertyHelpers::GetPropertyValueWithCallback::__anon72b8ee600102

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 221 · function

```
PCGPropertyHelpers::GetPropertyValueWithCallback::__anon72b8ee600102(auto Dummy)
```

Лямбда AST · строки 221–242

```
220 Захват лямбды — [&PropertyAccessor, &InFunc, InObject]
222 Операция — using Type = decltype(Dummy);
223 Объявляет — Type Value{};
224 Объявляет — FPCGAttributeAccessorKeysSingleObjectPtr<ObjectType> Key(InObject);
226 Если (PropertyAccessor->Get<Type>(Value, Key))
228   Возвращает InFunc(Value)
230 Иначе
232   Операция — using ReturnType = decltype(InFunc(0.0));
233   Если (std::is_same_v<ReturnType, void>)
235     Завершает вызов без значения
237   Иначе
239     Возвращает ReturnType{}
```

<a id="sym-578666"></a>

## PCGPropertyHelpers::SetPropertyValueFromCallback

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 251 · function

```
bool PCGPropertyHelpers::SetPropertyValueFromCallback(ObjectType * InObject,const FProperty * InProperty,Func InFunc)
```

AST · строки 251–282

```
253 Если (!InObject || !InProperty)
255   Возвращает false
258 Объявляет — TUniquePtr<IPCGAttributeAccessor> PropertyAccessor = PCGAttributeAccessorHelpers::CreatePropertyAccessor(InProperty);
260 Если (!PropertyAccessor.IsValid())
262   Возвращает false
265 Объявляет — auto Setter = [&PropertyAccessor, &InFunc, InObject](auto Dummy) -> bool { using Type = decltype(Dummy); Type Value{}; FPCGAttributeAccessorKeysSingleObjectPtr<std::remove_const_t<ObjectType>> Key(InObject); if (InFunc(Value)) { return PropertyAccessor->Set<Type>(Value, Key); } else { return false; } };
281 Возвращает PCGMetadataAttribute::CallbackWithRightType(PropertyAccessor->GetUnderlyingType(), Setter)
```

<a id="sym-578667"></a>

## PCGPropertyHelpers::SetPropertyValueFromCallback::__anon72b8ee600202

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 266 · function

```
bool PCGPropertyHelpers::SetPropertyValueFromCallback::__anon72b8ee600202(auto Dummy)
```

Лямбда AST · строки 266–279

```
265 Захват лямбды — [&PropertyAccessor, &InFunc, InObject]
267 Операция — using Type = decltype(Dummy);
268 Объявляет — Type Value{};
269 Объявляет — FPCGAttributeAccessorKeysSingleObjectPtr<std::remove_const_t<ObjectType>> Key(InObject);
271 Если (InFunc(Value))
273   Возвращает PropertyAccessor->Set<Type>(Value, Key)
275 Иначе
277   Возвращает false
```

<a id="sym-578668"></a>

## PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs

Plugins/PCG/Source/PCG/Public/Helpers/PCGPropertyHelpers.h, строка 285 · function

```
requires TModels_V<CStaticStructProvider,T> TArray<T> PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs(const UPCGParamData * InParamData,const TMap<FName,TTuple<FName,bool>> * OptionalNameMapping,FPCGContext * OptionalContext)
```

AST · строки 285–309

```
287 Если (!ensure(InParamData))
289   Возвращает {}
292 Объявляет — const int32 NumElements = InParamData->ConstMetadata()->GetItemCountForChild();
294 Если (NumElements == 0)
296   Возвращает {}
299 Объявляет — TArray<T> Result;
300 Объявляет — TArray<void*> ResultContainers;
301 Вызывает Result.SetNum(NumElements)
302 Вызывает ResultContainers.Reserve(NumElements)
303 Цикл — for (int32 i = 0; i < NumElements; i++)
305   Вызывает ResultContainers.Add(&Result[i])
308 Возвращает ExtractAttributeSetToContainers(InParamData, T::StaticStruct(), ResultContainers, OptionalNameMapping, OptionalContext) ? Result : TArray<T>{}
```

<a id="sym-578669"></a>

## UPCGSettingsHelpers::GetCommonlyUsedProperties

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 53 · prototype

```
TArray<FPCGSettingsPropertyDefinition> UPCGSettingsHelpers::GetCommonlyUsedProperties(TSubclassOf<UPCGSettings> InSettingsClass)
```

[Разбор связанной реализации](symbols-0570.md#sym-569209)

Комментарий исходника

```
Returns the list of overridable properties from the settings class.
```

<a id="sym-578670"></a>

## PCGSettingsHelpers::DeprecationBreakOutParamsToNewPin

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 61 · prototype

```
void PCGSettingsHelpers::DeprecationBreakOutParamsToNewPin(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0570.md#sym-569197)

Комментарий исходника

```
Utility to call from before-node-update deprecation. A dedicated pin for params will be added when the pins are updated. Here we detect any params
  connections to the In pin and disconnect them, and move the first params connection to a new params pin.
```

<a id="sym-578671"></a>

## PCGSettingsHelpers::GetOverrideValue

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 69 · function

```
bool PCGSettingsHelpers::GetOverrideValue(const FPCGDataCollection & InInputData,const UPCGSettings * InSettings,const FName InPropertyName,const T & InDefaultValue,T & OutValue)
```

AST · строки 69–111

```
71 Вызывает check(InSettings)
74 Операция — static_assert(PCG::Private::IsPCGType<T>());
77 Объявляет — const FPCGSettingsOverridableParam* Param = InSettings->OverridableParams().FindByPredicate([InPropertyName](const FPCGSettingsOverridableParam& InParam) { return !InParam.PropertiesNames.IsEmpty() && (InParam.PropertiesNames.Last() == InPropertyName);});
79 Записывает в OutValue значение InDefaultValue
81 Если (!Param)
83   Возвращает false
86 Объявляет — PCGAttributeAccessorHelpers::AccessorParamResult AccessorResult{};
87 Объявляет — TUniquePtr<const IPCGAttributeAccessor> AttributeAccessor = PCGAttributeAccessorHelpers::CreateConstAccessorForOverrideParamWithResult(InInputData, *Param, &AccessorResult);
89 Объявляет — const FName AttributeName = AccessorResult.AttributeName;
91 Если (!AttributeAccessor)
93   Возвращает false
96 Возвращает PCGMetadataAttribute::CallbackWithRightType(PCG::Private::MetadataTypes<T>::Id, [&AttributeAccessor, &Param, &AttributeName, &InDefaultValue, &OutValue](auto Dummy) -> bool { using PropertyType = decltype(Dummy); // Override were using the first entry (0) by default. FPCGAttributeAccessorKeysEntries FirstEntry(PCGFirstEntryKey); if (!AttributeAccessor->Get<T>(OutValue, FirstEntry, EPCGAttributeAccessorFlags::AllowBroadcast | EPCGAttributeAccessorFlags::AllowConstructible)) { UE_LOGF(LogPCG, Warning, "[PCGSettingsHelpers::GetOverrideValue] '%ls' parameter cannot be converted from '%ls' attribute, incompatible types.", *Param->Label.ToString(), *AttributeName.ToString()); return false; } return true; })
```

<a id="sym-578672"></a>

## PCGSettingsHelpers::GetOverrideValue::__anon45b3c8ac0102

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 77 · function

```
PCGSettingsHelpers::GetOverrideValue::__anon45b3c8ac0102(const FPCGSettingsOverridableParam& InParam)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [InPropertyName]
77 Возвращает !InParam.PropertiesNames.IsEmpty() && (InParam.PropertiesNames.Last() == InPropertyName)
```

<a id="sym-578673"></a>

## PCGSettingsHelpers::GetOverrideValue::__anon45b3c8ac0202

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 97 · function

```
bool PCGSettingsHelpers::GetOverrideValue::__anon45b3c8ac0202(auto Dummy)
```

Лямбда AST · строки 97–110

```
96 Захват лямбды — [&AttributeAccessor, &Param, &AttributeName, &InDefaultValue, &OutValue]
98 Операция — using PropertyType = decltype(Dummy);
101 Объявляет — FPCGAttributeAccessorKeysEntries FirstEntry(PCGFirstEntryKey);
103 Если (!AttributeAccessor->Get<T>(OutValue, FirstEntry, EPCGAttributeAccessorFlags::AllowBroadcast | EPCGAttributeAccessorFlags::AllowConstructible))
105   Вызывает UE_LOGF(LogPCG, Warning, "[PCGSettingsHelpers::GetOverrideValue] '%ls' parameter cannot be converted from '%ls' attribute, incompatible types.", *Param->Label.ToString(), *AttributeName.ToString())
106   Возвращает false
109 Возвращает true
```

<a id="sym-578674"></a>

## PCGSettingsHelpers::ComputeBoundingShape

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 113 · function

```
const UPCGSpatialData * PCGSettingsHelpers::ComputeBoundingShape(FPCGContext * Context,FName BoundingShapeLabel,bool & bOutUnionWasCreated)
```

AST · строки 113–125

```
115 Объявляет — const UPCGSpatialData* BoundingShape = Context->InputData.GetSpatialUnionOfInputsByPin(Context, BoundingShapeLabel, bOutUnionWasCreated);
118 Если (!BoundingShape && Context->ExecutionSource.IsValid())
120   Вызывает check(bOutUnionWasCreated == false)
121   Записывает в BoundingShape значение Cast<UPCGSpatialData>(Context->ExecutionSource->GetExecutionState().GetSelfData())
124 Возвращает BoundingShape
```

<a id="sym-578675"></a>

## PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::FPCGGetAllOverridableParamsConfig

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 130 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::FPCGGetAllOverridableParamsConfig()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578676"></a>

## PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::FPCGGetAllOverridableParamsConfig

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 131 · prototype

```
PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::FPCGGetAllOverridableParamsConfig(const FPCGGetAllOverridableParamsConfig &)
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578677"></a>

## PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::FPCGGetAllOverridableParamsConfig

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 132 · prototype

```
PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::FPCGGetAllOverridableParamsConfig(FPCGGetAllOverridableParamsConfig &&)
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578678"></a>

## PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::operator =

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 133 · prototype

```
FPCGGetAllOverridableParamsConfig & PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::operator =(const FPCGGetAllOverridableParamsConfig &)
```

Явное объявление · строки 133–133

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578679"></a>

## PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::operator =

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 134 · prototype

```
FPCGGetAllOverridableParamsConfig & PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig::operator =(FPCGGetAllOverridableParamsConfig &&)
```

Явное объявление · строки 134–134

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578680"></a>

## PCGSettingsHelpers::GetAllOverridableParams

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 203 · prototype

```
TArray<FPCGSettingsOverridableParam> PCGSettingsHelpers::GetAllOverridableParams(const UStruct * InClass,const FPCGGetAllOverridableParamsConfig & InConfig)
```

[Разбор связанной реализации](symbols-0570.md#sym-569204)

<a id="sym-578681"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::FPinTypeScopeHelper

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 209 · prototype

```
UE_API PCGSettingsHelpers::FPinTypeScopeHelper::FPinTypeScopeHelper()
```

[Разбор связанной реализации](symbols-0570.md#sym-569205)

<a id="sym-578682"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::~FPinTypeScopeHelper

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 210 · prototype

```
UE_API PCGSettingsHelpers::FPinTypeScopeHelper::~FPinTypeScopeHelper()
```

[Разбор связанной реализации](symbols-0570.md#sym-569206)

<a id="sym-578683"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::FPinTypeScopeHelper

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 211 · prototype

```
PCGSettingsHelpers::FPinTypeScopeHelper::FPinTypeScopeHelper(const FPinTypeScopeHelper &)
```

Явное объявление · строки 211–211

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-578684"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::FPinTypeScopeHelper

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 212 · prototype

```
PCGSettingsHelpers::FPinTypeScopeHelper::FPinTypeScopeHelper(FPinTypeScopeHelper &&)
```

Явное объявление · строки 212–212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-578685"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::operator =

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 213 · prototype

```
FPinTypeScopeHelper & PCGSettingsHelpers::FPinTypeScopeHelper::operator =(const FPinTypeScopeHelper &)
```

Явное объявление · строки 213–213

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-578686"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::operator =

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 214 · prototype

```
FPinTypeScopeHelper & PCGSettingsHelpers::FPinTypeScopeHelper::operator =(FPinTypeScopeHelper &&)
```

Явное объявление · строки 214–214

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-578687"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::GetCurrentPinType

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 217 · prototype

```
UE_API EPCGDataType PCGSettingsHelpers::FPinTypeScopeHelper::GetCurrentPinType(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569207)

<a id="sym-578688"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::GetCurrentPinTypeID

Plugins/PCG/Source/PCG/Public/Helpers/PCGSettingsHelpers.h, строка 219 · prototype

```
UE_API FPCGDataTypeIdentifier PCGSettingsHelpers::FPinTypeScopeHelper::GetCurrentPinTypeID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569208)

<a id="sym-578689"></a>

## FPCGSubgraphHelpers::CollapseIntoSubgraphWithReason

Plugins/PCG/Source/PCG/Public/Helpers/PCGSubgraphHelpers.h, строка 18 · prototype

```
UPCGGraph * FPCGSubgraphHelpers::CollapseIntoSubgraphWithReason(UPCGGraph * InOriginalGraph,const TArray<UPCGNode * > & InNodesToCollapse,const TArray<UObject * > & InExtraNodesToCollapse,FText & OutFailReason,UPCGGraph * OptionalPreAllocatedGraph=nullptr,TSubclassOf<UPCGBaseSubgraphSettings> InSubgraphSettingsClass=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569252)

<a id="sym-578690"></a>

## FPCGSubgraphHelpers::CollapseIntoSubgraph

Plugins/PCG/Source/PCG/Public/Helpers/PCGSubgraphHelpers.h, строка 19 · prototype

```
UPCGGraph * FPCGSubgraphHelpers::CollapseIntoSubgraph(UPCGGraph * InOriginalGraph,const TArray<UPCGNode * > & InNodesToCollapse,const TArray<UObject * > & InExtraNodesToCollapse,UPCGGraph * OptionalPreAllocatedGraph=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569251)

<a id="sym-578691"></a>

## FPCGSubgraphHelpers::SpawnNodeAndConnect

Plugins/PCG/Source/PCG/Public/Helpers/PCGSubgraphHelpers.h, строка 22 · prototype

```
UPCGNode * FPCGSubgraphHelpers::SpawnNodeAndConnect(UPCGGraph * InGraph,UPCGPin * InUpstreamPin,UPCGPin * InDownstreamPin,TSubclassOf<UPCGSettings> InSettingsClass,const TFunction<bool (UPCGSettings *)> & PostSettingsCreation={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569253)

Комментарий исходника

```
Generic function to spawn a node and connect it to the default in and out pins.
```

<a id="sym-578692"></a>

## PCG::Private::FParseTagResult::FParseTagResult

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 16 · prototype

```
PCG::Private::FParseTagResult::FParseTagResult()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578693"></a>

## PCG::Private::FParseTagResult::FParseTagResult

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 17 · prototype

```
UE_API PCG::Private::FParseTagResult::FParseTagResult(const FString & InTag)
```

[Разбор связанной реализации](symbols-0570.md#sym-569254)

<a id="sym-578694"></a>

## PCG::Private::FParseTagResult::FParseTagResult

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 18 · prototype

```
UE_API PCG::Private::FParseTagResult::FParseTagResult(FName InTag)
```

[Разбор связанной реализации](symbols-0570.md#sym-569255)

<a id="sym-578695"></a>

## PCG::Private::FParseTagResult::IsValid

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 20 · function

```
bool PCG::Private::FParseTagResult::IsValid() const
```

AST · строки 20–20

```
20 Возвращает !Attribute.IsEmpty()
```

<a id="sym-578696"></a>

## PCG::Private::FParseTagResult::HasBeenSanitized

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 21 · function

```
bool PCG::Private::FParseTagResult::HasBeenSanitized() const
```

Возвращает результат OriginalAttribute.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает OriginalAttribute.IsSet()
```

<a id="sym-578697"></a>

## PCG::Private::FParseTagResult::HasValue

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 22 · function

```
bool PCG::Private::FParseTagResult::HasValue() const
```

Возвращает результат Value.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает Value.IsSet()
```

<a id="sym-578698"></a>

## PCG::Private::FParseTagResult::HasNumericValue

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 23 · function

```
bool PCG::Private::FParseTagResult::HasNumericValue() const
```

Возвращает результат NumericValue.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NumericValue.IsSet()
```

<a id="sym-578699"></a>

## PCG::Private::FParseTagResult::HasBooleanValue

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 24 · function

```
bool PCG::Private::FParseTagResult::HasBooleanValue() const
```

Возвращает результат BooleanValue.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает BooleanValue.IsSet()
```

<a id="sym-578700"></a>

## PCG::Private::FParseTagResult::GetOriginalAttribute

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 25 · function

```
const FString & PCG::Private::FParseTagResult::GetOriginalAttribute() const
```

Границы Ctags · строки 25–25

```
25 Возвращает HasBeenSanitized() ? OriginalAttribute.GetValue() : Attribute
```

<a id="sym-578701"></a>

## PCG::Private::ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 41 · prototype

```
PCG::Private::ENUM_CLASS_FLAGS(ESetAttributeFromTagFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-578702"></a>

## PCG::Private::ParseTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 44 · prototype

```
FParseTagResult PCG::Private::ParseTag(const FString & InTag)
```

[Разбор связанной реализации](symbols-0570.md#sym-569256)

Комментарий исходника

```
Builds the tag result structure from the provided tag.
```

<a id="sym-578703"></a>

## PCG::Private::ParseTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 45 · prototype

```
FParseTagResult PCG::Private::ParseTag(FName InTag)
```

[Разбор связанной реализации](symbols-0570.md#sym-569257)

<a id="sym-578704"></a>

## PCG::Private::CreateAttributeFromTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 48 · prototype

```
bool PCG::Private::CreateAttributeFromTag(const FString & InTag,UPCGMetadata * InMetadata,FParseTagResult * OutResult=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569258)

Комментарий исходника

```
Parses a tag and creates the corresponding attribute on the provided metadata. If the name is invalid or the predicate rejects it, will return false.
```

<a id="sym-578705"></a>

## PCG::Private::CreateAttributeFromTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 49 · prototype

```
bool PCG::Private::CreateAttributeFromTag(const FParseTagResult & InTagData,UPCGMetadata * InMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569259)

<a id="sym-578706"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 52 · prototype

```
bool PCG::Private::SetAttributeFromTag(const FString & InTag,UPCGMetadata * InMetadata,PCGMetadataEntryKey InKey,ESetAttributeFromTagFlags Flags=ESetAttributeFromTagFlags::None,FParseTagResult * OutResult=nullptr,TOptional<FName> OptionalAttributeName={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569260)

Комментарий исходника

```
Parses a tag, optionally creates the corresponding attribute on the provided metadata and sets the value. If the name is invalid or the predicate rejects it, will return false.
```

<a id="sym-578707"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 53 · prototype

```
bool PCG::Private::SetAttributeFromTag(const FParseTagResult & InTagData,UPCGMetadata * InMetadata,PCGMetadataEntryKey InKey,ESetAttributeFromTagFlags Flags=ESetAttributeFromTagFlags::None,TOptional<FName> OptionalAttributeName={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569261)

<a id="sym-578708"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 55 · prototype

```
bool PCG::Private::SetAttributeFromTag(const FString & InTag,FPCGMetadataDomain * InMetadata,PCGMetadataEntryKey InKey,ESetAttributeFromTagFlags Flags=ESetAttributeFromTagFlags::None,FParseTagResult * OutResult=nullptr,TOptional<FName> OptionalAttributeName={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569262)

<a id="sym-578709"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 56 · prototype

```
bool PCG::Private::SetAttributeFromTag(const FParseTagResult & InTagData,FPCGMetadataDomain * InMetadata,PCGMetadataEntryKey InKey,ESetAttributeFromTagFlags Flags=ESetAttributeFromTagFlags::None,TOptional<FName> OptionalAttributeName={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569263)

<a id="sym-578710"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 60 · prototype

```
bool PCG::Private::SetAttributeFromTag(const FString & InTag,UPCGMetadata * InMetadata,PCGMetadataEntryKey InKey,bool bInCanCreateAttribute,FParseTagResult * OutResult=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569265)

Комментарий исходника

```
Deprecated methods
```

<a id="sym-578711"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Public/Helpers/PCGTagHelpers.h, строка 63 · prototype

```
bool PCG::Private::SetAttributeFromTag(const FParseTagResult & InTagData,UPCGMetadata * InMetadata,PCGMetadataEntryKey InKey,bool bInCanCreateAttribute)
```

[Разбор связанной реализации](symbols-0570.md#sym-569266)

<a id="sym-578712"></a>

## PCGWorldQueryHelpers::GetOrthonormalImpactTransform

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 57 · prototype

```
FTransform PCGWorldQueryHelpers::GetOrthonormalImpactTransform(const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-0570.md#sym-569267)

<a id="sym-578713"></a>

## PCGWorldQueryHelpers::FilterRayHitResult

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 61 · prototype

```
bool PCGWorldQueryHelpers::FilterRayHitResult(const FPCGFilterHitResultParams & InParams,bool & bOutPassesFilter)
```

[Разбор связанной реализации](symbols-0570.md#sym-569268)

Комментарий исходника

```
Returns true if hit was handled, in this case bOutPassesFilter will be set.
```

<a id="sym-578714"></a>

## PCGWorldQueryHelpers::FilterOverlapResult

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 64 · prototype

```
bool PCGWorldQueryHelpers::FilterOverlapResult(const FPCGFilterOverlapResultParams & InParams,bool & bOutPassesFilter)
```

[Разбор связанной реализации](symbols-0570.md#sym-569269)

Комментарий исходника

```
Returns true if overlap was handled, in this case bOutPassesFilter will be set.
```

<a id="sym-578715"></a>

## PCGWorldQueryHelpers::ApplyHitResultAttributes

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 67 · prototype

```
bool PCGWorldQueryHelpers::ApplyHitResultAttributes(const FPCGApplyHitResultAttributesParams & InParams,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0570.md#sym-569279)

Комментарий исходника

```
Returns true if hit was handled, in this case bOutSuccess will be set.
```

<a id="sym-578716"></a>

## PCGWorldQueryHelpers::FilterCommonQueryResults

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 70 · prototype

```
bool PCGWorldQueryHelpers::FilterCommonQueryResults(const FPCGWorldCommonQueryParams & QueryParams,const UPrimitiveComponent * TriggeredComponent,TWeakInterfacePtr<IPCGGraphExecutionSource> OriginatingExecutionSource,const TSet<FObjectKey> & FilteredObjectReferences)
```

[Разбор связанной реализации](symbols-0570.md#sym-569270)

Комментарий исходника

```
Returns false if a physics query doesn't meet the requirements of common query parameters.
```

<a id="sym-578717"></a>

## PCGWorldQueryHelpers::FilterRayHitResults

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 77 · prototype

```
TOptional<FHitResult> PCGWorldQueryHelpers::FilterRayHitResults(const FPCGWorldRaycastQueryParams & QueryParams,TWeakInterfacePtr<IPCGGraphExecutionSource> OriginatingExecutionSource,const TArray<FHitResult> & HitResults,const TSet<FObjectKey> & FilteredObjectReferences)
```

[Разбор связанной реализации](symbols-0570.md#sym-569273)

Комментарий исходника

```
Filters through an array of hit results, testing them against raycast query parameters. Optional extra filter predicate.
```

<a id="sym-578718"></a>

## PCGWorldQueryHelpers::FilterOverlapResults

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 84 · prototype

```
TOptional<FOverlapResult> PCGWorldQueryHelpers::FilterOverlapResults(const FPCGWorldVolumetricQueryParams & QueryParams,TWeakInterfacePtr<IPCGGraphExecutionSource> OriginatingExecutionSource,const TArray<FOverlapResult> & OverlapResults,const TSet<FObjectKey> & FilteredObjectReferences)
```

[Разбор связанной реализации](symbols-0570.md#sym-569274)

Комментарий исходника

```
Filters through an array of overlap results, testing them against raycast query parameters. Optional extra filter predicate.
```

<a id="sym-578719"></a>

## PCGWorldQueryHelpers::CreateRayHitAttributes

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 91 · prototype

```
bool PCGWorldQueryHelpers::CreateRayHitAttributes(const FPCGWorldRaycastQueryParams & QueryParams,UPCGMetadata * OutMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569275)

Комментарий исходника

```
Creates hit result attributes based off query params. Can be called before ApplyRayHitMetadata.
```

<a id="sym-578720"></a>

## PCGWorldQueryHelpers::CreateRayHitAttributes

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 94 · prototype

```
bool PCGWorldQueryHelpers::CreateRayHitAttributes(const FPCGWorldRaycastQueryParams & QueryParams,FPCGMetadataDomain * OutMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569276)

Комментарий исходника

```
Creates hit result attributes based off query params. Can be called before ApplyRayHitMetadata.
```

<a id="sym-578721"></a>

## PCGWorldQueryHelpers::ApplyRayMissMetadata

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 97 · prototype

```
bool PCGWorldQueryHelpers::ApplyRayMissMetadata(const FPCGWorldRaycastQueryParams & QueryParams,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569277)

Комментарий исходника

```
Applies a 'miss' hit result to the metadata. To be called if the ray misses the target and the point should be kept.
```

<a id="sym-578722"></a>

## PCGWorldQueryHelpers::ApplyRayHitMetadata

Plugins/PCG/Source/PCG/Public/Helpers/PCGWorldQueryHelpers.h, строка 100 · prototype

```
bool PCGWorldQueryHelpers::ApplyRayHitMetadata(const FHitResult & HitResult,const FPCGWorldRaycastQueryParams & QueryParams,const FVector & RayDirection,const FTransform & InTransform,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata,TWeakObjectPtr<UWorld> World)
```

[Разбор связанной реализации](symbols-0570.md#sym-569280)

Комментарий исходника

```
Applies common world ray hit results to attributes.
```

<a id="sym-578723"></a>

## PCGIndexing::FPCGIndexRange::FPCGIndexRange

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 13 · function

```
PCGIndexing::FPCGIndexRange::FPCGIndexRange(const int32 InStartIndex,const int32 InEndIndex)
```

AST · строки 13–13

```
13 Инициализирует — : StartIndex(InStartIndex), EndIndex(InEndIndex)
13 Пустое тело функции.
```

<a id="sym-578724"></a>

## PCGIndexing::FPCGIndexRange::ContainsIndex

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 16 · prototype

```
bool PCGIndexing::FPCGIndexRange::ContainsIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569281)

Комментарий исходника

```
Returns true if the index can be found in this range.
```

<a id="sym-578725"></a>

## PCGIndexing::FPCGIndexRange::GetIndexCount

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 19 · prototype

```
int32 PCGIndexing::FPCGIndexRange::GetIndexCount() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569282)

Комментарий исходника

```
Returns the total discrete indices within the range.
```

<a id="sym-578726"></a>

## PCGIndexing::FPCGIndexRange::operator <

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 21 · prototype

```
bool PCGIndexing::FPCGIndexRange::operator <(const FPCGIndexRange & OtherRange) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569283)

<a id="sym-578727"></a>

## PCGIndexing::FPCGIndexRange::operator ==

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 22 · prototype

```
bool PCGIndexing::FPCGIndexRange::operator ==(const FPCGIndexRange & OtherRange) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569284)

<a id="sym-578728"></a>

## PCGIndexing::FPCGIndexRange::operator !=

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 23 · prototype

```
bool PCGIndexing::FPCGIndexRange::operator !=(const FPCGIndexRange & OtherRange) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569285)

<a id="sym-578729"></a>

## PCGIndexing::FPCGIndexCollection::Invalid

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 33 · function

```
FPCGIndexCollection PCGIndexing::FPCGIndexCollection::Invalid()
```

AST · строки 33–33

```
33 Возвращает {}
```

<a id="sym-578730"></a>

## PCGIndexing::FPCGIndexCollection::FPCGIndexCollection

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 36 · function

```
PCGIndexing::FPCGIndexCollection::FPCGIndexCollection(const int32 InArraySize)
```

AST · строки 36–36

```
36 Инициализирует — : ArraySize(FMath::Max(InArraySize, -1))
36 Пустое тело функции.
```

<a id="sym-578731"></a>

## PCGIndexing::FPCGIndexCollection::FPCGIndexCollection

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 39 · prototype

```
PCGIndexing::FPCGIndexCollection::FPCGIndexCollection(const TArrayView<const int32> InArrayView)
```

[Разбор связанной реализации](symbols-0570.md#sym-569286)

Комментарий исходника

```
Direct conversion from an array view of indices. Size is implicitly calculated from max value.
```

<a id="sym-578732"></a>

## PCGIndexing::FPCGIndexCollection::FPCGIndexCollection

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 42 · prototype

```
PCGIndexing::FPCGIndexCollection::FPCGIndexCollection(const TArrayView<const int32> InArrayView,int32 InArraySize)
```

[Разбор связанной реализации](symbols-0570.md#sym-569287)

Комментарий исходника

```
Direct conversion from an array view of indices. Size is explicit.
```

<a id="sym-578733"></a>

## PCGIndexing::FPCGIndexCollection::AddRange

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 45 · prototype

```
bool PCGIndexing::FPCGIndexCollection::AddRange(int32 StartIndex,int32 EndIndex)
```

[Разбор связанной реализации](symbols-0570.md#sym-569288)

Комментарий исходника

```
Add a new index range to the collection directly via start and end indices.
```

<a id="sym-578734"></a>

## PCGIndexing::FPCGIndexCollection::AddRange

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 48 · prototype

```
bool PCGIndexing::FPCGIndexCollection::AddRange(const FPCGIndexRange & NewRange)
```

[Разбор связанной реализации](symbols-0570.md#sym-569289)

Комментарий исходника

```
Add a new index range to the collection directly via an index range.
```

<a id="sym-578735"></a>

## PCGIndexing::FPCGIndexCollection::RangeIsValid

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 51 · prototype

```
bool PCGIndexing::FPCGIndexCollection::RangeIsValid(const FPCGIndexRange & Range) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569290)

Комментарий исходника

```
Validates that a range is acceptable for this collection. Returns true if valid, false otherwise
```

<a id="sym-578736"></a>

## PCGIndexing::FPCGIndexCollection::ContainsIndex

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 54 · prototype

```
bool PCGIndexing::FPCGIndexCollection::ContainsIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569291)

Комментарий исходника

```
Returns true if this collection contains the given index.
```

<a id="sym-578737"></a>

## PCGIndexing::FPCGIndexCollection::GetArraySize

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 57 · prototype

```
int32 PCGIndexing::FPCGIndexCollection::GetArraySize() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569293)

Комментарий исходника

```
Returns the abstract size of the array tied to the collection.
```

<a id="sym-578738"></a>

## PCGIndexing::FPCGIndexCollection::GetTotalRangeCount

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 60 · prototype

```
int32 PCGIndexing::FPCGIndexCollection::GetTotalRangeCount() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569294)

Комментарий исходника

```
Gets the number of range structures currently in the collection.
```

<a id="sym-578739"></a>

## PCGIndexing::FPCGIndexCollection::GetTotalIndexCount

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 63 · prototype

```
int32 PCGIndexing::FPCGIndexCollection::GetTotalIndexCount() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569295)

Комментарий исходника

```
Gets the total number of concrete indices within the collection.
```

<a id="sym-578740"></a>

## PCGIndexing::FPCGIndexCollection::IsValid

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 66 · prototype

```
bool PCGIndexing::FPCGIndexCollection::IsValid() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569296)

Комментарий исходника

```
The index collection has a valid array size.
```

<a id="sym-578741"></a>

## PCGIndexing::FPCGIndexCollection::IsEmpty

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 69 · prototype

```
bool PCGIndexing::FPCGIndexCollection::IsEmpty() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569297)

Комментарий исходника

```
The index collection has no ranges.
```

<a id="sym-578742"></a>

## PCGIndexing::FPCGIndexCollection::ForEach

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 72 · prototype

```
void PCGIndexing::FPCGIndexCollection::ForEach(const TFunctionRef<bool (FPCGIndexRange)> Action) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569298)

Комментарий исходника

```
Iterate over the entire range of indices. Action should return true if the loop should terminate
```

<a id="sym-578743"></a>

## PCGIndexing::FPCGIndexCollection::operator ==

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 74 · prototype

```
bool PCGIndexing::FPCGIndexCollection::operator ==(const FPCGIndexCollection & Other) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569299)

<a id="sym-578744"></a>

## PCGIndexing::FPCGIndexCollection::operator +=

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 75 · prototype

```
FPCGIndexCollection & PCGIndexing::FPCGIndexCollection::operator +=(const FPCGIndexCollection & Other)
```

[Разбор связанной реализации](symbols-0570.md#sym-569300)

<a id="sym-578745"></a>

## PCGIndexing::FPCGIndexCollection::operator +=

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 76 · prototype

```
FPCGIndexCollection & PCGIndexing::FPCGIndexCollection::operator +=(const TArrayView<const int32> & InArrayView)
```

[Разбор связанной реализации](symbols-0570.md#sym-569301)

<a id="sym-578746"></a>

## PCGIndexing::FPCGIndexCollection::FPCGIndexCollection

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 79 · prototype

```
PCGIndexing::FPCGIndexCollection::FPCGIndexCollection()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578747"></a>

## PCGIndexing::FPCGIndexCollection::AdjustIndicesAndCreateRange

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 82 · prototype

```
FPCGIndexRange PCGIndexing::FPCGIndexCollection::AdjustIndicesAndCreateRange(int32 StartIndex,int32 EndIndex) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569302)

Комментарий исходника

```
Adjusts indices into a positive range, including offsetting the EndIndex if they are equal.
```

<a id="sym-578748"></a>

## PCGIndexing::FPCGIndexCollection::CheckOverlap

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 85 · prototype

```
bool PCGIndexing::FPCGIndexCollection::CheckOverlap(const FPCGIndexRange & FirstRange,const FPCGIndexRange & SecondRange) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569303)

Комментарий исходника

```
Checks two ranges for an overlap and returns true if they overlap.
```

<a id="sym-578749"></a>

## PCGIndexing::FPCGIndexCollection::MergeRanges

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 88 · prototype

```
FPCGIndexRange PCGIndexing::FPCGIndexCollection::MergeRanges(const FPCGIndexRange & FirstRange,const FPCGIndexRange & SecondRange) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569304)

Комментарий исходника

```
Returns the resultant range after merging two overlapping ranges.
```

<a id="sym-578750"></a>

## PCGIndexing::FPCGIndexCollection::AddIndices

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGIndexing.h, строка 91 · prototype

```
void PCGIndexing::FPCGIndexCollection::AddIndices(const TArrayView<const int32> InArrayView,bool bGrowIfNeeded=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569305)

Комментарий исходника

```
Helper to add an array of indices. If marked to grow, the max value will be used to determine the new array size.
```

<a id="sym-578751"></a>

## PCGParser::ParseIndexRanges

Plugins/PCG/Source/PCG/Public/Helpers/Parsing/PCGParsing.h, строка 26 · prototype

```
EPCGParserResult PCGParser::ParseIndexRanges(PCGIndexing::FPCGIndexCollection & OutIndexCollection,const FStringView & InputString)
```

[Разбор связанной реализации](symbols-0570.md#sym-569306)

Комментарий исходника

```
Indices should be included individually or with ranges using a delimiter. Negative terminating ranges are accepted.
For example, on an array of size 10: '0,2,4:5,7:-1' will include indices: 0,2,4,5,7,8
```

<a id="sym-578752"></a>

## FPCGPackedCustomData::GetViewForIndex

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 34 · prototype

```
TConstArrayView<float> FPCGPackedCustomData::GetViewForIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569324)

<a id="sym-578753"></a>

## FPCGPackedCustomData::Reset

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 35 · prototype

```
void FPCGPackedCustomData::Reset()
```

[Разбор связанной реализации](symbols-0570.md#sym-569325)

<a id="sym-578754"></a>

## PCGInstanceDataPackerBase::FPackedDataCommonParams::ValidateOffsets

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 58 · prototype

```
bool PCGInstanceDataPackerBase::FPackedDataCommonParams::ValidateOffsets(int32 OffsetIndex,int32 NumOfCustomFloats) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569307)

Комментарий исходника

```
For validation that the offset at OffsetIndex is not overlapping with NumOfCustomFloats.
```

<a id="sym-578755"></a>

## PCGInstanceDataPackerBase::FPackedDataCommonParams::ValidateNumOfFloats

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 61 · prototype

```
bool PCGInstanceDataPackerBase::FPackedDataCommonParams::ValidateNumOfFloats(int32 NumOfCustomFloats) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569308)

Комментарий исходника

```
For validation that the computed number of custom floats is less or equal than the expected value set in OutPackedCustomData.
```

<a id="sym-578756"></a>

## PCGInstanceDataPackerBase::FPackedDataCommonParams::ZeroOutCustomData

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 64 · prototype

```
void PCGInstanceDataPackerBase::FPackedDataCommonParams::ZeroOutCustomData()
```

[Разбор связанной реализации](symbols-0570.md#sym-569309)

Комментарий исходника

```
If there is any kind of error, zero out the buffer in OutPackedCustomData.
```

<a id="sym-578757"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAccessors

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 78 · prototype

```
void PCGInstanceDataPackerBase::PackCustomDataFromAccessors(FPackedDataFromAccessorParams & InParams)
```

[Разбор связанной реализации](symbols-0570.md#sym-569310)

<a id="sym-578758"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 100 · prototype

```
void PCGInstanceDataPackerBase::PackCustomDataFromAttributes(FPackedDataFromAttributesParams & InParams)
```

[Разбор связанной реализации](symbols-0570.md#sym-569318)

<a id="sym-578759"></a>

## PCGInstanceDataPackerBase::PackCustomData

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 113 · prototype

```
void PCGInstanceDataPackerBase::PackCustomData(FPackedDataParams & InParams)
```

[Разбор связанной реализации](symbols-0570.md#sym-569321)

<a id="sym-578760"></a>

## PCGInstanceDataPackerBase::AddTypeToPacking

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 116 · prototype

```
bool PCGInstanceDataPackerBase::AddTypeToPacking(int TypeId,int32 & OutNumCustomDataFloats)
```

[Разбор связанной реализации](symbols-0570.md#sym-569322)

Комментарий исходника

```
Will add the type packing size to OutPackedCustomData. Return false if the type is not supported.
```

<a id="sym-578761"></a>

## PCGInstanceDataPackerBase::GetTypePackingSize

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 119 · prototype

```
int32 PCGInstanceDataPackerBase::GetTypePackingSize(int TypeId)
```

[Разбор связанной реализации](symbols-0570.md#sym-569323)

Комментарий исходника

```
Return the type packing size. 0 if unsupported.
```

<a id="sym-578762"></a>

## UPCGInstanceDataPackerBase::PackInstances

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 130 · prototype

```
void UPCGInstanceDataPackerBase::PackInstances(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGMeshInstanceList & InstanceList,FPCGPackedCustomData & OutPackedCustomData) const
```

Явное объявление · строки 130–130

```
130 Событие UPCGInstanceDataPackerBase::PackInstances допускает переопределение в Blueprint. Нативная точка реализации — PackInstances_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0570.md#sym-569326)

<a id="sym-578763"></a>

## UPCGInstanceDataPackerBase::PackInstances_Implementation

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 132 · prototype

```
void UPCGInstanceDataPackerBase::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGMeshInstanceList & InstanceList,FPCGPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569326)

<a id="sym-578764"></a>

## UPCGInstanceDataPackerBase::AddTypeToPacking

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 136 · function

```
bool UPCGInstanceDataPackerBase::AddTypeToPacking(int TypeId,FPCGPackedCustomData & OutPackedCustomData) const
```

Возвращает результат PCGInstanceDataPackerBase::AddTypeToPacking с аргументами TypeId, OutPackedCustomData.NumCustomDataFloats. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает PCGInstanceDataPackerBase::AddTypeToPacking(TypeId, OutPackedCustomData.NumCustomDataFloats)
```

<a id="sym-578765"></a>

## UPCGInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 140 · prototype

```
void UPCGInstanceDataPackerBase::PackCustomDataFromAttributes(const FPCGMeshInstanceList & InstanceList,const UPCGMetadata * Metadata,const TArray<FName> & AttributeNames,FPCGPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569327)

Комментарий исходника

```
Build a PackedCustomData by processing each attribute in order for each point in the InstanceList
```

<a id="sym-578766"></a>

## UPCGInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 143 · prototype

```
void UPCGInstanceDataPackerBase::PackCustomDataFromAttributes(const FPCGMeshInstanceList & InstanceList,const TArray<const FPCGMetadataAttributeBase * > & Attributes,FPCGPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569328)

Комментарий исходника

```
Build a PackedCustomData by processing each attribute in order for each point in the InstanceList
```

<a id="sym-578767"></a>

## UPCGInstanceDataPackerBase::PackCustomDataFromAccessors

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 146 · prototype

```
void UPCGInstanceDataPackerBase::PackCustomDataFromAccessors(const FPCGMeshInstanceList & InstanceList,TArray<TUniquePtr<const IPCGAttributeAccessor>> Accessors,TArray<TUniquePtr<const IPCGAttributeAccessorKeys>> AccessorKeys,FPCGPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569329)

Комментарий исходника

```
Build a PackedCustomData by processing each accessor in order for each point in the InstanceList
```

<a id="sym-578768"></a>

## UPCGInstanceDataPackerBase::GetAttributeNames

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 149 · function

```
bool UPCGInstanceDataPackerBase::GetAttributeNames(TArray<FName> * OutNames)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–149

```
149 Возвращает false
```

<a id="sym-578769"></a>

## UPCGInstanceDataPackerBase::GetAttributeSelectors

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerBase.h, строка 152 · function

```
TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>> UPCGInstanceDataPackerBase::GetAttributeSelectors() const
```

AST · строки 152–152

```
152 Возвращает {}
```

<a id="sym-578770"></a>

## UPCGInstanceDataPackerByAttribute::PostLoad

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerByAttribute.h, строка 18 · prototype

```
void UPCGInstanceDataPackerByAttribute::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569330)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-578771"></a>

## UPCGInstanceDataPackerByAttribute::PackInstances_Implementation

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerByAttribute.h, строка 21 · prototype

```
void UPCGInstanceDataPackerByAttribute::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGMeshInstanceList & InstanceList,FPCGPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569331)

<a id="sym-578772"></a>

## UPCGInstanceDataPackerByAttribute::GetAttributeNames

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerByAttribute.h, строка 22 · prototype

```
bool UPCGInstanceDataPackerByAttribute::GetAttributeNames(TArray<FName> * OutNames)
```

[Разбор связанной реализации](symbols-0570.md#sym-569333)

<a id="sym-578773"></a>

## UPCGInstanceDataPackerByAttribute::GetAttributeSelectors

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerByAttribute.h, строка 23 · prototype

```
TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>> UPCGInstanceDataPackerByAttribute::GetAttributeSelectors() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569334)

<a id="sym-578774"></a>

## UPCGInstanceDataPackerByRegex::PackInstances_Implementation

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGInstanceDataPackerByRegex.h, строка 15 · prototype

```
void UPCGInstanceDataPackerByRegex::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGMeshInstanceList & InstanceList,FPCGPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569335)

<a id="sym-578775"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackInstances

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.h, строка 41 · prototype

```
UE_API void UPCGSkinnedMeshInstanceDataPackerBase::PackInstances(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGSkinnedMeshInstanceList & InstanceList,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

Явное объявление · строки 41–41

```
41 Событие UPCGSkinnedMeshInstanceDataPackerBase::PackInstances допускает переопределение в Blueprint. Нативная точка реализации — PackInstances_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0570.md#sym-569336)

<a id="sym-578776"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackInstances_Implementation

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.h, строка 43 · prototype

```
UE_API void UPCGSkinnedMeshInstanceDataPackerBase::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGSkinnedMeshInstanceList & InstanceList,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569336)

<a id="sym-578777"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::AddTypeToPacking

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.h, строка 47 · prototype

```
UE_API bool UPCGSkinnedMeshInstanceDataPackerBase::AddTypeToPacking(int TypeId,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569337)

Комментарий исходника

```
Interprets Metadata TypeId and increments OutPackedCustomData.NumCustomDataFloats appropriately. Returns false if the type could not be interpreted.
```

<a id="sym-578778"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.h, строка 51 · prototype

```
UE_API void UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAttributes(const FPCGSkinnedMeshInstanceList & InstanceList,const UPCGMetadata * Metadata,const TArray<FName> & AttributeNames,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569338)

Комментарий исходника

```
Build a PackedCustomData by processing each attribute in order for each point in the InstanceList
```

<a id="sym-578779"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.h, строка 54 · prototype

```
UE_API void UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAttributes(const FPCGSkinnedMeshInstanceList & InstanceList,const TArray<const FPCGMetadataAttributeBase * > & Attributes,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569339)

Комментарий исходника

```
Build a PackedCustomData by processing each attribute in order for each point in the InstanceList
```

<a id="sym-578780"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.h, строка 57 · prototype

```
UE_API void UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors(const FPCGSkinnedMeshInstanceList & InstanceList,TArray<TUniquePtr<const IPCGAttributeAccessor>> Accessors,TArray<TUniquePtr<const IPCGAttributeAccessorKeys>> AccessorKeys,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569340)

Комментарий исходника

```
Build a PackedCustomData by processing each accessor in order for each point in the InstanceList
```

<a id="sym-578781"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::GetAttributeNames

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.h, строка 60 · function

```
bool UPCGSkinnedMeshInstanceDataPackerBase::GetAttributeNames(TArray<FName> * OutNames)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-578782"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::GetAttributeSelectors

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.h, строка 63 · function

```
TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>> UPCGSkinnedMeshInstanceDataPackerBase::GetAttributeSelectors() const
```

AST · строки 63–63

```
63 Возвращает {}
```

<a id="sym-578783"></a>

## UPCGSkinnedMeshInstanceDataPackerByAttribute::PostLoad

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByAttribute.h, строка 18 · prototype

```
void UPCGSkinnedMeshInstanceDataPackerByAttribute::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569347)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-578784"></a>

## UPCGSkinnedMeshInstanceDataPackerByAttribute::PackInstances_Implementation

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByAttribute.h, строка 21 · prototype

```
void UPCGSkinnedMeshInstanceDataPackerByAttribute::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGSkinnedMeshInstanceList & InstanceList,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569348)

<a id="sym-578785"></a>

## UPCGSkinnedMeshInstanceDataPackerByAttribute::GetAttributeNames

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByAttribute.h, строка 22 · prototype

```
bool UPCGSkinnedMeshInstanceDataPackerByAttribute::GetAttributeNames(TArray<FName> * OutNames)
```

[Разбор связанной реализации](symbols-0570.md#sym-569350)

<a id="sym-578786"></a>

## UPCGSkinnedMeshInstanceDataPackerByAttribute::GetAttributeSelectors

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByAttribute.h, строка 23 · prototype

```
TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>> UPCGSkinnedMeshInstanceDataPackerByAttribute::GetAttributeSelectors() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569351)

<a id="sym-578787"></a>

## UPCGSkinnedMeshInstanceDataPackerByRegex::PackInstances_Implementation

Plugins/PCG/Source/PCG/Public/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByRegex.h, строка 14 · prototype

```
void UPCGSkinnedMeshInstanceDataPackerByRegex::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGSkinnedMeshInstanceList & InstanceList,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569352)

<a id="sym-578788"></a>

## UPCGMatchAndSetBase::PostLoad

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetBase.h, строка 33 · prototype

```
UE_API void UPCGMatchAndSetBase::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569353)

<a id="sym-578789"></a>

## UPCGMatchAndSetBase::UsesRandomProcess

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetBase.h, строка 38 · function

```
bool UPCGMatchAndSetBase::UsesRandomProcess() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-578790"></a>

## UPCGMatchAndSetBase::ShouldMutateSeed

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetBase.h, строка 41 · function

```
bool UPCGMatchAndSetBase::ShouldMutateSeed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-578791"></a>

## UPCGMatchAndSetBase::SetType

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetBase.h, строка 44 · prototype

```
UE_API void UPCGMatchAndSetBase::SetType(EPCGMetadataTypes InType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569354)

Комментарий исходника

```
Sets & propagates type change from the owner settings object
```

<a id="sym-578792"></a>

## UPCGMatchAndSetBase::ValidatePreconditions

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetBase.h, строка 48 · prototype

```
UE_API bool UPCGMatchAndSetBase::ValidatePreconditions(const UPCGPointData * InPointData) const
```

Явное объявление · строки 48–48

```
48 Событие UPCGMatchAndSetBase::ValidatePreconditions допускает переопределение в Blueprint. Нативная точка реализации — ValidatePreconditions_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0579.md#sym-578793)

<a id="sym-578793"></a>

## UPCGMatchAndSetBase::ValidatePreconditions_Implementation

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetBase.h, строка 50 · function

```
bool UPCGMatchAndSetBase::ValidatePreconditions_Implementation(const UPCGPointData * InPointData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-578794"></a>

## UPCGMatchAndSetBase::MatchAndSet

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetBase.h, строка 54 · prototype

```
UE_API void UPCGMatchAndSetBase::MatchAndSet(FPCGContext & Context,const UPCGPointMatchAndSetSettings * InSettings,const UPCGPointData * InPointData,UPCGPointData * OutPointData) const
```

Явное объявление · строки 54–54

```
54 Событие UPCGMatchAndSetBase::MatchAndSet допускает переопределение в Blueprint. Нативная точка реализации — MatchAndSet_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0570.md#sym-569355)

<a id="sym-578795"></a>

## UPCGMatchAndSetBase::MatchAndSet_Implementation

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetBase.h, строка 60 · prototype

```
UE_API void UPCGMatchAndSetBase::MatchAndSet_Implementation(FPCGContext & Context,const UPCGPointMatchAndSetSettings * InSettings,const UPCGPointData * InPointData,UPCGPointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569355)

<a id="sym-578796"></a>

## UPCGMatchAndSetBase::CreateAttributeIfNeeded

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetBase.h, строка 67 · prototype

```
UE_API bool UPCGMatchAndSetBase::CreateAttributeIfNeeded(FPCGContext & Context,const FPCGAttributePropertySelector & Selector,const FPCGMetadataTypesConstantStruct & Value,UPCGPointData * OutPointData,const UPCGPointMatchAndSetSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569356)

<a id="sym-578797"></a>

## FPCGMatchAndSetByAttributeEntry::FPCGMatchAndSetByAttributeEntry

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetByAttribute.h, строка 18 · prototype

```
UE_API FPCGMatchAndSetByAttributeEntry::FPCGMatchAndSetByAttributeEntry()
```

[Разбор связанной реализации](symbols-0570.md#sym-569358)

<a id="sym-578798"></a>

## FPCGMatchAndSetByAttributeEntry::OnPostLoad

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetByAttribute.h, строка 21 · prototype

```
UE_API void FPCGMatchAndSetByAttributeEntry::OnPostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569359)

<a id="sym-578799"></a>

## UPCGMatchAndSetByAttribute::SetType

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetByAttribute.h, строка 41 · prototype

```
void UPCGMatchAndSetByAttribute::SetType(EPCGMetadataTypes InType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569360)

<a id="sym-578800"></a>

## UPCGMatchAndSetByAttribute::SetSourceType

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetByAttribute.h, строка 44 · prototype

```
void UPCGMatchAndSetByAttribute::SetSourceType(EPCGMetadataTypes InType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569361)

Комментарий исходника

```
Propagates (does not set) the Match type to the entries
```

<a id="sym-578801"></a>

## UPCGMatchAndSetByAttribute::MatchAndSet_Implementation

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetByAttribute.h, строка 46 · prototype

```
void UPCGMatchAndSetByAttribute::MatchAndSet_Implementation(FPCGContext & Context,const UPCGPointMatchAndSetSettings * InSettings,const UPCGPointData * InPointData,UPCGPointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569364)

<a id="sym-578802"></a>

## UPCGMatchAndSetByAttribute::ValidatePreconditions_Implementation

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetByAttribute.h, строка 52 · prototype

```
bool UPCGMatchAndSetByAttribute::ValidatePreconditions_Implementation(const UPCGPointData * InPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569370)

<a id="sym-578803"></a>

## UPCGMatchAndSetByAttribute::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetByAttribute.h, строка 56 · prototype

```
void UPCGMatchAndSetByAttribute::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0570.md#sym-569362)

<a id="sym-578804"></a>

## UPCGMatchAndSetByAttribute::PostLoad

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetByAttribute.h, строка 57 · prototype

```
void UPCGMatchAndSetByAttribute::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569363)

<a id="sym-578805"></a>

## FPCGMatchAndSetWeightedEntry::OnPostLoad

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeighted.h, строка 20 · prototype

```
UE_API void FPCGMatchAndSetWeightedEntry::OnPostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569372)

<a id="sym-578806"></a>

## FPCGMatchAndSetWeightedEntry::FPCGMatchAndSetWeightedEntry

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeighted.h, строка 23 · prototype

```
UE_API FPCGMatchAndSetWeightedEntry::FPCGMatchAndSetWeightedEntry()
```

[Разбор связанной реализации](symbols-0570.md#sym-569371)

<a id="sym-578807"></a>

## UPCGMatchAndSetWeighted::UsesRandomProcess

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeighted.h, строка 43 · function

```
bool UPCGMatchAndSetWeighted::UsesRandomProcess() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-578808"></a>

## UPCGMatchAndSetWeighted::ShouldMutateSeed

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeighted.h, строка 44 · function

```
bool UPCGMatchAndSetWeighted::ShouldMutateSeed() const
```

AST · строки 44–44

```
44 Возвращает bShouldMutateSeed
```

<a id="sym-578809"></a>

## UPCGMatchAndSetWeighted::SetType

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeighted.h, строка 45 · prototype

```
UE_API void UPCGMatchAndSetWeighted::SetType(EPCGMetadataTypes InType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569373)

<a id="sym-578810"></a>

## UPCGMatchAndSetWeighted::MatchAndSet_Implementation

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeighted.h, строка 47 · prototype

```
UE_API void UPCGMatchAndSetWeighted::MatchAndSet_Implementation(FPCGContext & Context,const UPCGPointMatchAndSetSettings * InSettings,const UPCGPointData * InPointData,UPCGPointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569376)

<a id="sym-578811"></a>

## UPCGMatchAndSetWeighted::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeighted.h, строка 55 · prototype

```
UE_API void UPCGMatchAndSetWeighted::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0570.md#sym-569374)

<a id="sym-578812"></a>

## UPCGMatchAndSetWeighted::PostLoad

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeighted.h, строка 56 · prototype

```
UE_API void UPCGMatchAndSetWeighted::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569375)

<a id="sym-578813"></a>

## FPCGMatchAndSetWeightedByCategoryEntryList::FPCGMatchAndSetWeightedByCategoryEntryList

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 20 · prototype

```
UE_API FPCGMatchAndSetWeightedByCategoryEntryList::FPCGMatchAndSetWeightedByCategoryEntryList()
```

[Разбор связанной реализации](symbols-0570.md#sym-569380)

<a id="sym-578814"></a>

## FPCGMatchAndSetWeightedByCategoryEntryList::OnPostLoad

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 23 · prototype

```
UE_API void FPCGMatchAndSetWeightedByCategoryEntryList::OnPostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569381)

<a id="sym-578815"></a>

## FPCGMatchAndSetWeightedByCategoryEntryList::SetType

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 26 · prototype

```
UE_API void FPCGMatchAndSetWeightedByCategoryEntryList::SetType(EPCGMetadataTypes InType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569382)

<a id="sym-578816"></a>

## FPCGMatchAndSetWeightedByCategoryEntryList::GetTotalWeight

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 27 · prototype

```
UE_API int FPCGMatchAndSetWeightedByCategoryEntryList::GetTotalWeight() const
```

[Разбор связанной реализации](symbols-0570.md#sym-569383)

<a id="sym-578817"></a>

## UPCGMatchAndSetWeightedByCategory::UsesRandomProcess

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 47 · function

```
bool UPCGMatchAndSetWeightedByCategory::UsesRandomProcess() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-578818"></a>

## UPCGMatchAndSetWeightedByCategory::ShouldMutateSeed

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 48 · function

```
bool UPCGMatchAndSetWeightedByCategory::ShouldMutateSeed() const
```

AST · строки 48–48

```
48 Возвращает bShouldMutateSeed
```

<a id="sym-578819"></a>

## UPCGMatchAndSetWeightedByCategory::SetType

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 49 · prototype

```
UE_API void UPCGMatchAndSetWeightedByCategory::SetType(EPCGMetadataTypes InType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569384)

<a id="sym-578820"></a>

## UPCGMatchAndSetWeightedByCategory::SetCategoryType

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 51 · prototype

```
UE_API void UPCGMatchAndSetWeightedByCategory::SetCategoryType(EPCGMetadataTypes InType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569385)

Комментарий исходника

```
Propagates (does not set) category (e.g. Match) type to entries.
```

<a id="sym-578821"></a>

## UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 53 · prototype

```
UE_API void UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation(FPCGContext & Context,const UPCGPointMatchAndSetSettings * InSettings,const UPCGPointData * InPointData,UPCGPointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569388)

<a id="sym-578822"></a>

## UPCGMatchAndSetWeightedByCategory::ValidatePreconditions_Implementation

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 59 · prototype

```
UE_API bool UPCGMatchAndSetWeightedByCategory::ValidatePreconditions_Implementation(const UPCGPointData * InPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569395)

<a id="sym-578823"></a>

## UPCGMatchAndSetWeightedByCategory::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 63 · prototype

```
UE_API void UPCGMatchAndSetWeightedByCategory::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0570.md#sym-569386)

<a id="sym-578824"></a>

## UPCGMatchAndSetWeightedByCategory::PostLoad

Plugins/PCG/Source/PCG/Public/MatchAndSet/PCGMatchAndSetWeightedByCategory.h, строка 64 · prototype

```
UE_API void UPCGMatchAndSetWeightedByCategory::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569387)

<a id="sym-578825"></a>

## FPCGSoftISMComponentDescriptor::FPCGSoftISMComponentDescriptor

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGISMDescriptor.h, строка 17 · prototype

```
FPCGSoftISMComponentDescriptor::FPCGSoftISMComponentDescriptor()
```

[Разбор связанной реализации](symbols-0570.md#sym-569396)

<a id="sym-578826"></a>

## FPCGSoftISMComponentDescriptor::FPCGSoftISMComponentDescriptor

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGISMDescriptor.h, строка 18 · prototype

```
FPCGSoftISMComponentDescriptor::FPCGSoftISMComponentDescriptor(const FISMComponentDescriptor & Other)
```

[Разбор связанной реализации](symbols-0570.md#sym-569397)

<a id="sym-578827"></a>

## FPCGSoftISMComponentDescriptor::InitFrom

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGISMDescriptor.h, строка 19 · prototype

```
void FPCGSoftISMComponentDescriptor::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569398)

<a id="sym-578828"></a>

## FPCGSoftISMComponentDescriptor::InitComponent

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGISMDescriptor.h, строка 20 · prototype

```
void FPCGSoftISMComponentDescriptor::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569399)

<a id="sym-578829"></a>

## FPCGSoftISMComponentDescriptor::HasTags

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGISMDescriptor.h, строка 21 · function

```
bool FPCGSoftISMComponentDescriptor::HasTags() const
```

AST · строки 21–21

```
21 Возвращает !ComponentTags.IsEmpty() || !AdditionalCommaSeparatedTags.IsEmpty()
```

<a id="sym-578830"></a>

## FPCGSoftISMComponentDescriptor::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGISMDescriptor.h, строка 30 · prototype

```
bool FPCGSoftISMComponentDescriptor::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0570.md#sym-569400)

<a id="sym-578831"></a>

## FPCGMeshMaterialOverrideHelper::FPCGMeshMaterialOverrideHelper

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshMaterialOverrideHelper.h, строка 24 · prototype

```
FPCGMeshMaterialOverrideHelper::FPCGMeshMaterialOverrideHelper()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578832"></a>

## FPCGMeshMaterialOverrideHelper::Initialize

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshMaterialOverrideHelper.h, строка 27 · prototype

```
UE_API void FPCGMeshMaterialOverrideHelper::Initialize(FPCGContext & InContext,bool bUseMaterialOverrideAttributes,const TArray<TSoftObjectPtr<UMaterialInterface>> & InStaticMaterialOverrides,const TArray<FName> & InMaterialOverrideAttributeNames,const UPCGMetadata * InMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569402)

Комментарий исходника

```
Use this constructor when you have a 1:1 mapping between attributes or static overrides
```

<a id="sym-578833"></a>

## FPCGMeshMaterialOverrideHelper::Initialize

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshMaterialOverrideHelper.h, строка 35 · prototype

```
UE_API void FPCGMeshMaterialOverrideHelper::Initialize(FPCGContext & InContext,bool bInByAttributeOverride,const TArray<FName> & InMaterialOverrideAttributeNames,const UPCGMetadata * InMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569403)

Комментарий исходника

```
Use this constructor when you have common attribute usage or separate static overrides
```

<a id="sym-578834"></a>

## FPCGMeshMaterialOverrideHelper::Reset

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshMaterialOverrideHelper.h, строка 41 · prototype

```
UE_API void FPCGMeshMaterialOverrideHelper::Reset()
```

[Разбор связанной реализации](symbols-0570.md#sym-569405)

<a id="sym-578835"></a>

## FPCGMeshMaterialOverrideHelper::IsInitialized

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshMaterialOverrideHelper.h, строка 43 · function

```
bool FPCGMeshMaterialOverrideHelper::IsInitialized() const
```

AST · строки 43–43

```
43 Возвращает bIsInitialized
```

<a id="sym-578836"></a>

## FPCGMeshMaterialOverrideHelper::IsValid

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshMaterialOverrideHelper.h, строка 44 · function

```
bool FPCGMeshMaterialOverrideHelper::IsValid() const
```

AST · строки 44–44

```
44 Возвращает bIsValid
```

<a id="sym-578837"></a>

## FPCGMeshMaterialOverrideHelper::OverridesMaterials

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshMaterialOverrideHelper.h, строка 45 · function

```
bool FPCGMeshMaterialOverrideHelper::OverridesMaterials() const
```

AST · строки 45–45

```
45 Возвращает bUseMaterialOverrideAttributes
```

<a id="sym-578838"></a>

## FPCGMeshMaterialOverrideHelper::GetMaterialOverrides

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshMaterialOverrideHelper.h, строка 46 · prototype

```
UE_API const TArray<TSoftObjectPtr<UMaterialInterface>> & FPCGMeshMaterialOverrideHelper::GetMaterialOverrides(PCGMetadataEntryKey EntryKey)
```

[Разбор связанной реализации](symbols-0570.md#sym-569406)

<a id="sym-578839"></a>

## FPCGMeshMaterialOverrideHelper::Initialize

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshMaterialOverrideHelper.h, строка 63 · prototype

```
UE_API void FPCGMeshMaterialOverrideHelper::Initialize(FPCGContext & InContext)
```

[Разбор связанной реализации](symbols-0570.md#sym-569404)

<a id="sym-578840"></a>

## FPCGMeshInstanceList::FPCGMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorBase.h, строка 31 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGMeshInstanceList::FPCGMeshInstanceList(const FPCGSoftISMComponentDescriptor & InDescriptor)
```

AST · строки 31–34

```
32 Инициализирует — : Descriptor(InDescriptor) , AttributePartitionIndex(INDEX_NONE)
34 Пустое тело функции.
```

<a id="sym-578841"></a>

## FPCGMeshInstanceList::FPCGMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorBase.h, строка 36 · prototype

```
FPCGMeshInstanceList::FPCGMeshInstanceList()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578842"></a>

## FPCGMeshInstanceList::~FPCGMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorBase.h, строка 37 · prototype

```
FPCGMeshInstanceList::~FPCGMeshInstanceList()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578843"></a>

## FPCGMeshInstanceList::FPCGMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorBase.h, строка 38 · prototype

```
FPCGMeshInstanceList::FPCGMeshInstanceList(const FPCGMeshInstanceList &)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578844"></a>

## FPCGMeshInstanceList::FPCGMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorBase.h, строка 39 · prototype

```
FPCGMeshInstanceList::FPCGMeshInstanceList(FPCGMeshInstanceList &&)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578845"></a>

## FPCGMeshInstanceList::operator =

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorBase.h, строка 40 · prototype

```
FPCGMeshInstanceList & FPCGMeshInstanceList::operator =(const FPCGMeshInstanceList &)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578846"></a>

## FPCGMeshInstanceList::operator =

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorBase.h, строка 41 · prototype

```
FPCGMeshInstanceList & FPCGMeshInstanceList::operator =(FPCGMeshInstanceList &&)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578847"></a>

## UPCGMeshSelectorBase::SelectInstances

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorBase.h, строка 76 · function

```
bool UPCGMeshSelectorBase::SelectInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGPointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGPointData * OutPointData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–81

```
81 Возвращает true
```

<a id="sym-578848"></a>

## UPCGMeshSelectorBase::SelectMeshInstances

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorBase.h, строка 83 · prototype

```
UE_API bool UPCGMeshSelectorBase::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569401)

<a id="sym-578849"></a>

## UPCGMeshSelectorByAttribute::PostLoad

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorByAttribute.h, строка 17 · prototype

```
void UPCGMeshSelectorByAttribute::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569408)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-578850"></a>

## UPCGMeshSelectorByAttribute::SelectMeshInstances

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorByAttribute.h, строка 20 · prototype

```
bool UPCGMeshSelectorByAttribute::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569409)

<a id="sym-578851"></a>

## UPCGMeshSelectorPrimitiveData::SelectMeshInstances

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorPrimitiveData.h, строка 26 · prototype

```
bool UPCGMeshSelectorPrimitiveData::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569414)

<a id="sym-578852"></a>

## UPCGMeshSelectorPrimitiveData::PackCustomPrimitiveData

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorPrimitiveData.h, строка 33 · prototype

```
void UPCGMeshSelectorPrimitiveData::PackCustomPrimitiveData(const UPCGData * InputData,int32 NumInstances,FPCGPackedCustomData & OutCustomPrimitiveData,FPCGContext * OptionalContext=nullptr) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569416)

<a id="sym-578853"></a>

## PCGMeshSelectorWeighted::GetInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 15 · prototype

```
FPCGMeshInstanceList & PCGMeshSelectorWeighted::GetInstanceList(TArray<FPCGMeshInstanceList> & InstanceLists,bool bUseMaterialOverrides,const TArray<TSoftObjectPtr<UMaterialInterface>> & InMaterialOverrides,bool bInIsLocalToWorldDeterminantNegative,const UPCGBasePointData * InPointData)
```

[Разбор связанной реализации](symbols-0570.md#sym-569417)

Комментарий исходника

```
Returns variation matching the overrides & the reverse culling flag
```

<a id="sym-578854"></a>

## FPCGMeshSelectorWeightedEntry::FPCGMeshSelectorWeightedEntry

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 28 · prototype

```
FPCGMeshSelectorWeightedEntry::FPCGMeshSelectorWeightedEntry()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578855"></a>

## FPCGMeshSelectorWeightedEntry::FPCGMeshSelectorWeightedEntry

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 29 · prototype

```
UE_API FPCGMeshSelectorWeightedEntry::FPCGMeshSelectorWeightedEntry(TSoftObjectPtr<UStaticMesh> InMesh,int InWeight)
```

[Разбор связанной реализации](symbols-0570.md#sym-569418)

<a id="sym-578856"></a>

## FPCGMeshSelectorWeightedEntry::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 32 · prototype

```
UE_API void FPCGMeshSelectorWeightedEntry::ApplyDeprecation()
```

[Разбор связанной реализации](symbols-0570.md#sym-569419)

<a id="sym-578857"></a>

## UPCGMeshSelectorWeighted::SelectMeshInstances

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 79 · prototype

```
bool UPCGMeshSelectorWeighted::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569420)

<a id="sym-578858"></a>

## UPCGMeshSelectorWeighted::PostLoad

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 87 · prototype

```
void UPCGMeshSelectorWeighted::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569421)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-578859"></a>

## UPCGMeshSelectorWeighted::PostDuplicate

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 88 · prototype

```
void UPCGMeshSelectorWeighted::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0570.md#sym-569422)

<a id="sym-578860"></a>

## UPCGMeshSelectorWeighted::PostEditImport

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 89 · prototype

```
void UPCGMeshSelectorWeighted::PostEditImport()
```

[Разбор связанной реализации](symbols-0570.md#sym-569423)

<a id="sym-578861"></a>

## UPCGMeshSelectorWeighted::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 91 · prototype

```
void UPCGMeshSelectorWeighted::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0570.md#sym-569424)

<a id="sym-578862"></a>

## UPCGMeshSelectorWeighted::RefreshDisplayNames

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeighted.h, строка 95 · prototype

```
void UPCGMeshSelectorWeighted::RefreshDisplayNames()
```

[Разбор связанной реализации](symbols-0570.md#sym-569425)

Комментарий исходника

```
Refresh MeshEntries display names
```

<a id="sym-578863"></a>

## FPCGWeightedByCategoryEntryList::FPCGWeightedByCategoryEntryList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeightedByCategory.h, строка 17 · prototype

```
FPCGWeightedByCategoryEntryList::FPCGWeightedByCategoryEntryList()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578864"></a>

## FPCGWeightedByCategoryEntryList::FPCGWeightedByCategoryEntryList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeightedByCategory.h, строка 19 · function

```
FPCGWeightedByCategoryEntryList::FPCGWeightedByCategoryEntryList(const FString & InCategoryEntry,const TArray<FPCGMeshSelectorWeightedEntry> & InWeightedMeshEntries)
```

AST · строки 19–21

```
20 Инициализирует — : CategoryEntry(InCategoryEntry), WeightedMeshEntries(InWeightedMeshEntries)
21 Пустое тело функции.
```

<a id="sym-578865"></a>

## FPCGWeightedByCategoryEntryList::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeightedByCategory.h, строка 24 · prototype

```
UE_API void FPCGWeightedByCategoryEntryList::ApplyDeprecation()
```

[Разбор связанной реализации](symbols-0570.md#sym-569426)

<a id="sym-578866"></a>

## UPCGMeshSelectorWeightedByCategory::SelectMeshInstances

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeightedByCategory.h, строка 43 · prototype

```
bool UPCGMeshSelectorWeightedByCategory::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569427)

<a id="sym-578867"></a>

## UPCGMeshSelectorWeightedByCategory::PostLoad

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeightedByCategory.h, строка 51 · prototype

```
void UPCGMeshSelectorWeightedByCategory::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569428)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-578868"></a>

## UPCGMeshSelectorWeightedByCategory::PostDuplicate

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeightedByCategory.h, строка 52 · prototype

```
void UPCGMeshSelectorWeightedByCategory::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0570.md#sym-569429)

<a id="sym-578869"></a>

## UPCGMeshSelectorWeightedByCategory::PostEditImport

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeightedByCategory.h, строка 53 · prototype

```
void UPCGMeshSelectorWeightedByCategory::PostEditImport()
```

[Разбор связанной реализации](symbols-0570.md#sym-569430)

<a id="sym-578870"></a>

## UPCGMeshSelectorWeightedByCategory::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeightedByCategory.h, строка 55 · prototype

```
void UPCGMeshSelectorWeightedByCategory::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0570.md#sym-569431)

<a id="sym-578871"></a>

## UPCGMeshSelectorWeightedByCategory::RefreshDisplayNames

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGMeshSelectorWeightedByCategory.h, строка 59 · prototype

```
void UPCGMeshSelectorWeightedByCategory::RefreshDisplayNames()
```

[Разбор связанной реализации](symbols-0570.md#sym-569432)

Комментарий исходника

```
Refresh MeshEntries display names
```

<a id="sym-578872"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::FPCGSoftSkinnedMeshComponentDescriptor

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshDescriptor.h, строка 33 · prototype

```
FPCGSoftSkinnedMeshComponentDescriptor::FPCGSoftSkinnedMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-0570.md#sym-569433)

<a id="sym-578873"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::FPCGSoftSkinnedMeshComponentDescriptor

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshDescriptor.h, строка 34 · prototype

```
FPCGSoftSkinnedMeshComponentDescriptor::FPCGSoftSkinnedMeshComponentDescriptor(const FSkinnedMeshComponentDescriptor & Other)
```

[Разбор связанной реализации](symbols-0570.md#sym-569434)

<a id="sym-578874"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::InitFrom

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshDescriptor.h, строка 35 · prototype

```
void FPCGSoftSkinnedMeshComponentDescriptor::InitFrom(const UInstancedSkinnedMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-0570.md#sym-569435)

<a id="sym-578875"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::InitComponent

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshDescriptor.h, строка 36 · prototype

```
void FPCGSoftSkinnedMeshComponentDescriptor::InitComponent(UInstancedSkinnedMeshComponent * Component) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569436)

<a id="sym-578876"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::HasTags

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshDescriptor.h, строка 37 · function

```
bool FPCGSoftSkinnedMeshComponentDescriptor::HasTags() const
```

AST · строки 37–37

```
37 Возвращает !ComponentTags.IsEmpty() || !AdditionalCommaSeparatedTags.IsEmpty()
```

<a id="sym-578877"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::GetOrAddAnimationIndex

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshDescriptor.h, строка 40 · prototype

```
int32 FPCGSoftSkinnedMeshComponentDescriptor::GetOrAddAnimationIndex(const FSoftAnimBankItem & BankItem)
```

[Разбор связанной реализации](symbols-0570.md#sym-569437)

Комментарий исходника

```
GW-TODO:
```

<a id="sym-578878"></a>

## FPCGSkinnedMeshInstanceList::FPCGSkinnedMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshSelector.h, строка 34 · function

```
FPCGSkinnedMeshInstanceList::FPCGSkinnedMeshInstanceList(const FPCGSoftSkinnedMeshComponentDescriptor & InDescriptor)
```

AST · строки 34–37

```
35 Инициализирует — : Descriptor(InDescriptor) , AttributePartitionIndex(INDEX_NONE)
37 Пустое тело функции.
```

<a id="sym-578879"></a>

## FPCGSkinnedMeshInstanceList::FPCGSkinnedMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshSelector.h, строка 39 · prototype

```
FPCGSkinnedMeshInstanceList::FPCGSkinnedMeshInstanceList()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578880"></a>

## FPCGSkinnedMeshInstanceList::~FPCGSkinnedMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshSelector.h, строка 40 · prototype

```
FPCGSkinnedMeshInstanceList::~FPCGSkinnedMeshInstanceList()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578881"></a>

## FPCGSkinnedMeshInstanceList::FPCGSkinnedMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshSelector.h, строка 41 · prototype

```
FPCGSkinnedMeshInstanceList::FPCGSkinnedMeshInstanceList(const FPCGSkinnedMeshInstanceList &)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578882"></a>

## FPCGSkinnedMeshInstanceList::FPCGSkinnedMeshInstanceList

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshSelector.h, строка 42 · prototype

```
FPCGSkinnedMeshInstanceList::FPCGSkinnedMeshInstanceList(FPCGSkinnedMeshInstanceList &&)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578883"></a>

## FPCGSkinnedMeshInstanceList::operator =

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshSelector.h, строка 43 · prototype

```
FPCGSkinnedMeshInstanceList & FPCGSkinnedMeshInstanceList::operator =(const FPCGSkinnedMeshInstanceList &)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578884"></a>

## FPCGSkinnedMeshInstanceList::operator =

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshSelector.h, строка 44 · prototype

```
FPCGSkinnedMeshInstanceList & FPCGSkinnedMeshInstanceList::operator =(FPCGSkinnedMeshInstanceList &&)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-578885"></a>

## UPCGSkinnedMeshSelector::PostLoad

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshSelector.h, строка 69 · prototype

```
void UPCGSkinnedMeshSelector::PostLoad()
```

[Разбор связанной реализации](symbols-0570.md#sym-569439)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-578886"></a>

## UPCGSkinnedMeshSelector::SelectInstances

Plugins/PCG/Source/PCG/Public/MeshSelectors/PCGSkinnedMeshSelector.h, строка 72 · prototype

```
bool UPCGSkinnedMeshSelector::SelectInstances(FPCGSkinnedMeshSpawnerContext & Context,const UPCGSkinnedMeshSpawnerSettings * Settings,const UPCGPointData * InPointData,TArray<FPCGSkinnedMeshInstanceList> & OutMeshInstances,UPCGPointData * OutPointData) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569440)

<a id="sym-578887"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 45 · prototype

```
ENUM_CLASS_FLAGS(EPCGAttributeAccessorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-578888"></a>

## PCG::Private::GetOpType

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 58 · function

```
EPCGAttributeAccessorOperation PCG::Private::GetOpType(const FPCGMetadataAttributeDesc & ReadDesc,const FPCGMetadataAttributeDesc & WriteDesc,EPCGAttributeAccessorFlags Flags)
```

AST · строки 58–97

```
60 Если (IsEquivalentDesc<FString>(WriteDesc))
64   Если (IsEquivalentDesc<FSoftObjectPath>(ReadDesc) || IsEquivalentDesc<FSoftClassPath>(ReadDesc))
66     Возвращает EPCGAttributeAccessorOperation::Broadcast
71 Объявляет — EPCGAttributeAccessorOperation Result = EPCGAttributeAccessorOperation::Invalid;
73 Если (ReadDesc.IsSameType(WriteDesc))
75   Записывает в Result значение EPCGAttributeAccessorOperation::SameType
77 Иначе
77   Если (!!(Flags & EPCGAttributeAccessorFlags::AllowBroadcast) && PCG::Private::IsBroadcastable(ReadDesc, WriteDesc))
79     Записывает в Result значение EPCGAttributeAccessorOperation::Broadcast
81   Иначе
81     Если (!!(Flags & EPCGAttributeAccessorFlags::AllowConstructible) && PCG::Private::IsConstructible(WriteDesc, ReadDesc))
83       Записывает в Result значение EPCGAttributeAccessorOperation::Construct
85     Иначе
87       Возвращает EPCGAttributeAccessorOperation::Invalid
91 Если (ReadDesc.ContainsObject() && WriteDesc.ContainsObject())
93   Возвращает ReadDesc.IsCompatible(WriteDesc) ? Result : EPCGAttributeAccessorOperation::Invalid
96 Возвращает Result
```

<a id="sym-578889"></a>

## IPCGAttributeAccessor::~IPCGAttributeAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 111 · prototype

```
IPCGAttributeAccessor::~IPCGAttributeAccessor()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578890"></a>

## IPCGAttributeAccessor::Get

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 125 · function

```
bool IPCGAttributeAccessor::Get(T & OutValue,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType) const
```

AST · строки 125–128

```
127 Возвращает GetRange(TArrayView<T>(&OutValue, 1), Index, Keys, Flags)
```

<a id="sym-578891"></a>

## IPCGAttributeAccessor::Get

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 138 · function

```
bool IPCGAttributeAccessor::Get(T & OutValue,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType) const
```

Возвращает результат Get с аргументами OutValue, 0, Keys, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает Get(OutValue, 0, Keys, Flags)
```

<a id="sym-578892"></a>

## IPCGAttributeAccessor::Set

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 153 · function

```
bool IPCGAttributeAccessor::Set(const T & InValue,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType)
```

AST · строки 153–156

```
155 Возвращает SetRange(TArrayView<const T>(&InValue, 1), Index, Keys, Flags)
```

<a id="sym-578893"></a>

## IPCGAttributeAccessor::Set

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 166 · function

```
bool IPCGAttributeAccessor::Set(const T & InValue,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType)
```

Возвращает результат Set с аргументами InValue, 0, Keys, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает Set(InValue, 0, Keys, Flags)
```

<a id="sym-578894"></a>

## IPCGAttributeAccessor::Prepare

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 171 · function

```
void IPCGAttributeAccessor::Prepare(IPCGAttributeAccessorKeys & Keys,int32 Count,const bool bCanReuseEntryKeys)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-578895"></a>

## IPCGAttributeAccessor::GetUnderlyingType

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 174 · function

```
int16 IPCGAttributeAccessor::GetUnderlyingType() const
```

AST · строки 174–174

```
174 Возвращает UnderlyingDesc.IsSingleValue() ? UnderlyingType : static_cast<int16>(EPCGMetadataTypes::Unknown)
```

<a id="sym-578896"></a>

## IPCGAttributeAccessor::GetUnderlyingDesc

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 175 · function

```
const FPCGMetadataAttributeDesc & IPCGAttributeAccessor::GetUnderlyingDesc() const
```

Границы Ctags · строки 175–175

```
175 Возвращает UnderlyingDesc
```

<a id="sym-578897"></a>

## IPCGAttributeAccessor::IsReadOnly

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 176 · function

```
bool IPCGAttributeAccessor::IsReadOnly() const
```

AST · строки 176–176

```
176 Возвращает bReadOnly
```

<a id="sym-578898"></a>

## IPCGAttributeAccessor::IsAttribute

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 179 · function

```
bool IPCGAttributeAccessor::IsAttribute() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–179

```
179 Возвращает false
```

<a id="sym-578899"></a>

## IPCGAttributeAccessor::GetRange

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 191 · function

```
bool IPCGAttributeAccessor::GetRange(TArrayView<T> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType) const
```

AST · строки 191–207

```
193 Если (OutValues.IsEmpty())
196   Возвращает true
206 Возвращает GetRange_Internal(OutValues, Index, Keys, Flags)
```

<a id="sym-578900"></a>

## IPCGAttributeAccessor::SetRange

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 219 · function

```
bool IPCGAttributeAccessor::SetRange(TArrayView<const T> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType)
```

AST · строки 219–241

```
222 Если (bReadOnly || Index >= Keys.GetNum())
224   Возвращает false
227 Если (InValues.IsEmpty())
230   Возвращает true
240 Возвращает SetRange_Internal(InValues, Index, Keys, Flags)
```

<a id="sym-578901"></a>

## IPCGAttributeAccessor::CopyTo

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 253 · function

```
bool IPCGAttributeAccessor::CopyTo(const IPCGAttributeAccessorKeys & SrcKeys,IPCGAttributeAccessor & DestAccessor,IPCGAttributeAccessorKeys & DestKeys,int32 Index,int32 Count,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType) const
```

Возвращает результат CopyTo с аргументами SrcKeys, DestAccessor, DestKeys, /*InputIndex=*/Index, /*OutputIndex=*/Index, Count, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает CopyTo(SrcKeys, DestAccessor, DestKeys, /*InputIndex=*/Index, /*OutputIndex=*/Index, Count, Flags)
```

<a id="sym-578902"></a>

## IPCGAttributeAccessor::CopyTo

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 269 · prototype

```
bool IPCGAttributeAccessor::CopyTo(const IPCGAttributeAccessorKeys & SrcKeys,IPCGAttributeAccessor & DestAccessor,IPCGAttributeAccessorKeys & DestKeys,int32 InputIndex,int32 OutputIndex,int32 Count,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569444)

Комментарий исходника

```
Partial copy an accessor into another.
@param SrcKeys - Identification to know how to retrieve the value in this accessor
@param DestAccessor - Accessor to write into
@param DestKeys - Identification to know how to write the value in destination accessor
@param InputIndex - The index to start looking for in the input keys
@param OutputIndex - The index to start looking for in the output keys
@param Count - Number of values to copy
@param Flags - Optional flag to allow for specific operations. Cf EPCGAttributeAccessorFlags.
@return true if the copy succeeded, false otherwise
```

<a id="sym-578903"></a>

## IPCGAttributeAccessor::GetRange

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 282 · prototype

```
bool IPCGAttributeAccessor::GetRange(PCG::Private::FOutValues OutValues,const FPCGMetadataAttributeDesc & WriteDesc,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569445)

Комментарий исходника

```
Type erased version of GetRange. To be used with caution, it is the caller responsibility to allocate the right buffer.
If conversion is possible but the buffers are not allocated in OutValues, it will error out.
@param OutValues Type erased variant to write the values to.
@param WriteDesc Type of the underlying descriptor to write to. Must match the OutValues data.
@param Count     Number of values to copy
@param Index     The index to look for in the keys
@param Keys      Identification to know how to retrieve the value
@param Flags		Optional flag to allow for specific operations. Cf EPCGAttributeAccessorFlags.
@return true if the get succeeded, false otherwise
```

<a id="sym-578904"></a>

## IPCGAttributeAccessor::SetRange

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 294 · prototype

```
bool IPCGAttributeAccessor::SetRange(PCG::Private::FInValues InValues,const FPCGMetadataAttributeDesc & ReadDesc,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

[Разбор связанной реализации](symbols-0570.md#sym-569447)

Комментарий исходника

```
Type erased version of SetRange. To be used with caution, it is the caller responsibility to allocate the right buffer. 
@param InValues Type erased variant to read the values from.
@param ReadDesc Type of the underlying descriptor to read from. Must match the InValues data.
@param Count    Number of values to copy
@param Index    The index to look for in the keys
@param Keys     Identification to know how to retrieve the value
@param Flags	   Optional flag to allow for specific operations. Cf EPCGAttributeAccessorFlags.
@return true if the set succeeded, false otherwise
```

<a id="sym-578905"></a>

## IPCGAttributeAccessor::GetRangeVirtual

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 297 · prototype

```
bool IPCGAttributeAccessor::GetRangeVirtual(PCG::Private::FOutValues OutValues,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-578906"></a>

## IPCGAttributeAccessor::SetRangeVirtual

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 298 · prototype

```
bool IPCGAttributeAccessor::SetRangeVirtual(PCG::Private::FInValues InValues,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-578907"></a>

## IPCGAttributeAccessor::SupportsGet

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 302 · prototype

```
bool IPCGAttributeAccessor::SupportsGet(const PCG::Private::FOutValues & OutValues) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569448)

Комментарий исходника

```
To be overridden by child classes to know if we can process the Out/InValues
By default, it is if the underlying desc matches, but if we support more (like pointers), it needs to be explicitly set.
```

<a id="sym-578908"></a>

## IPCGAttributeAccessor::SupportsSet

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 303 · prototype

```
bool IPCGAttributeAccessor::SupportsSet(const PCG::Private::FInValues & InValues) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569449)

<a id="sym-578909"></a>

## IPCGAttributeAccessor::IPCGAttributeAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 306 · function

```
IPCGAttributeAccessor::IPCGAttributeAccessor(bool bInReadOnly,int16 InUnderlyingType)
```

AST · строки 306–313

```
307 Инициализирует — : bReadOnly(bInReadOnly) , UnderlyingType(InUnderlyingType) , UnderlyingDesc()
312 Записывает в UnderlyingDesc.ValueType значение static_cast<EPCGMetadataTypes>(UnderlyingType)
```

<a id="sym-578910"></a>

## IPCGAttributeAccessor::GetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 316 · function

```
requires (!std::is_pointer_v<T>)bool IPCGAttributeAccessor::GetRange_Internal(TArrayView<T> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags) const
```

AST · строки 316–335

```
318 Объявляет — const FPCGMetadataAttributeDesc& WriteDesc = PCG::Private::GetDefaultAttributeDesc<T>();
319 Объявляет — PCG::Private::EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(UnderlyingDesc, WriteDesc, Flags);
321 Если (OpType == PCG::Private::EPCGAttributeAccessorOperation::Invalid)
323   Возвращает false
326 Возвращает GetRange_Internal( PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesByValue>{}, OutValues.GetData(), OutValues.Num(), &WriteDesc}, WriteDesc, OutValues.Num(), Index, Keys, Flags, OpType )
```

<a id="sym-578911"></a>

## IPCGAttributeAccessor::GetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 339 · function

```
bool IPCGAttributeAccessor::GetRange_Internal(TArrayView<const T * > OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags) const
```

AST · строки 339–371

```
341 Объявляет — const FPCGMetadataAttributeDesc& WriteDesc = PCG::Private::GetDefaultAttributeDesc<T>();
342 Объявляет — PCG::Private::EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(UnderlyingDesc, WriteDesc, Flags);
344 Если (OpType != PCG::Private::EPCGAttributeAccessorOperation::SameType)
346   Возвращает false
350 Объявляет — TArray<const void*, TInlineAllocator<256>> Temp;
351 Вызывает Temp.SetNumUninitialized(OutValues.Num())
352 Объявляет — const bool bSuccess = GetRange_Internal( PCG::Private::FOutValues{ TInPlaceType<PCG::Private::FOutValuesByPtr>{}, Temp, /*Buffer=*/nullptr, &WriteDesc }, WriteDesc, OutValues.Num(), Index, Keys, Flags, OpType );
362 Если (bSuccess)
364   Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
366     Записывает в OutValues[i] значение static_cast<const T*>(Temp[i])
370 Возвращает bSuccess
```

<a id="sym-578912"></a>

## IPCGAttributeAccessor::GetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 375 · function

```
bool IPCGAttributeAccessor::GetRange_Internal(TArrayView<PCG::TPCGArrayAccessorWrapper<T>> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags) const
```

AST · строки 375–434

```
377 Объявляет — const FPCGMetadataAttributeDesc& WriteDesc = PCG::Private::GetDefaultAttributeDesc<TArray<T>>();
378 Объявляет — PCG::Private::EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(UnderlyingDesc, WriteDesc, Flags);
380 Если (OpType == PCG::Private::EPCGAttributeAccessorOperation::Invalid)
382   Возвращает false
386 Объявляет — TArray<TTuple<const void*, int32>, TInlineAllocator<256>> Temp;
387 Вызывает Temp.SetNumUninitialized(OutValues.Num())
388 Объявляет — const bool bSuccess = GetRange_Internal( PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesAsArray>{}, Temp, /*Buffers=*/TArrayView<PCG::FPCGAccessorBuffer>{}, &WriteDesc}, WriteDesc, OutValues.Num(), Index, Keys, Flags, PCG::Private::EPCGAttributeAccessorOperation::SameType );
398 Если (bSuccess)
401   Если (OpType == PCG::Private::EPCGAttributeAccessorOperation::SameType)
404     Перебор — for (auto [OutValue, PulledValue] : UE::Zip(OutValues, Temp))
406       Объявляет — auto [DataPtr, ArrayNum] = PulledValue;
407       Вызывает OutValue.SetupView(MakeConstArrayView<T>(static_cast<const T*>(DataPtr), ArrayNum))
410   Иначе
413     Объявляет — PCG::Private::FTransformFunc TransformFunc = OpType == PCG::Private::EPCGAttributeAccessorOperation::Broadcast ? PCG::Private::GetBroadcastTransformFunc(static_cast<int16>(UnderlyingDesc.ValueType), static_cast<int16>(WriteDesc.ValueType)) : PCG::Private::GetConstructibleTransformFunc(static_cast<int16>(WriteDesc.ValueType), static_cast<int16>(UnderlyingDesc.ValueType));
417     Вызывает check(TransformFunc)
419     Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
421       Объявляет — auto [DataPtr, ArrayNum] = Temp[i];
422       Объявляет — TArrayView<T> MutableView = OutValues[i].AllocateOwnMemory(ArrayNum);
423       Вызывает check(MutableView.Num() == ArrayNum)
425       Если (!MutableView.IsEmpty())
427         Вызывает TransformFunc(MutableView.GetData(), DataPtr, ArrayNum)
433 Возвращает bSuccess
```

<a id="sym-578913"></a>

## IPCGAttributeAccessor::GetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 438 · function

```
bool IPCGAttributeAccessor::GetRange_Internal(TArrayView<PCG::TScriptSetWrapper<T>> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags) const
```

AST · строки 438–464

```
440 Объявляет — const FPCGMetadataAttributeDesc& WriteDesc = PCG::Private::GetDefaultAttributeDesc<TSet<T>>();
441 Объявляет — PCG::Private::EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(UnderlyingDesc, WriteDesc, Flags);
443 Если (OpType != PCG::Private::EPCGAttributeAccessorOperation::SameType)
445   Возвращает false
448 Объявляет — TArray<FScriptSetHelper*, TInlineAllocator<256>> Temp;
449 Вызывает Temp.Reserve(OutValues.Num())
450 Перебор — for (PCG::TScriptSetWrapper<T>& Value : OutValues)
452   Вызывает Temp.Add(&Value.Helper)
455 Возвращает GetRange_Internal( PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesAsSet>{}, Temp, &WriteDesc}, WriteDesc, OutValues.Num(), Index, Keys, Flags, OpType )
```

<a id="sym-578914"></a>

## IPCGAttributeAccessor::GetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 468 · function

```
bool IPCGAttributeAccessor::GetRange_Internal(TArrayView<PCG::TScriptMapWrapper<KeyType,ValueType>> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags) const
```

AST · строки 468–494

```
470 Объявляет — const FPCGMetadataAttributeDesc& WriteDesc = PCG::Private::GetDefaultAttributeDesc<TMap<KeyType, ValueType>>();
471 Объявляет — PCG::Private::EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(UnderlyingDesc, WriteDesc, Flags);
473 Если (OpType != PCG::Private::EPCGAttributeAccessorOperation::SameType)
475   Возвращает false
478 Объявляет — TArray<FScriptMapHelper*, TInlineAllocator<256>> Temp;
479 Вызывает Temp.Reserve(OutValues.Num())
480 Перебор — for (PCG::TScriptMapWrapper<KeyType, ValueType>& Value : OutValues)
482   Вызывает Temp.Add(&Value.Helper)
485 Возвращает GetRange_Internal( PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesAsMap>{}, Temp, &WriteDesc}, WriteDesc, OutValues.Num(), Index, Keys, Flags, OpType )
```

<a id="sym-578915"></a>

## IPCGAttributeAccessor::SetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 497 · function

```
bool IPCGAttributeAccessor::SetRange_Internal(TArrayView<const T> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags=EPCGAttributeAccessorFlags::StrictType)
```

AST · строки 497–509

```
499 Объявляет — const FPCGMetadataAttributeDesc& ReadDesc = PCG::Private::GetDefaultAttributeDesc<T>();
501 Возвращает SetRange( PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesByValue>{}, InValues.GetData(), InValues.Num(), &ReadDesc}, ReadDesc, InValues.Num(), Index, Keys, Flags )
```

<a id="sym-578916"></a>

## IPCGAttributeAccessor::SetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 515 · function

```
requires (PCG::Concepts::CIsArrayLike<ArrayContainer>)bool IPCGAttributeAccessor::SetRange_Internal(TConstArrayView<ArrayContainer> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 515–540

```
517 Операция — using ElementType = std::remove_const_t<typename ArrayContainer::ElementType>;
519 Объявляет — const FPCGMetadataAttributeDesc& ReadDesc = PCG::Private::GetDefaultAttributeDesc<TArray<ElementType>>();
520 Объявляет — PCG::Private::EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(ReadDesc, UnderlyingDesc, Flags);
522 Если (OpType == PCG::Private::EPCGAttributeAccessorOperation::Invalid)
524   Возвращает false
527 Объявляет — TArray<TTuple<const void*, int32>, TInlineAllocator<256>> InValuesTuple;
528 Вызывает InValuesTuple.Reserve(InValues.Num())
529 Вызывает Algo::Transform(InValues, InValuesTuple, [](const auto& Item) { return TTuple<const void*, int32>{Item.GetData(), Item.Num()}; })
531 Возвращает SetRange_Internal( PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsArray>{}, InValuesTuple, &ReadDesc}, ReadDesc, InValues.Num(), Index, Keys, Flags, OpType )
```

<a id="sym-578917"></a>

## IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0102

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 529 · function

```
IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0102(const auto& Item)
```

Лямбда AST · строки 529–529

```
529 Захват лямбды — []
529 Возвращает TTuple<const void*, int32>{Item.GetData(), Item.Num()}
```

<a id="sym-578918"></a>

## IPCGAttributeAccessor::SetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 546 · function

```
bool IPCGAttributeAccessor::SetRange_Internal(TConstArrayView<TSet<T,Extra...>> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 546–577

```
548 Операция — using ElementType = std::remove_const_t<T>;
550 Объявляет — const FPCGMetadataAttributeDesc& ReadDesc = PCG::Private::GetDefaultAttributeDesc<TSet<ElementType>>();
551 Объявляет — PCG::Private::EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(ReadDesc, UnderlyingDesc, Flags);
553 Если (OpType != PCG::Private::EPCGAttributeAccessorOperation::SameType)
555   Возвращает false
558 Объявляет — TArray<TArray<const void*>, TInlineAllocator<256>> InSetValues;
559 Вызывает InSetValues.Reserve(InValues.Num())
560 Вызывает Algo::Transform(InValues, InSetValues, [](const auto& Item) -> TArray<const void*> { TArray<const void*> SetValues; SetValues.Reserve(Item.Num()); Algo::Transform(Item, SetValues, [](const ElementType& Value) -> const ElementType* { return &Value;}); return SetValues; })
568 Возвращает SetRange_Internal( PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsSet>{}, InSetValues, &ReadDesc}, ReadDesc, InValues.Num(), Index, Keys, Flags, OpType )
```

<a id="sym-578919"></a>

## IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0202

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 561 · function

```
TArray<const void * > IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0202(const auto& Item)
```

Лямбда AST · строки 561–566

```
560 Захват лямбды — []
562 Объявляет — TArray<const void*> SetValues;
563 Вызывает SetValues.Reserve(Item.Num())
564 Вызывает Algo::Transform(Item, SetValues, [](const ElementType& Value) -> const ElementType* { return &Value;})
565 Возвращает SetValues
```

<a id="sym-578920"></a>

## IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0202::__anon7107e07b0302

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 564 · function

```
const ElementType * IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0202::__anon7107e07b0302(const ElementType& Value)
```

Лямбда AST · строки 564–564

```
564 Захват лямбды — []
564 Возвращает &Value
```

<a id="sym-578921"></a>

## IPCGAttributeAccessor::SetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 583 · function

```
bool IPCGAttributeAccessor::SetRange_Internal(TConstArrayView<TMap<KeyType,ValueType,Extra...>> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 583–612

```
585 Объявляет — const FPCGMetadataAttributeDesc& ReadDesc = PCG::Private::GetDefaultAttributeDesc<TMap<std::remove_const_t<KeyType>, std::remove_const_t<ValueType>>>();
586 Объявляет — PCG::Private::EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(ReadDesc, UnderlyingDesc, Flags);
588 Если (OpType != PCG::Private::EPCGAttributeAccessorOperation::SameType)
590   Возвращает false
593 Объявляет — TArray<TArray<TPair<const void*, const void*>>, TInlineAllocator<256>> InMapValues;
594 Вызывает InMapValues.Reserve(InValues.Num())
595 Вызывает Algo::Transform(InValues, InMapValues, [](const auto& Item) -> TArray<TPair<const void*, const void*>> { TArray<TPair<const void*, const void*>> MapValues; MapValues.Reserve(Item.Num()); Algo::Transform(Item, MapValues, [](const auto& It) -> TPair<const void*, const void*> { return {&It.Key, &It.Value};}); return MapValues; })
603 Возвращает SetRange_Internal( PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsMap>{}, InMapValues, &ReadDesc}, ReadDesc, InValues.Num(), Index, Keys, Flags, OpType )
```

<a id="sym-578922"></a>

## IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0402

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 596 · function

```
TArray<TPair<const void *,const void * >> IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0402(const auto& Item)
```

Лямбда AST · строки 596–601

```
595 Захват лямбды — []
597 Объявляет — TArray<TPair<const void*, const void*>> MapValues;
598 Вызывает MapValues.Reserve(Item.Num())
599 Вызывает Algo::Transform(Item, MapValues, [](const auto& It) -> TPair<const void*, const void*> { return {&It.Key, &It.Value};})
600 Возвращает MapValues
```

<a id="sym-578923"></a>

## IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0402::__anon7107e07b0502

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 599 · function

```
TPair<const void *,const void * > IPCGAttributeAccessor::SetRange_Internal::__anon7107e07b0402::__anon7107e07b0502(const auto& It)
```

Лямбда AST · строки 599–599

```
599 Захват лямбды — []
599 Возвращает {&It.Key, &It.Value}
```

<a id="sym-578924"></a>

## IPCGAttributeAccessor::GetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 614 · prototype

```
bool IPCGAttributeAccessor::GetRange_Internal(PCG::Private::FOutValues OutValues,const FPCGMetadataAttributeDesc & WriteDesc,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags,PCG::Private::EPCGAttributeAccessorOperation OpType) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569450)

<a id="sym-578925"></a>

## IPCGAttributeAccessor::SetRange_Internal

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessor.h, строка 615 · prototype

```
bool IPCGAttributeAccessor::SetRange_Internal(PCG::Private::FInValues InValues,const FPCGMetadataAttributeDesc & ReadDesc,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags,PCG::Private::EPCGAttributeAccessorOperation OpType)
```

[Разбор связанной реализации](symbols-0570.md#sym-569451)

<a id="sym-578926"></a>

## IPCGAttributeAccessorT::IPCGAttributeAccessorT

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessorTpl.h, строка 22 · function

```
IPCGAttributeAccessorT::IPCGAttributeAccessorT(bool bInReadOnly)
```

AST · строки 22–24

```
23 Инициализирует — : IPCGAttributeAccessor(bInReadOnly, /*UnderlyingType=*/ PCG::Private::MetadataTypes<typename Derived::Type>::Id)
24 Пустое тело функции.
```

<a id="sym-578927"></a>

## IPCGAttributeAccessorT::GetRangeVirtual

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessorTpl.h, строка 27 · function

```
bool IPCGAttributeAccessorT::GetRangeVirtual(PCG::Private::FOutValues OutValues,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 27–40

```
29 Операция — using T = typename Derived::Type;
30 Объявляет — const Derived* This = static_cast<const Derived*>(this);
32 Если (PCG::Private::FOutValuesByValue* Values = OutValues.TryGet<PCG::Private::FOutValuesByValue>())
34   Возвращает This->GetRangeImpl(MakeArrayView(static_cast<T*>(Values->OutValues), Count), Index, Keys)
36 Иначе
38   Возвращает false
```

<a id="sym-578928"></a>

## IPCGAttributeAccessorT::SetRangeVirtual

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/IPCGAttributeAccessorTpl.h, строка 42 · function

```
bool IPCGAttributeAccessorT::SetRangeVirtual(PCG::Private::FInValues InValues,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 42–55

```
44 Операция — using T = typename Derived::Type;
45 Объявляет — Derived* This = static_cast<Derived*>(this);
47 Если (PCG::Private::FInValuesByValue* Values = InValues.TryGet<PCG::Private::FInValuesByValue>())
49   Возвращает This->SetRangeImpl(MakeArrayView(static_cast<const T*>(Values->InValues), Count), Index, Keys, Flags)
51 Иначе
53   Возвращает false
```

<a id="sym-578929"></a>

## FPCGAttributeGenericAccessor::FPCGAttributeGenericAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 24 · function

```
FPCGAttributeGenericAccessor::FPCGAttributeGenericAccessor(FPCGMetadataAttributeBase * InAttribute,FPCGMetadataDomain * InMetadataDomain,bool bForceReadOnly=false)
```

AST · строки 24–31

```
25 Инициализирует — : Super(/*bInReadOnly=*/ InMetadataDomain == nullptr || bForceReadOnly, static_cast<int16>(InAttribute->GetAttributeDesc().ValueType)) , Attribute(InAttribute) , MetadataDomain(InMetadataDomain)
29 Вызывает check(InAttribute && (!InMetadataDomain || InAttribute->GetMetadataDomain() == InMetadataDomain))
30 Записывает в UnderlyingDesc значение InAttribute->GetAttributeDesc()
```

<a id="sym-578930"></a>

## FPCGAttributeGenericAccessor::FPCGAttributeGenericAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 33 · function

```
FPCGAttributeGenericAccessor::FPCGAttributeGenericAccessor(const FPCGMetadataAttributeBase * InAttribute,const FPCGMetadataDomain * InMetadataDomain,bool bForceReadOnly=false)
```

AST · строки 33–40

```
34 Инициализирует — : Super(/*bInReadOnly=*/ true, static_cast<int16>(InAttribute->GetAttributeDesc().ValueType)) , Attribute(const_cast<FPCGMetadataAttributeBase*>(InAttribute)) , MetadataDomain(const_cast<FPCGMetadataDomain*>(InMetadataDomain))
38 Вызывает check(InAttribute && (!InMetadataDomain || InAttribute->GetMetadataDomain() == InMetadataDomain))
39 Записывает в UnderlyingDesc значение InAttribute->GetAttributeDesc()
```

<a id="sym-578931"></a>

## FPCGAttributeGenericAccessor::SupportsGet

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 42 · function

```
bool FPCGAttributeGenericAccessor::SupportsGet(const PCG::Private::FOutValues & OutValues) const
```

AST · строки 42–53

```
44 Объявляет — using namespace PCG::Private;
45 Если (OutValues.IsType<FOutValuesByPtr>())
47   Возвращает UnderlyingDesc.IsValid() && UnderlyingDesc.IsSingleValue()
49 Иначе
51   Возвращает Super::SupportsGet(OutValues)
```

<a id="sym-578932"></a>

## FPCGAttributeGenericAccessor::SupportsSet

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 55 · function

```
bool FPCGAttributeGenericAccessor::SupportsSet(const PCG::Private::FInValues & InValues) const
```

AST · строки 55–66

```
57 Объявляет — using namespace PCG::Private;
58 Если (InValues.IsType<FInValuesByPtr>())
60   Возвращает UnderlyingDesc.IsValid() && UnderlyingDesc.IsSingleValue()
62 Иначе
64   Возвращает Super::SupportsSet(InValues)
```

<a id="sym-578933"></a>

## FPCGAttributeGenericAccessor::GetRangeVirtual

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 68 · function

```
bool FPCGAttributeGenericAccessor::GetRangeVirtual(PCG::Private::FOutValues OutValues,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 68–88

```
70 Объявляет — TArray<const PCGMetadataEntryKey*, TInlineAllocator<256>> EntryKeyPtrs;
71 Вызывает EntryKeyPtrs.SetNumUninitialized(Count)
73 Объявляет — TArrayView<const PCGMetadataEntryKey*> EntryKeysView(EntryKeyPtrs);
74 Если (!Keys.GetKeys<PCGMetadataEntryKey>(Index, EntryKeysView))
76   Возвращает false
79 Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<256>> EntryKeys;
80 Вызывает EntryKeys.Reserve(EntryKeyPtrs.Num())
81 Вызывает Algo::Transform(EntryKeyPtrs, EntryKeys, [](const PCGMetadataEntryKey* KeyPtr) { return *KeyPtr; })
83 Объявляет — TArray<PCGMetadataValueKey> ValueKeys;
84 Вызывает Attribute->GetValueKeys(PCGValueRangeHelpers::MakeConstValueRange<PCGMetadataEntryKey>(EntryKeys), ValueKeys)
85 Вызывает Attribute->GetValues_Internal(ValueKeys, MoveTemp(OutValues))
87 Возвращает true
```

<a id="sym-578934"></a>

## FPCGAttributeGenericAccessor::GetRangeVirtual::__anona94938120102

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 81 · function

```
FPCGAttributeGenericAccessor::GetRangeVirtual::__anona94938120102(const PCGMetadataEntryKey* KeyPtr)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — []
81 Возвращает *KeyPtr
```

<a id="sym-578935"></a>

## FPCGAttributeGenericAccessor::SetRangeVirtual

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 90 · function

```
bool FPCGAttributeGenericAccessor::SetRangeVirtual(PCG::Private::FInValues InValues,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 90–126

```
92 Если (EnumHasAnyFlags(Flags, EPCGAttributeAccessorFlags::AllowSetDefaultValue) && Keys.GetNum() == 1)
94   Объявляет — PCGMetadataEntryKey* EntryKey = nullptr;
95   Вызывает Keys.GetKey(EntryKey)
97   Если (EntryKey && *EntryKey == PCGInvalidEntryKey)
99     Вызывает check(Count > 0)
100     Вызывает Attribute->AddValues_Internal(InValues, 1, /*bExistingIndex=*/PCG::Private::ExistingIndexForDefaultValue)
101     Возвращает true
105 Объявляет — TArray<PCGMetadataEntryKey*, TInlineAllocator<512>> EntryKeys;
106 Вызывает EntryKeys.SetNumUninitialized(Count)
107 Объявляет — TArrayView<PCGMetadataEntryKey*> EntryKeysView(EntryKeys);
109 Если (!bWasPrepared || Attribute->DoesCompressData())
111   Если (!Prepare(Keys, Count, /*bCanReuseEntryKeys=*/EnumHasAnyFlags(Flags, EPCGAttributeAccessorFlags::AllowReuseMetadataEntryKey), Index, /*bPreallocateValues=*/false, &EntryKeysView))
113     Возвращает false
116   Объявляет — TArray<PCGMetadataValueKey> ValueKeys = Attribute->DoesCompressData() ? Attribute->AddCompressedValues(InValues, Count) : Attribute->AddValues_Internal(InValues, Count);
117   Вызывает Attribute->SetValuesFromValueKeys(EntryKeys, ValueKeys)
119 Иначе
121   Вызывает check(StartIndex != INDEX_NONE)
122   Вызывает Attribute->AddValues_Internal(InValues, Count, /*bExistingIndex=*/StartIndex + Index, /*bLockless=*/true)
125 Возвращает true
```

<a id="sym-578936"></a>

## FPCGAttributeGenericAccessor::IsAttribute

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 128 · function

```
bool FPCGAttributeGenericAccessor::IsAttribute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-578937"></a>

## FPCGAttributeGenericAccessor::Prepare

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 130 · function

```
bool FPCGAttributeGenericAccessor::Prepare(IPCGAttributeAccessorKeys & Keys,int32 Count,const bool bCanReuseEntryKeys,int32 Index,bool bPreallocateValues,TArrayView<PCGMetadataEntryKey * > * OutEntryKeys=nullptr)
```

AST · строки 130–195

```
132 Если (!MetadataDomain || IsReadOnly())
134   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("ReadOnlyInvalidPrepare", "Try to prepare an attribute accessor with a read only accessor. This is invalid."))
135   Возвращает false
138 Объявляет — const bool bSupportsMultiEntries = MetadataDomain->SupportsMultiEntries();
139 Если (!bSupportsMultiEntries && Count > 1)
141   Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("InvalidDomain", "Try to prepare multiple values to set in an attribute from a domain that doesn't support multi entries ({0})"), FText::FromString(MetadataDomain->GetDomainID().DebugName.ToString())))
142   Возвращает false
145 Вызывает check(!OutEntryKeys || OutEntryKeys->Num() == Count)
147 Объявляет — TArray<PCGMetadataEntryKey*, TInlineAllocator<512>> EntryKeys;
148 Объявляет — TArrayView<PCGMetadataEntryKey*> EntryKeysView;
149 Если (!OutEntryKeys)
151   Вызывает EntryKeys.SetNumUninitialized(Count)
152   Записывает в EntryKeysView значение TArrayView<PCGMetadataEntryKey*>(EntryKeys)
154 Иначе
156   Записывает в EntryKeysView значение *OutEntryKeys
159 Если (!Keys.GetKeys<PCGMetadataEntryKey>(Index, EntryKeysView))
161   Возвращает false
164 Объявляет — TArray<PCGMetadataEntryKey*, TInlineAllocator<512>> EntriesToSet;
165 Вызывает EntriesToSet.Reserve(Count)
168 Цикл — for (int EntryIndex = 0; EntryIndex < EntryKeysView.Num(); ++EntryIndex)
170   Объявляет — PCGMetadataEntryKey& EntryKey = *EntryKeysView[EntryIndex];
171   Если (EntryKey == PCGInvalidEntryKey || (EntryKey < MetadataDomain->GetItemKeyCountForParent() && !bCanReuseEntryKeys))
173     Вызывает EntriesToSet.Add(&EntryKey)
177 Если (!EntriesToSet.IsEmpty())
179   Если (bSupportsMultiEntries || (MetadataDomain->GetItemCountForChild() == 0 && ensure(EntriesToSet.Num() == 1)))
181     Вызывает MetadataDomain->AddEntriesInPlace(EntriesToSet)
183   Иначе
183     Если (!bSupportsMultiEntries && ensure(EntriesToSet.Num() == 1))
185       Записывает в *(EntriesToSet[0]) значение PCGFirstEntryKey
189 Если (bPreallocateValues && ensure(!bWasPrepared))
191   Записывает в StartIndex значение Attribute->PreallocateValues(EntryKeysView, /*bLockless=*/false)
194 Возвращает true
```

<a id="sym-578938"></a>

## FPCGAttributeGenericAccessor::Prepare

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessor.h, строка 197 · function

```
void FPCGAttributeGenericAccessor::Prepare(IPCGAttributeAccessorKeys & Keys,int32 Count,const bool bCanReuseEntryKeys)
```

AST · строки 197–206

```
199 Если (!ensure(!bWasPrepared))
201   Завершает вызов без значения
204 Вызывает Attribute->Prepare(Count)
205 Записывает в bWasPrepared значение Prepare(Keys, Count, bCanReuseEntryKeys, /*Index=*/0, /*bPreallocateValues=*/true, /*OutEntryKeys=*/nullptr)
```

<a id="sym-578939"></a>

## FPCGAttributeSelectorMenuEntry::FPCGAttributeSelectorMenuEntry

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 33 · function

```
FPCGAttributeSelectorMenuEntry::FPCGAttributeSelectorMenuEntry(FText InLabel,FText InTooltip,FPCGAttributePropertySelector InSelector,bool bInReadOnly=false)
```

AST · строки 33–38

```
34 Инициализирует — : Label(std::move(InLabel)) , Tooltip(std::move(InTooltip)) , Selector(std::move(InSelector)) , bReadOnly(bInReadOnly)
38 Пустое тело функции.
```

<a id="sym-578940"></a>

## FPCGAttributeAccessorMethods::FillSelectorMenuEntryFromEnum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 63 · function

```
void FPCGAttributeAccessorMethods::FillSelectorMenuEntryFromEnum(const TArrayView<const FText> InMenuHierarchy={})
```

AST · строки 63–63

```
63 Вызывает FillSelectorMenuEntryFromEnum(StaticEnum<EnumType>(), InMenuHierarchy)
```

<a id="sym-578941"></a>

## FPCGAttributeAccessorMethods::FillSelectorMenuEntryFromEnum

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 65 · prototype

```
void FPCGAttributeAccessorMethods::FillSelectorMenuEntryFromEnum(const UEnum * EnumType,const TArrayView<const FText> InMenuHierarchy={})
```

[Разбор связанной реализации](symbols-0570.md#sym-569457)

<a id="sym-578942"></a>

## FPCGAttributeAccessorFactory::GetMutableInstance

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 77 · prototype

```
FPCGAttributeAccessorFactory & FPCGAttributeAccessorFactory::GetMutableInstance()
```

[Разбор связанной реализации](symbols-0570.md#sym-569459)

<a id="sym-578943"></a>

## FPCGAttributeAccessorFactory::GetInstance

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 78 · prototype

```
const FPCGAttributeAccessorFactory & FPCGAttributeAccessorFactory::GetInstance()
```

[Разбор связанной реализации](symbols-0570.md#sym-569460)

<a id="sym-578944"></a>

## FPCGAttributeAccessorFactory::CreateSimpleAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 81 · prototype

```
TUniquePtr<IPCGAttributeAccessor> FPCGAttributeAccessorFactory::CreateSimpleAccessor(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569461)

Комментарий исходника

```
Create a simple accessor based on the data passed as input. No chain of extraction. Internal function deliberately not exposed. Use PCGAttributeAccessorHelpers::CreateAccessor.
```

<a id="sym-578945"></a>

## FPCGAttributeAccessorFactory::CreateSimpleConstAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 84 · prototype

```
TUniquePtr<const IPCGAttributeAccessor> FPCGAttributeAccessorFactory::CreateSimpleConstAccessor(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569463)

Комментарий исходника

```
Create a simple const accessor based on the data passed as input. No chain of extraction. Internal function deliberately not exposed. Use PCGAttributeAccessorHelpers::CreateConstAccessor.
```

<a id="sym-578946"></a>

## FPCGAttributeAccessorFactory::CreateSimpleKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 87 · prototype

```
TUniquePtr<IPCGAttributeAccessorKeys> FPCGAttributeAccessorFactory::CreateSimpleKeys(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569465)

Комментарий исходника

```
Create a simple key based on the data passed as input. Internal function deliberately not exposed. Use PCGAttributeAccessorHelpers::CreateKeys.
```

<a id="sym-578947"></a>

## FPCGAttributeAccessorFactory::CreateSimpleConstKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 90 · prototype

```
TUniquePtr<const IPCGAttributeAccessorKeys> FPCGAttributeAccessorFactory::CreateSimpleConstKeys(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569467)

Комментарий исходника

```
Create a simple key based on the data passed as input. Internal function deliberately not exposed. Use PCGAttributeAccessorHelpers::CreateConstKeys.
```

<a id="sym-578948"></a>

## FPCGAttributeAccessorFactory::ForEachSelectorMenu

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 94 · prototype

```
void FPCGAttributeAccessorFactory::ForEachSelectorMenu(TFunctionRef<void (const FPCGAttributeSelectorMenu &)> Callback) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569469)

Комментарий исходника

```
Call a Callback on all the FPCGAttributeSelectorMenu currently registered.
```

<a id="sym-578949"></a>

## FPCGAttributeAccessorFactory::RegisterMethods

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 98 · function

```
void FPCGAttributeAccessorFactory::RegisterMethods(FPCGAttributeAccessorMethods && InAccessorMethods)
```

AST · строки 98–98

```
98 Вызывает RegisterMethods(T::StaticClass(), std::move(InAccessorMethods))
```

<a id="sym-578950"></a>

## FPCGAttributeAccessorFactory::RegisterMethods

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 100 · prototype

```
void FPCGAttributeAccessorFactory::RegisterMethods(TSubclassOf<UPCGData> PCGDataClass,FPCGAttributeAccessorMethods && InAccessorMethods)
```

[Разбор связанной реализации](symbols-0570.md#sym-569470)

<a id="sym-578951"></a>

## FPCGAttributeAccessorFactory::UnregisterMethods

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 103 · function

```
void FPCGAttributeAccessorFactory::UnregisterMethods()
```

AST · строки 103–103

```
103 Вызывает UnregisterMethods(T::StaticClass())
```

<a id="sym-578952"></a>

## FPCGAttributeAccessorFactory::UnregisterMethods

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 105 · prototype

```
void FPCGAttributeAccessorFactory::UnregisterMethods(TSubclassOf<UPCGData> PCGDataClass)
```

[Разбор связанной реализации](symbols-0570.md#sym-569471)

<a id="sym-578953"></a>

## FPCGAttributeAccessorFactory::RegisterDefaultMethods

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 109 · prototype

```
void FPCGAttributeAccessorFactory::RegisterDefaultMethods()
```

[Разбор связанной реализации](symbols-0570.md#sym-569472)

Комментарий исходника

```
To be called by the FPCGModule on register. Will register the default UPCGData accessor (Metadata), keys and the spatial const keys (special case).
```

<a id="sym-578954"></a>

## FPCGAttributeAccessorFactory::UnregisterDefaultMethods

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 110 · prototype

```
void FPCGAttributeAccessorFactory::UnregisterDefaultMethods()
```

[Разбор связанной реализации](symbols-0570.md#sym-569473)

<a id="sym-578955"></a>

## FPCGAttributeAccessorFactory::CallOnMethod

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorFactory.h, строка 113 · prototype

```
decltype(auto) FPCGAttributeAccessorFactory::CallOnMethod(PCGData * InData,Func Callback) const
```

[Разбор связанной реализации](symbols-0570.md#sym-569456)

<a id="sym-578956"></a>

## PCGAttributeAccessorHelpers::IsPropertyAccessorSupported

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 30 · prototype

```
bool PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(const FProperty * InProperty,bool bUseGenericAccessor=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569485)

Комментарий исходника

```
Returns true if the property is supported by PCG types and has a conversion to a Metadata type. For deprecation, the default behavior will be to return the old accessors. For the new ones, set bUseGenericAccessor to true.
```

<a id="sym-578957"></a>

## PCGAttributeAccessorHelpers::IsPropertyAccessorSupported

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 33 · prototype

```
bool PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(const FName InPropertyName,const UStruct * InStruct,bool bUseGenericAccessor=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569487)

Комментарий исходника

```
Returns true if the property is supported by PCG types and has a conversion to a Metadata type.  For deprecation, the default behavior will be to return the old accessors. For the new ones, set bUseGenericAccessor to true.
```

<a id="sym-578958"></a>

## PCGAttributeAccessorHelpers::IsPropertyAccessorChainSupported

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 36 · prototype

```
bool PCGAttributeAccessorHelpers::IsPropertyAccessorChainSupported(const TArray<FName> & InPropertyNames,const UStruct * InStruct,bool bUseGenericAccessor=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569489)

Комментарий исходника

```
Returns true if the property chain exists,  and the last property is supported by PCG types and has a conversion to a Metadata type.  For deprecation, the default behavior will be to return the old accessors. For the new ones, set bUseGenericAccessor to true.
```

<a id="sym-578959"></a>

## PCGAttributeAccessorHelpers::GetMetadataTypeForProperty

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 39 · prototype

```
EPCGMetadataTypes PCGAttributeAccessorHelpers::GetMetadataTypeForProperty(const FProperty * InProperty,bool bUseGenericAccessor=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569490)

Комментарий исходника

```
Returns the metadata type associated with this property. For deprecation, the default behavior will be to return the old accessors. For the new ones, set bUseGenericAccessor to true.
```

<a id="sym-578960"></a>

## PCGAttributeAccessorHelpers::CreatePropertyAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 42 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyAccessor(const FProperty * InProperty,bool bUseGenericAccessor=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569478)

Комментарий исходника

```
Create an accessor for the given property. Property needs to be supported by PCG (cf. IsPropertyAccessorSupported). For deprecation, the default behavior will be to return the old accessors. For the new ones, set bUseGenericAccessor to true.
```

<a id="sym-578961"></a>

## PCGAttributeAccessorHelpers::CreatePropertyAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 45 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyAccessor(const FName InPropertyName,const UStruct * InStruct,bool bUseGenericAccessor=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569480)

Комментарий исходника

```
Look for a property in the provided class/struct and create an accessor for it. Property needs to be supported by PCG (cf. IsPropertyAccessorSupported). For deprecation, the default behavior will be to return the old accessors. For the new ones, set bUseGenericAccessor to true.
```

<a id="sym-578962"></a>

## PCGAttributeAccessorHelpers::CreatePropertyChainAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 51 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(TArray<const FProperty * > && InProperties,bool bUseGenericAccessor=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569482)

Комментарий исходника

```
Create a chain accessor for the given properties. Last property needs to be supported by PCG (cf. IsPropertyAccessorSupported). For deprecation, the default behavior will be to return the old accessors. For the new ones, set bUseGenericAccessor to true.
USE WITH CAUTION: There is no validation that the properties are related and may corrupt memory if used incorrectly.
```

<a id="sym-578963"></a>

## PCGAttributeAccessorHelpers::CreatePropertyChainAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 54 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(const TArray<FName> & InPropertyNames,const UStruct * InStruct,bool bUseGenericAccessor=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569484)

Комментарий исходника

```
Create a chain accessor for the given properties, starting from the provided class/struct. Last property needs to be supported by PCG (cf. IsPropertyAccessorSupported). For deprecation, the default behavior will be to return the old accessors. For the new ones, set bUseGenericAccessor to true.
```

<a id="sym-578964"></a>

## PCGAttributeAccessorHelpers::CreateExtraAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 57 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateExtraAccessor(EPCGExtraProperties InExtraProperties)
```

[Разбор связанной реализации](symbols-0570.md#sym-569492)

Комментарий исходника

```
Create a special accessor for all the supported extra properties (cf. EPCGExtraProperties).
```

<a id="sym-578965"></a>

## PCGAttributeAccessorHelpers::CreateChainAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 60 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateChainAccessor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0570.md#sym-569474)

Комментарий исходника

```
Create a chain accessor to extract the "Name" out of the Accessor. Example: InAccessor is of type Vector, and name is `X`, it will create an accessor to access the X component on vectors.
```

<a id="sym-578966"></a>

## PCGAttributeAccessorHelpers::CreateChainAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 63 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateChainAccessor(TUniquePtr<IPCGAttributeAccessor> InAccessor,const FPCGAttributePropertySelector & InSelector,bool & bOutSuccess,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569476)

Комментарий исходника

```
Create a chain accessor using the extra names from the selector. Example: InAccessor is of type Vector, and extra names are [`X`], it will create an accessor to access the X component on vectors.
```

<a id="sym-578967"></a>

## PCGAttributeAccessorHelpers::GetPropertyChain

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 66 · prototype

```
bool PCGAttributeAccessorHelpers::GetPropertyChain(const TArray<FName> & InPropertyNames,const UStruct * InStruct,TArray<const FProperty * > & OutProperties)
```

[Разбор связанной реализации](symbols-0570.md#sym-569477)

Комментарий исходника

```
From a list of property names, starting from provided class/struct, return the property chain.
```

<a id="sym-578968"></a>

## PCGAttributeAccessorHelpers::CreateConstAccessorForOverrideParamWithResult

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 85 · prototype

```
TUniquePtr<const IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateConstAccessorForOverrideParamWithResult(const FPCGDataCollection & InInputData,const FPCGSettingsOverridableParam & InParam,AccessorParamResult * OutResult=nullptr)
```

[Разбор связанной реализации](symbols-0570.md#sym-569493)

Комментарий исходника

```
Create a const accessor depending on an overridable param
```

<a id="sym-578969"></a>

## PCGAttributeAccessorHelpers::CreateConstAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 93 · prototype

```
TUniquePtr<const IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateConstAccessor(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569494)

Комментарий исходника

```
Creates a const accessor to the property or attribute pointed at by the InSelector.
Note that InData must not be null if the selector points to an attribute,
but in the case of properties, it either has to be the appropriate type or null.
Make sure to update your selector before-hand if you want to support "@Last"
```

<a id="sym-578970"></a>

## PCGAttributeAccessorHelpers::CreateConstAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 98 · prototype

```
TUniquePtr<const IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateConstAccessor(const FPCGMetadataAttributeBase * InAttribute,const UPCGMetadata * InMetadata,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569495)

Комментарий исходника

```
Creates a const accessor to an attribute without requiring a selector.
```

<a id="sym-578971"></a>

## PCGAttributeAccessorHelpers::CreateConstAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 99 · prototype

```
TUniquePtr<const IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateConstAccessor(const FPCGMetadataAttributeBase * InAttribute,const FPCGMetadataDomain * InMetadata,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569496)

<a id="sym-578972"></a>

## PCGAttributeAccessorHelpers::CreateAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 107 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessor(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569497)

Комментарий исходника

```
Creates an accessor to the property or attribute pointed at by the InSelector.
Note that InData must not be null if the selector points to an attribute,
but in the case of properties, it either has to be the appropriate type or null.
Make sure to update your selector before-hand if you want to support "@Source". Otherwise the creation will fail.
```

<a id="sym-578973"></a>

## PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 131 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(const FPCGCreateAccessorWithAttributeCreationParams & InParams)
```

[Разбор связанной реализации](symbols-0570.md#sym-569501)

<a id="sym-578974"></a>

## PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 134 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const IPCGAttributeAccessor * InMatchingAccessor,EPCGAttributeAccessorFlags InTypeMatching=EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569500)

<a id="sym-578975"></a>

## PCGAttributeAccessorHelpers::CreateAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 139 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessor(FPCGMetadataAttributeBase * InAttribute,UPCGMetadata * InMetadata,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569498)

Комментарий исходника

```
Creates an accessor to an attribute without requiring a selector.
```

<a id="sym-578976"></a>

## PCGAttributeAccessorHelpers::CreateAccessor

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 140 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessor(FPCGMetadataAttributeBase * InAttribute,FPCGMetadataDomain * InMetadata,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0570.md#sym-569499)

<a id="sym-578977"></a>

## PCGAttributeAccessorHelpers::CreateConstKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 142 · prototype

```
TUniquePtr<const IPCGAttributeAccessorKeys> PCGAttributeAccessorHelpers::CreateConstKeys(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569502)

<a id="sym-578978"></a>

## PCGAttributeAccessorHelpers::CreateKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 143 · prototype

```
TUniquePtr<IPCGAttributeAccessorKeys> PCGAttributeAccessorHelpers::CreateKeys(UPCGData * InData,const FPCGAttributePropertySelector & InSelector)
```

[Разбор связанной реализации](symbols-0570.md#sym-569503)

<a id="sym-578979"></a>

## PCGAttributeAccessorHelpers::CreateConstKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 145 · prototype

```
TUniquePtr<const IPCGAttributeAccessorKeys> PCGAttributeAccessorHelpers::CreateConstKeys(const FPCGMetadataAttributeBase * InAttribute)
```

[Разбор связанной реализации](symbols-0570.md#sym-569504)

<a id="sym-578980"></a>

## PCGAttributeAccessorHelpers::CreateKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 146 · prototype

```
TUniquePtr<IPCGAttributeAccessorKeys> PCGAttributeAccessorHelpers::CreateKeys(FPCGMetadataAttributeBase * InAttribute)
```

[Разбор связанной реализации](symbols-0570.md#sym-569505)

<a id="sym-578981"></a>

## PCGAttributeAccessorHelpers::ExtractAllValues

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 158 · function

```
bool PCGAttributeAccessorHelpers::ExtractAllValues(const IPCGAttributeAccessor * InAccessor,const IPCGAttributeAccessorKeys * InKeys,TArray<T,AllocatorType> & OutArray,EPCGAttributeAccessorFlags GetFlags=EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
```

AST · строки 158–180

```
160 Если (!InAccessor || !InKeys)
162   Возвращает false
165 Если (InKeys->GetNum() < 1)
167   Возвращает true
170 Если (std::is_trivially_copyable_v<T>)
172   Вызывает OutArray.SetNumUninitialized(InKeys->GetNum())
174 Иначе
176   Вызывает OutArray.SetNum(InKeys->GetNum())
179 Возвращает InAccessor->GetRange<T>(OutArray, 0, *InKeys, GetFlags)
```

<a id="sym-578982"></a>

## PCGAttributeAccessorHelpers::ExtractAllValues

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 193 · function

```
bool PCGAttributeAccessorHelpers::ExtractAllValues(const UPCGData * InData,const FPCGAttributePropertyInputSelector & InSelector,TArray<T,AllocatorType> & OutArray,FPCGContext * Context=nullptr,EPCGAttributeAccessorFlags GetFlags=EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible,bool bQuiet=false)
```

AST · строки 193–224

```
197 Объявляет — const FPCGAttributePropertyInputSelector Selector = InSelector.CopyAndFixLast(InData);
199 Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = CreateConstAccessor(InData, Selector, bQuiet);
200 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys = CreateConstKeys(InData, Selector);
201 Если (!Accessor.IsValid())
203   Если (!bQuiet)
205     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, Context)
207   Возвращает false
210 Если (!Keys.IsValid())
212   Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, Context)
213   Возвращает false
216 Объявляет — const bool bResult = ExtractAllValues<T, AllocatorType>(Accessor.Get(), Keys.Get(), OutArray, GetFlags);
218 Если (!bResult && !bQuiet)
220   Вызывает PCGLog::Metadata::LogFailToGetAttributeError(Selector, Context)
223 Возвращает bResult
```

<a id="sym-578983"></a>

## PCGAttributeAccessorHelpers::ExtractParamValue

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 227 · function

```
bool PCGAttributeAccessorHelpers::ExtractParamValue(const UPCGData * InData,const FPCGAttributePropertyInputSelector & InSelector,T & OutValue,FPCGContext * Context=nullptr,EPCGAttributeAccessorFlags GetFlags=EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible,bool bQuiet=false)
```

AST · строки 227–250

```
229 Объявляет — const FPCGAttributePropertyInputSelector Selector = InSelector.CopyAndFixLast(InData);
231 Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = CreateConstAccessor(InData, Selector, bQuiet);
232 Если (!Accessor.IsValid())
234   Если (!bQuiet)
236     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, Context)
238   Возвращает false
241 Объявляет — FPCGAttributeAccessorKeysEntries FirstEntry(PCGFirstEntryKey);
242 Объявляет — bool bResult = Accessor->Get<T>(OutValue, FirstEntry, GetFlags);
244 Если (!bResult && !bQuiet)
246   Вызывает PCGLog::Metadata::LogFailToGetAttributeError(Selector, Context)
249 Возвращает bResult
```

<a id="sym-578984"></a>

## PCGAttributeAccessorHelpers::WriteAllValues

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 264 · function

```
bool PCGAttributeAccessorHelpers::WriteAllValues(UPCGData * OutputData,const FPCGAttributePropertyOutputSelector & OutputSelector,TArrayView<const T> InValues,const FPCGAttributePropertyInputSelector * SourceSelector=nullptr,FPCGContext * Context=nullptr,EPCGAttributeAccessorFlags SetFlags=EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
```

AST · строки 264–290

```
268 Объявляет — const FPCGAttributePropertyOutputSelector Selector = OutputSelector.CopyAndFixSource(SourceSelector, OutputData);
270 Объявляет — TUniquePtr<IPCGAttributeAccessor> Accessor = CreateAccessor(OutputData, Selector);
271 Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> Keys = CreateKeys(OutputData, Selector);
272 Если (!Accessor.IsValid() || !Keys.IsValid())
274   Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, Context)
275   Возвращает false
278 Если (!ensureMsgf(Keys->GetNum() == InValues.Num(), TEXT("Number of values passed (%d) mismatches with the number of keys (%d)"), Keys->GetNum(), InValues.Num()))
280   Возвращает false
283 Если (!Accessor->SetRange<T>(InValues, 0, *Keys, SetFlags))
285   Вызывает PCGLog::Metadata::LogFailToSetAttributeError<T>(Selector, Accessor.Get(), Context)
286   Возвращает false
289 Возвращает true
```

<a id="sym-578985"></a>

## PCGAttributeAccessorHelpers::Private::__anond670b0c50102

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 295 · function

```
int32 PCGAttributeAccessorHelpers::Private::__anond670b0c50102(int32 Index)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает Index
```

<a id="sym-578986"></a>

## PCGAttributeAccessorHelpers::Private::DefaultStableCompareLess

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 299 · function

```
bool PCGAttributeAccessorHelpers::Private::DefaultStableCompareLess(const T & A,const T & B,int32 IndexA,int32 IndexB,bool bAscending)
```

AST · строки 299–307

```
301 Если (PCG::Private::MetadataTraits<T>::Equal(A, B))
303   Возвращает (bAscending == (IndexA < IndexB))
306 Возвращает PCG::Private::MetadataTraits<T>::Less(A, B)
```

<a id="sym-578987"></a>

## PCGAttributeAccessorHelpers::Private::__anond670b0c50202

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 310 · function

```
bool PCGAttributeAccessorHelpers::Private::__anond670b0c50202(const auto& A, const auto& B, int32 IndexA, int32 IndexB, bool bAscending)
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — []
310 Возвращает DefaultStableCompareLess(A, B, IndexA, IndexB, bAscending)
```

<a id="sym-578988"></a>

## PCGAttributeAccessorHelpers::SortKeyIndicesByAttribute

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 322 · function

```
TArray<int32> PCGAttributeAccessorHelpers::SortKeyIndicesByAttribute(const IPCGAttributeAccessor & InAccessor,const IPCGAttributeAccessorKeys & InKeys,int32 KeyCount,bool bAscending,GetIndexFunc CustomGetIndex=Private::DefaultIndexGetter,CompareLessFunc CompareLess=Private::DefaultStableCompareLessLambda)
```

AST с фрагментами · строки 322–397

```
324 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGAttributeAccessorHelpers::SortKeyIndicesByAttribute)
325 Вызывает check(KeyCount <= InKeys.GetNum())
327 Если (KeyCount == 0)
329   Возвращает {}
333 Объявляет — TArray<int32> ElementsIndexes;
335 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGAttributeAccessorHelpers::SortByAttribute::PrepareIndexes)
336 Вызывает ElementsIndexes.Reserve(KeyCount)
337 Цикл — for (int i = 0; i < KeyCount; ++i)
339   Вызывает ElementsIndexes.Add(i)
343 Объявляет — auto SortIndexes = [&InAccessor, &InKeys, bAscending, &CustomGetIndex, &CompareLess, &ElementsIndexes](auto Dummy) { using ValueType = decltype(Dummy); if constexpr (PCG::Private::MetadataTraits<ValueType>::CanCompare) { TArray<ValueType> CachedValues; { TRACE_CPUPROFILER_EVENT_SCOPE(PCGAttributeAccessorHelpers::SortByAttribute::AllocateCachedValues); if constexpr (std::is_trivially_copyable_v<ValueType>) { CachedValues.SetNumUninitialized(InKeys.GetNum()); } else { CachedValues.SetNum(InKeys.GetNum()); } } { TRACE_CPUPROFILER_EVENT_SCOPE(PCGAttributeAccessorHelpers::SortByAttribute::GatherCachedValues); InAccessor.GetRange(TArrayView<ValueType>(CachedValues), 0, InKeys); } // Pass bAscending bool to the compare function to be able to negate the condition on equal, for it to be also stable in descending mode. auto CompareAscending = [&CachedValues, &CustomGetIndex, &CompareLess, bAscending](int LHS, int RHS) { const int32 LHSIndex = CustomGetIndex(LHS); const int32 RHSIndex = CustomGetIndex(RHS); return CompareLess(CachedValues[LHSIndex], CachedValues[RHSIndex], LHSIndex, RHSIndex, bAscending); }; auto CompareDescending = [&CompareAscending](int LHS, int RHS) { return !CompareAscending(LHS, RHS); }; { TRACE_CPUPROFILER_EVENT_SCOPE(PCGAttributeAccessorHelpers::SortByAttribute::SortIndexes); if (bAscending) { ElementsIndexes.Sort(CompareAscending); } else { ElementsIndexes.Sort(CompareDescending); } } } };
394 Вызывает PCGMetadataAttribute::CallbackWithRightType(InAccessor.GetUnderlyingType(), SortIndexes)
396 Возвращает ElementsIndexes
```

<a id="sym-578989"></a>

## PCGAttributeAccessorHelpers::SortKeyIndicesByAttribute::__anond670b0c50302

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 344 · function

```
PCGAttributeAccessorHelpers::SortKeyIndicesByAttribute::__anond670b0c50302(auto Dummy)
```

Лямбда AST · строки 344–391

```
343 Захват лямбды — [&InAccessor, &InKeys, bAscending, &CustomGetIndex, &CompareLess, &ElementsIndexes]
345 Операция — using ValueType = decltype(Dummy);
347 Если (PCG::Private::MetadataTraits<ValueType>::CanCompare)
349   Объявляет — TArray<ValueType> CachedValues;
352   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGAttributeAccessorHelpers::SortByAttribute::AllocateCachedValues)
353   Если (std::is_trivially_copyable_v<ValueType>)
355     Вызывает CachedValues.SetNumUninitialized(InKeys.GetNum())
357   Иначе
359     Вызывает CachedValues.SetNum(InKeys.GetNum())
364   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGAttributeAccessorHelpers::SortByAttribute::GatherCachedValues)
365   Вызывает InAccessor.GetRange(TArrayView<ValueType>(CachedValues), 0, InKeys)
370   Объявляет — auto CompareAscending = [&CachedValues, &CustomGetIndex, &CompareLess, bAscending](int LHS, int RHS) { const int32 LHSIndex = CustomGetIndex(LHS); const int32 RHSIndex = CustomGetIndex(RHS); return CompareLess(CachedValues[LHSIndex], CachedValues[RHSIndex], LHSIndex, RHSIndex, bAscending); };
377   Объявляет — auto CompareDescending = [&CompareAscending](int LHS, int RHS) { return !CompareAscending(LHS, RHS); };
380   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGAttributeAccessorHelpers::SortByAttribute::SortIndexes)
381   Если (bAscending)
383     Вызывает ElementsIndexes.Sort(CompareAscending)
385   Иначе
387     Вызывает ElementsIndexes.Sort(CompareDescending)
```

<a id="sym-578990"></a>

## PCGAttributeAccessorHelpers::SortKeyIndicesByAttribute::__anond670b0c50302::__anond670b0c50402

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 371 · function

```
PCGAttributeAccessorHelpers::SortKeyIndicesByAttribute::__anond670b0c50302::__anond670b0c50402(int LHS, int RHS)
```

Лямбда AST · строки 371–375

```
370 Захват лямбды — [&CachedValues, &CustomGetIndex, &CompareLess, bAscending]
372 Объявляет — const int32 LHSIndex = CustomGetIndex(LHS);
373 Объявляет — const int32 RHSIndex = CustomGetIndex(RHS);
374 Возвращает CompareLess(CachedValues[LHSIndex], CachedValues[RHSIndex], LHSIndex, RHSIndex, bAscending)
```

<a id="sym-578991"></a>

## PCGAttributeAccessorHelpers::SortKeyIndicesByAttribute::__anond670b0c50302::__anond670b0c50502

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 377 · function

```
PCGAttributeAccessorHelpers::SortKeyIndicesByAttribute::__anond670b0c50302::__anond670b0c50502(int LHS, int RHS)
```

Лямбда AST · строки 377–377

```
377 Захват лямбды — [&CompareAscending]
377 Возвращает !CompareAscending(LHS, RHS)
```

<a id="sym-578992"></a>

## PCGAttributeAccessorHelpers::SortByAttribute

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 408 · function

```
void PCGAttributeAccessorHelpers::SortByAttribute(const IPCGAttributeAccessor & InAccessor,const IPCGAttributeAccessorKeys & InKeys,TArray<T> & InArray,bool bAscending,GetIndexFunc CustomGetIndex=Private::DefaultIndexGetter,CompareLessFunc CompareLess=Private::DefaultStableCompareLessLambda)
```

AST · строки 408–425

```
410 Объявляет — TArray<int32> SortedKeyIndices = SortKeyIndicesByAttribute(InAccessor, InKeys, InArray.Num(), bAscending, CustomGetIndex, CompareLess);
413 Объявляет — TArray<T> SortedArray;
415 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGAttributeAccessorHelpers::SortByAttribute::WriteBackInSortedArray)
416 Вызывает SortedArray.Reserve(InArray.Num())
418 Цикл — for (int i = 0; i < InArray.Num(); ++i)
420   Вызывает SortedArray.Add(MoveTemp(InArray[SortedKeyIndices[i]]))
424 Записывает в InArray значение MoveTemp(SortedArray)
```

<a id="sym-578993"></a>

## PCGAttributeAccessorHelpers::GetOverrideParamValue

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorHelpers.h, строка 428 · function

```
bool PCGAttributeAccessorHelpers::GetOverrideParamValue(const IPCGAttributeAccessor & InAccessor,T & OutValue)
```

AST · строки 428–433

```
431 Объявляет — FPCGAttributeAccessorKeysEntries FirstEntry(PCGFirstEntryKey);
432 Возвращает InAccessor.Get<T>(OutValue, FirstEntry, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
```

<a id="sym-578994"></a>

## PCGAttributeAccessorKeys::GetKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 23 · function

```
bool PCGAttributeAccessorKeys::GetKeys(Container & InContainer,int32 InStart,TArrayView<T * > OutItems,Func && Transform)
```

AST · строки 23–46

```
25 Если (InContainer.Num() == 0)
27   Возвращает false
30 Объявляет — int32 Current = InStart;
31 Если (Current >= InContainer.Num())
33   Обновляет Current операцией %= с InContainer.Num()
36 Цикл — for (int32 i = 0; i < OutItems.Num(); ++i)
38   Записывает в OutItems[i] значение Transform(InContainer[Current++])
39   Если (Current >= InContainer.Num())
41     Записывает в Current значение 0
45 Возвращает true
```

<a id="sym-578995"></a>

## PCGAttributeAccessorKeys::IsClassSupported

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 56 · function

```
bool PCGAttributeAccessorKeys::IsClassSupported(const UStruct * InClass)
```

AST · строки 56–66

```
58 Если (TModels_V<CStaticClassProvider, ObjectType> || TModels_V<CStaticStructProvider, ObjectType>)
60   Возвращает InClass && InClass->IsChildOf<ObjectType>()
62 Иначе
64   Возвращает false
```

<a id="sym-578996"></a>

## IPCGAttributeAccessorKeys::IPCGAttributeAccessorKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 77 · function

```
IPCGAttributeAccessorKeys::IPCGAttributeAccessorKeys(bool bInReadOnly)
```

AST · строки 77–79

```
78 Инициализирует — : bIsReadOnly(bInReadOnly)
79 Пустое тело функции.
```

<a id="sym-578997"></a>

## IPCGAttributeAccessorKeys::~IPCGAttributeAccessorKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 81 · prototype

```
IPCGAttributeAccessorKeys::~IPCGAttributeAccessorKeys()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-578998"></a>

## IPCGAttributeAccessorKeys::GetKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 92 · prototype

```
bool IPCGAttributeAccessorKeys::GetKeys(int32 InStart,TArrayView<ObjectType * > OutKeys)
```

[Разбор связанной реализации](symbols-0580.md#sym-579086)

Комментарий исходника

```
Retrieve in the given view pointers of the wanted type
Need to be a supported type, such as FPCGPoint, PCGMetadataEntryKey or void.
It will wrap around if the index/range goes outside the number of keys.
@param InStart - Index to start looking in the keys.
@param OutKeys - View on the out keys. Its size will indicate the number of elements to get.
@return true if it succeeded, false otherwise. (like num == 0,unsupported type or read only)
```

<a id="sym-578999"></a>

## IPCGAttributeAccessorKeys::GetKeys

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 96 · prototype

```
bool IPCGAttributeAccessorKeys::GetKeys(int32 InStart,TArrayView<const ObjectType * > OutKeys) const
```

[Разбор связанной реализации](symbols-0580.md#sym-579087)

Комментарий исходника

```
Same function but const.
```

<a id="sym-579000"></a>

## IPCGAttributeAccessorKeys::GetKeyIndices

Plugins/PCG/Source/PCG/Public/Metadata/Accessors/PCGAttributeAccessorKeys.h, строка 107 · function

```
bool IPCGAttributeAccessorKeys::GetKeyIndices(int32 InStart,int32 InCount,TArray<int32> & OutKeyIndices,bool & bOutContiguous) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–107

```
107 Возвращает false
```

