# Записи 302001–303000

[По модулям](README.md) · [Предыдущий том](symbols-0302.md) · [Следующий том](symbols-0304.md)

<a id="sym-302001"></a>

## UNaniteAssemblySkeletalMeshBuilder::CreateBindingBySocketName

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 92 · prototype

```
bool UNaniteAssemblySkeletalMeshBuilder::CreateBindingBySocketName(FNaniteAssemblySkeletalMeshPartBinding & OutBinding,FName SocketName,const FTransform & Transform=FTransform (),ENaniteAssemblyNodeTransformSpace TransformSpace=ENaniteAssemblyNodeTransformSpace::BoneRelative)
```

[Разбор связанной реализации](symbols-0302.md#sym-301962)

Комментарий исходника

```
Attempts to create a new skeletal mesh part binding from a socket's name.
WARNING: Don't add additional bone influences to the binding when creating from a socket, or the attachment won't look right.
```

<a id="sym-302002"></a>

## UNaniteAssemblySkeletalMeshBuilder::AddBoneInfluenceByName

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 100 · prototype

```
bool UNaniteAssemblySkeletalMeshBuilder::AddBoneInfluenceByName(FNaniteAssemblySkeletalMeshPartBinding & Binding,FName BoneName,float Weight=1.0f)
```

[Разбор связанной реализации](symbols-0302.md#sym-301963)

Комментарий исходника

```
Attempts to add a bone influence to a skeletal mesh binding based on the bone's name.
```

<a id="sym-302003"></a>

## UNaniteAssemblySkeletalMeshBuilder::ValidateBindings

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 107 · prototype

```
bool UNaniteAssemblySkeletalMeshBuilder::ValidateBindings(TArrayView<const FNaniteAssemblySkeletalMeshPartBinding> Bindings) const
```

[Разбор связанной реализации](symbols-0302.md#sym-301964)

<a id="sym-302004"></a>

## UNaniteAssemblyStaticMeshBuilder::UNaniteAssemblyStaticMeshBuilder

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 18 · prototype

```
UNaniteAssemblyStaticMeshBuilder::UNaniteAssemblyStaticMeshBuilder(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0302.md#sym-301965)

<a id="sym-302005"></a>

## UNaniteAssemblyStaticMeshBuilder::GetTargetMeshObject

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 20 · function

```
UObject * UNaniteAssemblyStaticMeshBuilder::GetTargetMeshObject() const
```

AST · строки 20–20

```
20 Возвращает TargetMesh
```

<a id="sym-302006"></a>

## UNaniteAssemblyStaticMeshBuilder::BeginNewStaticMeshAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 26 · prototype

```
UNaniteAssemblyStaticMeshBuilder * UNaniteAssemblyStaticMeshBuilder::BeginNewStaticMeshAssemblyBuild(const FNaniteAssemblyCreateNewParameters & Parameters)
```

[Разбор связанной реализации](symbols-0302.md#sym-301966)

Комментарий исходника

```
Creates a Nanite Assembly Static Mesh builder to generate a new Static Mesh asset.
```

<a id="sym-302007"></a>

## UNaniteAssemblyStaticMeshBuilder::BeginEditStaticMeshAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 33 · prototype

```
UNaniteAssemblyStaticMeshBuilder * UNaniteAssemblyStaticMeshBuilder::BeginEditStaticMeshAssemblyBuild(UStaticMesh * BaseMesh)
```

[Разбор связанной реализации](symbols-0302.md#sym-301967)

Комментарий исходника

```
Creates a Nanite Assembly Static Mesh builder to add assembly parts to the specified Static Mesh, or overwrite its
assembly parts if it is an existing Nanite Assembly mesh.
```

<a id="sym-302008"></a>

## UNaniteAssemblyStaticMeshBuilder::BeginAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 35 · prototype

```
bool UNaniteAssemblyStaticMeshBuilder::BeginAssemblyBuild(UStaticMesh * InTargetMesh)
```

[Разбор связанной реализации](symbols-0302.md#sym-301968)

<a id="sym-302009"></a>

## UNaniteAssemblyStaticMeshBuilder::FinishAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 39 · prototype

```
bool UNaniteAssemblyStaticMeshBuilder::FinishAssemblyBuild(UStaticMesh * & OutStaticMesh)
```

[Разбор связанной реализации](symbols-0302.md#sym-301969)

Комментарий исходника

```
Finalizes the assembly build and returns the finished assembly mesh.
```

<a id="sym-302010"></a>

## UNaniteAssemblyStaticMeshBuilder::AddAssemblyParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 41 · prototype

```
bool UNaniteAssemblyStaticMeshBuilder::AddAssemblyParts(const UStaticMesh * PartMesh,TArrayView<const FTransform> LocalTransforms,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions=FNaniteAssemblyMaterialMergeOptions ())
```

[Разбор связанной реализации](symbols-0302.md#sym-301970)

<a id="sym-302011"></a>

## UNaniteAssemblyStaticMeshBuilder::AddAssemblyParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 49 · function

```
bool UNaniteAssemblyStaticMeshBuilder::AddAssemblyParts(const UStaticMesh * PartMesh,const TArray<FTransform> & LocalTransforms,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions=FNaniteAssemblyMaterialMergeOptions ())
```

AST · строки 49–56

```
55 Возвращает AddAssemblyParts(PartMesh, TArrayView<const FTransform>(LocalTransforms), MaterialMergeOptions)
```

<a id="sym-302012"></a>

## UNaniteAssemblyStaticMeshBuilder::AddAssemblyPart

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 60 · function

```
bool UNaniteAssemblyStaticMeshBuilder::AddAssemblyPart(const UStaticMesh * PartMesh,const FTransform & LocalTransform,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions=FNaniteAssemblyMaterialMergeOptions ())
```

AST · строки 60–67

```
66 Возвращает AddAssemblyParts(PartMesh, MakeConstArrayView(&LocalTransform, 1), MaterialMergeOptions)
```

<a id="sym-302013"></a>

## UNaniteAssemblyStaticMeshBuilder::AddAssemblyPartsFromComponent

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyStaticMeshBuilder.h, строка 75 · prototype

```
bool UNaniteAssemblyStaticMeshBuilder::AddAssemblyPartsFromComponent(const UStaticMeshComponent * PartComponent,const FTransform & OriginTransform=FTransform (),const USceneComponent * OriginObject=nullptr,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions=FNaniteAssemblyMaterialMergeOptions ())
```

[Разбор связанной реализации](symbols-0302.md#sym-301971)

Комментарий исходника

```
Adds the meshes, materials, and instances of the specified component to the assembly.
If an origin object is specified, all instance transforms of the component will be made relative to that object's
world transform, and OriginTransform will be considered relative to the origin object's world-space transform.
```

<a id="sym-302014"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Internal/NaniteDisplacedMeshLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNaniteDisplacedMesh,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-302015"></a>

## FNaniteDisplacedMeshAsyncBuildWorker::FNaniteDisplacedMeshAsyncBuildWorker

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 62 · function

```
FNaniteDisplacedMeshAsyncBuildWorker::FNaniteDisplacedMeshAsyncBuildWorker(FNaniteBuildAsyncCacheTask * InOwner,const FIoHash & InIoHash)
```

AST · строки 62–68

```
65 Инициализирует — : Owner(InOwner) , IoHash(InIoHash)
67 Пустое тело функции.
```

<a id="sym-302016"></a>

## FNaniteDisplacedMeshAsyncBuildWorker::GetStatId

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 70 · function

```
TStatId FNaniteDisplacedMeshAsyncBuildWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNaniteDisplacedMeshAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNaniteDisplacedMeshAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-302017"></a>

## FNaniteDisplacedMeshAsyncBuildWorker::DoWork

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 75 · prototype

```
void FNaniteDisplacedMeshAsyncBuildWorker::DoWork()
```

[Разбор связанной реализации](symbols-0303.md#sym-302034)

<a id="sym-302018"></a>

## FNaniteDisplacedMeshAsyncBuildTask::FNaniteDisplacedMeshAsyncBuildTask

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 80 · function

```
FNaniteDisplacedMeshAsyncBuildTask::FNaniteDisplacedMeshAsyncBuildTask(FNaniteBuildAsyncCacheTask * InOwner,const FIoHash & InIoHash)
```

AST · строки 80–85

```
83 Инициализирует — : FAsyncTask<FNaniteDisplacedMeshAsyncBuildWorker>(InOwner, InIoHash)
84 Пустое тело функции.
```

<a id="sym-302019"></a>

## FNaniteBuildAsyncCacheTask::FNaniteBuildAsyncCacheTask

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 91 · prototype

```
FNaniteBuildAsyncCacheTask::FNaniteBuildAsyncCacheTask(const FIoHash & InKeyHash,FNaniteData * InData,UNaniteDisplacedMesh & InDisplacedMesh,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0303.md#sym-302032)

<a id="sym-302020"></a>

## FNaniteBuildAsyncCacheTask::Wait

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 98 · function

```
void FNaniteBuildAsyncCacheTask::Wait()
```

AST · строки 98–111

```
100 Если (bIsWaitingOnMeshCompilation)
102   Вызывает WaitForDependenciesAndBeginCache()
105 Если (BuildTask != nullptr)
107   Вызывает BuildTask->EnsureCompletion()
110 Вызывает Owner.Wait()
```

<a id="sym-302021"></a>

## FNaniteBuildAsyncCacheTask::WaitWithTimeout

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 113 · function

```
bool FNaniteBuildAsyncCacheTask::WaitWithTimeout(float TimeLimitSeconds)
```

AST · строки 113–129

```
115 Если (bIsWaitingOnMeshCompilation)
117   Если (!WaitForDependenciesAndBeginCacheWithTimeout(TimeLimitSeconds))
119     Возвращает false
123 Если (BuildTask != nullptr && !BuildTask->WaitCompletionWithTimeout(TimeLimitSeconds))
125   Возвращает false
128 Возвращает Owner.Poll()
```

<a id="sym-302022"></a>

## FNaniteBuildAsyncCacheTask::Poll

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 131 · function

```
bool FNaniteBuildAsyncCacheTask::Poll()
```

AST · строки 131–145

```
133 Если (bIsWaitingOnMeshCompilation)
135   Вызывает BeginCacheIfDependenciesAreFree()
136   Возвращает false
139 Если (BuildTask && !BuildTask->IsDone())
141   Возвращает false
144 Возвращает Owner.Poll()
```

<a id="sym-302023"></a>

## FNaniteBuildAsyncCacheTask::Cancel

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 147 · function

```
void FNaniteBuildAsyncCacheTask::Cancel()
```

AST · строки 147–158

```
150 Записывает в bIsWaitingOnMeshCompilation значение false
152 Если (BuildTask)
154   Вызывает BuildTask->Cancel()
157 Вызывает Owner.Cancel()
```

<a id="sym-302024"></a>

## FNaniteBuildAsyncCacheTask::Reschedule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 160 · prototype

```
void FNaniteBuildAsyncCacheTask::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-0303.md#sym-302045)

<a id="sym-302025"></a>

## FNaniteBuildAsyncCacheTask::ShouldWaitForBaseMeshCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 163 · prototype

```
bool FNaniteBuildAsyncCacheTask::ShouldWaitForBaseMeshCompilation() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302036)

<a id="sym-302026"></a>

## FNaniteBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 165 · prototype

```
void FNaniteBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree()
```

[Разбор связанной реализации](symbols-0303.md#sym-302037)

<a id="sym-302027"></a>

## FNaniteBuildAsyncCacheTask::WaitForDependenciesAndBeginCache

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 166 · prototype

```
void FNaniteBuildAsyncCacheTask::WaitForDependenciesAndBeginCache()
```

[Разбор связанной реализации](symbols-0303.md#sym-302038)

<a id="sym-302028"></a>

## FNaniteBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 167 · prototype

```
bool FNaniteBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-0303.md#sym-302039)

<a id="sym-302029"></a>

## FNaniteBuildAsyncCacheTask::BeginCache

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 169 · prototype

```
void FNaniteBuildAsyncCacheTask::BeginCache(const FIoHash & KeyHash)
```

[Разбор связанной реализации](symbols-0303.md#sym-302040)

<a id="sym-302030"></a>

## FNaniteBuildAsyncCacheTask::EndCache

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 170 · prototype

```
void FNaniteBuildAsyncCacheTask::EndCache(UE::DerivedData::FCacheGetValueResponse && Response)
```

[Разбор связанной реализации](symbols-0303.md#sym-302041)

<a id="sym-302031"></a>

## FNaniteBuildAsyncCacheTask::BuildData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 171 · prototype

```
bool FNaniteBuildAsyncCacheTask::BuildData(const UE::FSharedString & Name,const UE::DerivedData::FCacheKey & Key)
```

[Разбор связанной реализации](symbols-0303.md#sym-302044)

<a id="sym-302032"></a>

## FNaniteBuildAsyncCacheTask::FNaniteBuildAsyncCacheTask

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 189 · function

```
FNaniteBuildAsyncCacheTask::FNaniteBuildAsyncCacheTask(const FIoHash & InKeyHash,FNaniteData * InData,UNaniteDisplacedMesh & InDisplacedMesh,const ITargetPlatform * TargetPlatform)
```

AST · строки 189–215

```
195 Инициализирует — : Data(InData) , WeakDisplacedMesh(&InDisplacedMesh) , Parameters(InDisplacedMesh.Parameters) // Once we pass the BeginCache throttling gate, we want to finish as fast as possible // to avoid holding on to memory for a long time. We use the high priority since it will go fast, // but also it will avoid starving the critical threads in the subsequent task. , Owner(UE::DerivedData::EPriority::High) , bIsWaitingOnMeshCompilation(ShouldWaitForBaseMeshCompilation()) , KeyHash(InKeyHash)
211 Если (!bIsWaitingOnMeshCompilation)
213   Вызывает BeginCache(InKeyHash)
```

<a id="sym-302033"></a>

## GetBaseMeshSourceModel

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 217 · function

```
FStaticMeshSourceModel & GetBaseMeshSourceModel(UStaticMesh & BaseMesh)
```

Границы Ctags · строки 217–221

```
219 Объявляет — const bool bHasHiResSourceModel = BaseMesh.IsHiResMeshDescriptionValid();
220 Возвращает bHasHiResSourceModel ? BaseMesh.GetHiResSourceModel() : BaseMesh.GetSourceModel(0)
```

<a id="sym-302034"></a>

## FNaniteDisplacedMeshAsyncBuildWorker::DoWork

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 223 · function

```
void FNaniteDisplacedMeshAsyncBuildWorker::DoWork()
```

AST · строки 223–236

```
225 Объявляет — using namespace UE::DerivedData;
226 Если (UNaniteDisplacedMesh* DisplacedMesh = Owner->WeakDisplacedMesh.Get())
230   Записывает в Owner->ExecutionResource значение FExecutionResourceContext::Get()
232   Объявляет — static const FCacheBucket Bucket("NaniteDisplacedMesh");
233   Вызывает GetCache().GetValue({ {{DisplacedMesh->GetPathName()}, {Bucket, IoHash}} }, Owner->Owner, [Task = Owner](FCacheGetValueResponse&& Response) { Task->EndCache(MoveTemp(Response)); })
```

<a id="sym-302035"></a>

## FNaniteDisplacedMeshAsyncBuildWorker::DoWork::__anonb1b3bbeb0102

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 234 · function

```
FNaniteDisplacedMeshAsyncBuildWorker::DoWork::__anonb1b3bbeb0102(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [Task = Owner]
234 Вызывает Task->EndCache(MoveTemp(Response))
```

<a id="sym-302036"></a>

## FNaniteBuildAsyncCacheTask::ShouldWaitForBaseMeshCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 238 · function

```
bool FNaniteBuildAsyncCacheTask::ShouldWaitForBaseMeshCompilation() const
```

AST · строки 238–252

```
240 Если (UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get())
243   Если (DisplacedMesh->Parameters.BaseMesh->HasAnyFlags(RF_NeedPostLoad))
245     Возвращает true
248   Возвращает DisplacedMesh->Parameters.BaseMesh->IsCompiling()
251 Возвращает false
```

<a id="sym-302037"></a>

## FNaniteBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 254 · function

```
void FNaniteBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree()
```

AST · строки 254–268

```
256 Если (UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get())
258   Если (!ShouldWaitForBaseMeshCompilation())
260     Записывает в bIsWaitingOnMeshCompilation значение false
261     Вызывает BeginCache(KeyHash)
264 Иначе
266   Записывает в bIsWaitingOnMeshCompilation значение false
```

<a id="sym-302038"></a>

## FNaniteBuildAsyncCacheTask::WaitForDependenciesAndBeginCache

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 270 · function

```
void FNaniteBuildAsyncCacheTask::WaitForDependenciesAndBeginCache()
```

AST · строки 270–288

```
272 Если (UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get())
274   Если (DisplacedMesh->Parameters.BaseMesh->HasAnyFlags(RF_NeedPostLoad))
276     Вызывает DisplacedMesh->Parameters.BaseMesh->ConditionalPostLoad()
279   Вызывает FStaticMeshCompilingManager::Get().FinishCompilation({DisplacedMesh->Parameters.BaseMesh})
281   Записывает в bIsWaitingOnMeshCompilation значение false
282   Вызывает BeginCache(KeyHash)
284 Иначе
286   Записывает в bIsWaitingOnMeshCompilation значение false
```

<a id="sym-302039"></a>

## FNaniteBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 290 · function

```
bool FNaniteBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout(float TimeLimitSeconds)
```

AST · строки 290–304

```
292 Если (UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get())
294   Если (DisplacedMesh->Parameters.BaseMesh->IsCompiling() && !DisplacedMesh->Parameters.BaseMesh->AsyncTask->WaitCompletionWithTimeout(TimeLimitSeconds))
296     Возвращает false
301 Вызывает WaitForDependenciesAndBeginCache()
303 Возвращает true
```

<a id="sym-302040"></a>

## FNaniteBuildAsyncCacheTask::BeginCache

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 306 · function

```
void FNaniteBuildAsyncCacheTask::BeginCache(const FIoHash & InKeyHash)
```

AST · строки 306–338

```
308 Объявляет — using namespace UE::DerivedData;
310 Если (UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get())
313   Объявляет — FQueuedThreadPool* ThreadPool = FNaniteDisplacedMeshCompilingManager::Get().GetThreadPool();
314   Объявляет — EQueuedWorkPriority BasePriority = FNaniteDisplacedMeshCompilingManager::Get().GetBasePriority(DisplacedMesh);
316   Объявляет — int64 RequiredMemory = -1;
318   Если (UE::NaniteDisplacedMesh::Private::CVarNaniteDisplacedMeshEstimate.GetValueOnAnyThread())
320     Объявляет — UStaticMesh* BaseMesh = Parameters.BaseMesh;
322     Если (IsValid(BaseMesh) && BaseMesh->IsMeshDescriptionValid(0))
324       Объявляет — FStaticMeshSourceModel& SourceModel = GetBaseMeshSourceModel(*BaseMesh);
326       Если (SourceModel.StaticMeshDescriptionBulkData != nullptr)
328         Объявляет — FMeshDescriptionBulkData& BulkData = SourceModel.StaticMeshDescriptionBulkData->GetBulkData();
329         Записывает в RequiredMemory значение static_cast<int64>(BulkData.GetBulkDataSize() * 1.5f)
334   Вызывает check(BuildTask == nullptr)
335   Записывает в BuildTask значение MakeUnique<FNaniteDisplacedMeshAsyncBuildTask>(this, InKeyHash)
336   Вызывает BuildTask->StartBackgroundTask(ThreadPool, BasePriority, EQueuedWorkFlags::DoNotRunInsideBusyWait, RequiredMemory, TEXT("NaniteDisplacedMesh"))
```

<a id="sym-302041"></a>

## FNaniteBuildAsyncCacheTask::EndCache

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 340 · function

```
void FNaniteBuildAsyncCacheTask::EndCache(UE::DerivedData::FCacheGetValueResponse && Response)
```

AST с фрагментами · строки 340–398

```
342 Объявляет — using namespace UE::DerivedData;
344 Если (Response.Status == EStatus::Ok)
346   Вызывает Owner.LaunchTask(TEXT("NaniteDisplacedMeshSerialize"), [this, Value = MoveTemp(Response.Value)] { // Release execution resource as soon as the task is done ON_SCOPE_EXIT { ExecutionResource = nullptr; }; if (UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get()) { FSharedBuffer RecordData = Value.GetData().Decompress(); FMemoryReaderView Ar(RecordData, /*bIsPersistent*/ true); Data->ResourcesPtr->Serialize(Ar, DisplacedMesh, /*bCooked*/ false); FStaticMeshSectionArray SMSections; Ar << SMSections; Data->MeshSections = Nanite::BuildMeshSections(SMSections); // The initialization of the resources is done by FNaniteDisplacedMeshCompilingManager to avoid race conditions } })
365 Иначе
365   Если (Response.Status == EStatus::Error)
367     Вызывает Owner.LaunchTask(TEXT("NaniteDisplacedMeshBuild"), [this, Name = Response.Name, Key = Response.Key] { // Release execution resource as soon as the task is done ON_SCOPE_EXIT { ExecutionResource = nullptr; }; if (!BuildData(Name, Key)) { return; } if (UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get()) { InitNaniteResources(Data->ResourcesPtr); TArray64<uint8> RecordData; FMemoryWriter64 Ar(RecordData, /*bIsPersistent*/ true); Data->ResourcesPtr->Serialize(Ar, DisplacedMesh, /*bCooked*/ false); FStaticMeshSectionArray SMSections = Nanite::BuildStaticMeshSections(Data->MeshSections); Ar << SMSections; GetCache().PutValue({ {Name, Key, FValue::Compress(MakeSharedBufferFromArray(MoveTemp(RecordData)))} }, Owner); // The initialization of the resources is done by FNaniteDisplacedMeshCompilingManager to avoid race conditions } })
393   Иначе
396     Записывает в ExecutionResource значение nullptr
```

<a id="sym-302042"></a>

## FNaniteBuildAsyncCacheTask::EndCache::__anonb1b3bbeb0202

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 347 · function

```
FNaniteBuildAsyncCacheTask::EndCache::__anonb1b3bbeb0202
```

Лямбда AST с фрагментами · строки 347–363

```
346 Захват лямбды — [this, Value = MoveTemp(Response.Value)]
349 Операция — ON_SCOPE_EXIT { ExecutionResource = nullptr; }
351 Если (UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get())
353   Объявляет — FSharedBuffer RecordData = Value.GetData().Decompress();
354   Объявляет — FMemoryReaderView Ar(RecordData, /*bIsPersistent*/ true);
355   Вызывает Data->ResourcesPtr->Serialize(Ar, DisplacedMesh, /*bCooked*/ false)
357   Объявляет — FStaticMeshSectionArray SMSections;
358   Операция — Ar << SMSections
359   Записывает в Data->MeshSections значение Nanite::BuildMeshSections(SMSections)
```

<a id="sym-302043"></a>

## FNaniteBuildAsyncCacheTask::EndCache::__anonb1b3bbeb0302

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 368 · function

```
FNaniteBuildAsyncCacheTask::EndCache::__anonb1b3bbeb0302
```

Лямбда AST с фрагментами · строки 368–391

```
367 Захват лямбды — [this, Name = Response.Name, Key = Response.Key]
370 Операция — ON_SCOPE_EXIT { ExecutionResource = nullptr; }
372 Если (!BuildData(Name, Key))
374   Завершает вызов без значения
376 Если (UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get())
378   Вызывает InitNaniteResources(Data->ResourcesPtr)
380   Объявляет — TArray64<uint8> RecordData;
381   Объявляет — FMemoryWriter64 Ar(RecordData, /*bIsPersistent*/ true);
382   Вызывает Data->ResourcesPtr->Serialize(Ar, DisplacedMesh, /*bCooked*/ false)
384   Объявляет — FStaticMeshSectionArray SMSections = Nanite::BuildStaticMeshSections(Data->MeshSections);
385   Операция — Ar << SMSections
387   Вызывает GetCache().PutValue({ {Name, Key, FValue::Compress(MakeSharedBufferFromArray(MoveTemp(RecordData)))} }, Owner)
```

<a id="sym-302044"></a>

## FNaniteBuildAsyncCacheTask::BuildData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 400 · function

```
bool FNaniteBuildAsyncCacheTask::BuildData(const UE::FSharedString & Name,const UE::DerivedData::FCacheKey & Key)
```

AST · строки 400–579

```
402 Объявляет — using namespace UE::DerivedData;
404 Объявляет — UNaniteDisplacedMesh* DisplacedMesh = WeakDisplacedMesh.Get();
405 Если (!DisplacedMesh)
407   Возвращает false
410 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNaniteBuildAsyncCacheTask::BuildData)
412 Объявляет — Nanite::IBuilderModule& NaniteBuilderModule = Nanite::IBuilderModule::Get();
414 Вызывает ClearNaniteResources(Data->ResourcesPtr)
415 Вызывает Data->MeshSections.Empty()
417 Объявляет — UStaticMesh* BaseMesh = Parameters.BaseMesh;
419 Если (!IsValid(BaseMesh))
421   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Error, "Cannot find a valid base mesh to build the displaced mesh asset.")
422   Возвращает false
425 Если (!BaseMesh->IsMeshDescriptionValid(0))
427   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Error, "Cannot find a valid mesh description to build the displaced mesh asset.")
428   Возвращает false
431 Объявляет — FStaticMeshSourceModel& SourceModel = GetBaseMeshSourceModel(*BaseMesh);
433 Объявляет — FMeshDescription MeshDescription;
434 Если (!SourceModel.CloneMeshDescription(MeshDescription))
436   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Error, "Cannot find a valid mesh description to build the displaced mesh asset.")
437   Возвращает false
443 Объявляет — FMeshNaniteSettings NaniteSettings;
444 Записывает в NaniteSettings.bEnabled значение true
445 Записывает в NaniteSettings.bExplicitTangents значение BaseMesh->GetNaniteSettings().bExplicitTangents
446 Записывает в NaniteSettings.TrimRelativeError значение Parameters.RelativeError
448 Объявляет — FMeshBuildSettings& BuildSettings = SourceModel.BuildSettings;
449 Объявляет — FMeshDescriptionHelper MeshDescriptionHelper(&BuildSettings);
450 Вызывает MeshDescriptionHelper.SetupRenderMeshDescription(BaseMesh, MeshDescription, true, NaniteSettings.bExplicitTangents)
452 Объявляет — const FMeshSectionInfoMap BeforeBuildSectionInfoMap = BaseMesh->GetSectionInfoMap();
453 Объявляет — const FMeshSectionInfoMap BeforeBuildOriginalSectionInfoMap = BaseMesh->GetOriginalSectionInfoMap();
455 Объявляет — const int32 NumSourceModels = BaseMesh->GetNumSourceModels();
457 Объявляет — TArray<FMeshDescription> MeshDescriptions;
458 Вызывает MeshDescriptions.SetNum(NumSourceModels)
460 Объявляет — Nanite::IBuilderModule::FInputMeshData InputMeshData;
462 Объявляет — TArray<int32> RemapVerts;
463 Объявляет — TArray<int32> WedgeMap;
465 Объявляет — TArray<TArray<uint32>> PerSectionIndices;
466 Вызывает PerSectionIndices.AddDefaulted(MeshDescription.PolygonGroups().Num())
468 Объявляет — FStaticMeshSectionArray StaticMeshSections;
469 Вызывает StaticMeshSections.Empty(MeshDescription.PolygonGroups().Num())
471 Объявляет — FBoxSphereBounds MeshBounds;
472 Вызывает UE::Private::StaticMeshBuilder::BuildVertexBuffer( BaseMesh, MeshDescription, BuildSettings, WedgeMap, StaticMeshSections, PerSectionIndices, InputMeshData.Vertices, MeshDescriptionHelper.GetOverlappingCorners(), RemapVerts, MeshBounds, NaniteSettings.bExplicitTangents /* bNeedTangents */, false /* bNeedWedgeMap */ )
487 Если (Owner.IsCanceled())
489   Возвращает false
492 Объявляет — const uint32 NumTextureCoord = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate).GetNumChannels();
496 Вызывает MeshDescription.Empty()
498 Объявляет — TArray<uint32> CombinedIndices;
499 Объявляет — bool bNeeds32BitIndices = false;
500 Вызывает UE::Private::StaticMeshBuilder::BuildCombinedSectionIndices( PerSectionIndices, StaticMeshSections, InputMeshData.TriangleIndices, bNeeds32BitIndices )
507 Если (Owner.IsCanceled())
509   Возвращает false
512 Записывает в InputMeshData.Sections значение Nanite::BuildMeshSections(StaticMeshSections)
516 Цикл — for (int32 SectionIndex = 0; SectionIndex < InputMeshData.Sections.Num(); SectionIndex++)
518   Записывает в InputMeshData.Sections[SectionIndex].MaterialIndex значение BaseMesh->GetSectionInfoMap().Get(0, SectionIndex).MaterialIndex
522 Вызывает InputMeshData.MaterialIndices.Reserve( InputMeshData.TriangleIndices.Num() / 3 )
524 Перебор — for (const Nanite::FMeshDataSection& Section : InputMeshData.Sections)
526   Если (Section.NumTriangles > 0)
528     Вызывает Data->MeshSections.Add(Section)
531   Цикл — for (uint32 TriIndex = 0; TriIndex < Section.NumTriangles; ++TriIndex)
533     Вызывает InputMeshData.MaterialIndices.Add(Section.MaterialIndex)
539 Если (!UE::NaniteDisplacedMesh::DisplaceNaniteMesh( Parameters, InputMeshData.Vertices, InputMeshData.TriangleIndices, InputMeshData.MaterialIndices, InputMeshData.VertexBounds) )
547   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Error, "Failed to build perform displacement mapping for Nanite displaced mesh asset.")
548   Возвращает false
551 Если (Owner.IsCanceled())
553   Возвращает false
556 Вызывает InputMeshData.TriangleCounts.Add(InputMeshData.TriangleIndices.Num() / 3)
557 Записывает в InputMeshData.NumTexCoords значение NumTextureCoord
560 Если (!NaniteBuilderModule.Build( *Data->ResourcesPtr.Get(), InputMeshData, nullptr, // OutFallbackMeshData nullptr, // OutRayTracingFallbackMeshData nullptr, // RayTracingFallbackBuildSettings NaniteSettings) )
569   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Error, "Failed to build Nanite for displaced mesh asset.")
570   Возвращает false
573 Если (Owner.IsCanceled())
575   Возвращает false
578 Возвращает true
```

<a id="sym-302045"></a>

## FNaniteBuildAsyncCacheTask::Reschedule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 581 · function

```
void FNaniteBuildAsyncCacheTask::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

AST · строки 581–587

```
583 Если (BuildTask)
585   Вызывает BuildTask->Reschedule(InThreadPool, InPriority)
```

<a id="sym-302046"></a>

## FNaniteDisplacedMeshParams::ClearInvalidAssetsForDisplacement

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 589 · function

```
void FNaniteDisplacedMeshParams::ClearInvalidAssetsForDisplacement()
```

AST · строки 589–603

```
591 Перебор — for (FNaniteDisplacedMeshDisplacementMap& DisplacementMap : DisplacementMaps)
593   Если (!CanUseAssetForDisplacement(DisplacementMap.Texture))
595     Записывает в DisplacementMap.Texture значение nullptr
599 Если (!CanUseAssetForDisplacement(BaseMesh))
601   Записывает в BaseMesh значение nullptr
```

<a id="sym-302047"></a>

## FNaniteDisplacedMeshParams::IsDisplacementRequired

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 605 · function

```
bool FNaniteDisplacedMeshParams::IsDisplacementRequired() const
```

AST · строки 605–620

```
608 Объявляет — bool bApplyDisplacement = false;
609 Перебор — for (const FNaniteDisplacedMeshDisplacementMap& DisplacementMap : DisplacementMaps)
611   Записывает в bApplyDisplacement значение bApplyDisplacement || (DisplacementMap.Magnitude > 0.0f && CanUseAssetForDisplacement(DisplacementMap.Texture))
614 Если (!CanUseAssetForDisplacement(BaseMesh) || !bApplyDisplacement || RelativeError <= 0.0f)
616   Возвращает false
619 Возвращает true
```

<a id="sym-302048"></a>

## FNaniteDisplacedMeshParams::CanUseAssetForDisplacement

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 622 · function

```
bool FNaniteDisplacedMeshParams::CanUseAssetForDisplacement(const UObject * InAsset)
```

AST · строки 622–642

```
624 Если (!IsValid(InAsset))
626   Возвращает false
629 Если (UPackage* AssetPackage = InAsset->GetPackage())
631   Если (AssetPackage->HasAnyPackageFlags(PKG_Cooked))
633     Возвращает false
636 Иначе
638   Возвращает false
641 Возвращает true
```

<a id="sym-302049"></a>

## FValidatedNaniteDisplacedMeshParams::IsDisplacementRequired

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 644 · function

```
bool FValidatedNaniteDisplacedMeshParams::IsDisplacementRequired() const
```

AST · строки 644–659

```
647 Объявляет — bool bApplyDisplacement = false;
648 Перебор — for (const FNaniteDisplacedMeshDisplacementMap& DisplacementMap : ValidatedParams.DisplacementMaps)
650   Записывает в bApplyDisplacement значение bApplyDisplacement || (DisplacementMap.Magnitude > 0.0f && IsValid(DisplacementMap.Texture))
653 Если (!IsValid(ValidatedParams.BaseMesh) || !bApplyDisplacement || ValidatedParams.RelativeError <= 0.0f)
655   Возвращает false
658 Возвращает true
```

<a id="sym-302050"></a>

## UNaniteDisplacedMesh::UNaniteDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 666 · function

```
UNaniteDisplacedMesh::UNaniteDisplacedMesh(const FObjectInitializer & Init)
```

AST · строки 666–670

```
667 Инициализирует — : Super(Init)
669 Вызывает ClearNaniteResources(Data.ResourcesPtr)
```

<a id="sym-302051"></a>

## UNaniteDisplacedMesh::Serialize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 672 · function

```
void UNaniteDisplacedMesh::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 672–704

```
674 Вызывает Super::Serialize(Ar)
676 Если (Ar.IsFilterEditorOnly() && !Ar.IsObjectReferenceCollector() && !Ar.ShouldSkipBulkData())
678   Ветка препроцессора — #if WITH_EDITOR
679     Если (Ar.IsCooking())
681       Если (IsCompiling())
683         Вызывает FNaniteDisplacedMeshCompilingManager::Get().FinishCompilation({this})
686       Объявляет — FNaniteData& CookedData = CacheDerivedData(Ar.CookingTarget());
687       Вызывает CookedData.ResourcesPtr->Serialize(Ar, this, /*bCooked*/ true)
689       Объявляет — FStaticMeshSectionArray SMSections;
690       Записывает в SMSections значение Nanite::BuildStaticMeshSections(CookedData.MeshSections)
691       Операция — Ar << SMSections
693     Фрагмент с неоднозначным синтаксисом — else
696   Вызывает InitNaniteResources(Data.ResourcesPtr)
697   Вызывает Data.ResourcesPtr->Serialize(Ar, this, /*bCooked*/ true)
699   Объявляет — FStaticMeshSectionArray SMSections;
700   Операция — Ar << SMSections
701   Записывает в Data.MeshSections значение Nanite::BuildMeshSections(SMSections)
```

<a id="sym-302052"></a>

## UNaniteDisplacedMesh::PostLoad

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 706 · function

```
void UNaniteDisplacedMesh::PostLoad()
```

AST · строки 706–728

```
708 Вызывает InitNaniteResources(Data.ResourcesPtr)
710 Если (FApp::CanEverRender())
713   Если (Data.ResourcesPtr->PageStreamingStates.Num() > 0)
715     Вызывает InitResources()
717   Ветка препроцессора — #if WITH_EDITOR
718     Вложенное определение — else if (ITargetPlatform* RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform())
727 Вызывает Super::PostLoad()
```

<a id="sym-302053"></a>

## UNaniteDisplacedMesh::BeginDestroy

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 730 · function

```
void UNaniteDisplacedMesh::BeginDestroy()
```

AST · строки 730–739

```
732 Вызывает Super::BeginDestroy()
734 Вызывает ReleaseResources()
736 Ветка препроцессора — #if WITH_EDITOR
737   Вызывает OnDependenciesChanged.Broadcast(this)
```

<a id="sym-302054"></a>

## UNaniteDisplacedMesh::IsReadyForFinishDestroy

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 741 · function

```
bool UNaniteDisplacedMesh::IsReadyForFinishDestroy()
```

AST · строки 741–756

```
743 Если (!Super::IsReadyForFinishDestroy())
745   Возвращает false
748 Ветка препроцессора — #if WITH_EDITOR
749   Если (!TryCancelAsyncTasks())
751     Возвращает false
755 Возвращает ReleaseResourcesFence.IsFenceComplete()
```

<a id="sym-302055"></a>

## UNaniteDisplacedMesh::NeedsLoadForTargetPlatform

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 758 · function

```
bool UNaniteDisplacedMesh::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

Возвращает результат DoesTargetPlatformSupportNanite с аргументами TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает DoesTargetPlatformSupportNanite(TargetPlatform)
```

<a id="sym-302056"></a>

## UNaniteDisplacedMesh::InitResources

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 763 · function

```
void UNaniteDisplacedMesh::InitResources()
```

AST · строки 763–775

```
765 Если (!FApp::CanEverRender())
767   Завершает вызов без значения
770 Если (!bIsInitialized)
772   Вызывает Data.ResourcesPtr->InitResources(this)
773   Записывает в bIsInitialized значение true
```

<a id="sym-302057"></a>

## UNaniteDisplacedMesh::ReleaseResources

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 777 · function

```
void UNaniteDisplacedMesh::ReleaseResources()
```

AST · строки 777–792

```
779 Если (!bIsInitialized)
781   Завершает вызов без значения
784 Если (Data.ResourcesPtr->ReleaseResources())
788   Вызывает ReleaseResourcesFence.BeginFence()
791 Записывает в bIsInitialized значение false
```

<a id="sym-302058"></a>

## UNaniteDisplacedMesh::HasValidNaniteData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 794 · function

```
bool UNaniteDisplacedMesh::HasValidNaniteData() const
```

AST · строки 794–797

```
796 Возвращает bIsInitialized && Data.ResourcesPtr->PageStreamingStates.Num() > 0
```

<a id="sym-302059"></a>

## UNaniteDisplacedMesh::PostEditChangeProperty

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 801 · function

```
void UNaniteDisplacedMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 801–814

```
803 Вызывает Parameters.ClearInvalidAssetsForDisplacement()
805 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
807 Вызывает OnDependenciesChanged.Broadcast(this)
812 Объявляет — ITargetPlatform* RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
813 Вызывает BeginCacheDerivedData(RunningPlatform)
```

<a id="sym-302060"></a>

## UNaniteDisplacedMesh::BeginCacheForCookedPlatformData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 816 · function

```
void UNaniteDisplacedMesh::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 816–820

```
818 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
819 Вызывает BeginCacheDerivedData(TargetPlatform)
```

<a id="sym-302061"></a>

## UNaniteDisplacedMesh::IsCachedCookedPlatformDataLoaded

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 822 · function

```
bool UNaniteDisplacedMesh::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 822–837

```
824 Объявляет — const FIoHash KeyHash = CreateDerivedDataKeyHash(TargetPlatform);
825 Если (KeyHash.IsZero())
827   Возвращает true
830 Если (PollCacheDerivedData(KeyHash))
832   Вызывает EndCacheDerivedData(KeyHash)
833   Возвращает true
836 Возвращает false
```

<a id="sym-302062"></a>

## UNaniteDisplacedMesh::ClearAllCachedCookedPlatformData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 839 · function

```
void UNaniteDisplacedMesh::ClearAllCachedCookedPlatformData()
```

AST · строки 839–857

```
841 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNaniteDisplacedMesh::ClearAllCachedCookedPlatformData)
844 Если (!TryCancelAsyncTasks())
846   Вызывает FinishAsyncTasks()
853 Вызывает check(CacheTasksByKeyHash.IsEmpty())
855 Вызывает DataByPlatformKeyHash.Empty()
856 Вызывает Super::ClearAllCachedCookedPlatformData()
```

<a id="sym-302063"></a>

## UNaniteDisplacedMesh::RegisterOnRenderingDataChanged

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 859 · function

```
FDelegateHandle UNaniteDisplacedMesh::RegisterOnRenderingDataChanged(const FOnRebuild & Delegate)
```

Возвращает результат OnRenderingDataChanged.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает OnRenderingDataChanged.Add(Delegate)
```

<a id="sym-302064"></a>

## UNaniteDisplacedMesh::UnregisterOnRenderingDataChanged

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 864 · function

```
void UNaniteDisplacedMesh::UnregisterOnRenderingDataChanged(FDelegateUserObject Unregister)
```

Передаёт управление OnRenderingDataChanged.RemoveAll с аргументами Unregister. Сам вызов записан как отдельная инструкция.

AST · строки 864–867

```
866 Вызывает OnRenderingDataChanged.RemoveAll(Unregister)
```

<a id="sym-302065"></a>

## UNaniteDisplacedMesh::UnregisterOnRenderingDataChanged

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 869 · function

```
void UNaniteDisplacedMesh::UnregisterOnRenderingDataChanged(FDelegateHandle Handle)
```

Передаёт управление OnRenderingDataChanged.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 869–872

```
871 Вызывает OnRenderingDataChanged.Remove(Handle)
```

<a id="sym-302066"></a>

## UNaniteDisplacedMesh::NotifyOnRenderingDataChanged

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 874 · function

```
void UNaniteDisplacedMesh::NotifyOnRenderingDataChanged()
```

Передаёт управление OnRenderingDataChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 874–877

```
876 Вызывает OnRenderingDataChanged.Broadcast()
```

<a id="sym-302067"></a>

## UNaniteDisplacedMesh::CreateDerivedDataKeyHash

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 879 · function

```
FIoHash UNaniteDisplacedMesh::CreateDerivedDataKeyHash(const ITargetPlatform * TargetPlatform)
```

AST · строки 879–937

```
881 Если (!DoesTargetPlatformSupportNanite(TargetPlatform) || !Parameters.IsDisplacementRequired())
883   Возвращает FIoHash::Zero
886 Объявляет — FMemoryHasherBlake3 Writer;
888 Объявляет — FGuid DisplacedMeshVersionGuid(0x30E6E166, 0xB41F49F7, 0xBD245D08, 0x62B124DB);
889 Операция — Writer << DisplacedMeshVersionGuid
891 Объявляет — FGuid NaniteVersionGuid = FDevSystemGuids::GetSystemGuid(FDevSystemGuids::Get().NANITE_DERIVEDDATA_VER);
892 Операция — Writer << NaniteVersionGuid
894 Объявляет — const FStaticMeshLODSettings& PlatformLODSettings = TargetPlatform->GetStaticMeshLODSettings();
896 Если (FNaniteDisplacedMeshParams::CanUseAssetForDisplacement(Parameters.BaseMesh))
898   Объявляет — const FStaticMeshLODGroup& LODGroup = PlatformLODSettings.GetLODGroup(Parameters.BaseMesh->GetLODGroup());
899   Объявляет — FString StaticMeshKey = UE::Private::StaticMesh::BuildStaticMeshDerivedDataKey(TargetPlatform, Parameters.BaseMesh, LODGroup);
900   Операция — Writer << StaticMeshKey
903 Операция — Writer << Parameters.RelativeError
905 Перебор — for( auto& DisplacementMap : Parameters.DisplacementMaps )
907   Если (FNaniteDisplacedMeshParams::CanUseAssetForDisplacement(DisplacementMap.Texture))
909     Объявляет — FGuid TextureId = DisplacementMap.Texture->Source.GetId();
910     Операция — Writer << TextureId
911     Операция — Writer << DisplacementMap.Texture->AddressX
912     Операция — Writer << DisplacementMap.Texture->AddressY
915   Операция — Writer << DisplacementMap.Magnitude
916   Операция — Writer << DisplacementMap.Center
917   Если (DisplacementMap.UVChannel != 0 || DisplacementMap.MaskUVChannel != 1)
921     Объявляет — FGuid CustomUVChannelGuid(0x52fe3faf, 0xff02595b, 0x65b59ac1, 0x458d62f5);
922     Операция — Writer << CustomUVChannelGuid
923     Операция — Writer << DisplacementMap.UVChannel
924     Операция — Writer << DisplacementMap.MaskUVChannel
928 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
932   Объявляет — FString ArmSuffix(TEXT("_arm64"));
933   Операция — Writer << ArmSuffix
936 Возвращает Writer.Finalize()
```

<a id="sym-302068"></a>

## UNaniteDisplacedMesh::BeginCacheDerivedData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 939 · function

```
FIoHash UNaniteDisplacedMesh::BeginCacheDerivedData(const ITargetPlatform * TargetPlatform)
```

AST · строки 939–978

```
941 Объявляет — const FIoHash KeyHash = CreateDerivedDataKeyHash(TargetPlatform);
943 Если (KeyHash.IsZero() || DataKeyHash == KeyHash || DataByPlatformKeyHash.Contains(KeyHash))
945   Возвращает KeyHash
949 Объявляет — UNaniteDisplacedMesh* LValueThis = this;
950 Вызывает FNaniteDisplacedMeshCompilingManager::Get().FinishCompilation(TArrayView<UNaniteDisplacedMesh* const>(&LValueThis, 1))
953 Вызывает ReleaseResources()
954 Вызывает ReleaseResourcesFence.Wait()
955 Вызывает ClearNaniteResources(Data.ResourcesPtr)
956 Вызывает Data.MeshSections.Empty()
958 Вызывает NotifyOnRenderingDataChanged()
960 Объявляет — FNaniteData* TargetData = nullptr;
961 Если (TargetPlatform->IsRunningPlatform())
963   Записывает в DataKeyHash значение KeyHash
964   Записывает в TargetData значение &Data
966 Иначе
968   Записывает в TargetData значение DataByPlatformKeyHash.Emplace(KeyHash, MakeUnique<FNaniteData>()).Get()
971 Вызывает InitNaniteResources(TargetData->ResourcesPtr)
972 Вызывает CacheTasksByKeyHash.Emplace(KeyHash, MakePimpl<FNaniteBuildAsyncCacheTask>(KeyHash, TargetData, *this, TargetPlatform))
975 Вызывает FNaniteDisplacedMeshCompilingManager::Get().AddNaniteDisplacedMeshes({this})
977 Возвращает KeyHash
```

<a id="sym-302069"></a>

## UNaniteDisplacedMesh::FinishAsyncTasks

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 980 · function

```
void UNaniteDisplacedMesh::FinishAsyncTasks()
```

AST · строки 980–987

```
982 Цикл — for (auto It = CacheTasksByKeyHash.CreateIterator(); It; ++It)
984   Вызывает It->Value->Wait()
985   Вызывает It.RemoveCurrent()
```

<a id="sym-302070"></a>

## UNaniteDisplacedMesh::IsCompiling

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 989 · function

```
bool UNaniteDisplacedMesh::IsCompiling() const
```

AST · строки 989–992

```
991 Возвращает CacheTasksByKeyHash.Num() > 0
```

<a id="sym-302071"></a>

## UNaniteDisplacedMesh::TryCancelAsyncTasks

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 994 · function

```
bool UNaniteDisplacedMesh::TryCancelAsyncTasks()
```

AST · строки 994–1024

```
996 Объявляет — bool bHadCachedTaskForRunningPlatform = CacheTasksByKeyHash.Contains(DataKeyHash);
998 Цикл — for (auto It = CacheTasksByKeyHash.CreateIterator(); It; ++It)
1000   Если (It->Value->Poll())
1002     Вызывает It.RemoveCurrent()
1004   Иначе
1006     Вызывает It->Value->Cancel()
1009     Если (It->Value->Poll())
1011       Вызывает It.RemoveCurrent()
1017 Если (bHadCachedTaskForRunningPlatform && !CacheTasksByKeyHash.Contains(DataKeyHash))
1020   Записывает в DataKeyHash значение FIoHash()
1023 Возвращает CacheTasksByKeyHash.IsEmpty()
```

<a id="sym-302072"></a>

## UNaniteDisplacedMesh::WaitForAsyncTasks

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 1026 · function

```
bool UNaniteDisplacedMesh::WaitForAsyncTasks(float TimeLimitSeconds)
```

AST · строки 1026–1039

```
1028 Объявляет — double StartTimeSeconds = FPlatformTime::Seconds();
1029 Перебор — for (auto& Pair : CacheTasksByKeyHash)
1032   Объявляет — const float TimeLimit = FMath::Min(0.0f, TimeLimitSeconds - (FPlatformTime::Seconds() - StartTimeSeconds));
1033   Если (!Pair.Value->WaitWithTimeout(TimeLimit))
1035     Возвращает false
1038 Возвращает true
```

<a id="sym-302073"></a>

## UNaniteDisplacedMesh::IsAsyncTaskComplete

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 1041 · function

```
bool UNaniteDisplacedMesh::IsAsyncTaskComplete() const
```

AST · строки 1041–1052

```
1043 Перебор — for (auto& Pair : CacheTasksByKeyHash)
1045   Если (!Pair.Value->Poll())
1047     Возвращает false
1051 Возвращает true
```

<a id="sym-302074"></a>

## UNaniteDisplacedMesh::Reschedule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 1054 · function

```
void UNaniteDisplacedMesh::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

AST · строки 1054–1060

```
1056 Перебор — for (auto& Pair : CacheTasksByKeyHash)
1058   Вызывает Pair.Value->Reschedule(InThreadPool, InPriority)
```

<a id="sym-302075"></a>

## UNaniteDisplacedMesh::PollCacheDerivedData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 1062 · function

```
bool UNaniteDisplacedMesh::PollCacheDerivedData(const FIoHash & KeyHash) const
```

AST · строки 1062–1075

```
1064 Если (KeyHash.IsZero())
1066   Возвращает true
1069 Если (const TPimplPtr<FNaniteBuildAsyncCacheTask>* Task = CacheTasksByKeyHash.Find(KeyHash))
1071   Возвращает (*Task)->Poll()
1074 Возвращает true
```

<a id="sym-302076"></a>

## UNaniteDisplacedMesh::EndCacheDerivedData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 1077 · function

```
void UNaniteDisplacedMesh::EndCacheDerivedData(const FIoHash & KeyHash)
```

AST · строки 1077–1089

```
1079 Если (KeyHash.IsZero())
1081   Завершает вызов без значения
1084 Объявляет — TPimplPtr<FNaniteBuildAsyncCacheTask> Task;
1085 Если (CacheTasksByKeyHash.RemoveAndCopyValue(KeyHash, Task))
1087   Вызывает Task->Wait()
```

<a id="sym-302077"></a>

## UNaniteDisplacedMesh::CacheDerivedData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMesh.cpp, строка 1091 · function

```
FNaniteData & UNaniteDisplacedMesh::CacheDerivedData(const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 1091–1098

```
1093 Объявляет — const FIoHash KeyHash = BeginCacheDerivedData(TargetPlatform);
1094 Вызывает EndCacheDerivedData(KeyHash)
1095 Объявляет — FNaniteData& NaniteData = (DataKeyHash == KeyHash) ? Data : *DataByPlatformKeyHash[KeyHash];
1096 Вызывает InitNaniteResources(NaniteData.ResourcesPtr)
1097 Возвращает NaniteData
```

<a id="sym-302078"></a>

## FallOff1D

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 19 · function

```
T FallOff1D(const T Value,const T FallOffDist)
```

AST · строки 19–34

```
21 Вызывает ensure(Value <= T(1))
22 Вызывает ensure(Value >= T(0))
24 Если (Value < FallOffDist)
26   Возвращает FMath::SmoothStep(T(0.), FallOffDist, Value)
28 Иначе
28   Если (Value > T(1) - FallOffDist)
30     Возвращает FMath::SmoothStep(T(0.), FallOffDist, (T(1) - Value))
33 Возвращает T(1.)
```

<a id="sym-302079"></a>

## UserGetDisplacement

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 36 · function

```
FVector3f UserGetDisplacement(const FVector3f & Barycentrics,const FLerpVert & Vert0,const FLerpVert & Vert1,const FLerpVert & Vert2,int32 MaterialIndex,TArrayView<UE::Geometry::FDisplacementMap> DisplacementMaps,TArrayView<int32> MappedUVs,int32 MaskUVChannel,UE::NaniteDisplacedMesh::EDisplacementOptions Options)
```

AST · строки 36–97

```
47 Объявляет — using namespace UE::NaniteDisplacedMesh;
49 Объявляет — const int32 DisplacementIndex = FMath::IsWithin(MaskUVChannel, 0, static_cast<int32>(MAX_STATIC_TEXCOORDS)) ? FMath::FloorToInt(Vert0.UVs[MaskUVChannel].X) : 0;
51 Если (!DisplacementMaps.IsValidIndex(DisplacementIndex) || !MappedUVs.IsValidIndex(DisplacementIndex))
53   Возвращает FVector3f::ZeroVector
55 Объявляет — const int32 SamplingUVChannel = MappedUVs[DisplacementIndex];
56 Если (!FMath::IsWithin(SamplingUVChannel, 0, static_cast<int32>(MAX_STATIC_TEXCOORDS)))
58   Возвращает FVector3f::ZeroVector
61 Объявляет — FVector2f UV;
62 Записывает в UV значение Vert0.UVs[SamplingUVChannel] * Barycentrics.X
63 Обновляет UV операцией += с Vert1.UVs[SamplingUVChannel] * Barycentrics.Y
64 Обновляет UV операцией += с Vert2.UVs[SamplingUVChannel] * Barycentrics.Z
66 Объявляет — float DisplacementWeight = 1.0f;
67 Если (EnumHasAnyFlags(Options, EDisplacementOptions::IgnoreNonNormalizedDisplacementUVs))
69   Если (UV.X < DisplacementIndex || UV.X > DisplacementIndex + 1 || UV.Y < 0.0f || UV.Y > 1.0f)
71     Возвращает FVector3f::ZeroVector
74   Записывает в DisplacementWeight значение FallOff1D(fmodf(UV[0], 1.f), 0.2f) * FallOff1D(fmodf(UV[1], 1.f), 0.2f)
78 Объявляет — const FVector3f Normal0 = FVector3f(Vert0.UVs[6].X, Vert0.UVs[6].Y, Vert0.UVs[7].X);
79 Объявляет — const FVector3f Normal1 = FVector3f(Vert1.UVs[6].X, Vert1.UVs[6].Y, Vert1.UVs[7].X);
80 Объявляет — const FVector3f Normal2 = FVector3f(Vert2.UVs[6].X, Vert2.UVs[6].Y, Vert2.UVs[7].X);
82 Объявляет — FVector3f Normal;
83 Записывает в Normal значение Normal0 * Barycentrics.X
84 Обновляет Normal операцией += с Normal1 * Barycentrics.Y
85 Обновляет Normal операцией += с Normal2 * Barycentrics.Z
87 Если (Normal0.IsUnit() && Normal1.IsUnit() && Normal2.IsUnit())
91   Вызывает Normal.Normalize()
94 Объявляет — const float Displacement = DisplacementMaps[DisplacementIndex].Sample(UV);
96 Возвращает Normal * (Displacement * DisplacementWeight)
```

<a id="sym-302080"></a>

## UserGetErrorBounds

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 99 · function

```
FVector2f UserGetErrorBounds(const FVector3f Barycentrics[3],const FLerpVert & Vert0,const FLerpVert & Vert1,const FLerpVert & Vert2,const FVector3f & Displacement0,const FVector3f & Displacement1,const FVector3f & Displacement2,int32 MaterialIndex,TArrayView<UE::Geometry::FDisplacementMap> DisplacementMaps,TArrayView<int32> MappedUVs,int32 MaskUVChannel)
```

AST · строки 99–210

```
112 Объявляет — using namespace UE::Geometry;
113 Ветка препроцессора — #if 1
114   Объявляет — float MinBarycentric0 = FMath::Min3( Barycentrics[0].X, Barycentrics[1].X, Barycentrics[2].X );
115   Объявляет — float MaxBarycentric0 = FMath::Max3( Barycentrics[0].X, Barycentrics[1].X, Barycentrics[2].X );
117   Объявляет — float MinBarycentric1 = FMath::Min3( Barycentrics[0].Y, Barycentrics[1].Y, Barycentrics[2].Y );
118   Объявляет — float MaxBarycentric1 = FMath::Max3( Barycentrics[0].Y, Barycentrics[1].Y, Barycentrics[2].Y );
120   Объявляет — TAffine< float, 2 > Barycentric0( MinBarycentric0, MaxBarycentric0, 0 );
121   Объявляет — TAffine< float, 2 > Barycentric1( MinBarycentric1, MaxBarycentric1, 1 );
122   Объявляет — TAffine< float, 2 > Barycentric2 = TAffine< float, 2 >( 1.0f ) - Barycentric0 - Barycentric1;
124   Объявляет — TAffine< FVector3f, 2 > LerpedDisplacement;
125   Записывает в LerpedDisplacement значение TAffine< FVector3f, 2 >( Displacement0 ) * Barycentric0
126   Обновляет LerpedDisplacement операцией += с TAffine< FVector3f, 2 >( Displacement1 ) * Barycentric1
127   Обновляет LerpedDisplacement операцией += с TAffine< FVector3f, 2 >( Displacement2 ) * Barycentric2
129   Объявляет — const FVector3f Normal0 = FVector3f(Vert0.UVs[6].X, Vert0.UVs[6].Y, Vert0.UVs[7].X);
130   Объявляет — const FVector3f Normal1 = FVector3f(Vert1.UVs[6].X, Vert1.UVs[6].Y, Vert1.UVs[7].X);
131   Объявляет — const FVector3f Normal2 = FVector3f(Vert2.UVs[6].X, Vert2.UVs[6].Y, Vert2.UVs[7].X);
133   Объявляет — TAffine< FVector3f, 2 > Normal;
134   Записывает в Normal значение TAffine< FVector3f, 2 >( Normal0 ) * Barycentric0
135   Обновляет Normal операцией += с TAffine< FVector3f, 2 >( Normal1 ) * Barycentric1
136   Обновляет Normal операцией += с TAffine< FVector3f, 2 >( Normal2 ) * Barycentric2
138   Если ( Normal0.IsUnit() && Normal1.IsUnit() && Normal2.IsUnit() )
142     Записывает в Normal значение Normalize( Normal )
145   Объявляет — FVector2f DisplacementBounds(0.0f, 0.0f);
148   Объявляет — const int32 DisplacementIndex = FMath::IsWithin(MaskUVChannel, 0, static_cast<int32>(MAX_STATIC_TEXCOORDS)) ? FMath::FloorToInt(Vert0.UVs[MaskUVChannel].X) : 0;
149   Если (DisplacementMaps.IsValidIndex(DisplacementIndex) && MappedUVs.IsValidIndex(DisplacementIndex))
151     Объявляет — const int32 SamplingUVChannel = MappedUVs[DisplacementIndex];
152     Объявляет — FVector2f MinUV = { MAX_flt, MAX_flt };
153     Объявляет — FVector2f MaxUV = { -MAX_flt, -MAX_flt };
154     Цикл — for( int k = 0; k < 3; k++ )
156       Объявляет — FVector2f UV;
157       Записывает в UV значение Vert0.UVs[SamplingUVChannel] * Barycentrics[k].X
158       Обновляет UV операцией += с Vert1.UVs[SamplingUVChannel] * Barycentrics[k].Y
159       Обновляет UV операцией += с Vert2.UVs[SamplingUVChannel] * Barycentrics[k].Z
161       Записывает в MinUV значение FVector2f::Min(MinUV, UV)
162       Записывает в MaxUV значение FVector2f::Max(MaxUV, UV)
165     Записывает в DisplacementBounds значение DisplacementMaps[ DisplacementIndex ].Sample( MinUV, MaxUV )
168   Объявляет — TAffine< float, 2 > Displacement( DisplacementBounds.X, DisplacementBounds.Y );
169   Объявляет — TAffine< float, 2 > Error = ( Normal * Displacement - LerpedDisplacement ).SizeSquared();
171   Возвращает FVector2f( Error.GetMin(), Error.GetMax() )
172   Ветка препроцессора — #else
173     Объявляет — float ScalarDisplacement0 = Displacement0.Length();
174     Объявляет — float ScalarDisplacement1 = Displacement1.Length();
175     Объявляет — float ScalarDisplacement2 = Displacement2.Length();
176     Объявляет — float LerpedDisplacement[3];
178     Объявляет — FVector2f MinUV = { MAX_flt, MAX_flt };
179     Объявляет — FVector2f MaxUV = { -MAX_flt, -MAX_flt };
180     Цикл — for( int k = 0; k < 3; k++ )
182       Записывает в LerpedDisplacement[k] значение ScalarDisplacement0 * Barycentrics[k].X
183       Обновляет LerpedDisplacement[k] операцией += с ScalarDisplacement1 * Barycentrics[k].Y
184       Обновляет LerpedDisplacement[k] операцией += с ScalarDisplacement2 * Barycentrics[k].Z
186       Объявляет — FVector2f UV;
187       Записывает в UV значение Vert0.UVs[0] * Barycentrics[k].X
188       Обновляет UV операцией += с Vert1.UVs[0] * Barycentrics[k].Y
189       Обновляет UV операцией += с Vert2.UVs[0] * Barycentrics[k].Z
191       Записывает в MinUV значение FVector2f::Min( MinUV, UV )
192       Записывает в MaxUV значение FVector2f::Max( MaxUV, UV )
195     Объявляет — FVector2f LerpedBounds;
196     Записывает в LerpedBounds.X значение FMath::Min3( LerpedDisplacement[0], LerpedDisplacement[1], LerpedDisplacement[2] )
197     Записывает в LerpedBounds.Y значение FMath::Max3( LerpedDisplacement[0], LerpedDisplacement[1], LerpedDisplacement[2] )
199     Объявляет — FVector2f DisplacementBounds = DisplacementMaps[ DisplacementIndex ].Sample( MinUV, MaxUV );
201     Объявляет — FVector2f Delta( DisplacementBounds.X - LerpedBounds.Y, DisplacementBounds.Y - LerpedBounds.X );
202     Объявляет — FVector2f DeltaSqr = Delta * Delta;
204     Объявляет — FVector2f ErrorBounds;
205     Записывает в ErrorBounds.X значение DeltaSqr.GetMin()
206     Записывает в ErrorBounds.Y значение DeltaSqr.GetMax()
207     Если ( Delta.X * Delta.Y < 0.0f )
208       Записывает в ErrorBounds.X значение 0.0f
```

<a id="sym-302081"></a>

## UserGetNumSamples

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 212 · function

```
int32 UserGetNumSamples(const FVector3f Barycentrics[3],const FLerpVert & Vert0,const FLerpVert & Vert1,const FLerpVert & Vert2,int32 MaterialIndex,TArrayView<UE::Geometry::FDisplacementMap> DisplacementMaps,TArrayView<int32> MappedUVs,int32 MaskUVChannel)
```

AST · строки 212–255

```
223 Объявляет — const int32 DisplacementIndex = FMath::IsWithin(MaskUVChannel, 0, static_cast<int32>(MAX_STATIC_TEXCOORDS)) ? FMath::FloorToInt(Vert0.UVs[MaskUVChannel].X) : 0;
225 Если ( DisplacementMaps.IsValidIndex( DisplacementIndex ) )
227   Объявляет — const int32 SamplingUVChannel = MappedUVs[DisplacementIndex];
229   Объявляет — FVector2f UVs[3];
230   Цикл — for( int k = 0; k < 3; k++ )
232     Записывает в UVs[k] значение Vert0.UVs[SamplingUVChannel] * Barycentrics[k].X
233     Обновляет UVs[k] операцией += с Vert1.UVs[SamplingUVChannel] * Barycentrics[k].Y
234     Обновляет UVs[k] операцией += с Vert2.UVs[SamplingUVChannel] * Barycentrics[k].Z
236     Обновляет UVs[k].X операцией *= с (float)DisplacementMaps[ DisplacementIndex ].GetSizeX()
237     Обновляет UVs[k].Y операцией *= с (float)DisplacementMaps[ DisplacementIndex ].GetSizeY()
240   Объявляет — FVector2f Edge01 = UVs[1] - UVs[0];
241   Объявляет — FVector2f Edge12 = UVs[2] - UVs[1];
242   Объявляет — FVector2f Edge20 = UVs[0] - UVs[2];
244   Объявляет — float MaxEdgeLength = FMath::Sqrt( FMath::Max3( Edge01.SizeSquared(), Edge12.SizeSquared(), Edge20.SizeSquared() ) );
249   Объявляет — float AreaInTexels = FMath::Abs( 0.5f * ( Edge01 ^ Edge12 ) );
251   Возвращает FMath::CeilToInt( FMath::Max( MaxEdgeLength, AreaInTexels ) )
254 Возвращает 1
```

<a id="sym-302082"></a>

## UE::NaniteDisplacedMesh::DisplaceNaniteMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 257 · function

```
bool UE::NaniteDisplacedMesh::DisplaceNaniteMesh(const FNaniteDisplacedMeshParams & Parameters,FMeshBuildVertexData & Verts,TArray<uint32> & Indexes,TArray<int32> & MaterialIndexes,FBounds3f & VertexBounds,EDisplacementOptions Options)
```

Границы Ctags · строки 257–506

```
266 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::NaniteDisplacedMesh::DisplaceNaniteMesh)
268 Объявляет — uint32 Time0 = FPlatformTime::Cycles();
273 Объявляет — const int32 Map0MaskUV = Parameters.DisplacementMaps.IsValidIndex(0) ? Parameters.DisplacementMaps[0].MaskUVChannel : 1;
274 Объявляет — const int32 SanitizedMaskUV = FMath::IsWithin(Map0MaskUV, static_cast<int32>(INDEX_NONE), Verts.UVs.Num()) ? Map0MaskUV : 1;
276 Объявляет — TArray<FVector3f> VertDisplacements;
277 Если (Verts.UVs.IsValidIndex(SanitizedMaskUV) || SanitizedMaskUV == INDEX_NONE)
279   Объявляет — TArray<uint32> VertSamples;
280   Вызывает VertSamples.SetNumZeroed(Verts.Position.Num())
281   Вызывает VertDisplacements.SetNumZeroed(Verts.Position.Num())
283   Вызывает ParallelFor(TEXT("Nanite.Displace.Guide"), Verts.Position.Num(), 1024, [&](int32 VertIndex) { for (int32 GuideVertIndex = 0; GuideVertIndex < Verts.Position.Num(); ++GuideVertIndex) { if (SanitizedMaskUV != INDEX_NONE && Verts.UVs[SanitizedMaskUV][GuideVertIndex].Y >= 0.0f) { continue; } FVector3f GuideVertPos = Verts.Position[GuideVertIndex]; // Matches the geoscript prototype (TODO: Remove) const bool bApplyTolerance = true; if (bApplyTolerance) { float Tolerance = 0.01f; GuideVertPos /= Tolerance; GuideVertPos.X = float(FMath::CeilToInt(GuideVertPos.X)) * Tolerance; GuideVertPos.Y = float(FMath::CeilToInt(GuideVertPos.Y)) * Tolerance; GuideVertPos.Z = float(FMath::CeilToInt(GuideVertPos.Z)) * Tolerance; } if (FVector3f::Distance(Verts.Position[VertIndex], GuideVertPos) < 0.1f) { ++VertSamples[VertIndex]; VertDisplacements[VertIndex] += Verts.TangentZ[GuideVertIndex]; } } if (VertSamples[VertIndex] > 0) { VertDisplacements[VertIndex].Normalize(); } })
321 Объявляет — FBounds3f Bounds;
322 Перебор — for( const FVector3f& VertPosition : Verts.Position )
323   Обновляет Bounds операцией += с VertPosition
325 Объявляет — float SurfaceArea = 0.0f;
326 Цикл — for( int32 TriIndex = 0; TriIndex < MaterialIndexes.Num(); TriIndex++ )
328   Объявляет — const FVector3f& Vert0Position = Verts.Position[ Indexes[ TriIndex * 3 + 0 ] ];
329   Объявляет — const FVector3f& Vert1Position = Verts.Position[ Indexes[ TriIndex * 3 + 1 ] ];
330   Объявляет — const FVector3f& Vert2Position = Verts.Position[ Indexes[ TriIndex * 3 + 2 ] ];
332   Объявляет — FVector3f Edge01 = Vert1Position - Vert0Position;
333   Объявляет — FVector3f Edge12 = Vert2Position - Vert1Position;
334   Объявляет — FVector3f Edge20 = Vert0Position - Vert2Position;
336   Обновляет SurfaceArea операцией += с 0.5f * ( Edge01 ^ Edge20 ).Size()
339 Объявляет — float TargetError = Parameters.RelativeError * 0.01f * FMath::Sqrt( FMath::Min( 2.0f * SurfaceArea, Bounds.GetSurfaceArea() ) );
342 Обновляет TargetError операцией *= с 1.5f
344 Объявляет — TArray< UE::Geometry::FDisplacementMap > DisplacementMaps;
345 Перебор — for( auto& DisplacementMap : Parameters.DisplacementMaps )
348   Если (DisplacementMap.Texture)
350     Если (IsValid(DisplacementMap.Texture) && DisplacementMap.Texture->Source.IsValid())
352       Объявляет — FImage FirstMipImage;
353       Если (DisplacementMap.Texture->Source.GetMipImage(FirstMipImage, 0))
355         Вызывает DisplacementMaps.Add(UE::Geometry::FDisplacementMap( MoveTemp(FirstMipImage.RawData), FImageCoreUtils::ConvertToTextureSourceFormat(FirstMipImage.Format), FirstMipImage.SizeX, FirstMipImage.SizeY, DisplacementMap.Magnitude, DisplacementMap.Center, DisplacementMap.Texture->AddressX, DisplacementMap.Texture->AddressY))
365       Иначе
368         Вызывает UE_LOGF( LogStaticMesh, Error, "Adaptive tessellate failed because it couldn't read the displacement texture source data")
369         Возвращает false
372     Иначе
375       Вызывает UE_LOGF( LogStaticMesh, Error, "Adaptive tessellate failed because it couldn't use the displacement texture")
376       Возвращает false
379   Иначе
381     Вызывает DisplacementMaps.AddDefaulted()
385 Объявляет — TArray< FLerpVert > LerpVerts;
386 Вызывает LerpVerts.AddUninitialized( Verts.Position.Num() )
387 Цикл — for( int32 i = 0; i < Verts.Position.Num(); i++ )
388   Записывает в LerpVerts[i] значение MakeStaticMeshVertex(Verts, i)
390 Если (!VertDisplacements.IsEmpty())
392   Цикл — for (int32 i = 0; i < Verts.Position.Num(); i++)
394     Записывает в LerpVerts[i].UVs[6].X значение VertDisplacements[i].X
395     Записывает в LerpVerts[i].UVs[6].Y значение VertDisplacements[i].Y
396     Записывает в LerpVerts[i].UVs[7].X значение VertDisplacements[i].Z
400 Объявляет — TArray<int32> MappedUVs;
401 Вызывает Algo::Transform(Parameters.DisplacementMaps, MappedUVs, [](const FNaniteDisplacedMeshDisplacementMap& DisplacementMap) { return FMath::IsWithin(DisplacementMap.UVChannel, 0, static_cast<int32>(MAX_STATIC_TEXCOORDS)) ? DisplacementMap.UVChannel : 0; })
407 Вызывает Nanite::AdaptiveTessellation::TessellateAdaptive( LerpVerts, Indexes, MaterialIndexes, TargetError, TargetError, true, [&](const FVector3f& Barycentrics, const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, int32 MaterialIndex) { return UserGetDisplacement( Barycentrics, Vert0, Vert1, Vert2, MaterialIndex, DisplacementMaps, MappedUVs, SanitizedMaskUV, Options ); }, [&](const FVector3f Barycentrics[3], const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, const FVector3f& Displacement0, const FVector3f& Displacement1, const FVector3f& Displacement2, int32 MaterialIndex ) { return UserGetErrorBounds( Barycentrics, Vert0, Vert1, Vert2, Displacement0, Displacement1, Displacement2, MaterialIndex, DisplacementMaps, MappedUVs, SanitizedMaskUV); }, [&](const FVector3f Barycentrics[3], const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, int32 MaterialIndex ) { return UserGetNumSamples( Barycentrics, Vert0, Vert1, Vert2, MaterialIndex, DisplacementMaps, MappedUVs, SanitizedMaskUV); } )
464 Объявляет — const bool bHasVertexColor = Verts.Color.Num() > 0;
466 Вызывает Verts.Position.SetNumUninitialized(LerpVerts.Num())
467 Вызывает Verts.TangentX.SetNumUninitialized(LerpVerts.Num())
468 Вызывает Verts.TangentY.SetNumUninitialized(LerpVerts.Num())
469 Вызывает Verts.TangentZ.SetNumUninitialized(LerpVerts.Num())
472 Вызывает check(Verts.CurveRadius.Num() == 0)
474 Цикл — for (int32 UVCoord = 0; UVCoord < Verts.UVs.Num(); ++UVCoord)
476   Вызывает Verts.UVs[UVCoord].SetNumUninitialized(LerpVerts.Num())
479 Вызывает Verts.Color.SetNumUninitialized(bHasVertexColor ? LerpVerts.Num() : 0)
481 Цикл — for (int32 LerpIndex = 0; LerpIndex < LerpVerts.Num(); ++LerpIndex)
483   Объявляет — const FLerpVert& LerpVert = LerpVerts[LerpIndex];
484   Записывает в Verts.Position[LerpIndex] значение LerpVert.Position
485   Записывает в Verts.TangentX[LerpIndex] значение LerpVert.TangentX
486   Записывает в Verts.TangentY[LerpIndex] значение LerpVert.TangentY
487   Записывает в Verts.TangentZ[LerpIndex] значение LerpVert.TangentZ
489   Цикл — for (int32 UVCoord = 0; UVCoord < Verts.UVs.Num(); ++UVCoord)
491     Записывает в Verts.UVs[UVCoord][LerpIndex] значение LerpVert.UVs[UVCoord]
494   Если (bHasVertexColor)
496     Записывает в Verts.Color[LerpIndex] значение LerpVert.Color.ToFColor(false)
499   Обновляет VertexBounds операцией += с LerpVert.Position
502 Объявляет — uint32 Time1 = FPlatformTime::Cycles();
503 Вызывает UE_LOGF( LogStaticMesh, Log, "Adaptive tessellate [%.2fs], tris: %i", FPlatformTime::ToMilliseconds( Time1 - Time0 ) / 1000.0f, Indexes.Num() / 3 )
505 Возвращает true
```

<a id="sym-302083"></a>

## UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0102

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 285 · function

```
UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0102(int32 VertIndex)
```

Лямбда AST · строки 285–317

```
284 Захват лямбды — [&]
286 Цикл — for (int32 GuideVertIndex = 0; GuideVertIndex < Verts.Position.Num(); ++GuideVertIndex)
288   Если (SanitizedMaskUV != INDEX_NONE && Verts.UVs[SanitizedMaskUV][GuideVertIndex].Y >= 0.0f)
290     Переходит к следующей итерации — continue;
293   Объявляет — FVector3f GuideVertPos = Verts.Position[GuideVertIndex];
296   Объявляет — const bool bApplyTolerance = true;
297   Если (bApplyTolerance)
299     Объявляет — float Tolerance = 0.01f;
300     Обновляет GuideVertPos операцией /= с Tolerance
301     Записывает в GuideVertPos.X значение float(FMath::CeilToInt(GuideVertPos.X)) * Tolerance
302     Записывает в GuideVertPos.Y значение float(FMath::CeilToInt(GuideVertPos.Y)) * Tolerance
303     Записывает в GuideVertPos.Z значение float(FMath::CeilToInt(GuideVertPos.Z)) * Tolerance
306   Если (FVector3f::Distance(Verts.Position[VertIndex], GuideVertPos) < 0.1f)
308     Операция — ++VertSamples[VertIndex]
309     Обновляет VertDisplacements[VertIndex] операцией += с Verts.TangentZ[GuideVertIndex]
313 Если (VertSamples[VertIndex] > 0)
315   Вызывает VertDisplacements[VertIndex].Normalize()
```

<a id="sym-302084"></a>

## UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0202

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 403 · function

```
UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0202(const FNaniteDisplacedMeshDisplacementMap& DisplacementMap)
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — []
404 Возвращает FMath::IsWithin(DisplacementMap.UVChannel, 0, static_cast<int32>(MAX_STATIC_TEXCOORDS)) ? DisplacementMap.UVChannel : 0
```

<a id="sym-302085"></a>

## UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0302

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 413 · function

```
UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0302(const FVector3f& Barycentrics, const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, int32 MaterialIndex)
```

Лямбда AST · строки 413–424

```
408 Захват лямбды — [&]
414 Возвращает UserGetDisplacement( Barycentrics, Vert0, Vert1, Vert2, MaterialIndex, DisplacementMaps, MappedUVs, SanitizedMaskUV, Options )
```

<a id="sym-302086"></a>

## UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0402

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 433 · function

```
UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0402(const FVector3f Barycentrics[3], const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, const FVector3f& Displacement0, const FVector3f& Displacement1, const FVector3f& Displacement2, int32 MaterialIndex )
```

Лямбда AST · строки 433–446

```
425 Захват лямбды — [&]
434 Возвращает UserGetErrorBounds( Barycentrics, Vert0, Vert1, Vert2, Displacement0, Displacement1, Displacement2, MaterialIndex, DisplacementMaps, MappedUVs, SanitizedMaskUV)
```

<a id="sym-302087"></a>

## UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0502

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshAlgo.cpp, строка 452 · function

```
UE::NaniteDisplacedMesh::DisplaceNaniteMesh::__anonc46f102e0502(const FVector3f Barycentrics[3], const FLerpVert& Vert0, const FLerpVert& Vert1, const FLerpVert& Vert2, int32 MaterialIndex )
```

Лямбда AST · строки 452–462

```
447 Захват лямбды — [&]
453 Возвращает UserGetNumSamples( Barycentrics, Vert0, Vert1, Vert2, MaterialIndex, DisplacementMaps, MappedUVs, SanitizedMaskUV)
```

<a id="sym-302088"></a>

## __anon15febba60102

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 27 · function

```
__anon15febba60102()
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Вызывает FNaniteDisplacedMeshCompilingManager::Get().FinishAllCompilation()
```

<a id="sym-302089"></a>

## NaniteDisplacedMeshCompilingManagerImpl::EnsureInitializedCVars

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 34 · function

```
void NaniteDisplacedMeshCompilingManagerImpl::EnsureInitializedCVars()
```

AST · строки 34–47

```
36 Объявляет — static bool bIsInitialized = false;
38 Если (!bIsInitialized)
40   Записывает в bIsInitialized значение true
42   Вызывает AsyncCompilationHelpers::EnsureInitializedCVars( TEXT("NaniteDisplacedMesh"), CVarAsyncNaniteDisplacedMeshStandard.AsyncCompilation, CVarAsyncNaniteDisplacedMeshStandard.AsyncCompilationMaxConcurrency)
```

<a id="sym-302090"></a>

## FNaniteDisplacedMeshCompilingManager::FNaniteDisplacedMeshCompilingManager

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 50 · function

```
FNaniteDisplacedMeshCompilingManager::FNaniteDisplacedMeshCompilingManager()
```

AST · строки 50–56

```
51 Инициализирует — : Notification(MakeUnique<FAsyncCompilationNotification>(GetAssetNameFormat()))
53 Вызывает NaniteDisplacedMeshCompilingManagerImpl::EnsureInitializedCVars()
55 Записывает в PostReachabilityAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddRaw(this, &FNaniteDisplacedMeshCompilingManager::OnPostReachabilityAnalysis)
```

<a id="sym-302091"></a>

## FNaniteDisplacedMeshCompilingManager::OnPostReachabilityAnalysis

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 58 · function

```
void FNaniteDisplacedMeshCompilingManager::OnPostReachabilityAnalysis()
```

AST · строки 58–87

```
60 Если (GetNumRemainingAssets())
62   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNaniteDisplacedMeshCompilingManager::CancelUnreachableMeshes)
64   Объявляет — TArray<UNaniteDisplacedMesh*> PendingNaniteDisplacedMeshes;
65   Вызывает PendingNaniteDisplacedMeshes.Reserve(GetNumRemainingAssets())
67   Цикл — for (auto Iterator = RegisteredNaniteDisplacedMesh.CreateIterator(); Iterator; ++Iterator)
69     Объявляет — UNaniteDisplacedMesh* NaniteDisplacedMesh = Iterator->GetEvenIfUnreachable();
70     Если (NaniteDisplacedMesh && NaniteDisplacedMesh->IsUnreachable())
72       Вызывает UE_LOGF(LogNaniteDisplacedMesh, Verbose, "Cancelling nanite displaced mesh %ls compilation because it's being garbage collected", *NaniteDisplacedMesh->GetName())
74       Если (NaniteDisplacedMesh->TryCancelAsyncTasks())
76         Вызывает Iterator.RemoveCurrent()
78       Иначе
80         Вызывает PendingNaniteDisplacedMeshes.Add(NaniteDisplacedMesh)
85   Вызывает FinishCompilation(PendingNaniteDisplacedMeshes)
```

<a id="sym-302092"></a>

## FNaniteDisplacedMeshCompilingManager::GetAssetTypeName

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 89 · function

```
FName FNaniteDisplacedMeshCompilingManager::GetAssetTypeName() const
```

Возвращает результат TEXT с аргументами "UE-NaniteDisplacedMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает TEXT("UE-NaniteDisplacedMesh")
```

<a id="sym-302093"></a>

## FNaniteDisplacedMeshCompilingManager::GetAssetNameFormat

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 94 · function

```
FTextFormat FNaniteDisplacedMeshCompilingManager::GetAssetNameFormat() const
```

AST · строки 94–97

```
96 Возвращает LOCTEXT("NaniteDisplacedMeshNameFormat", "{0}|plural(one=Nanite Displaced Mesh,other=Nanite Displaced Meshes)")
```

<a id="sym-302094"></a>

## FNaniteDisplacedMeshCompilingManager::GetDependentTypeNames

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 99 · function

```
TArrayView<FName> FNaniteDisplacedMeshCompilingManager::GetDependentTypeNames() const
```

AST · строки 99–109

```
101 Объявляет — static FName DependentTypeNames[] = { // NaniteDisplacedMesh can wait on StaticMesh to finish their own compilation before compiling themselves // so they need to be processed before us. This is especially important when FinishAllCompilation is issued // so that we know once we're called that all static mesh have finished compiling. FStaticMeshCompilingManager::GetStaticAssetTypeName() };
108 Возвращает TArrayView<FName>(DependentTypeNames)
```

<a id="sym-302095"></a>

## FNaniteDisplacedMeshCompilingManager::GetBasePriority

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 111 · function

```
EQueuedWorkPriority FNaniteDisplacedMeshCompilingManager::GetBasePriority(UNaniteDisplacedMesh * InNaniteDisplacedMesh) const
```

AST · строки 111–114

```
113 Возвращает EQueuedWorkPriority::Low
```

<a id="sym-302096"></a>

## FNaniteDisplacedMeshCompilingManager::GetThreadPool

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 116 · function

```
FQueuedThreadPool * FNaniteDisplacedMeshCompilingManager::GetThreadPool() const
```

AST · строки 116–133

```
118 Объявляет — static FQueuedThreadPoolDynamicWrapper* GNaniteDisplacedMeshThreadPool = nullptr;
119 Если (GNaniteDisplacedMeshThreadPool == nullptr && FAssetCompilingManager::Get().GetThreadPool() != nullptr)
122   Записывает в GNaniteDisplacedMeshThreadPool значение new FQueuedThreadPoolDynamicWrapper(FAssetCompilingManager::Get().GetThreadPool(), -1, [](EQueuedWorkPriority) { return EQueuedWorkPriority::Low; })
124   Вызывает AsyncCompilationHelpers::BindThreadPoolToCVar( GNaniteDisplacedMeshThreadPool, CVarAsyncNaniteDisplacedMeshStandard.AsyncCompilation, CVarAsyncNaniteDisplacedMeshStandard.AsyncCompilationResume, CVarAsyncNaniteDisplacedMeshStandard.AsyncCompilationMaxConcurrency )
132 Возвращает GNaniteDisplacedMeshThreadPool
```

<a id="sym-302097"></a>

## FNaniteDisplacedMeshCompilingManager::GetThreadPool::__anon15febba60202

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 122 · function

```
FNaniteDisplacedMeshCompilingManager::GetThreadPool::__anon15febba60202(EQueuedWorkPriority)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Возвращает EQueuedWorkPriority::Low
```

<a id="sym-302098"></a>

## FNaniteDisplacedMeshCompilingManager::Shutdown

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 135 · function

```
void FNaniteDisplacedMeshCompilingManager::Shutdown()
```

AST · строки 135–162

```
137 Записывает в bHasShutdown значение true
138 Если (GetNumRemainingAssets())
140   Вызывает check(IsInGameThread())
141   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNaniteDisplacedMeshCompilingManager::Shutdown)
143   Объявляет — TArray<UNaniteDisplacedMesh*> PendingNaniteDisplacedMeshes;
144   Вызывает PendingNaniteDisplacedMeshes.Reserve(GetNumRemainingAssets())
146   Перебор — for (TWeakObjectPtr<UNaniteDisplacedMesh>& WeakNaniteDisplacedMesh : RegisteredNaniteDisplacedMesh)
148     Если (WeakNaniteDisplacedMesh.IsValid())
150       Объявляет — UNaniteDisplacedMesh* NaniteDisplacedMesh = WeakNaniteDisplacedMesh.Get();
151       Если (!NaniteDisplacedMesh->TryCancelAsyncTasks())
153         Вызывает PendingNaniteDisplacedMeshes.Add(NaniteDisplacedMesh)
158   Вызывает FinishCompilation(PendingNaniteDisplacedMeshes)
161 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostReachabilityAnalysisHandle)
```

<a id="sym-302099"></a>

## FNaniteDisplacedMeshCompilingManager::AddReferencedObjects

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 164 · function

```
void FNaniteDisplacedMeshCompilingManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами GCReferedNaniteDisplacedMesh. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает Collector.AddReferencedObjects(GCReferedNaniteDisplacedMesh)
```

<a id="sym-302100"></a>

## FNaniteDisplacedMeshCompilingManager::GetReferencerName

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 169 · function

```
FString FNaniteDisplacedMeshCompilingManager::GetReferencerName() const
```

AST · строки 169–172

```
171 Возвращает FString(TEXT("FNaniteDisplacedMeshCompilingManager"))
```

<a id="sym-302101"></a>

## FNaniteDisplacedMeshCompilingManager::UpdateCompilationNotification

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 175 · function

```
void FNaniteDisplacedMeshCompilingManager::UpdateCompilationNotification()
```

AST · строки 175–179

```
177 Вызывает TRACE_COUNTER_SET(QueuedNaniteDisplacedMeshCompilation, GetNumRemainingAssets())
178 Вызывает Notification->Update(GetNumRemainingAssets())
```

<a id="sym-302102"></a>

## FNaniteDisplacedMeshCompilingManager::PostCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 181 · function

```
void FNaniteDisplacedMeshCompilingManager::PostCompilation(TArrayView<UNaniteDisplacedMesh * const> InNaniteDisplacedMeshes)
```

AST · строки 181–210

```
183 Если (InNaniteDisplacedMeshes.Num())
185   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OnAssetPostCompileEvent)
187   Объявляет — TArray<FAssetCompileData> AssetsData;
188   Вызывает AssetsData.Reserve(InNaniteDisplacedMeshes.Num())
190   Перебор — for (UNaniteDisplacedMesh* NaniteDisplacedMesh : InNaniteDisplacedMeshes)
193     Если (!NaniteDisplacedMesh->IsUnreachable())
195       Вызывает AssetsData.Emplace(NaniteDisplacedMesh)
197       Если (FApp::CanEverRender())
199         Вызывает NaniteDisplacedMesh->InitResources()
200         Вызывает NaniteDisplacedMesh->NotifyOnRenderingDataChanged()
205   Если (AssetsData.Num())
207     Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().Broadcast(AssetsData)
```

<a id="sym-302103"></a>

## FNaniteDisplacedMeshCompilingManager::PostCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 212 · function

```
void FNaniteDisplacedMeshCompilingManager::PostCompilation(UNaniteDisplacedMesh * NaniteDisplacedMesh)
```

AST · строки 212–245

```
214 Объявляет — using namespace NaniteDisplacedMeshCompilingManagerImpl;
217 Если (!IsEngineExitRequested())
219   Вызывает check(IsInGameThread())
220   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PostCompilation)
222   Вызывает NaniteDisplacedMesh->FinishAsyncTasks()
225   Если (NaniteDisplacedMesh->IsUnreachable())
227     Завершает вызов без значения
230   Вызывает NaniteDisplacedMesh->InitResources()
231   Вызывает NaniteDisplacedMesh->NotifyOnRenderingDataChanged()
237   Если (!GExitPurge && !IsGarbageCollecting())
241     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
242     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(NaniteDisplacedMesh, EmptyPropertyChangedEvent)
```

<a id="sym-302104"></a>

## FNaniteDisplacedMeshCompilingManager::Get

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 247 · function

```
FNaniteDisplacedMeshCompilingManager & FNaniteDisplacedMeshCompilingManager::Get()
```

Границы Ctags · строки 247–251

```
249 Объявляет — static FNaniteDisplacedMeshCompilingManager Singleton;
250 Возвращает Singleton
```

<a id="sym-302105"></a>

## FNaniteDisplacedMeshCompilingManager::GetNumRemainingAssets

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 253 · function

```
int32 FNaniteDisplacedMeshCompilingManager::GetNumRemainingAssets() const
```

Возвращает результат RegisteredNaniteDisplacedMesh.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает RegisteredNaniteDisplacedMesh.Num()
```

<a id="sym-302106"></a>

## FNaniteDisplacedMeshCompilingManager::AddNaniteDisplacedMeshes

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 258 · function

```
void FNaniteDisplacedMeshCompilingManager::AddNaniteDisplacedMeshes(TArrayView<UNaniteDisplacedMesh * const> InNaniteDisplacedMeshes)
```

AST · строки 258–279

```
260 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNaniteDisplacedMeshCompilingManager::AddNaniteDisplacedMeshes)
261 Вызывает check(IsInGameThread())
263 Перебор — for (UNaniteDisplacedMesh* NaniteDisplacedMesh : InNaniteDisplacedMeshes)
265   Вызывает RegisteredNaniteDisplacedMesh.Emplace(NaniteDisplacedMesh)
266   Если (NaniteDisplacedMesh && NaniteDisplacedMesh->HasAnyFlags(RF_Transient) && !NaniteDisplacedMesh->HasAnyFlags(RF_Standalone))
274     Вызывает GCReferedNaniteDisplacedMesh.Add(NaniteDisplacedMesh)
278 Вызывает TRACE_COUNTER_SET(QueuedNaniteDisplacedMeshCompilation, GetNumRemainingAssets())
```

<a id="sym-302107"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 281 · function

```
void FNaniteDisplacedMeshCompilingManager::FinishCompilation(TArrayView<UNaniteDisplacedMesh * const> InNaniteDisplacedMeshes)
```

AST · строки 281–347

```
283 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNaniteDisplacedMeshCompilingManager::FinishCompilation)
286 Если (Algo::NoneOf(InNaniteDisplacedMeshes, &UNaniteDisplacedMesh::IsCompiling))
288   Завершает вызов без значения
291 Вызывает check(IsInGameThread())
293 Объявляет — TArray<UNaniteDisplacedMesh*> PendingNaniteDisplacedMeshes;
294 Вызывает PendingNaniteDisplacedMeshes.Reserve(InNaniteDisplacedMeshes.Num())
296 Объявляет — int32 NaniteDisplacedMeshIndex = 0;
297 Перебор — for (UNaniteDisplacedMesh* NaniteDisplacedMesh : InNaniteDisplacedMeshes)
299   Если (RegisteredNaniteDisplacedMesh.Contains(NaniteDisplacedMesh))
301     Вызывает PendingNaniteDisplacedMeshes.Emplace(NaniteDisplacedMesh)
305 Если (PendingNaniteDisplacedMeshes.Num())
307   Операция — class FCompilableNaniteDisplacedMesh : public AsyncCompilationHelpers::ICompilable { public: FCompilableNaniteDisplacedMesh(UNaniteDisplacedMesh* InNaniteDisplacedMesh) : NaniteDisplacedMesh(InNaniteDisplacedMesh) { } void Reschedule(FQueuedThreadPool* InThreadPool, EQueuedWorkPriority InPriority) { NaniteDisplacedMesh->Reschedule(InThreadPool, InPriority); } bool WaitCompletionWithTimeout(float TimeLimitSeconds) override { return NaniteDisplacedMesh->WaitForAsyncTasks(TimeLimitSeconds); } UNaniteDisplacedMesh* NaniteDisplacedMesh; FName GetName() override { return NaniteDisplacedMesh->GetOutermost()->GetFName(); } }
329   Объявляет — TArray<FCompilableNaniteDisplacedMesh> CompilableNaniteDisplacedMeshes(PendingNaniteDisplacedMeshes);
330   Объявляет — FObjectCacheContextScope ObjectCacheScope;
331   Вызывает AsyncCompilationHelpers::FinishCompilation( [&CompilableNaniteDisplacedMeshes](int32 Index) -> AsyncCompilationHelpers::ICompilable& { return CompilableNaniteDisplacedMeshes[Index]; }, CompilableNaniteDisplacedMeshes.Num(), LOCTEXT("NaniteDisplacedMeshes", "Nanite Displaced Meshes"), LogNaniteDisplacedMesh, [this](AsyncCompilationHelpers::ICompilable* Object) { UNaniteDisplacedMesh* NaniteDisplacedMesh = static_cast<FCompilableNaniteDisplacedMesh*>(Object)->NaniteDisplacedMesh; PostCompilation(NaniteDisplacedMesh); RegisteredNaniteDisplacedMesh.Remove(NaniteDisplacedMesh); GCReferedNaniteDisplacedMesh.Remove(NaniteDisplacedMesh); } )
345   Вызывает PostCompilation(PendingNaniteDisplacedMeshes)
```

<a id="sym-302108"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilation::FCompilableNaniteDisplacedMesh::FCompilableNaniteDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 310 · function

```
FNaniteDisplacedMeshCompilingManager::FinishCompilation::FCompilableNaniteDisplacedMesh::FCompilableNaniteDisplacedMesh(UNaniteDisplacedMesh * InNaniteDisplacedMesh)
```

AST · строки 310–313

```
311 Инициализирует — : NaniteDisplacedMesh(InNaniteDisplacedMesh)
312 Пустое тело функции.
```

<a id="sym-302109"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilation::FCompilableNaniteDisplacedMesh::Reschedule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 315 · function

```
void FNaniteDisplacedMeshCompilingManager::FinishCompilation::FCompilableNaniteDisplacedMesh::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

Передаёт управление NaniteDisplacedMesh->Reschedule с аргументами InThreadPool, InPriority. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает NaniteDisplacedMesh->Reschedule(InThreadPool, InPriority)
```

<a id="sym-302110"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilation::FCompilableNaniteDisplacedMesh::WaitCompletionWithTimeout

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 320 · function

```
bool FNaniteDisplacedMeshCompilingManager::FinishCompilation::FCompilableNaniteDisplacedMesh::WaitCompletionWithTimeout(float TimeLimitSeconds)
```

Возвращает результат NaniteDisplacedMesh->WaitForAsyncTasks с аргументами TimeLimitSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает NaniteDisplacedMesh->WaitForAsyncTasks(TimeLimitSeconds)
```

<a id="sym-302111"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilation::FCompilableNaniteDisplacedMesh::GetName

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 326 · function

```
FName FNaniteDisplacedMeshCompilingManager::FinishCompilation::FCompilableNaniteDisplacedMesh::GetName()
```

AST · строки 326–326

```
326 Возвращает NaniteDisplacedMesh->GetOutermost()->GetFName()
```

<a id="sym-302112"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilation::__anon15febba60302

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 332 · function

```
AsyncCompilationHelpers::ICompilable & FNaniteDisplacedMeshCompilingManager::FinishCompilation::__anon15febba60302(int32 Index)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [&CompilableNaniteDisplacedMeshes]
332 Возвращает CompilableNaniteDisplacedMeshes[Index]
```

<a id="sym-302113"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilation::__anon15febba60402

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 337 · function

```
FNaniteDisplacedMeshCompilingManager::FinishCompilation::__anon15febba60402(AsyncCompilationHelpers::ICompilable* Object)
```

Лямбда AST · строки 337–342

```
336 Захват лямбды — [this]
338 Объявляет — UNaniteDisplacedMesh* NaniteDisplacedMesh = static_cast<FCompilableNaniteDisplacedMesh*>(Object)->NaniteDisplacedMesh;
339 Вызывает PostCompilation(NaniteDisplacedMesh)
340 Вызывает RegisteredNaniteDisplacedMesh.Remove(NaniteDisplacedMesh)
341 Вызывает GCReferedNaniteDisplacedMesh.Remove(NaniteDisplacedMesh)
```

<a id="sym-302114"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilationsForGame

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 349 · function

```
void FNaniteDisplacedMeshCompilingManager::FinishCompilationsForGame()
```

AST · строки 349–352

```
350 Пустое тело функции.
```

<a id="sym-302115"></a>

## FNaniteDisplacedMeshCompilingManager::FinishAllCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 354 · function

```
void FNaniteDisplacedMeshCompilingManager::FinishAllCompilation()
```

AST с фрагментами · строки 354–374

```
356 Вызывает check(IsInGameThread())
357 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNaniteDisplacedMeshCompilingManager::FinishAllCompilation)
359 Если (GetNumRemainingAssets())
361   Объявляет — TArray<UNaniteDisplacedMesh*> PendingNaniteDisplacedMeshes;
362   Вызывает PendingNaniteDisplacedMeshes.Reserve(GetNumRemainingAssets())
364   Перебор — for (TWeakObjectPtr<UNaniteDisplacedMesh>& NaniteDisplacedMesh : RegisteredNaniteDisplacedMesh)
366     Если (NaniteDisplacedMesh.IsValid())
368       Вызывает PendingNaniteDisplacedMeshes.Add(NaniteDisplacedMesh.Get())
372   Вызывает FinishCompilation(PendingNaniteDisplacedMeshes)
```

<a id="sym-302116"></a>

## FNaniteDisplacedMeshCompilingManager::Reschedule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 376 · function

```
void FNaniteDisplacedMeshCompilingManager::Reschedule()
```

AST · строки 376–379

```
377 Пустое тело функции.
```

<a id="sym-302117"></a>

## FNaniteDisplacedMeshCompilingManager::ProcessNaniteDisplacedMeshes

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 381 · function

```
void FNaniteDisplacedMeshCompilingManager::ProcessNaniteDisplacedMeshes(bool bLimitExecutionTime,int32 MinBatchSize)
```

AST · строки 381–431

```
383 Объявляет — using namespace NaniteDisplacedMeshCompilingManagerImpl;
384 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNaniteDisplacedMeshCompilingManager::ProcessNaniteDisplacedMeshes)
385 Объявляет — const int32 NumRemainingMeshes = GetNumRemainingAssets();
387 Объявляет — const int32 MaxMeshUpdatesPerFrame = bLimitExecutionTime ? FMath::Max(64, NumRemainingMeshes / 10) : INT32_MAX;
389 Объявляет — FObjectCacheContextScope ObjectCacheScope;
390 Если (NumRemainingMeshes && NumRemainingMeshes >= MinBatchSize)
392   Объявляет — TSet<UNaniteDisplacedMesh*> NaniteDisplacedMeshesToProcess;
393   Перебор — for (TWeakObjectPtr<UNaniteDisplacedMesh>& NaniteDisplacedMesh : RegisteredNaniteDisplacedMesh)
395     Если (NaniteDisplacedMesh.IsValid())
397       Вызывает NaniteDisplacedMeshesToProcess.Add(NaniteDisplacedMesh.Get())
402   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessFinishedNaniteDisplacedMeshes)
404   Объявляет — const double TickStartTime = FPlatformTime::Seconds();
406   Объявляет — TSet<TWeakObjectPtr<UNaniteDisplacedMesh>> NaniteDisplacedMeshesToPostpone;
407   Объявляет — TArray<UNaniteDisplacedMesh*> ProcessedNaniteDisplacedMeshes;
408   Если (NaniteDisplacedMeshesToProcess.Num())
410     Перебор — for (UNaniteDisplacedMesh* NaniteDisplacedMesh : NaniteDisplacedMeshesToProcess)
412       Объявляет — const bool bHasMeshUpdateLeft = ProcessedNaniteDisplacedMeshes.Num() <= MaxMeshUpdatesPerFrame;
413       Если (bHasMeshUpdateLeft && NaniteDisplacedMesh->IsAsyncTaskComplete())
415         Вызывает PostCompilation(NaniteDisplacedMesh)
416         Вызывает ProcessedNaniteDisplacedMeshes.Add(NaniteDisplacedMesh)
417         Вызывает GCReferedNaniteDisplacedMesh.Remove(NaniteDisplacedMesh)
419       Иначе
421         Вызывает NaniteDisplacedMeshesToPostpone.Emplace(NaniteDisplacedMesh)
426   Записывает в RegisteredNaniteDisplacedMesh значение MoveTemp(NaniteDisplacedMeshesToPostpone)
428   Вызывает PostCompilation(ProcessedNaniteDisplacedMeshes)
```

<a id="sym-302118"></a>

## FNaniteDisplacedMeshCompilingManager::ProcessAsyncTasks

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.cpp, строка 433 · function

```
void FNaniteDisplacedMeshCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 433–443

```
435 Объявляет — FObjectCacheContextScope ObjectCacheScope;
436 Вызывает FinishCompilationsForGame()
438 Вызывает Reschedule()
440 Вызывает ProcessNaniteDisplacedMeshes(bLimitExecutionTime)
442 Вызывает UpdateCompilationNotification()
```

<a id="sym-302119"></a>

## FNaniteDisplacedMeshCompilingManager::Get

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 19 · prototype

```
FNaniteDisplacedMeshCompilingManager & FNaniteDisplacedMeshCompilingManager::Get()
```

[Разбор связанной реализации](symbols-0303.md#sym-302104)

<a id="sym-302120"></a>

## FNaniteDisplacedMeshCompilingManager::GetNumRemainingAssets

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 24 · prototype

```
int32 FNaniteDisplacedMeshCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302105)

Комментарий исходника

```
Returns the number of outstanding compilations.
```

<a id="sym-302121"></a>

## FNaniteDisplacedMeshCompilingManager::AddNaniteDisplacedMeshes

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 29 · prototype

```
void FNaniteDisplacedMeshCompilingManager::AddNaniteDisplacedMeshes(TArrayView<UNaniteDisplacedMesh * const> InNaniteDisplacedMeshes)
```

[Разбор связанной реализации](symbols-0303.md#sym-302106)

Комментарий исходника

```
Queue nanite displaced meshes to be compiled asynchronously so they are monitored.
```

<a id="sym-302122"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 34 · prototype

```
void FNaniteDisplacedMeshCompilingManager::FinishCompilation(TArrayView<UNaniteDisplacedMesh * const> InNaniteDisplacedMeshes)
```

[Разбор связанной реализации](symbols-0303.md#sym-302107)

Комментарий исходника

```
Blocks until completion of the requested nanite displaced meshes.
```

<a id="sym-302123"></a>

## FNaniteDisplacedMeshCompilingManager::FinishAllCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 39 · prototype

```
void FNaniteDisplacedMeshCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-0303.md#sym-302115)

Комментарий исходника

```
Blocks until completion of all async nanite displaced mesh compilation.
```

<a id="sym-302124"></a>

## FNaniteDisplacedMeshCompilingManager::GetBasePriority

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 44 · prototype

```
EQueuedWorkPriority FNaniteDisplacedMeshCompilingManager::GetBasePriority(UNaniteDisplacedMesh * InNaniteDisplacedMeshes) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302095)

Комментарий исходника

```
Returns the priority at which the given nanite displaced mesh should be scheduled.
```

<a id="sym-302125"></a>

## FNaniteDisplacedMeshCompilingManager::GetThreadPool

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 49 · prototype

```
FQueuedThreadPool * FNaniteDisplacedMeshCompilingManager::GetThreadPool() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302096)

Комментарий исходника

```
Returns the thread pool where nanite displaced mesh compilation should be scheduled.
```

<a id="sym-302126"></a>

## FNaniteDisplacedMeshCompilingManager::Shutdown

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 54 · prototype

```
void FNaniteDisplacedMeshCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-0303.md#sym-302098)

Комментарий исходника

```
Cancel any pending work and blocks until it is safe to shut down.
```

<a id="sym-302127"></a>

## FNaniteDisplacedMeshCompilingManager::AddReferencedObjects

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 57 · prototype

```
void FNaniteDisplacedMeshCompilingManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0303.md#sym-302099)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-302128"></a>

## FNaniteDisplacedMeshCompilingManager::GetReferencerName

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 58 · prototype

```
FString FNaniteDisplacedMeshCompilingManager::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302100)

<a id="sym-302129"></a>

## FNaniteDisplacedMeshCompilingManager::FNaniteDisplacedMeshCompilingManager

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 64 · prototype

```
FNaniteDisplacedMeshCompilingManager::FNaniteDisplacedMeshCompilingManager()
```

[Разбор связанной реализации](symbols-0303.md#sym-302090)

<a id="sym-302130"></a>

## FNaniteDisplacedMeshCompilingManager::GetAssetTypeName

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 66 · prototype

```
FName FNaniteDisplacedMeshCompilingManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302092)

<a id="sym-302131"></a>

## FNaniteDisplacedMeshCompilingManager::GetAssetNameFormat

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 67 · prototype

```
FTextFormat FNaniteDisplacedMeshCompilingManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302093)

<a id="sym-302132"></a>

## FNaniteDisplacedMeshCompilingManager::GetDependentTypeNames

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 68 · prototype

```
TArrayView<FName> FNaniteDisplacedMeshCompilingManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302094)

<a id="sym-302133"></a>

## FNaniteDisplacedMeshCompilingManager::ProcessAsyncTasks

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 71 · prototype

```
void FNaniteDisplacedMeshCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-0303.md#sym-302118)

Комментарий исходника

```
Called once per frame, fetches completed tasks and applies them to the scene.
```

<a id="sym-302134"></a>

## FNaniteDisplacedMeshCompilingManager::FinishCompilationsForGame

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 81 · prototype

```
void FNaniteDisplacedMeshCompilingManager::FinishCompilationsForGame()
```

[Разбор связанной реализации](symbols-0303.md#sym-302114)

<a id="sym-302135"></a>

## FNaniteDisplacedMeshCompilingManager::Reschedule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 82 · prototype

```
void FNaniteDisplacedMeshCompilingManager::Reschedule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302116)

<a id="sym-302136"></a>

## FNaniteDisplacedMeshCompilingManager::ProcessNaniteDisplacedMeshes

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 83 · prototype

```
void FNaniteDisplacedMeshCompilingManager::ProcessNaniteDisplacedMeshes(bool bLimitExecutionTime,int32 MinBatchSize=1)
```

[Разбор связанной реализации](symbols-0303.md#sym-302117)

<a id="sym-302137"></a>

## FNaniteDisplacedMeshCompilingManager::UpdateCompilationNotification

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 84 · prototype

```
void FNaniteDisplacedMeshCompilingManager::UpdateCompilationNotification()
```

[Разбор связанной реализации](symbols-0303.md#sym-302101)

<a id="sym-302138"></a>

## FNaniteDisplacedMeshCompilingManager::PostCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 86 · prototype

```
void FNaniteDisplacedMeshCompilingManager::PostCompilation(TArrayView<UNaniteDisplacedMesh * const> InNaniteDisplacedMeshes)
```

[Разбор связанной реализации](symbols-0303.md#sym-302102)

<a id="sym-302139"></a>

## FNaniteDisplacedMeshCompilingManager::PostCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 87 · prototype

```
void FNaniteDisplacedMeshCompilingManager::PostCompilation(UNaniteDisplacedMesh * InNaniteDisplacedMesh)
```

[Разбор связанной реализации](symbols-0303.md#sym-302103)

<a id="sym-302140"></a>

## FNaniteDisplacedMeshCompilingManager::OnPostReachabilityAnalysis

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshCompiler.h, строка 89 · prototype

```
void FNaniteDisplacedMeshCompilingManager::OnPostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-0303.md#sym-302091)

<a id="sym-302141"></a>

## __anon64c549fe0102

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 16 · function

```
__anon64c549fe0102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — []
17 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-302142"></a>

## UNaniteDisplacedMeshComponent::PostLoad

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 22 · function

```
void UNaniteDisplacedMeshComponent::PostLoad()
```

AST · строки 22–32

```
24 Вызывает Super::PostLoad()
26 Ветка препроцессора — #if WITH_EDITOR
27   Если (GIsEditor)
29     Вызывает BindCallback()
```

<a id="sym-302143"></a>

## UNaniteDisplacedMeshComponent::BeginDestroy

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 34 · function

```
void UNaniteDisplacedMeshComponent::BeginDestroy()
```

AST · строки 34–41

```
36 Ветка препроцессора — #if WITH_EDITOR
37   Вызывает UnbindCallback()
40 Вызывает Super::BeginDestroy()
```

<a id="sym-302144"></a>

## UNaniteDisplacedMeshComponent::OnRegister

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 43 · function

```
void UNaniteDisplacedMeshComponent::OnRegister()
```

Передаёт управление Super::OnRegister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Super::OnRegister()
```

<a id="sym-302145"></a>

## UNaniteDisplacedMeshComponent::TickComponent

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 48 · function

```
void UNaniteDisplacedMeshComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

Передаёт управление Super::TickComponent с аргументами DeltaTime, TickType, ThisTickFunction. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-302146"></a>

## UNaniteDisplacedMeshComponent::GetNaniteResources

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 53 · function

```
const Nanite::FResources * UNaniteDisplacedMeshComponent::GetNaniteResources() const
```

AST · строки 53–74

```
57 Если (GRenderNaniteDisplacedMesh == 0)
59   Возвращает nullptr
62 Если (IsValid(DisplacedMesh) && DisplacedMesh->HasValidNaniteData())
64   Возвращает DisplacedMesh->GetNaniteData()
68 Если (GetStaticMesh() && GetStaticMesh()->GetRenderData())
70   Возвращает GetStaticMesh()->GetRenderData()->NaniteResourcesPtr.Get()
73 Возвращает nullptr
```

<a id="sym-302147"></a>

## UNaniteDisplacedMeshComponent::CreateSceneProxy

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 76 · function

```
FPrimitiveSceneProxy * UNaniteDisplacedMeshComponent::CreateSceneProxy()
```

Возвращает результат Super::CreateSceneProxy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает Super::CreateSceneProxy()
```

<a id="sym-302148"></a>

## UNaniteDisplacedMeshComponent::PreEditChange

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 85 · function

```
void UNaniteDisplacedMeshComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 85–97

```
87 Если (GIsEditor)
89   Объявляет — const FName PropertyName = PropertyAboutToChange ? PropertyAboutToChange->GetFName() : NAME_None;
90   Если (PropertyName == NAME_DisplacedMesh)
92     Вызывает UnbindCallback()
96 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-302149"></a>

## UNaniteDisplacedMeshComponent::PostEditChangeProperty

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 99 · function

```
void UNaniteDisplacedMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 99–112

```
101 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
103 Если (GIsEditor)
105   Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
107   Если (PropertyName == NAME_DisplacedMesh)
109     Вызывает BindCallback()
```

<a id="sym-302150"></a>

## UNaniteDisplacedMeshComponent::PostEditUndo

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 114 · function

```
void UNaniteDisplacedMeshComponent::PostEditUndo()
```

Передаёт управление Super::PostEditUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает Super::PostEditUndo()
```

<a id="sym-302151"></a>

## UNaniteDisplacedMeshComponent::OnRebuild

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 119 · function

```
void UNaniteDisplacedMeshComponent::OnRebuild()
```

Передаёт управление MarkRenderStateDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает MarkRenderStateDirty()
```

<a id="sym-302152"></a>

## UNaniteDisplacedMeshComponent::UnbindCallback

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 124 · function

```
void UNaniteDisplacedMeshComponent::UnbindCallback()
```

AST · строки 124–130

```
126 Если (DisplacedMesh)
128   Вызывает DisplacedMesh->UnregisterOnRenderingDataChanged(this)
```

<a id="sym-302153"></a>

## UNaniteDisplacedMeshComponent::BindCallback

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshComponent.cpp, строка 132 · function

```
void UNaniteDisplacedMeshComponent::BindCallback()
```

AST · строки 132–140

```
134 Если (DisplacedMesh)
136   Вызывает DisplacedMesh->RegisterOnRenderingDataChanged( UNaniteDisplacedMesh::FOnRebuild::CreateUObject(this, &UNaniteDisplacedMeshComponent::OnRebuild) )
```

<a id="sym-302154"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogNaniteDisplacedMesh)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-302155"></a>

## FNaniteDisplacedMeshModule::StartupModule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshModule.cpp, строка 15 · function

```
void FNaniteDisplacedMeshModule::StartupModule()
```

AST · строки 15–20

```
17 Ветка препроцессора — #if WITH_EDITOR
18   Вызывает FAssetCompilingManager::Get().RegisterManager(&FNaniteDisplacedMeshCompilingManager::Get())
```

<a id="sym-302156"></a>

## FNaniteDisplacedMeshModule::ShutdownModule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshModule.cpp, строка 22 · function

```
void FNaniteDisplacedMeshModule::ShutdownModule()
```

AST · строки 22–27

```
24 Ветка препроцессора — #if WITH_EDITOR
25   Вызывает FAssetCompilingManager::Get().UnregisterManager(&FNaniteDisplacedMeshCompilingManager::Get())
```

<a id="sym-302157"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Private/NaniteDisplacedMeshModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FNaniteDisplacedMeshModule,NaniteDisplacedMesh)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-302158"></a>

## FNaniteDisplacedMeshDisplacementMap::operator ==

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 50 · prototype

```
bool FNaniteDisplacedMeshDisplacementMap::operator ==(const FNaniteDisplacedMeshDisplacementMap & Other) const
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-302159"></a>

## FNaniteDisplacedMeshDisplacementMap::operator !=

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 51 · prototype

```
bool FNaniteDisplacedMeshDisplacementMap::operator !=(const FNaniteDisplacedMeshDisplacementMap & Other) const
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-302160"></a>

## FNaniteDisplacedMeshDisplacementMap::IsEquivalent

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 53 · function

```
bool FNaniteDisplacedMeshDisplacementMap::IsEquivalent(const FNaniteDisplacedMeshDisplacementMap & Other) const
```

AST · строки 53–61

```
55 Если (GenerateDisplacement())
57   Возвращает *this == Other
60 Возвращает !Other.GenerateDisplacement()
```

<a id="sym-302161"></a>

## FNaniteDisplacedMeshDisplacementMap::GenerateDisplacement

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 63 · function

```
bool FNaniteDisplacedMeshDisplacementMap::GenerateDisplacement() const
```

AST · строки 63–66

```
65 Возвращает Texture && Magnitude > 0.f
```

<a id="sym-302162"></a>

## FNaniteDisplacedMeshParams::FNaniteDisplacedMeshParams

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 87 · function

```
FNaniteDisplacedMeshParams::FNaniteDisplacedMeshParams()
```

AST · строки 87–90

```
88 Инициализирует — : BaseMesh(nullptr) , RelativeError(0.03f)
90 Пустое тело функции.
```

<a id="sym-302163"></a>

## FNaniteDisplacedMeshParams::operator ==

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 92 · prototype

```
bool FNaniteDisplacedMeshParams::operator ==(const FNaniteDisplacedMeshParams & Other) const
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-302164"></a>

## FNaniteDisplacedMeshParams::operator !=

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 93 · prototype

```
bool FNaniteDisplacedMeshParams::operator !=(const FNaniteDisplacedMeshParams & Other) const
```

Явное объявление · строки 93–93

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-302165"></a>

## FNaniteDisplacedMeshParams::IsEquivalent

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 95 · function

```
bool FNaniteDisplacedMeshParams::IsEquivalent(const FNaniteDisplacedMeshParams & Other) const
```

AST · строки 95–113

```
97 Если (BaseMesh != Other.BaseMesh || RelativeError != Other.RelativeError || DisplacementMaps.Num() != Other.DisplacementMaps.Num())
101   Возвращает false
104 Цикл — for (int32 i = 0; i < DisplacementMaps.Num(); i++)
106   Если (!DisplacementMaps[i].IsEquivalent(Other.DisplacementMaps[i]))
108     Возвращает false
112 Возвращает true
```

<a id="sym-302166"></a>

## FNaniteDisplacedMeshParams::ClearInvalidAssetsForDisplacement

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 115 · prototype

```
UE_API void FNaniteDisplacedMeshParams::ClearInvalidAssetsForDisplacement()
```

[Разбор связанной реализации](symbols-0303.md#sym-302046)

<a id="sym-302167"></a>

## FNaniteDisplacedMeshParams::IsDisplacementRequired

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 120 · prototype

```
UE_API bool FNaniteDisplacedMeshParams::IsDisplacementRequired() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302047)

Комментарий исходника

```
Does the settings would result in the creation of some rendering data
```

<a id="sym-302168"></a>

## FNaniteDisplacedMeshParams::CanUseAssetForDisplacement

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 122 · prototype

```
UE_API bool FNaniteDisplacedMeshParams::CanUseAssetForDisplacement(const UObject * InAsset)
```

[Разбор связанной реализации](symbols-0303.md#sym-302048)

<a id="sym-302169"></a>

## FValidatedNaniteDisplacedMeshParams::FValidatedNaniteDisplacedMeshParams

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 130 · function

```
FValidatedNaniteDisplacedMeshParams::FValidatedNaniteDisplacedMeshParams(const FNaniteDisplacedMeshParams & InParams)
```

AST · строки 130–134

```
131 Инициализирует — : ValidatedParams(InParams)
133 Вызывает ValidatedParams.ClearInvalidAssetsForDisplacement()
```

<a id="sym-302170"></a>

## FValidatedNaniteDisplacedMeshParams::FValidatedNaniteDisplacedMeshParams

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 136 · function

```
FValidatedNaniteDisplacedMeshParams::FValidatedNaniteDisplacedMeshParams(FNaniteDisplacedMeshParams && InParams)
```

AST · строки 136–140

```
137 Инициализирует — : ValidatedParams(MoveTemp(InParams))
139 Вызывает ValidatedParams.ClearInvalidAssetsForDisplacement()
```

<a id="sym-302171"></a>

## FValidatedNaniteDisplacedMeshParams::IsDisplacementRequired

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 145 · prototype

```
UE_API bool FValidatedNaniteDisplacedMeshParams::IsDisplacementRequired() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302049)

Комментарий исходника

```
Does the settings would result in the creation of some rendering data
```

<a id="sym-302172"></a>

## FValidatedNaniteDisplacedMeshParams::operator const FNaniteDisplacedMeshParams&

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 147 · function

```
FValidatedNaniteDisplacedMeshParams::operator const FNaniteDisplacedMeshParams&() const
```

Границы Ctags · строки 147–150

```
149 Возвращает ValidatedParams
```

<a id="sym-302173"></a>

## FValidatedNaniteDisplacedMeshParams::ConvertToNaniteDisplacedMeshParams

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 153 · function

```
FNaniteDisplacedMeshParams FValidatedNaniteDisplacedMeshParams::ConvertToNaniteDisplacedMeshParams()
```

Возвращает результат MoveTemp с аргументами ValidatedParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает MoveTemp(ValidatedParams)
```

<a id="sym-302174"></a>

## UNaniteDisplacedMesh::UNaniteDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 180 · prototype

```
UE_API UNaniteDisplacedMesh::UNaniteDisplacedMesh(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0303.md#sym-302050)

<a id="sym-302175"></a>

## UNaniteDisplacedMesh::Serialize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 182 · prototype

```
UE_API void UNaniteDisplacedMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0303.md#sym-302051)

<a id="sym-302176"></a>

## UNaniteDisplacedMesh::PostLoad

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 183 · prototype

```
UE_API void UNaniteDisplacedMesh::PostLoad()
```

[Разбор связанной реализации](symbols-0303.md#sym-302052)

<a id="sym-302177"></a>

## UNaniteDisplacedMesh::BeginDestroy

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 184 · prototype

```
UE_API void UNaniteDisplacedMesh::BeginDestroy()
```

[Разбор связанной реализации](symbols-0303.md#sym-302053)

<a id="sym-302178"></a>

## UNaniteDisplacedMesh::IsReadyForFinishDestroy

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 185 · prototype

```
UE_API bool UNaniteDisplacedMesh::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0303.md#sym-302054)

<a id="sym-302179"></a>

## UNaniteDisplacedMesh::NeedsLoadForTargetPlatform

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 186 · prototype

```
UE_API bool UNaniteDisplacedMesh::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302055)

<a id="sym-302180"></a>

## UNaniteDisplacedMesh::InitResources

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 188 · prototype

```
UE_API void UNaniteDisplacedMesh::InitResources()
```

[Разбор связанной реализации](symbols-0303.md#sym-302056)

<a id="sym-302181"></a>

## UNaniteDisplacedMesh::ReleaseResources

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 189 · prototype

```
UE_API void UNaniteDisplacedMesh::ReleaseResources()
```

[Разбор связанной реализации](symbols-0303.md#sym-302057)

<a id="sym-302182"></a>

## UNaniteDisplacedMesh::HasValidNaniteData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 191 · prototype

```
UE_API bool UNaniteDisplacedMesh::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302058)

<a id="sym-302183"></a>

## UNaniteDisplacedMesh::GetNaniteData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 193 · function

```
Nanite::FResources * UNaniteDisplacedMesh::GetNaniteData()
```

Возвращает результат Data.ResourcesPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает Data.ResourcesPtr.Get()
```

<a id="sym-302184"></a>

## UNaniteDisplacedMesh::GetNaniteData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 198 · function

```
const Nanite::FResources * UNaniteDisplacedMesh::GetNaniteData() const
```

Возвращает результат Data.ResourcesPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает Data.ResourcesPtr.Get()
```

<a id="sym-302185"></a>

## UNaniteDisplacedMesh::GetMeshSections

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 203 · function

```
const Nanite::FMeshDataSectionArray & UNaniteDisplacedMesh::GetMeshSections() const
```

Границы Ctags · строки 203–206

```
205 Возвращает Data.MeshSections
```

<a id="sym-302186"></a>

## UNaniteDisplacedMesh::PostEditChangeProperty

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 209 · prototype

```
UE_API void UNaniteDisplacedMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0303.md#sym-302059)

<a id="sym-302187"></a>

## UNaniteDisplacedMesh::BeginCacheForCookedPlatformData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 210 · prototype

```
UE_API void UNaniteDisplacedMesh::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0303.md#sym-302060)

<a id="sym-302188"></a>

## UNaniteDisplacedMesh::IsCachedCookedPlatformDataLoaded

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 211 · prototype

```
UE_API bool UNaniteDisplacedMesh::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0303.md#sym-302061)

<a id="sym-302189"></a>

## UNaniteDisplacedMesh::ClearAllCachedCookedPlatformData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 212 · prototype

```
UE_API void UNaniteDisplacedMesh::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-0303.md#sym-302062)

<a id="sym-302190"></a>

## UNaniteDisplacedMesh::IsCompiling

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 215 · prototype

```
UE_API bool UNaniteDisplacedMesh::IsCompiling() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302070)

Комментарий исходника

```
Returns whether or not the asset is currently being compiled
```

<a id="sym-302191"></a>

## UNaniteDisplacedMesh::TryCancelAsyncTasks

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 220 · prototype

```
UE_API bool UNaniteDisplacedMesh::TryCancelAsyncTasks()
```

[Разбор связанной реализации](symbols-0303.md#sym-302071)

Комментарий исходника

```
Try to cancel any pending async tasks.
 Returns true if there is no more async tasks pending, false otherwise.
```

<a id="sym-302192"></a>

## UNaniteDisplacedMesh::IsAsyncTaskComplete

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 223 · prototype

```
UE_API bool UNaniteDisplacedMesh::IsAsyncTaskComplete() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302073)

Комментарий исходника

```
Returns false if there is currently an async task running
```

<a id="sym-302193"></a>

## UNaniteDisplacedMesh::WaitForAsyncTasks

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 229 · prototype

```
UE_API bool UNaniteDisplacedMesh::WaitForAsyncTasks(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-0303.md#sym-302072)

Комментарий исходника

```
Wait until all async tasks are complete, up to a time limit
Returns true if all tasks are completed
```

<a id="sym-302194"></a>

## UNaniteDisplacedMesh::FinishAsyncTasks

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 232 · prototype

```
UE_API void UNaniteDisplacedMesh::FinishAsyncTasks()
```

[Разбор связанной реализации](symbols-0303.md#sym-302069)

Комментарий исходника

```
Make sure all async tasks are completed before returning
```

<a id="sym-302195"></a>

## UNaniteDisplacedMesh::Reschedule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 236 · prototype

```
UE_API void UNaniteDisplacedMesh::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-0303.md#sym-302074)

<a id="sym-302196"></a>

## UNaniteDisplacedMesh::CreateDerivedDataKeyHash

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 262 · prototype

```
UE_API FIoHash UNaniteDisplacedMesh::CreateDerivedDataKeyHash(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0303.md#sym-302067)

<a id="sym-302197"></a>

## UNaniteDisplacedMesh::BeginCacheDerivedData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 263 · prototype

```
UE_API FIoHash UNaniteDisplacedMesh::BeginCacheDerivedData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0303.md#sym-302068)

<a id="sym-302198"></a>

## UNaniteDisplacedMesh::PollCacheDerivedData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 264 · prototype

```
UE_API bool UNaniteDisplacedMesh::PollCacheDerivedData(const FIoHash & KeyHash) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302075)

<a id="sym-302199"></a>

## UNaniteDisplacedMesh::EndCacheDerivedData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 265 · prototype

```
UE_API void UNaniteDisplacedMesh::EndCacheDerivedData(const FIoHash & KeyHash)
```

[Разбор связанной реализации](symbols-0303.md#sym-302076)

<a id="sym-302200"></a>

## UNaniteDisplacedMesh::CacheDerivedData

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 268 · prototype

```
UE_API FNaniteData & UNaniteDisplacedMesh::CacheDerivedData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0303.md#sym-302077)

Комментарий исходника

```
Synchronously cache and return derived data for the target platform.
```

<a id="sym-302201"></a>

## UNaniteDisplacedMesh::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 274 · prototype

```
UNaniteDisplacedMesh::DECLARE_MULTICAST_DELEGATE(FOnNaniteDisplacedMeshRenderingDataChanged)
```

Явное объявление · строки 274–274

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNaniteDisplacedMeshRenderingDataChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-302202"></a>

## UNaniteDisplacedMesh::RegisterOnRenderingDataChanged

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 281 · prototype

```
UE_API FDelegateHandle UNaniteDisplacedMesh::RegisterOnRenderingDataChanged(const FOnRebuild & Delegate)
```

[Разбор связанной реализации](symbols-0303.md#sym-302063)

<a id="sym-302203"></a>

## UNaniteDisplacedMesh::UnregisterOnRenderingDataChanged

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 282 · prototype

```
UE_API void UNaniteDisplacedMesh::UnregisterOnRenderingDataChanged(FDelegateUserObject Unregister)
```

[Разбор связанной реализации](symbols-0303.md#sym-302064)

<a id="sym-302204"></a>

## UNaniteDisplacedMesh::UnregisterOnRenderingDataChanged

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 283 · prototype

```
UE_API void UNaniteDisplacedMesh::UnregisterOnRenderingDataChanged(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0303.md#sym-302065)

<a id="sym-302205"></a>

## UNaniteDisplacedMesh::NotifyOnRenderingDataChanged

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 285 · prototype

```
UE_API void UNaniteDisplacedMesh::NotifyOnRenderingDataChanged()
```

[Разбор связанной реализации](symbols-0303.md#sym-302066)

<a id="sym-302206"></a>

## UNaniteDisplacedMesh::DECLARE_EVENT_OneParam

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMesh.h, строка 291 · prototype

```
UNaniteDisplacedMesh::DECLARE_EVENT_OneParam(UNaniteDisplacedMesh,FOnNaniteDisplacmentMeshDependenciesChanged,UNaniteDisplacedMesh *)
```

Явное объявление · строки 291–291

```
Объявляет событие. Аргументы объявления — (UNaniteDisplacedMesh,FOnNaniteDisplacmentMeshDependenciesChanged,UNaniteDisplacedMesh *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-302207"></a>

## UE::NaniteDisplacedMesh::DisplaceNaniteMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshAlgo.h, строка 24 · prototype

```
bool UE::NaniteDisplacedMesh::DisplaceNaniteMesh(const FNaniteDisplacedMeshParams & Parameters,FMeshBuildVertexData & Verts,TArray<uint32> & Indexes,TArray<int32> & MaterialIndexes,FBounds3f & VertexBounds,EDisplacementOptions Options=EDisplacementOptions::None)
```

[Разбор связанной реализации](symbols-0303.md#sym-302082)

<a id="sym-302208"></a>

## DisplaceNaniteMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshAlgo.h, строка 48 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool DisplaceNaniteMesh(const FNaniteDisplacedMeshParams & Parameters,const uint32 NumTextureCoord,FMeshBuildVertexData & Verts,TArray<uint32> & Indexes,TArray<int32> & MaterialIndexes,FBounds3f & VertexBounds,EDisplaceNaniteMeshOptions::Type Options=EDisplaceNaniteMeshOptions::None)
```

AST · строки 48–65

```
58 Возвращает UE::NaniteDisplacedMesh::DisplaceNaniteMesh( Parameters, Verts, Indexes, MaterialIndexes, VertexBounds, static_cast<UE::NaniteDisplacedMesh::EDisplacementOptions>(Options))
```

<a id="sym-302209"></a>

## UNaniteDisplacedMeshComponent::PostLoad

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 22 · prototype

```
UE_API void UNaniteDisplacedMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0303.md#sym-302142)

<a id="sym-302210"></a>

## UNaniteDisplacedMeshComponent::BeginDestroy

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 24 · prototype

```
UE_API void UNaniteDisplacedMeshComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0303.md#sym-302143)

<a id="sym-302211"></a>

## UNaniteDisplacedMeshComponent::TickComponent

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 26 · prototype

```
UE_API void UNaniteDisplacedMeshComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0303.md#sym-302145)

<a id="sym-302212"></a>

## UNaniteDisplacedMeshComponent::OnRegister

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 27 · prototype

```
UE_API void UNaniteDisplacedMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0303.md#sym-302144)

<a id="sym-302213"></a>

## UNaniteDisplacedMeshComponent::GetNaniteResources

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 29 · prototype

```
UE_API const Nanite::FResources * UNaniteDisplacedMeshComponent::GetNaniteResources() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302146)

<a id="sym-302214"></a>

## UNaniteDisplacedMeshComponent::CreateSceneProxy

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 31 · prototype

```
UE_API FPrimitiveSceneProxy * UNaniteDisplacedMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0303.md#sym-302147)

<a id="sym-302215"></a>

## UNaniteDisplacedMeshComponent::PreEditChange

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 34 · prototype

```
UE_API void UNaniteDisplacedMeshComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0303.md#sym-302148)

<a id="sym-302216"></a>

## UNaniteDisplacedMeshComponent::PostEditChangeProperty

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 35 · prototype

```
UE_API void UNaniteDisplacedMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0303.md#sym-302149)

<a id="sym-302217"></a>

## UNaniteDisplacedMeshComponent::PostEditUndo

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 36 · prototype

```
UE_API void UNaniteDisplacedMeshComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0303.md#sym-302150)

<a id="sym-302218"></a>

## UNaniteDisplacedMeshComponent::OnRebuild

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 38 · prototype

```
UE_API void UNaniteDisplacedMeshComponent::OnRebuild()
```

[Разбор связанной реализации](symbols-0303.md#sym-302151)

<a id="sym-302219"></a>

## UNaniteDisplacedMeshComponent::UnbindCallback

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 46 · prototype

```
void UNaniteDisplacedMeshComponent::UnbindCallback()
```

[Разбор связанной реализации](symbols-0303.md#sym-302152)

<a id="sym-302220"></a>

## UNaniteDisplacedMeshComponent::BindCallback

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMesh/Public/NaniteDisplacedMeshComponent.h, строка 47 · prototype

```
void UNaniteDisplacedMeshComponent::BindCallback()
```

[Разбор связанной реализации](symbols-0303.md#sym-302153)

<a id="sym-302221"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetName

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/AssetTypeActions_NaniteDisplacedMesh.cpp, строка 8 · function

```
FText FAssetTypeActions_NaniteDisplacedMesh::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Name", "Nanite Displaced Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает LOCTEXT("Name", "Nanite Displaced Mesh")
```

<a id="sym-302222"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetSupportedClass

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/AssetTypeActions_NaniteDisplacedMesh.cpp, строка 13 · function

```
UClass * FAssetTypeActions_NaniteDisplacedMesh::GetSupportedClass() const
```

Возвращает результат UNaniteDisplacedMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает UNaniteDisplacedMesh::StaticClass()
```

<a id="sym-302223"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetTypeColor

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/AssetTypeActions_NaniteDisplacedMesh.cpp, строка 18 · function

```
FColor FAssetTypeActions_NaniteDisplacedMesh::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 127, 40. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FColor(255, 127, 40)
```

<a id="sym-302224"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetActions

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/AssetTypeActions_NaniteDisplacedMesh.cpp, строка 23 · function

```
void FAssetTypeActions_NaniteDisplacedMesh::GetActions(const TArray<UObject * > & InObjects,class FMenuBuilder & MenuBuilder)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-302225"></a>

## FAssetTypeActions_NaniteDisplacedMesh::OpenAssetEditor

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/AssetTypeActions_NaniteDisplacedMesh.cpp, строка 27 · function

```
void FAssetTypeActions_NaniteDisplacedMesh::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

Передаёт управление FSimpleAssetEditor::CreateEditor с аргументами EToolkitMode::Standalone, EditWithinLevelEditor, InObjects. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, EditWithinLevelEditor, InObjects)
```

<a id="sym-302226"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetCategories

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/AssetTypeActions_NaniteDisplacedMesh.cpp, строка 32 · function

```
uint32 FAssetTypeActions_NaniteDisplacedMesh::GetCategories()
```

AST · строки 32–35

```
34 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-302227"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetAssetDescription

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/AssetTypeActions_NaniteDisplacedMesh.cpp, строка 37 · function

```
FText FAssetTypeActions_NaniteDisplacedMesh::GetAssetDescription(const struct FAssetData & AssetData) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FText::GetEmpty()
```

<a id="sym-302228"></a>

## UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::GatherEditorOnlyPluginMounts

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 44 · function

```
TArray<FString> UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::GatherEditorOnlyPluginMounts()
```

AST · строки 44–99

```
46 Объявляет — TArray<FString> Mounts;
47 Ветка препроцессора — #if WITH_EDITOR
48   Объявляет — TSet<FString> EditorOnlyPluginNames;
50   Перебор — for (const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetEnabledPlugins())
52     Объявляет — bool bEditorOnly = false;
53     Если (const TSharedPtr<FJsonObject>& DescriptorJson = Plugin->GetDescriptorJson())
55       Вызывает DescriptorJson->TryGetBoolField(TEXT("EditorOnly"), bEditorOnly)
57     Если (bEditorOnly)
59       Вызывает EditorOnlyPluginNames.Add(Plugin->GetName())
63   Если (const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject())
65     Перебор — for (const FPluginReferenceDescriptor& PluginRef : Project->Plugins)
67       Если (PluginRef.bEnabled && !PluginRef.IsEnabledForTarget(EBuildTargetType::Client) && !PluginRef.IsEnabledForTarget(EBuildTargetType::Server))
71         Вызывает EditorOnlyPluginNames.Add(PluginRef.Name)
76   Вызывает Mounts.Reserve(EditorOnlyPluginNames.Num())
77   Перебор — for (const FString& PluginName : EditorOnlyPluginNames)
79     Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
81       Если (Plugin->CanContainContent())
85         Объявляет — FString Mount = Plugin->GetMountedAssetPath();
86         Цикл с условием — while (Mount.EndsWith(TEXT("/")))
88           Вызывает Mount.LeftChopInline(1, EAllowShrinking::No)
90         Если (!Mount.IsEmpty())
92           Вызывает Mounts.Add(MoveTemp(Mount))
98 Возвращает Mounts
```

<a id="sym-302229"></a>

## UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::GatherNeverCookPackagePathPrefixes

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 105 · function

```
TArray<FString> UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::GatherNeverCookPackagePathPrefixes()
```

AST · строки 105–133

```
107 Объявляет — TArray<FString> Prefixes;
108 Объявляет — const UProjectPackagingSettings* PackagingSettings = GetDefault<UProjectPackagingSettings>();
109 Если (!PackagingSettings)
111   Возвращает Prefixes
113 Вызывает Prefixes.Reserve(PackagingSettings->DirectoriesToNeverCook.Num())
114 Перебор — for (const FDirectoryPath& Dir : PackagingSettings->DirectoriesToNeverCook)
116   Если (Dir.Path.IsEmpty())
118     Переходит к следующей итерации — continue;
120   Объявляет — FString LongPackagePath = Dir.Path.StartsWith(TEXT("/")) ? Dir.Path : FString(TEXT("/Game/")) + Dir.Path;
123   Цикл с условием — while (LongPackagePath.EndsWith(TEXT("/")))
125     Вызывает LongPackagePath.LeftChopInline(1, EAllowShrinking::No)
127   Если (!LongPackagePath.IsEmpty())
129     Вызывает Prefixes.Add(MoveTemp(LongPackagePath))
132 Возвращает Prefixes
```

<a id="sym-302230"></a>

## UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::PackagePathHasPrefix

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 137 · function

```
bool UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::PackagePathHasPrefix(const FString & PackagePath,const FString & Prefix)
```

AST · строки 137–144

```
139 Если (PackagePath.Len() < Prefix.Len() || !PackagePath.StartsWith(Prefix, ESearchCase::IgnoreCase))
141   Возвращает false
143 Возвращает PackagePath.Len() == Prefix.Len() || PackagePath[Prefix.Len()] == TEXT('/')
```

<a id="sym-302231"></a>

## UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::ShouldSkipPackage

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 149 · function

```
bool UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::ShouldSkipPackage(FName PackageName,const TArray<FString> & EditorOnlyPluginMounts,const TArray<FString> & NeverCookPackagePathPrefixes)
```

AST · строки 149–174

```
154 Если (PackageName.IsNone())
156   Возвращает false
158 Объявляет — const FString PackagePath = PackageName.ToString();
159 Перебор — for (const FString& Prefix : NeverCookPackagePathPrefixes)
161   Если (PackagePathHasPrefix(PackagePath, Prefix))
163     Возвращает true
166 Перебор — for (const FString& Mount : EditorOnlyPluginMounts)
168   Если (PackagePathHasPrefix(PackagePath, Mount))
170     Возвращает true
173 Возвращает false
```

<a id="sym-302232"></a>

## UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::ShouldLoadLevel

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 176 · function

```
bool UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::ShouldLoadLevel(const FAssetData & LevelAssetData,const TSet<FTopLevelAssetPath> & ImportToLookFor)
```

AST · строки 176–221

```
178 Если (ImportToLookFor.IsEmpty())
180   Возвращает true
183 Если (ULevel::GetIsLevelUsingExternalActorsFromAsset(LevelAssetData))
185   Возвращает true
194 Если (UPackage* Package = LoadPackage(nullptr, *LevelAssetData.PackageName.ToString(), LOAD_Verify | LOAD_NoVerify))
196   Объявляет — FLinkerLoad* LinkerLoad = Package->GetLinker();
199   Записывает в LinkerLoad->LoadFlags значение LOAD_None
201   Перебор — for (const FObjectImport& Dependency : LinkerLoad->ImportMap)
203     Если (Dependency.OuterIndex.IsImport() && !Dependency.ObjectName.IsNone())
205       Объявляет — const FObjectImport& PackageDependency = LinkerLoad->ImportMap[Dependency.OuterIndex.ToImport()];
206       Если (PackageDependency.OuterIndex.IsNull())
208         Объявляет — FTopLevelAssetPath Import(PackageDependency.ObjectName, Dependency.ObjectName);
211         Если (ImportToLookFor.Contains(Import))
213           Возвращает true
220 Возвращает false
```

<a id="sym-302233"></a>

## UGenerateNaniteDisplacedMeshCommandlet::IsRunning

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 225 · function

```
bool UGenerateNaniteDisplacedMeshCommandlet::IsRunning()
```

AST · строки 225–230

```
227 Объявляет — static UClass* ThisCommandlet = StaticClass();
228 Объявляет — static UClass* RunningCommandlet = GetRunningCommandletClass();
229 Возвращает RunningCommandlet != nullptr && RunningCommandlet->IsChildOf(ThisCommandlet)
```

<a id="sym-302234"></a>

## UGenerateNaniteDisplacedMeshCommandlet::Main

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 232 · function

```
int32 UGenerateNaniteDisplacedMeshCommandlet::Main(const FString & CmdLineParams)
```

AST с фрагментами · строки 232–691

```
234 Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
235 Объявляет — bool bSuccess = true;
237 Записывает в WritableFoldersPermission значение IAssetTools::Get().GetWritableFolderPermissionList()
238 Если (!WritableFoldersPermission->HasFiltering())
240   Вызывает WritableFoldersPermission.Reset()
244 Объявляет — TArray<FString> Tokens, Switches;
245 Объявляет — TMap<FString, FString> Params;
246 Вызывает ParseCommandLine(*CmdLineParams, Tokens, Switches, Params)
247 Объявляет — const FString CollectionFilter = Params.FindRef(TEXT("GNDMCollectionFilter"));
248 Объявляет — const FString SubmitWithDescription = Params.FindRef(TEXT("GNDMSubmitWithDescription"));
249 Объявляет — const FString ActorClassPathFilterString = Params.FindRef(TEXT("GNDMActorClassPathFilter"));
250 Объявляет — const bool bDeleteUnused = Switches.Contains(TEXT("GNDMDeleteUnused"));
251 Объявляет — const FString MapsPackageFilter = Params.FindRef(TEXT("Map"));
252 Записывает в bSaveModifiedActor значение Switches.Contains(TEXT("GNDMSaveModifiedActors"))
254 Объявляет — FPackageSourceControlHelper SourceControlHelper;
255 Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Revision control enabled: %ls", SourceControlHelper.UseSourceControl() ? TEXT("true") : TEXT("false"))
257 Объявляет — FARFilter Filter;
258 Вызывает Filter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName())
259 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
260 Если (!CollectionFilter.IsEmpty())
262   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Use collection filter: %ls", *CollectionFilter)
264   Объявляет — ICollectionManager& CollectionManager = FCollectionManagerModule::GetModule().Get();
265   Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
266   Объявляет — FName CollectionName;
267   Объявляет — ECollectionShareType::Type ShareType = ECollectionShareType::CST_All;
268   Если (CollectionManager.TryParseCollectionPath(CollectionFilter, &CollectionContainer, &CollectionName, &ShareType))
270     Вызывает CollectionContainer->GetObjectsInCollection(CollectionName, ShareType, Filter.SoftObjectPaths, ECollectionRecursionFlags::SelfAndChildren)
274 Если (!MapsPackageFilter.IsEmpty())
276   Объявляет — TArray<FStringView> MapPackages;
277   Вызывает UE::String::ParseTokens(FStringView(MapsPackageFilter), TEXT('+'), MapPackages, UE::String::EParseTokensOptions::SkipEmpty | UE::String::EParseTokensOptions::Trim)
279   Вызывает Filter.PackageNames.Reserve(MapPackages.Num())
280   Перебор — for (const FStringView& MapPackage : MapPackages)
282     Вызывает Filter.PackageNames.Add(FName(MapPackage))
286 Объявляет — TArray<FTopLevelAssetPath> ClassesPathForActor;
287 Если (!ActorClassPathFilterString.IsEmpty())
289   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Use actor class path filter: %ls", *ActorClassPathFilterString)
290   Объявляет — FStringView Argument = ActorClassPathFilterString;
291   Объявляет — TArray<FStringView> ActorClassesString;
292   Вызывает UE::String::ParseTokens(Argument, TEXT(","), ActorClassesString, UE::String::EParseTokensOptions::SkipEmpty | UE::String::EParseTokensOptions::Trim)
294   Вызывает ClassesPathForActor.Reserve(ActorClassesString.Num())
295   Перебор — for (const FStringView& ClassString : ActorClassesString)
297     Вызывает ClassesPathForActor.Emplace(ClassString)
302 Объявляет — int32 ValueInMB;
303 Если (GConfig->GetInt(TEXT("CookSettings"), TEXT("MemoryMinFreeVirtual"), ValueInMB, GEditorIni))
305   Записывает в ValueInMB значение FMath::Max(ValueInMB, 0)
306   Записывает в MemoryMinFreeVirtual значение ValueInMB * 1024ULL * 1024ULL
307   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Loaded MemoryMinFreeVirtual from CookSettings (%d MiB)", ValueInMB)
310 Если (GConfig->GetInt(TEXT("CookSettings"), TEXT("MemoryMaxUsedVirtual"), ValueInMB, GEditorIni))
312   Записывает в ValueInMB значение FMath::Max(ValueInMB, 0)
313   Записывает в MemoryMaxUsedVirtual значение ValueInMB * 1024ULL * 1024ULL
314   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Loaded MemoryMaxUsedVirtual from CookSettings (%d MiB)", ValueInMB)
317 Если (GConfig->GetInt(TEXT("CookSettings"), TEXT("MemoryMinFreePhysical"), ValueInMB, GEditorIni))
319   Записывает в ValueInMB значение FMath::Max(ValueInMB, 0)
320   Записывает в MemoryMinFreePhysical значение ValueInMB * 1024ULL * 1024ULL
321   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Loaded MemoryMinFreePhysical from CookSettings (%d MiB)", ValueInMB)
324 Если (GConfig->GetInt(TEXT("CookSettings"), TEXT("MemoryMaxUsedPhysical"), ValueInMB, GEditorIni))
326   Записывает в ValueInMB значение FMath::Max(ValueInMB, 0)
327   Записывает в MemoryMaxUsedPhysical значение ValueInMB * 1024ULL * 1024ULL
328   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Loaded MemoryMaxUsedPhysical from CookSettings (%d MiB)", ValueInMB)
331 Объявляет — IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
340 Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Searching all assets (this may take a while)...")
343 Вызывает AssetRegistry.SearchAllAssets(true)
347 Перебор — for (const FSoftObjectPath& SoftObjectPaths : Filter.SoftObjectPaths)
349   Вызывает AssetRegistry.WaitForPackage(SoftObjectPaths.GetLongPackageName())
352 Объявляет — TArray<FAssetData> LevelAssets;
353 Вызывает AssetRegistry.GetAssets(Filter, LevelAssets)
357 Объявляет — const TArray<FString> EditorOnlyPluginMounts = UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::GatherEditorOnlyPluginMounts();
358 Объявляет — const TArray<FString> NeverCookPackagePathPrefixes = UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::GatherNeverCookPackagePathPrefixes();
359 Если (EditorOnlyPluginMounts.Num() > 0)
361   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Excluding content from %d editor-only plugin(s):\n\t%ls", EditorOnlyPluginMounts.Num(), *FString::Join(EditorOnlyPluginMounts, TEXT("\n\t")))
363 Если (NeverCookPackagePathPrefixes.Num() > 0)
365   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Excluding content from %d DirectoriesToNeverCook entry(ies):\n\t%ls", NeverCookPackagePathPrefixes.Num(), *FString::Join(NeverCookPackagePathPrefixes, TEXT("\n\t")))
368 Объявляет — const int32 PreFilterCount = LevelAssets.Num();
369 Вызывает LevelAssets.RemoveAll([&EditorOnlyPluginMounts, &NeverCookPackagePathPrefixes](const FAssetData& LevelAsset) { if (UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::ShouldSkipPackage(LevelAsset.PackageName, EditorOnlyPluginMounts, NeverCookPackagePathPrefixes)) { UE_LOGF(LogNaniteDisplacedMesh, Verbose, "Skipping editor-only/NeverCook level: %ls", *LevelAsset.PackageName.ToString()); return true; } return false; })
378 Если (const int32 RemovedCount = PreFilterCount - LevelAssets.Num(); RemovedCount > 0)
380   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Excluded %d editor-only/NeverCook level(s) from the primary scan list", RemovedCount)
385 Объявляет — TArray<FAssetData> LevelAssetsAddedByDependencies;
387 Объявляет — TSet<FName> StopSearchAt;
388 Вызывает StopSearchAt.Reserve(LevelAssets.Num())
389 Перебор — for (const FAssetData& LevelAsset : LevelAssets)
391   Вызывает StopSearchAt.Add(LevelAsset.PackageName)
394 Объявляет — TSet<FName> DependenciesToProcess;
395 Объявляет — TArray<FName> CurrentDependencies;
396 Объявляет — UE::AssetRegistry::FDependencyQuery QueryFlags;
397 Записывает в QueryFlags.Required значение UE::AssetRegistry::EDependencyProperty::Game | UE::AssetRegistry::EDependencyProperty::Build
398 Перебор — for (const FAssetData& LevelAsset : LevelAssets)
401   Вызывает AssetRegistry.GetDependencies(LevelAsset.PackageName, CurrentDependencies, UE::AssetRegistry::EDependencyCategory::Package, QueryFlags)
402   Цикл с условием — while (!CurrentDependencies.IsEmpty())
404     Объявляет — FName DependendPackageName = CurrentDependencies.Pop(EAllowShrinking::No);
405     Если (!StopSearchAt.Contains(DependendPackageName))
407       Вызывает StopSearchAt.Add(DependendPackageName)
410       Если (UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::ShouldSkipPackage(DependendPackageName, EditorOnlyPluginMounts, NeverCookPackagePathPrefixes))
412         Вызывает UE_LOGF(LogNaniteDisplacedMesh, Verbose, "Skipping editor-only/NeverCook dependency: %ls", *DependendPackageName.ToString())
413         Переходит к следующей итерации — continue;
415       Вызывает DependenciesToProcess.Add(DependendPackageName)
416       Вызывает AssetRegistry.WaitForPackage(DependendPackageName.ToString())
417       Вызывает AssetRegistry.GetDependencies(DependendPackageName, CurrentDependencies, UE::AssetRegistry::EDependencyCategory::Package, QueryFlags)
428 Вызывает AssetRegistry.WaitForCompletion()
429 Объявляет — FARFilter WorldFilter;
430 Вызывает WorldFilter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName())
431 Записывает в WorldFilter.bIncludeOnlyOnDiskAssets значение true
432 Объявляет — TArray<FAssetData> AllLevels;
433 Вызывает AssetRegistry.GetAssets(WorldFilter, AllLevels)
435 Объявляет — TSet<FName> AlreadyScannedReferences;
436 Объявляет — TSet<FName> LevelsName;
437 Вызывает LevelsName.Reserve(AllLevels.Num())
438 Перебор — for (const FAssetData& LevelAsset : AllLevels)
440   Вызывает LevelsName.Add(LevelAsset.PackageName)
443 Объявляет — FString ExternalActorFolder(TEXT("/__ExternalActors__/"));
444 Объявляет — FString ExternalObjectFolder(TEXT("/__ExternalObjects__/"));
445 Объявляет — UE::AssetRegistry::FDependencyQuery WorkAroundQueryFlags;
450 Перебор — for (const FAssetData& LevelAsset : AllLevels)
452   Если (StopSearchAt.Contains(LevelAsset.PackageName))
454     Переходит к следующей итерации — continue;
456   Если (UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::ShouldSkipPackage(LevelAsset.PackageName, EditorOnlyPluginMounts, NeverCookPackagePathPrefixes))
458     Переходит к следующей итерации — continue;
461   Объявляет — TArray<FName> LevelReferencers;
462   Вызывает AssetRegistry.GetReferencers(LevelAsset.PackageName, LevelReferencers, UE::AssetRegistry::EDependencyCategory::Package, WorkAroundQueryFlags)
463   Перебор — for (const FName& LevelReference : LevelReferencers)
465     Если (StopSearchAt.Contains(LevelReference))
467       Вызывает DependenciesToProcess.Add(LevelAsset.PackageName)
468       Вызывает StopSearchAt.Add(LevelAsset.PackageName)
469       Выходит из ближайшего цикла или switch — break;
472     Если (AlreadyScannedReferences.Contains(LevelReference))
474       Переходит к следующей итерации — continue;
478     Объявляет — bool bHasAddedLevelToDependenciesToProcess = false;
480     Объявляет — FString LevelReferenceAsString = LevelReference.ToString();
481     Если (LevelReferenceAsString.Contains(ExternalActorFolder) || LevelReferenceAsString.Contains(ExternalObjectFolder))
483       Объявляет — TArray<FName> Dependencies;
484       Вызывает AssetRegistry.GetDependencies(LevelReference, Dependencies, UE::AssetRegistry::EDependencyCategory::Package, WorkAroundQueryFlags)
485       Перебор — for (const FName& Dependency : Dependencies)
488         Если (StopSearchAt.Contains(Dependency) && LevelsName.Contains(Dependency))
490           Записывает в bHasAddedLevelToDependenciesToProcess значение true
491           Вызывает DependenciesToProcess.Add(LevelAsset.PackageName)
492           Выходит из ближайшего цикла или switch — break;
496       Если (bHasAddedLevelToDependenciesToProcess)
498         Вызывает StopSearchAt.Add(LevelReference)
499         Выходит из ближайшего цикла или switch — break;
501       Иначе
503         Вызывает AlreadyScannedReferences.Add(LevelReference)
510 Объявляет — FARFilter DependenciesFilter;
511 Вызывает DependenciesFilter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName())
512 Записывает в DependenciesFilter.bIncludeOnlyOnDiskAssets значение true
513 Записывает в DependenciesFilter.PackageNames значение DependenciesToProcess.Array()
514 Вызывает AssetRegistry.GetAssets(DependenciesFilter, LevelAssetsAddedByDependencies)
519 Объявляет — FARFilter ActorsARFilter;
520 Записывает в ActorsARFilter.ClassPaths значение MoveTemp(ClassesPathForActor)
521 Записывает в ActorsARFilter.bRecursiveClasses значение true
522 Записывает в ActorsARFilter.bIncludeOnlyOnDiskAssets значение true
523 Вызывает AssetRegistry.CompileFilter(ActorsARFilter, PreCompiledActorsFilter)
527 Объявляет — TArray<FAssetData> Redirectors;
528 Вызывает AssetRegistry.GetAssetsByClass(UObjectRedirector::StaticClass()->GetClassPathName(), Redirectors)
529 Перебор — for (const FAssetData& Redirector : Redirectors)
531   Объявляет — FSoftObjectPath RedirectedPath = AssetRegistry.GetRedirectedObjectPath(Redirector.GetSoftObjectPath());
532   Объявляет — FTopLevelAssetPath RedirectedPathAsTopLevelAsset(RedirectedPath.GetAssetPath());
533   Если (PreCompiledActorsFilter.ClassPaths.Contains(RedirectedPathAsTopLevelAsset))
535     Вызывает PreCompiledActorsFilter.ClassPaths.Add(FTopLevelAssetPath(Redirector.PackageName, Redirector.AssetName))
540 Объявляет — FNaniteDisplacedMeshEditorModule& Module = FNaniteDisplacedMeshEditorModule::GetModule();
541 Вызывает Module.OverrideNaniteDisplacedMeshLink.BindUObject(this, &UGenerateNaniteDisplacedMeshCommandlet::OnLinkDisplacedMesh)
543 Объявляет — const int32 LevelCount = LevelAssets.Num() + LevelAssetsAddedByDependencies.Num();
544 Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Processing %d level(s)...", LevelCount)
546 Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Processing %d level(s) from the original query...", LevelAssets.Num())
547 Объявляет — uint32 LevelIndex = 0;
548 Перебор — for (const FAssetData& LevelAsset : LevelAssets)
550   Операция — ++LevelIndex
551   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "-------------------------------------------------------------------")
552   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Process Level: %ls (%d/%d)", *LevelAsset.GetSoftObjectPath().ToString(), LevelIndex, LevelCount)
553   Вызывает LoadLevel(LevelAsset)
556 Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Processing the %d dependencies of the level(s) ...", LevelAssetsAddedByDependencies.Num())
558 Перебор — for (const FAssetData& LevelAsset : LevelAssetsAddedByDependencies)
560   Операция — ++LevelIndex
561   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "-------------------------------------------------------------------")
562   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Process Level: %ls (%d/%d)", *LevelAsset.GetSoftObjectPath().ToString(), LevelIndex, LevelCount)
563   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "This level was added because it's a dependency of one of the processed level(s)")
564   Вызывает LoadLevel(LevelAsset)
567 Вызывает Module.OverrideNaniteDisplacedMeshLink.Unbind()
569 Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "======================= All levels processed ======================")
570 Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Linked %d unique mesh(es)", LinkedPackageNames.Num())
572 Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "-------------------------------------------------------------------")
574 Если (LinkedPackageFolders.Num() > 0)
576   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Find existing meshes (with prefix %ls) in %d folder(s):\n\t%ls", LinkedDisplacedMeshAssetNamePrefix, LinkedPackageFolders.Num(), *FString::Join(LinkedPackageFolders, TEXT("\n\t")))
578   Объявляет — const TSet<FString> ExistingPackageNames = GetPackagesInFolders(LinkedPackageFolders, LinkedDisplacedMeshAssetNamePrefix);
579   Объявляет — const TSet<FString> UnusedPackageNames = ExistingPackageNames.Difference(LinkedPackageNames);
581   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "-------------------------------------------------------------------")
583   Если (ExistingPackageNames.Num() > 0)
585     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Found %d existing mesh(es):\n\t%ls", ExistingPackageNames.Num(), *FString::Join(ExistingPackageNames, TEXT("\n\t")))
587   Иначе
589     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "No existing meshes found")
592   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "-------------------------------------------------------------------")
595   Объявляет — TArray<FString> AddedPackageNamesAsArray = AddedPackageNames.Array();
596   Если (AddedPackageNames.Num() > 0)
599     Вызывает SourceControlHelper.AddToSourceControl(AddedPackageNamesAsArray)
600     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Found %d added mesh(es):\n\t%ls", AddedPackageNames.Num(), *FString::Join(AddedPackageNames, TEXT("\n\t")))
602   Иначе
604     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "No added meshes found")
607   Объявляет — TArray<FString> OtherAddedPackagesAsArray = AddedOtherPackages.Array();
608   Если (OtherAddedPackagesAsArray.Num())
611     Вызывает SourceControlHelper.AddToSourceControl(OtherAddedPackagesAsArray)
612     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Modified %d Actor(s) or Level(s):\n\t%ls", OtherAddedPackagesAsArray.Num(), *FString::Join(OtherAddedPackagesAsArray, TEXT("\n\t")))
615   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "-------------------------------------------------------------------")
617   Если (UnusedPackageNames.Num() > 0)
619     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Found %d unused mesh(es):\n\t%ls", UnusedPackageNames.Num(), *FString::Join(UnusedPackageNames, TEXT("\n\t")))
621   Иначе
623     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "No unused meshes found")
626   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "-------------------------------------------------------------------")
628   Объявляет — TArray<FString> DeletedFilenames;
629   Если (bDeleteUnused)
631     Объявляет — const TArray<FString> PackagesToDelete = UnusedPackageNames.Array();
632     Вызывает DeletedFilenames.Append(SourceControlHelpers::PackageFilenames(PackagesToDelete))
634     Если (PackagesToDelete.Num() > 0)
636       Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Deleting %d unused mesh(es)...", PackagesToDelete.Num())
637       Если (!SourceControlHelper.Delete(PackagesToDelete))
639         Вызывает UE_LOGF(LogNaniteDisplacedMesh, Error, "Failed to delete unused meshes!")
640         Записывает в bSuccess значение false
643     Иначе
645       Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "No unused meshes to delete")
648     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "-------------------------------------------------------------------")
651   Если (bSuccess && !SubmitWithDescription.IsEmpty())
653     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Use submit description: %ls", *SubmitWithDescription)
655     Объявляет — TArray<FString> SubmitFilenames = SourceControlHelpers::PackageFilenames(AddedPackageNamesAsArray);
656     Вызывает SubmitFilenames.Append(DeletedFilenames)
658     Если (SubmitFilenames.Num() > 0)
660       Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Submitting %d changed mesh(es)...", SubmitFilenames.Num())
661       Если (!SourceControlHelpers::CheckInFiles(SubmitFilenames, SubmitWithDescription))
663         Вызывает UE_LOGF(LogNaniteDisplacedMesh, Error, "Failed to submit changed meshes!")
664         Записывает в bSuccess значение false
667     Иначе
669       Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "No changed meshes to submit")
672     Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "-------------------------------------------------------------------")
675 Иначе
677   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "No meshes linked in processed levels")
680 Вызывает CollectGarbage(RF_NoFlags)
682 Объявляет — const FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
683 Вызывает UE_LOG(LogNaniteDisplacedMesh, Display, TEXT("Peak virtual memory usage: %" UINT64_FMT " MiB"), MemoryStats.PeakUsedVirtual / (1024 * 1024))
684 Вызывает UE_LOG(LogNaniteDisplacedMesh, Display, TEXT("Peak physical memory usage: %" UINT64_FMT " MiB"), MemoryStats.PeakUsedPhysical / (1024 * 1024))
686 Объявляет — const uint64 EndTime = FPlatformTime::Cycles64();
687 Объявляет — const int64 DurationInSeconds = FMath::CeilToInt(FPlatformTime::ToSeconds64(EndTime - StartTime));
688 Вызывает UE_LOG(LogNaniteDisplacedMesh, Display, TEXT("Commandlet duration: %" INT64_FMT " second(s)"), DurationInSeconds)
690 Возвращает bSuccess ? 0 : 1
```

<a id="sym-302235"></a>

## UGenerateNaniteDisplacedMeshCommandlet::Main::__anonb584b9610102

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 370 · function

```
UGenerateNaniteDisplacedMeshCommandlet::Main::__anonb584b9610102(const FAssetData& LevelAsset)
```

Лямбда AST · строки 370–377

```
369 Захват лямбды — [&EditorOnlyPluginMounts, &NeverCookPackagePathPrefixes]
371 Если (UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::ShouldSkipPackage(LevelAsset.PackageName, EditorOnlyPluginMounts, NeverCookPackagePathPrefixes))
373   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Verbose, "Skipping editor-only/NeverCook level: %ls", *LevelAsset.PackageName.ToString())
374   Возвращает true
376 Возвращает false
```

<a id="sym-302236"></a>

## UGenerateNaniteDisplacedMeshCommandlet::OnLinkDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 693 · function

```
UNaniteDisplacedMesh * UGenerateNaniteDisplacedMeshCommandlet::OnLinkDisplacedMesh(UNaniteDisplacedMesh * ExistingDisplacedMesh,FValidatedNaniteDisplacedMeshParams && InParameters,const FNaniteDisplacedMeshLinkParameters & InLinkParameters)
```

AST · строки 693–725

```
695 Объявляет — FNaniteDisplacedMeshEditorModule& Module = FNaniteDisplacedMeshEditorModule::GetModule();
696 Вызывает Module.OverrideNaniteDisplacedMeshLink.Unbind()
698 Объявляет — bool bCreatedNewAsset = false;
699 Объявляет — FNaniteDisplacedMeshLinkParameters ModifiedLinkParameter = InLinkParameters;
700 Записывает в ModifiedLinkParameter.bOutCreatedNewMesh значение &bCreatedNewAsset
701 Записывает в ModifiedLinkParameter.LinkDisplacedMeshAssetSetting значение ELinkDisplacedMeshAssetSetting::LinkAgainstPersistentAsset
702 Объявляет — UNaniteDisplacedMesh* NaniteDisplacedMesh = LinkDisplacedMeshAsset(ExistingDisplacedMesh, MoveTemp(InParameters), ModifiedLinkParameter);
703 Если (InLinkParameters.bOutCreatedNewMesh)
705   Записывает в *InLinkParameters.bOutCreatedNewMesh значение bCreatedNewAsset
708 Если (NaniteDisplacedMesh != nullptr)
710   Объявляет — const FString PackageName = NaniteDisplacedMesh->GetPackage()->GetPathName();
711   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Linked mesh: %ls", *PackageName)
713   Вызывает LinkedPackageNames.Add(PackageName)
714   Вызывает LinkedPackageFolders.Emplace(InLinkParameters.DisplacedMeshFolder)
716   Если (bCreatedNewAsset)
718     Вызывает AddedPackageNames.Add(PackageName)
719     Вызывает PackagesToSave.Add(NaniteDisplacedMesh->GetPackage())
723 Вызывает Module.OverrideNaniteDisplacedMeshLink.BindUObject(this, &UGenerateNaniteDisplacedMeshCommandlet::OnLinkDisplacedMesh)
724 Возвращает NaniteDisplacedMesh
```

<a id="sym-302237"></a>

## UGenerateNaniteDisplacedMeshCommandlet::LoadLevel

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 727 · function

```
void UGenerateNaniteDisplacedMeshCommandlet::LoadLevel(const FAssetData & AssetData)
```

AST · строки 727–814

```
729 Если (AssetData.GetClass() != UWorld::StaticClass())
731   Завершает вызов без значения
734 Если (!UE::NaniteDisplacedMesh::Private::GenerateNaniteDisplacedMesh::ShouldLoadLevel(AssetData, PreCompiledActorsFilter.ClassPaths))
736   Завершает вызов без значения
739 Объявляет — TSet<FName> LoadTags;
741 Вызывает LoadTags.Add(ULevel::DontLoadExternalObjectsTag)
744 Объявляет — FLinkerInstancingContext InstancingContext(MoveTemp(LoadTags));
745 Вызывает LoadPackage(nullptr, *AssetData.PackageName.ToString(), LOAD_None, nullptr, &InstancingContext)
748 Объявляет — UWorld* World = Cast<UWorld>(AssetData.GetAsset(LoadTags));
749 Если (World == nullptr)
751   Завершает вызов без значения
754 Вызывает World->AddToRoot()
757 Если (const ULevel* PersistentLevel = World->PersistentLevel)
759   Если (PersistentLevel->bUseExternalActors)
761     Объявляет — const FString ExternalActorsPath = ULevel::GetExternalActorsPath(AssetData.PackageName.ToString());
763     Объявляет — IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
767     Объявляет — FARFilter ActorsPathFilter;
768     Вызывает ActorsPathFilter.PackagePaths.Add(FName(*ExternalActorsPath))
769     Записывает в ActorsPathFilter.bRecursivePaths значение true
770     Записывает в ActorsPathFilter.bIncludeOnlyOnDiskAssets значение true
771     Объявляет — FARCompiledFilter CompiledActorsPathFilter;
772     Вызывает AssetRegistry.CompileFilter(ActorsPathFilter, CompiledActorsPathFilter)
774     Записывает в PreCompiledActorsFilter.PackagePaths значение MoveTemp(CompiledActorsPathFilter.PackagePaths)
775     Вызывает AssetRegistry.EnumerateAssets(PreCompiledActorsFilter, [this](const FAssetData& AssetData) { // This will load the actor and the commandlet will capture the emitted linking events. UObject* Asset = AssetData.GetAsset(); if (bSaveModifiedActor && Asset) { UPackage* AssetPackage = Asset->GetPackage(); if (AssetPackage && AssetPackage->IsDirty()) { PackagesToSave.Add(AssetPackage); AddedOtherPackages.Add(AssetPackage->GetPathName()); } } FreeMemoryIfNeeded(); return true; })
794   Иначе
796     Если (bSaveModifiedActor)
798       Если (UPackage* LevelPackage = PersistentLevel->GetPackage())
800         Если (LevelPackage->IsDirty())
802           Вызывает PackagesToSave.Add(LevelPackage)
803           Вызывает AddedOtherPackages.Add(LevelPackage->GetPathName())
808     Вызывает FreeMemoryIfNeeded()
812 Вызывает SavePackages()
813 Вызывает World->RemoveFromRoot()
```

<a id="sym-302238"></a>

## UGenerateNaniteDisplacedMeshCommandlet::LoadLevel::__anonb584b9610202

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 776 · function

```
UGenerateNaniteDisplacedMeshCommandlet::LoadLevel::__anonb584b9610202(const FAssetData& AssetData)
```

Лямбда AST · строки 776–792

```
775 Захват лямбды — [this]
778 Объявляет — UObject* Asset = AssetData.GetAsset();
780 Если (bSaveModifiedActor && Asset)
782   Объявляет — UPackage* AssetPackage = Asset->GetPackage();
783   Если (AssetPackage && AssetPackage->IsDirty())
785     Вызывает PackagesToSave.Add(AssetPackage)
786     Вызывает AddedOtherPackages.Add(AssetPackage->GetPathName())
790 Вызывает FreeMemoryIfNeeded()
791 Возвращает true
```

<a id="sym-302239"></a>

## UGenerateNaniteDisplacedMeshCommandlet::SavePackages

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 816 · function

```
void UGenerateNaniteDisplacedMeshCommandlet::SavePackages()
```

AST · строки 816–821

```
818 Объявляет — TArray<UPackage*> PackagesToSaveAsArray = PackagesToSave.Array();
819 Вызывает PackagesToSave.Reset()
820 Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSaveAsArray, /*bOnlyDirty=*/ false)
```

<a id="sym-302240"></a>

## UGenerateNaniteDisplacedMeshCommandlet::FreeMemoryIfNeeded

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 823 · function

```
void UGenerateNaniteDisplacedMeshCommandlet::FreeMemoryIfNeeded()
```

AST · строки 823–831

```
825 Если (ShouldFreeMemory())
828   Вызывает SavePackages()
829   Вызывает CollectGarbage(RF_NoFlags)
```

<a id="sym-302241"></a>

## UGenerateNaniteDisplacedMeshCommandlet::ShouldFreeMemory

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 833 · function

```
bool UGenerateNaniteDisplacedMeshCommandlet::ShouldFreeMemory() const
```

AST · строки 833–861

```
835 Объявляет — const FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
836 Если (MemoryMinFreeVirtual > 0 && MemoryStats.AvailableVirtual < MemoryMinFreeVirtual)
838   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Low virtual memory available (%lld MiB). kicking GC.", MemoryStats.AvailableVirtual / 1024 / 1024)
839   Возвращает true
842 Если (MemoryMinFreePhysical > 0 && MemoryStats.AvailablePhysical < MemoryMinFreePhysical)
844   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Low physical memory available (%lld MiB). kicking GC.", MemoryStats.AvailablePhysical / 1024 / 1024)
845   Возвращает true
848 Если (MemoryMaxUsedVirtual > 0 && MemoryStats.UsedVirtual > MemoryMaxUsedVirtual)
850   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "High virtual memory usage (%lld MiB). kicking GC.", MemoryStats.UsedVirtual / 1024 / 1024)
851   Возвращает true
854 Если (MemoryMaxUsedPhysical > 0 && MemoryStats.UsedPhysical > MemoryMaxUsedPhysical)
856   Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "High physical memory usage (%lld MiB). kicking GC.", MemoryStats.UsedPhysical / 1024 / 1024)
857   Возвращает true
860 Возвращает false
```

<a id="sym-302242"></a>

## UGenerateNaniteDisplacedMeshCommandlet::GetPackagesInFolders

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 863 · function

```
TSet<FString> UGenerateNaniteDisplacedMeshCommandlet::GetPackagesInFolders(const TSet<FString> & Folders,const FString & NamePrefix)
```

AST · строки 863–882

```
865 Объявляет — TSet<FString> PackageNames;
866 Объявляет — const IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
868 Перебор — for (const FString& Folder : Folders)
870   Объявляет — TArray<FAssetData> Assets;
871   Вызывает AssetRegistry.GetAssetsByPath(*Folder, Assets, true, true)
873   Объявляет — const FString PackageNamePrefix = Folder / NamePrefix;
874   Перебор — for (const FAssetData& Asset : Assets)
876     Объявляет — const FString PackageName = Asset.PackageName.ToString();
877     Если (PackageName.StartsWith(PackageNamePrefix))
877       Вызывает PackageNames.Add(PackageName)
881 Возвращает MoveTemp(PackageNames)
```

<a id="sym-302243"></a>

## UE::GenerateNaniteDisplacedMesh::Private::RunCommandlet

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.cpp, строка 886 · function

```
void UE::GenerateNaniteDisplacedMesh::Private::RunCommandlet(const TArray<FString> & Args)
```

AST · строки 886–899

```
888 Объявляет — TArray<FString> CmdLineArgs;
889 Если (Args.IsValidIndex(0))
889   Вызывает CmdLineArgs.Add(FString::Printf(TEXT("-GNDMCollectionFilter=\"%s\""), *Args[0]))
890 Если (Args.IsValidIndex(1) && Args[1].Equals(TEXT("true"), ESearchCase::IgnoreCase))
890   Вызывает CmdLineArgs.Add(TEXT("-GNDMDeleteUnused"))
891 Если (Args.IsValidIndex(2))
891   Вызывает CmdLineArgs.Add(FString::Printf(TEXT("-GNDMSubmitWithDescription=\"%s\""), *Args[2]))
892 Объявляет — const FString CmdLineParams = FString::Join(CmdLineArgs, TEXT(" "));
894 Вызывает UE_LOGF(LogNaniteDisplacedMesh, Display, "Run commandlet GenerateNaniteDisplacedMesh: %ls", *CmdLineParams)
896 Объявляет — UGenerateNaniteDisplacedMeshCommandlet* Commandlet = NewObject<UGenerateNaniteDisplacedMeshCommandlet>();
897 Объявляет — FGCObjectScopeGuard ScopeGuard(Commandlet);
898 Вызывает Commandlet->Main(CmdLineParams)
```

<a id="sym-302244"></a>

## UGenerateNaniteDisplacedMeshCommandlet::IsRunning

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.h, строка 31 · prototype

```
bool UGenerateNaniteDisplacedMeshCommandlet::IsRunning()
```

[Разбор связанной реализации](symbols-0303.md#sym-302233)

<a id="sym-302245"></a>

## UGenerateNaniteDisplacedMeshCommandlet::Main

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.h, строка 34 · prototype

```
int32 UGenerateNaniteDisplacedMeshCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-0303.md#sym-302234)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-302246"></a>

## UGenerateNaniteDisplacedMeshCommandlet::OnLinkDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.h, строка 39 · prototype

```
UNaniteDisplacedMesh * UGenerateNaniteDisplacedMeshCommandlet::OnLinkDisplacedMesh(UNaniteDisplacedMesh * ExistingDisplacedMesh,FValidatedNaniteDisplacedMeshParams && InParameters,const FNaniteDisplacedMeshLinkParameters & InLinkParameters)
```

[Разбор связанной реализации](symbols-0303.md#sym-302236)

<a id="sym-302247"></a>

## UGenerateNaniteDisplacedMeshCommandlet::LoadLevel

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.h, строка 40 · prototype

```
void UGenerateNaniteDisplacedMeshCommandlet::LoadLevel(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302237)

<a id="sym-302248"></a>

## UGenerateNaniteDisplacedMeshCommandlet::SavePackages

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.h, строка 41 · prototype

```
void UGenerateNaniteDisplacedMeshCommandlet::SavePackages()
```

[Разбор связанной реализации](symbols-0303.md#sym-302239)

<a id="sym-302249"></a>

## UGenerateNaniteDisplacedMeshCommandlet::FreeMemoryIfNeeded

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.h, строка 42 · prototype

```
void UGenerateNaniteDisplacedMeshCommandlet::FreeMemoryIfNeeded()
```

[Разбор связанной реализации](symbols-0303.md#sym-302240)

<a id="sym-302250"></a>

## UGenerateNaniteDisplacedMeshCommandlet::ShouldFreeMemory

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.h, строка 43 · prototype

```
bool UGenerateNaniteDisplacedMeshCommandlet::ShouldFreeMemory() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302241)

<a id="sym-302251"></a>

## UGenerateNaniteDisplacedMeshCommandlet::GetPackagesInFolders

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GenerateNaniteDisplacedMeshCommandlet.h, строка 44 · prototype

```
TSet<FString> UGenerateNaniteDisplacedMeshCommandlet::GetPackagesInFolders(const TSet<FString> & Folders,const FString & NamePrefix)
```

[Разбор связанной реализации](symbols-0303.md#sym-302242)

<a id="sym-302252"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::RegisterClassHandler

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 17 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::RegisterClassHandler(const TSubclassOf<AActor> & ActorClass,FActorClassHandler && ActorClassHandler)
```

AST · строки 17–20

```
19 Вызывает ActorClassHandlers.Add(ActorClass.Get(), MoveTemp(ActorClassHandler))
```

<a id="sym-302253"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UnregisterClassHandler

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 22 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::UnregisterClassHandler(const TSubclassOf<AActor> & ActorClass)
```

AST · строки 22–70

```
24 Объявляет — const UClass* ClassToRemove = ActorClass.Get();
25 Вызывает ActorClassHandlers.Remove(ClassToRemove)
27 Объявляет — TSet<UClass*> SubClassesRegistered;
28 Перебор — for (const TPair<UClass*, FActorClassHandler>& ActorHandler : ActorClassHandlers)
30   Если (ActorHandler.Key->IsChildOf(ClassToRemove))
32     Вызывает SubClassesRegistered.Add(ActorHandler.Key)
36 Объявляет — TChunkedArray<TObjectKey<AActor>> ActorsToRemove;
37 Перебор — for (const TPair<TObjectKey<AActor>, TArray<TObjectKey<UObject>>>& ActorToDependencies : ActorsToDependencies)
39   Объявляет — const AActor* Actor = ActorToDependencies.Key.ResolveObjectPtr();
40   Если (!Actor)
43     Вызывает ActorsToRemove.AddElement(ActorToDependencies.Key)
44     Переходит к следующей итерации — continue;
47   Объявляет — UClass* Class = Actor->GetClass();
48   Цикл с условием — while (Class)
50     Если (SubClassesRegistered.Find(Class))
52       Выходит из ближайшего цикла или switch — break;
55     Если (Class == ClassToRemove)
57       Вызывает ActorsToRemove.AddElement(ActorToDependencies.Key)
58       Выходит из ближайшего цикла или switch — break;
61     Записывает в Class значение Class->GetSuperClass()
66 Перебор — for (const TObjectKey<AActor>& Actor : ActorsToRemove)
68   Вызывает RemoveActor(Actor, GetTypeHash(Actor))
```

<a id="sym-302254"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateActorDependencies

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 72 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateActorDependencies(AActor * Actor,TArray<TObjectKey<UObject>> && Dependencies)
```

AST · строки 72–104

```
74 Если (!Actor || !FindClassHandler(Actor->GetClass()))
78   Завершает вызов без значения
81 Вызывает Dependencies.RemoveAll([this](const TObjectKey<UObject>& WeakObject) { const bool bCanObjectBeTracked = CanObjectBeTracked(WeakObject.ResolveObjectPtr()); ensure(bCanObjectBeTracked); return !bCanObjectBeTracked; })
89 Если (Dependencies.IsEmpty())
91   Вызывает RemoveActor(Actor)
92   Завершает вызов без значения
95 Объявляет — TObjectKey<AActor> WeakActor(Actor);
96 Объявляет — uint32 WeakActorHash = GetTypeHash(WeakActor);
97 Объявляет — TArray<TObjectKey<UObject>> RegistredActorDependencies = ActorsToDependencies.FindOrAddByHash(WeakActorHash, WeakActor);
98 Записывает в RegistredActorDependencies значение MoveTemp(Dependencies)
100 Перебор — for (const TObjectKey<UObject>& Dependency : RegistredActorDependencies)
102   Вызывает DependenciesToActors.FindOrAdd(Dependency).AddByHash(WeakActorHash, WeakActor)
```

<a id="sym-302255"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateActorDependencies::__anon62c061570102

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 82 · function

```
UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateActorDependencies::__anon62c061570102(const TObjectKey<UObject>& WeakObject)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [this]
83 Объявляет — const bool bCanObjectBeTracked = CanObjectBeTracked(WeakObject.ResolveObjectPtr());
84 Вызывает ensure(bCanObjectBeTracked)
85 Возвращает !bCanObjectBeTracked
```

<a id="sym-302256"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::RemoveActor

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 106 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::RemoveActor(const AActor * ActorToRemove)
```

AST · строки 106–110

```
108 Объявляет — TObjectKey<AActor> WeakActorToRemove(ActorToRemove);
109 Вызывает RemoveActor(WeakActorToRemove, GetTypeHash(WeakActorToRemove))
```

<a id="sym-302257"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::Initialize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 112 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 112–146

```
114 Вызывает Super::Initialize(Collection)
116 Если (GEngine)
118   Записывает в OnObjectsReplacedHandle значение FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectsReplaced)
119   Записывает в OnLevelActorDeletedHandle значение GEngine->OnLevelActorDeleted().AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::OnLevelActorDeleted)
120   Записывает в OnPostEditChangeHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPostEditChange)
121   Записывает в OnPreEditChangeHandle значение FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPreEditChange)
123   Вызывает GUObjectArray.AddUObjectDeleteListener(this)
125   Записывает в OnPreGarbageCollectHandle значение FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateIsEngineCollectingGarbage, true)
126   Записывает в OnPostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateIsEngineCollectingGarbage, false)
129 Если (GEditor)
132   Если (UImportSubsystem* ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>())
134     Вызывает UNaniteDisplacedMesh::OnDependenciesChanged.AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacementMeshToAssets)
135     Записывает в OnAssetReimportHandle значение ImportSubsystem->OnAssetReimport.AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacedMeshesDueToAssetChanges)
138     Записывает в OnAssetPostImportHandle значение ImportSubsystem->OnAssetPostImport.AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPostImport)
139     Записывает в OnAssetPreImportHandle значение ImportSubsystem->OnAssetPreImport.AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPreImport)
143 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
144 Записывает в OnInMemoryAssetDeletedHandle значение AssetRegistryModule.Get().OnInMemoryAssetDeleted().AddUObject(this, &UGeneratedNaniteDisplacedMeshEditorSubsystem::WaitForDependentDisplacedMeshesToFinishTheirCompilation)
```

<a id="sym-302258"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::Deinitialize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 148 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::Deinitialize()
```

AST · строки 148–187

```
150 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::LoadModulePtr<FAssetRegistryModule>("AssetRegistry"))
152   Вызывает AssetRegistryModule->Get().OnInMemoryAssetDeleted().Remove(OnInMemoryAssetDeletedHandle)
155 Если (GEditor)
158   Если (UImportSubsystem* ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>())
160     Вызывает ImportSubsystem->OnAssetPreImport.Remove(OnAssetPreImportHandle)
161     Вызывает ImportSubsystem->OnAssetPostImport.Remove(OnAssetPostImportHandle)
162     Вызывает ImportSubsystem->OnAssetReimport.Remove(OnAssetReimportHandle)
165   Вызывает UNaniteDisplacedMesh::OnDependenciesChanged.RemoveAll(this)
168 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(OnPostGarbageCollectHandle)
169 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().Remove(OnPreGarbageCollectHandle)
171 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
173 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Remove(OnPreEditChangeHandle)
174 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnPostEditChangeHandle)
176 Если (GEngine)
178   Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedHandle)
180 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove(OnObjectsReplacedHandle)
182 Вызывает ActorClassHandlers.Empty()
183 Вызывает ActorsToDependencies.Empty()
184 Вызывает DependenciesToActors.Empty()
186 Вызывает Super::Deinitialize()
```

<a id="sym-302259"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPreEditChange

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 189 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPreEditChange(UObject * Object,const FEditPropertyChain & EditPropertyChain)
```

Передаёт управление WaitForDependentDisplacedMeshesToFinishTheirCompilation с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает WaitForDependentDisplacedMeshesToFinishTheirCompilation(Object)
```

<a id="sym-302260"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPostEditChange

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 194 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 194–231

```
196 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
198   Если (CanObjectBeTracked(Object))
200     Объявляет — TObjectKey<UObject> WeakObject(Object);
201     Объявляет — uint32 WeakObjectHash = GetTypeHash(WeakObject);
202     Если (TSet<TObjectKey<AActor>>* PointerToDependentActors = DependenciesToActors.FindByHash(WeakObjectHash, WeakObject))
204       Объявляет — bool bActorRemoved = false;
207       Объявляет — TArray<TObjectKey<AActor>> DependentActors = PointerToDependentActors->Array();
209       Перебор — for (const TObjectKey<AActor>& DependentActor : DependentActors)
211         Если (AActor* RawActor = DependentActor.ResolveObjectPtr())
213           Если (FActorClassHandler* ClassHandler = FindClassHandler(RawActor->GetClass()))
215             Если (ShouldCallback(Object->GetClass(), *ClassHandler, PropertyChangedEvent))
217               Вызывает ClassHandler->Callback(RawActor, Object, PropertyChangedEvent)
221         Иначе
223           Обновляет bActorRemoved операцией |= с RemoveActor(DependentActor, GetTypeHash(DependentActor))
229   Вызывает UpdateDisplacedMeshesDueToAssetChanges(Object)
```

<a id="sym-302261"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectsReplaced

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 233 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 233–364

```
235 Перебор — for (const TPair<UObject*, UObject*>& ReplacedObject : ReplacementMap)
237   Объявляет — UObject* OldObject = ReplacedObject.Key;
238   Объявляет — UObject* NewObject = ReplacedObject.Value;
240   Если (UClass* OldClass = Cast<UClass>(OldObject))
242     Объявляет — UClass* NewClass = Cast<UClass>(NewObject);
243     Объявляет — uint32 NewClassHash = GetTypeHash(NewClass);
246     Объявляет — FActorClassHandler RemovedClassHandler;
247     Объявляет — uint32 OldClassHash = GetTypeHash(OldClass);
248     Если (ActorClassHandlers.RemoveAndCopyValueByHash(OldClassHash, OldClass, RemovedClassHandler))
250       Если (NewClass)
252         Вызывает ActorClassHandlers.AddByHash(NewClassHash, NewClass, MoveTemp(RemovedClassHandler))
257     Перебор — for (TPair<UClass*, FActorClassHandler>& ActorClassHandler : ActorClassHandlers)
259       Объявляет — TSet<FProperty*> OldPropertiesToWatch;
260       Если (ActorClassHandler.Value.PropertiesToWatchPerAssetType.RemoveAndCopyValueByHash(OldClassHash, OldClass, OldPropertiesToWatch))
262         Если (NewClass)
264           Объявляет — TSet<FProperty*> NewPropertyToWatch;
265           Вызывает NewPropertyToWatch.Reserve(OldPropertiesToWatch.Num())
267           Перебор — for (FProperty* OdlProperty : OldPropertiesToWatch)
269             Если (FProperty* NewProperty = NewClass->FindPropertyByName(OdlProperty->GetFName()))
271               Вызывает NewPropertyToWatch.Add(NewProperty)
275           Если (!NewPropertyToWatch.IsEmpty())
277             Вызывает ActorClassHandler.Value.PropertiesToWatchPerAssetType.AddByHash(NewClassHash, NewClass, MoveTemp(NewPropertyToWatch))
283   Иначе
283     Если (AActor* OldActor = Cast<AActor>(OldObject))
286       Объявляет — TArray<TObjectKey<UObject>> AssetDependencies;
287       Объявляет — TObjectKey<AActor> WeakOldActor(OldActor);
288       Объявляет — uint32 WeakOldActorHash = GetTypeHash(WeakOldActor);
289       Если (ActorsToDependencies.RemoveAndCopyValueByHash(WeakOldActorHash, WeakOldActor, AssetDependencies))
291         Объявляет — AActor* NewActor = Cast<AActor>(NewObject);
292         Объявляет — const bool bIsNewActorValid = IsValid(NewActor);
293         Объявляет — TObjectKey<AActor> WeakNewActor(NewActor);
294         Объявляет — uint32 WeakNewActorHash = GetTypeHash(WeakNewActor);
296         Перебор — for (const TObjectKey<UObject>& AssetDependency : AssetDependencies)
298           Объявляет — uint32 AssetDependencyHash = GetTypeHash(AssetDependency);
299           Если (TSet<TObjectKey<AActor>>* PointerToActors = DependenciesToActors.FindByHash(AssetDependencyHash, AssetDependency))
301             Вызывает PointerToActors->RemoveByHash(WeakOldActorHash, WeakOldActor)
303             Если (bIsNewActorValid)
305               Вызывает PointerToActors->AddByHash(WeakNewActorHash, WeakNewActor)
307             Иначе
307               Если (PointerToActors->IsEmpty())
309                 Вызывает DependenciesToActors.RemoveByHash(AssetDependencyHash, AssetDependency)
314         Если (bIsNewActorValid)
316           Вызывает ActorsToDependencies.AddByHash(WeakNewActorHash, WeakNewActor, MoveTemp(AssetDependencies))
320     Иначе
323       Объявляет — TSet<TObjectKey<AActor>> DependentActors;
324       Если (DependenciesToActors.RemoveAndCopyValue(OldObject, DependentActors))
326         Объявляет — const bool bIsNewObjectValid = CanObjectBeTracked(NewObject);
327         Объявляет — TObjectKey<UObject> WeakNewObject(NewObject);
329         Перебор — for (const TObjectKey<AActor>& DependentActor : DependentActors)
331           Объявляет — uint32 DependentActorHash = GetTypeHash(DependentActor) ;
332           Если (TArray<TObjectKey<UObject>>* PointerToDependencies = ActorsToDependencies.FindByHash(DependentActorHash, DependentActor))
334             Вызывает PointerToDependencies->Remove(OldObject)
336             Если (bIsNewObjectValid)
338               Вызывает PointerToDependencies->Add(WeakNewObject)
340             Иначе
340               Если (PointerToDependencies->IsEmpty())
342                 Вызывает ActorsToDependencies.RemoveByHash(DependentActorHash, DependentActor)
347         Если (bIsNewObjectValid)
349           Вызывает DependenciesToActors.Add(WeakNewObject, MoveTemp(DependentActors))
355       Вызывает MeshesAndAssetsReimportTracking.ReplaceObject(OldObject, NewObject)
359 Перебор — for (const TPair<UObject*, UObject*>& ReplacedObject : ReplacementMap)
362   Вызывает WaitForDependentDisplacedMeshesToFinishTheirCompilation(ReplacedObject.Value)
```

<a id="sym-302262"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnLevelActorDeleted

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 366 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnLevelActorDeleted(AActor * Actor)
```

AST · строки 366–371

```
368 Объявляет — TObjectKey<AActor> WeakActor(Actor);
369 Объявляет — uint32 WeakActorHash = GetTypeHash(WeakActor);
370 Вызывает RemoveActor(WeakActor, WeakActorHash)
```

<a id="sym-302263"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPreImport

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 373 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPreImport(UFactory * InFactory,UClass * InClass,UObject * InParent,const FName & Name,const TCHAR * Type)
```

AST · строки 373–383

```
375 Если (InParent)
377   Если (UObject* Asset = FindObjectFast<UObject>(InParent, Name, EFindObjectFlags::None))
379     Вызывает WaitForDependentDisplacedMeshesToFinishTheirCompilation(Asset)
```

<a id="sym-302264"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPostImport

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 385 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPostImport(UFactory * InFactory,UObject * InCreatedObject)
```

Передаёт управление UpdateDisplacedMeshesDueToAssetChanges с аргументами InCreatedObject. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает UpdateDisplacedMeshesDueToAssetChanges(InCreatedObject)
```

<a id="sym-302265"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::CanObjectBeTracked

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 390 · function

```
bool UGeneratedNaniteDisplacedMeshEditorSubsystem::CanObjectBeTracked(UObject * InObject)
```

AST · строки 390–394

```
393 Возвращает InObject && InObject->IsAsset()
```

<a id="sym-302266"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::RemoveActor

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 396 · function

```
bool UGeneratedNaniteDisplacedMeshEditorSubsystem::RemoveActor(TObjectKey<AActor> InActorToRemove,uint32 InWeakActorHash)
```

AST · строки 396–418

```
398 Объявляет — TArray<TObjectKey<UObject>> Dependencies;
399 Если (ActorsToDependencies.RemoveAndCopyValueByHash(InWeakActorHash, InActorToRemove, Dependencies))
401   Перебор — for (const TObjectKey<UObject>& Asset : Dependencies)
403     Объявляет — uint32 AssetHash = GetTypeHash(Asset);
404     Если (TSet<TObjectKey<AActor>>* PointerToActorSet = DependenciesToActors.FindByHash(AssetHash, Asset))
406       Вызывает PointerToActorSet->RemoveByHash(InWeakActorHash, InActorToRemove)
407       Если (PointerToActorSet->IsEmpty())
409         Вызывает DependenciesToActors.RemoveByHash(AssetHash, Asset)
414   Возвращает true
417 Возвращает false
```

<a id="sym-302267"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FindClassHandler

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 420 · function

```
UGeneratedNaniteDisplacedMeshEditorSubsystem::FActorClassHandler * UGeneratedNaniteDisplacedMeshEditorSubsystem::FindClassHandler(UClass * Class)
```

AST · строки 420–433

```
422 Цикл с условием — while (Class)
424   Если (FActorClassHandler* ClassHandler = ActorClassHandlers.Find(Class))
426     Возвращает ClassHandler
429   Записывает в Class значение Class->GetSuperClass()
432 Возвращает nullptr
```

<a id="sym-302268"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::ShouldCallback

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 435 · function

```
bool UGeneratedNaniteDisplacedMeshEditorSubsystem::ShouldCallback(UClass * AssetClass,const FActorClassHandler & ClassHandler,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 435–454

```
437 Если (!PropertyChangedEvent.Property)
439   Возвращает true
442 Цикл с условием — while (AssetClass)
444   Если (const TSet<FProperty*>* PropertiesToWatch = ClassHandler.PropertiesToWatchPerAssetType.Find(AssetClass))
446     Возвращает bool(PropertiesToWatch->Find(PropertyChangedEvent.Property))
449   Записывает в AssetClass значение AssetClass->GetSuperClass()
453 Возвращает true
```

<a id="sym-302269"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacedMeshesDueToAssetChanges

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 456 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacedMeshesDueToAssetChanges(UObject * Asset)
```

AST · строки 456–470

```
458 Если (IsValid(Asset))
460   Объявляет — const TArray<TObjectKey<UNaniteDisplacedMesh>> MeshKeys = MeshesAndAssetsReimportTracking.GetMeshesThatUseAsset(Asset);
461   Перебор — for (TObjectKey<UNaniteDisplacedMesh> MeshKey : MeshKeys)
463     Если (UNaniteDisplacedMesh* Mesh = MeshKey.ResolveObjectPtr())
466       Вызывает Mesh->PostEditChange()
```

<a id="sym-302270"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacementMeshToAssets

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 472 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacementMeshToAssets(UNaniteDisplacedMesh * DisplacementMesh)
```

AST · строки 472–513

```
474 Если (DisplacementMesh->HasAnyFlags(RF_BeginDestroyed))
476   Вызывает MeshesAndAssetsReimportTracking.RemoveDisplacedMesh(DisplacementMesh)
477   Завершает вызов без значения
480 Объявляет — const FNaniteDisplacedMeshParams& Params = DisplacementMesh->Parameters;
482 Объявляет — TSet<UObject*> AssetsToTrack;
483 Вызывает AssetsToTrack.Reserve(1 + Params.DisplacementMaps.Num())
485 Если (IsValid(Params.BaseMesh))
487   Вызывает AssetsToTrack.Add(Params.BaseMesh)
489 Иначе
492   Вызывает MeshesAndAssetsReimportTracking.RemoveDisplacedMesh(DisplacementMesh)
493   Завершает вызов без значения
496 Перебор — for (const FNaniteDisplacedMeshDisplacementMap& DisplacementMap : Params.DisplacementMaps)
498   Если (!FMath::IsNearlyZero(DisplacementMap.Magnitude) && DisplacementMap.Texture)
500     Вызывает AssetsToTrack.Add(DisplacementMap.Texture)
505 Если (AssetsToTrack.Num() > 1)
507   Вызывает MeshesAndAssetsReimportTracking.AddDisplacedMesh(DisplacementMesh, MoveTemp(AssetsToTrack))
509 Иначе
511   Вызывает MeshesAndAssetsReimportTracking.RemoveDisplacedMesh(DisplacementMesh)
```

<a id="sym-302271"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::WaitForDependentDisplacedMeshesToFinishTheirCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 515 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::WaitForDependentDisplacedMeshesToFinishTheirCompilation(UObject * AssetAboutToChange)
```

AST · строки 515–533

```
517 Если (IsValid(AssetAboutToChange))
519   Объявляет — const TArray<TObjectKey<UNaniteDisplacedMesh>> MeshKeys = MeshesAndAssetsReimportTracking.GetMeshesThatUseAsset(AssetAboutToChange);
521   Перебор — for (TObjectKey<UNaniteDisplacedMesh> MeshKey : MeshKeys)
523     Если (UNaniteDisplacedMesh* Mesh = MeshKey.ResolveObjectPtr())
525       Если (Mesh->IsCompiling())
527         Вызывает UE_LOGF(LogNaniteDisplacedMesh, Log, "Staling the game thread while waiting for the NaniteDisplacedMesh (%ls) to finish compiling.", *(Mesh->GetPathName()))
528         Вызывает Mesh->FinishAsyncTasks()
```

<a id="sym-302272"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::NotifyUObjectDeleted

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 535 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::NotifyUObjectDeleted(const UObjectBase * ObjectBase,int32 Index)
```

AST · строки 535–568

```
537 Если (!ObjectBase->GetClass()->IsChildOf<UObject>())
539   Завершает вызов без значения
542 Объявляет — const UObject* Object = static_cast<const UObject*>(ObjectBase);
544 Объявляет — const bool bHasValidAssetFlags = !(Object->HasAnyFlags(RF_Transient | RF_ClassDefaultObject)) && Object->HasAnyFlags(RF_Public);
546 Если (bHasValidAssetFlags)
549   Если (UPackage* LocalOuterPackage = dynamic_cast<UPackage*>(Object->GetOuter()))
552     Если (LocalOuterPackage != GetTransientPackage() && !LocalOuterPackage->HasAnyFlags(RF_Transient))
555       Если (!bIsEngineCollectingGarbage)
558         Завершает вызов без значения
565 Вызывает MeshesAndAssetsReimportTracking.RemoveAssetForReimportTracking(const_cast<UObject*>(Object))
567 Завершает вызов без значения
```

<a id="sym-302273"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnUObjectArrayShutdown

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 570 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnUObjectArrayShutdown()
```

Передаёт управление GUObjectArray.RemoveUObjectDeleteListener с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-302274"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetAllocatedSize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 575 · function

```
SIZE_T UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetAllocatedSize() const
```

Границы Ctags · строки 575–588

```
577 Объявляет — SIZE_T AllocatedSize = MeshToAssets.GetAllocatedSize();
578 Перебор — for (const TPair<UNaniteDisplacedMesh*, TSet<UObject*>>& Pair : MeshToAssets)
580   Обновляет AllocatedSize операцией += с Pair.Value.GetAllocatedSize()
582 Обновляет AllocatedSize операцией += с AssetToMeshes.GetAllocatedSize()
583 Перебор — for (const TPair<UObject*, TSet<UNaniteDisplacedMesh*>>& Pair : AssetToMeshes)
585   Обновляет AllocatedSize операцией += с Pair.Value.GetAllocatedSize()
587 Возвращает AllocatedSize
```

<a id="sym-302275"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::GetAllocatedSize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 590 · function

```
SIZE_T UGeneratedNaniteDisplacedMeshEditorSubsystem::GetAllocatedSize() const
```

AST · строки 590–604

```
592 Объявляет — SIZE_T AllocatedSize = ActorsToDependencies.GetAllocatedSize();
593 Перебор — for (const TPair<TObjectKey<AActor>, TArray<TObjectKey<UObject>>>& Pair : ActorsToDependencies)
595   Обновляет AllocatedSize операцией += с Pair.Value.GetAllocatedSize()
597 Обновляет AllocatedSize операцией += с DependenciesToActors.GetAllocatedSize()
598 Перебор — for (const TPair<TObjectKey<UObject>, TSet<TObjectKey<AActor>>>& Pair : DependenciesToActors)
600   Обновляет AllocatedSize операцией += с Pair.Value.GetAllocatedSize()
602 Обновляет AllocatedSize операцией += с MeshesAndAssetsReimportTracking.GetAllocatedSize()
603 Возвращает AllocatedSize
```

<a id="sym-302276"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateIsEngineCollectingGarbage

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 606 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateIsEngineCollectingGarbage(bool bIsCollectingGarbage)
```

Выполняет присваивание bIsEngineCollectingGarbage из bIsCollectingGarbage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 606–609

```
608 Записывает в bIsEngineCollectingGarbage значение bIsCollectingGarbage
```

<a id="sym-302277"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::RemoveDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 611 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::RemoveDisplacedMesh(UNaniteDisplacedMesh * DisplacedMesh)
```

Границы Ctags · строки 611–631

```
613 Объявляет — uint32 DisplacedMeshHash = GetTypeHash(DisplacedMesh);
614 Объявляет — TSet<UObject*> Assets;
615 Если (MeshToAssets.RemoveAndCopyValueByHash(DisplacedMeshHash, DisplacedMesh, Assets))
617   Перебор — for (const UObject* Asset : Assets)
619     Объявляет — uint32 AssetHash = GetTypeHash(Asset);
620     Если (TSet<UNaniteDisplacedMesh*>* Meshes = AssetToMeshes.FindByHash(AssetHash, Asset))
622       Вызывает Meshes->RemoveByHash(DisplacedMeshHash, DisplacedMesh)
624       Если (Meshes->IsEmpty())
626         Вызывает AssetToMeshes.RemoveByHash(AssetHash, Asset)
```

<a id="sym-302278"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::RemoveAssetForReimportTracking

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 633 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::RemoveAssetForReimportTracking(UObject * Object)
```

Границы Ctags · строки 633–653

```
635 Объявляет — uint32 ObjectHash = GetTypeHash(Object);
636 Объявляет — TSet<UNaniteDisplacedMesh*> Meshes;
637 Если (AssetToMeshes.RemoveAndCopyValueByHash(ObjectHash, Object, Meshes))
639   Перебор — for (UNaniteDisplacedMesh* Mesh : Meshes)
641     Объявляет — uint32 MeshHash = GetTypeHash(Mesh);
642     Если (TSet<UObject*>* Assets = MeshToAssets.FindByHash(MeshHash, Mesh))
644       Вызывает Assets->RemoveByHash(ObjectHash, Object)
646       Если (Assets->IsEmpty())
648         Вызывает MeshToAssets.RemoveByHash(MeshHash, Mesh)
```

<a id="sym-302279"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::AddDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 655 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::AddDisplacedMesh(UNaniteDisplacedMesh * Mesh,TSet<UObject * > && AssetsToTrack)
```

Границы Ctags · строки 655–666

```
657 Вызывает RemoveDisplacedMesh(Mesh)
659 Объявляет — uint32 MeshHash = GetTypeHash(Mesh);
660 Перебор — for (UObject* Asset : AssetsToTrack)
662   Вызывает AssetToMeshes.FindOrAdd(Asset).AddByHash(MeshHash, Mesh)
665 Вызывает MeshToAssets.AddByHash(MeshHash, Mesh, MoveTemp(AssetsToTrack))
```

<a id="sym-302280"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetMeshesThatUseAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 668 · function

```
const TArray<TObjectKey<UNaniteDisplacedMesh>> UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetMeshesThatUseAsset(UObject * Object)
```

Границы Ctags · строки 668–671

```
670 Возвращает GetMeshesThatUseAsset(Object, GetTypeHash(Object))
```

<a id="sym-302281"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetMeshesThatUseAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 673 · function

```
const TArray<TObjectKey<UNaniteDisplacedMesh>> UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetMeshesThatUseAsset(UObject * Object,uint32 Hash)
```

Границы Ctags · строки 673–691

```
675 Если (TSet<UNaniteDisplacedMesh*>* DisplacedMeshesSet = AssetToMeshes.FindByHash(Hash, Object))
677   Объявляет — TArray<TObjectKey<UNaniteDisplacedMesh>> DisplacedMeshes;
678   Вызывает DisplacedMeshes.Reserve(DisplacedMeshesSet->Num())
679   Перебор — for (UNaniteDisplacedMesh* DisplacedMesh : *DisplacedMeshesSet)
681     Если (IsValid(DisplacedMesh))
683       Вызывает DisplacedMeshes.Emplace(DisplacedMesh)
687   Возвращает DisplacedMeshes
690 Возвращает {}
```

<a id="sym-302282"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::ReplaceObject

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/GeneratedNaniteDisplacedMeshEditorSubsystem.cpp, строка 693 · function

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::ReplaceObject(UObject * OldObject,UObject * NewObject)
```

Границы Ctags · строки 693–761

```
695 Если (const UNaniteDisplacedMesh* OldDisplacedMesh = Cast<UNaniteDisplacedMesh>(OldObject))
697   Объявляет — uint32 OldDisplacedMeshHash = GetTypeHash(OldDisplacedMesh);
698   Объявляет — TSet<UObject*> Assets;
699   Если (MeshToAssets.RemoveAndCopyValueByHash(OldDisplacedMeshHash, OldDisplacedMesh, Assets))
701     Объявляет — UNaniteDisplacedMesh* NewMesh = Cast<UNaniteDisplacedMesh>(NewObject);
702     Объявляет — uint32 NewMeshHash = GetTypeHash(NewMesh);
704     Перебор — for (UObject* Asset : Assets)
706       Объявляет — uint32 AssetHash = GetTypeHash(Asset);
707       Если (TSet<UNaniteDisplacedMesh*>* Meshes = AssetToMeshes.FindByHash(AssetHash, Asset))
709         Вызывает Meshes->RemoveByHash(OldDisplacedMeshHash, OldDisplacedMesh)
711         Если (NewMesh)
713           Вызывает Meshes->AddByHash(NewMeshHash, NewMesh)
715         Иначе
715           Если (Meshes->IsEmpty())
717             Вызывает AssetToMeshes.RemoveByHash(AssetHash, Asset)
722     Если (NewMesh)
724       Вызывает MeshToAssets.AddByHash(NewMeshHash, NewMesh, MoveTemp(Assets))
728 Иначе
730   Объявляет — uint32 OldObjectHash = GetTypeHash(OldObject);
732   Объявляет — TSet<UNaniteDisplacedMesh*> Meshes;
733   Если (AssetToMeshes.RemoveAndCopyValueByHash(OldObjectHash, OldObject, Meshes))
735     Объявляет — uint32 NewObjectHash = GetTypeHash(NewObject);
737     Перебор — for (UNaniteDisplacedMesh* Mesh : Meshes)
739       Объявляет — uint32 MeshHash = GetTypeHash(Mesh);
740       Если (TSet<UObject*>* Assets = MeshToAssets.FindByHash(MeshHash, Mesh))
742         Вызывает Assets->RemoveByHash(OldObjectHash, OldObject)
744         Если (NewObject)
746           Вызывает Assets->AddByHash(NewObjectHash, NewObject)
748         Иначе
748           Если (Assets->IsEmpty())
750             Вызывает MeshToAssets.RemoveByHash(MeshHash, Mesh)
755     Если (NewObject)
757       Вызывает AssetToMeshes.AddByHash(NewObjectHash, NewObject, MoveTemp(Meshes))
```

<a id="sym-302283"></a>

## FNaniteDisplacedMeshDetails::MakeInstance

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FNaniteDisplacedMeshDetails::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FNaniteDisplacedMeshDetails>()
```

<a id="sym-302284"></a>

## FNaniteDisplacedMeshDetails::CustomizeDetails

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshCustomization.cpp, строка 20 · function

```
void FNaniteDisplacedMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–83

```
22 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsCustomized;
23 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
25 Вызывает CustomizedPairs.Reserve(ObjectsCustomized.Num())
27 Перебор — for (const TWeakObjectPtr<UObject>& ObjectCustomized : ObjectsCustomized)
29   Если (UNaniteDisplacedMesh* DisplacedMesh = Cast<UNaniteDisplacedMesh>(ObjectCustomized.Get()))
31     Вызывает CustomizedPairs.Emplace(TWeakObjectPtr<UNaniteDisplacedMesh>(DisplacedMesh), DisplacedMesh->Parameters)
36 Объявляет — IDetailCategoryBuilder& ParametersCategory = DetailBuilder.EditCategory(TEXT("Parameters"));
38 Объявляет — UStruct* NaniteDisplacedMeshStaticStruct = FNaniteDisplacedMeshParams::StaticStruct();
39 Цикл — for (int32 Index = 0; Index < CustomizedPairs.Num(); ++Index)
41   Объявляет — FNaniteDisplacedMeshParams& DisplacedMeshParams = CustomizedPairs[Index].Value;
44   Объявляет — TArray<IDetailPropertyRow*> PropertyRows;
45   Вызывает ParametersCategory.AddAllExternalStructureProperties(MakeShared<FStructOnScope>(NaniteDisplacedMeshStaticStruct, static_cast<uint8*>(static_cast<void*>(&DisplacedMeshParams))), EPropertyLocation::Default, &PropertyRows)
47   Перебор — for (IDetailPropertyRow* PropertyRow : PropertyRows)
59     Вызывает PropertyRow->EditCondition(GetCanEditAttribute(Index), FOnBooleanValueChanged())
62   Операция — ParametersCategory.AddCustomRow(LOCTEXT("ApplyChanges", "Apply Changes")) .ValueContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &FNaniteDisplacedMeshDetails::ApplyNaniteDisplacedMeshParams) .IsEnabled(this, &FNaniteDisplacedMeshDetails::IsApplyNaniteDisplacedMeshParamsNeeded) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ApplyChanges", "Apply Changes")) .Font(DetailBuilder.GetDetailFont()) ] ]
81 Объявляет — TSharedRef<IPropertyHandle> ParametersPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNaniteDisplacedMesh, Parameters));
82 Вызывает ParametersPropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-302285"></a>

## FNaniteDisplacedMeshDetails::ApplyNaniteDisplacedMeshParams

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshCustomization.cpp, строка 85 · function

```
FReply FNaniteDisplacedMeshDetails::ApplyNaniteDisplacedMeshParams()
```

AST · строки 85–101

```
87 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyDisplacementParamaterToMesh", "Apply Parameters to Nanite Displaced Mesh"));
88 Объявляет — FProperty* ParametersProperty = UNaniteDisplacedMesh::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UNaniteDisplacedMesh, Parameters));
89 Перебор — for (TPair<TWeakObjectPtr<UNaniteDisplacedMesh>, FNaniteDisplacedMeshParams>& Pair : CustomizedPairs)
91   Если (UNaniteDisplacedMesh* DisplacedMesh = Pair.Key.Get())
93     Вызывает DisplacedMesh->PreEditChange(ParametersProperty)
94     Записывает в DisplacedMesh->Parameters значение Pair.Value
95     Объявляет — FPropertyChangedEvent ChangedEvent(ParametersProperty, EPropertyChangeType::ValueSet);
96     Вызывает DisplacedMesh->PostEditChangeProperty(ChangedEvent)
100 Возвращает FReply::Handled()
```

<a id="sym-302286"></a>

## FNaniteDisplacedMeshDetails::IsApplyNaniteDisplacedMeshParamsNeeded

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshCustomization.cpp, строка 103 · function

```
bool FNaniteDisplacedMeshDetails::IsApplyNaniteDisplacedMeshParamsNeeded() const
```

AST · строки 103–117

```
105 Перебор — for (const TPair<TWeakObjectPtr<UNaniteDisplacedMesh>, FNaniteDisplacedMeshParams>& Pair : CustomizedPairs)
107   Если (UNaniteDisplacedMesh* DisplacedMesh = Pair.Key.Get())
109     Если (DisplacedMesh->Parameters != Pair.Value)
111       Возвращает true
116 Возвращает false
```

<a id="sym-302287"></a>

## FNaniteDisplacedMeshDetails::DoesParamDifferFromOriginalValue

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshCustomization.cpp, строка 119 · function

```
bool FNaniteDisplacedMeshDetails::DoesParamDifferFromOriginalValue(TSharedPtr<IPropertyHandle> Handle,int32 ObjectIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–134

```
133 Возвращает false
```

<a id="sym-302288"></a>

## FNaniteDisplacedMeshDetails::ResetParamToOriginalValue

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshCustomization.cpp, строка 136 · function

```
void FNaniteDisplacedMeshDetails::ResetParamToOriginalValue(TSharedPtr<IPropertyHandle> Handle,int32 ObjectIndex)
```

AST · строки 136–151

```
137 Пустое тело функции.
```

<a id="sym-302289"></a>

## FNaniteDisplacedMeshDetails::GetCanEditAttribute

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshCustomization.cpp, строка 153 · function

```
TAttribute<bool> FNaniteDisplacedMeshDetails::GetCanEditAttribute(int32 ObjectIndex)
```

AST · строки 153–165

```
155 Объявляет — TPair<TWeakObjectPtr<UNaniteDisplacedMesh>, FNaniteDisplacedMeshParams>& Pair = CustomizedPairs[ObjectIndex];
156 Возвращает TAttribute<bool>::Create([WeakMesh = Pair.Key] { if (UNaniteDisplacedMesh* DisplacedMesh = WeakMesh.Get()) { return DisplacedMesh->bIsEditable; } return false; })
```

<a id="sym-302290"></a>

## FNaniteDisplacedMeshDetails::GetCanEditAttribute::__anon370b336b0102

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshCustomization.cpp, строка 157 · function

```
FNaniteDisplacedMeshDetails::GetCanEditAttribute::__anon370b336b0102
```

Лямбда AST · строки 157–164

```
156 Захват лямбды — [WeakMesh = Pair.Key]
158 Если (UNaniteDisplacedMesh* DisplacedMesh = WeakMesh.Get())
160   Возвращает DisplacedMesh->bIsEditable
163 Возвращает false
```

<a id="sym-302291"></a>

## FNaniteDisplacedMeshEditorModule::StartupModule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.cpp, строка 13 · function

```
void FNaniteDisplacedMeshEditorModule::StartupModule()
```

AST · строки 13–26

```
15 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
16 Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
18 Записывает в NaniteDisplacedMeshAssetActions значение new FAssetTypeActions_NaniteDisplacedMesh()
19 Вызывает AssetTools.RegisterAssetTypeActions(MakeShareable(NaniteDisplacedMeshAssetActions))
22 Вызывает NaniteDisplacedMeshTransientPackage.Reset(NewObject<UPackage>(nullptr, TEXT("/Engine/Transient/NaniteDisplacedMesh"), RF_Transient))
24 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Вызывает PropertyModule.RegisterCustomClassLayout(TEXT("NaniteDisplacedMesh"), FOnGetDetailCustomizationInstance::CreateStatic(&FNaniteDisplacedMeshDetails::MakeInstance))
```

<a id="sym-302292"></a>

## FNaniteDisplacedMeshEditorModule::ShutdownModule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.cpp, строка 28 · function

```
void FNaniteDisplacedMeshEditorModule::ShutdownModule()
```

AST · строки 28–32

```
30 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
31 Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("NaniteDisplacedMesh"))
```

<a id="sym-302293"></a>

## FNaniteDisplacedMeshEditorModule::GetModule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.cpp, строка 34 · function

```
FNaniteDisplacedMeshEditorModule & FNaniteDisplacedMeshEditorModule::GetModule()
```

Границы Ctags · строки 34–38

```
36 Объявляет — static const FName ModuleName = "NaniteDisplacedMeshEditor";
37 Возвращает FModuleManager::LoadModuleChecked<FNaniteDisplacedMeshEditorModule>(ModuleName)
```

<a id="sym-302294"></a>

## FNaniteDisplacedMeshEditorModule::GetNaniteDisplacementMeshTransientPackage

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.cpp, строка 40 · function

```
UPackage * FNaniteDisplacedMeshEditorModule::GetNaniteDisplacementMeshTransientPackage() const
```

Возвращает результат NaniteDisplacedMeshTransientPackage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает NaniteDisplacedMeshTransientPackage.Get()
```

<a id="sym-302295"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(FNaniteDisplacedMeshEditorModule,NaniteDisplacedMeshEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-302296"></a>

## FNaniteDisplacedMeshEditorModule::StartupModule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.h, строка 24 · prototype

```
void FNaniteDisplacedMeshEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302291)

<a id="sym-302297"></a>

## FNaniteDisplacedMeshEditorModule::ShutdownModule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.h, строка 25 · prototype

```
void FNaniteDisplacedMeshEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302292)

<a id="sym-302298"></a>

## FNaniteDisplacedMeshEditorModule::GetModule

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.h, строка 27 · prototype

```
FNaniteDisplacedMeshEditorModule & FNaniteDisplacedMeshEditorModule::GetModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302293)

<a id="sym-302299"></a>

## FNaniteDisplacedMeshEditorModule::GetNaniteDisplacementMeshTransientPackage

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.h, строка 29 · prototype

```
UPackage * FNaniteDisplacedMeshEditorModule::GetNaniteDisplacementMeshTransientPackage() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302294)

<a id="sym-302300"></a>

## FNaniteDisplacedMeshEditorModule::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.h, строка 32 · prototype

```
FNaniteDisplacedMeshEditorModule::DECLARE_DELEGATE_RetVal_ThreeParams(UNaniteDisplacedMesh *,FOnLinkDisplacedMesh,const FNaniteDisplacedMeshParams &,const FString &,const ELinkDisplacedMeshAssetSetting &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (UNaniteDisplacedMesh *,FOnLinkDisplacedMesh,const FNaniteDisplacedMeshParams &,const FString &,const ELinkDisplacedMeshAssetSetting &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-302301"></a>

## FNaniteDisplacedMeshEditorModule::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshEditorModule.h, строка 39 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FNaniteDisplacedMeshEditorModule::DECLARE_DELEGATE_RetVal_ThreeParams(UNaniteDisplacedMesh *,FOOnOverideDisplacedMeshLink,UNaniteDisplacedMesh *,FValidatedNaniteDisplacedMeshParams &&,const FNaniteDisplacedMeshLinkParameters &)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (UNaniteDisplacedMesh *,FOOnOverideDisplacedMeshLink,UNaniteDisplacedMesh *,FValidatedNaniteDisplacedMeshParams &&,const FNaniteDisplacedMeshLinkParameters &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-302302"></a>

## UE::NaniteDisplacedMesh::Private::Factory::CanLinkAgainstTransientAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 38 · function

```
bool UE::NaniteDisplacedMesh::Private::Factory::CanLinkAgainstTransientAsset(ELinkDisplacedMeshAssetSetting LinkSetting)
```

AST · строки 38–42

```
40 Возвращает LinkSetting == ELinkDisplacedMeshAssetSetting::LinkAgainstTransientAsset || LinkSetting == ELinkDisplacedMeshAssetSetting::CanLinkAgainstPersistentAndTransientAsset
```

<a id="sym-302303"></a>

## UE::NaniteDisplacedMesh::Private::Factory::CanLinkAgainstPersistentAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 44 · function

```
bool UE::NaniteDisplacedMesh::Private::Factory::CanLinkAgainstPersistentAsset(ELinkDisplacedMeshAssetSetting LinkSetting)
```

Результат определяет оператор != для левого операнда LinkSetting и правого операнда ELinkDisplacedMeshAssetSetting::LinkAgainstTransientAsset.

AST · строки 44–47

```
46 Возвращает LinkSetting != ELinkDisplacedMeshAssetSetting::LinkAgainstTransientAsset
```

<a id="sym-302304"></a>

## UE::NaniteDisplacedMesh::Private::Factory::CanLinkAgainstNewAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 49 · function

```
bool UE::NaniteDisplacedMesh::Private::Factory::CanLinkAgainstNewAsset(ELinkDisplacedMeshAssetSetting LinkSetting)
```

Результат определяет оператор != для левого операнда LinkSetting и правого операнда ELinkDisplacedMeshAssetSetting::LinkAgainstExistingPersistentAsset.

AST · строки 49–52

```
51 Возвращает LinkSetting != ELinkDisplacedMeshAssetSetting::LinkAgainstExistingPersistentAsset
```

<a id="sym-302305"></a>

## UNaniteDisplacedMeshFactory::UNaniteDisplacedMeshFactory

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 56 · function

```
UNaniteDisplacedMeshFactory::UNaniteDisplacedMeshFactory()
```

AST · строки 56–61

```
58 Записывает в bCreateNew значение true
59 Записывает в bEditAfterNew значение true
60 Записывает в SupportedClass значение UNaniteDisplacedMesh::StaticClass()
```

<a id="sym-302306"></a>

## UNaniteDisplacedMeshFactory::StaticFactoryCreateNew

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 63 · function

```
UNaniteDisplacedMesh * UNaniteDisplacedMeshFactory::StaticFactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 63–66

```
65 Возвращает static_cast<UNaniteDisplacedMesh*>(NewObject<UNaniteDisplacedMesh>(InParent, Class, Name, Flags | RF_Transactional | RF_Public | RF_Standalone))
```

<a id="sym-302307"></a>

## UNaniteDisplacedMeshFactory::FactoryCreateNew

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 68 · function

```
UObject * UNaniteDisplacedMeshFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 68–74

```
70 Объявляет — UNaniteDisplacedMesh* NewNaniteDisplacedMesh = StaticFactoryCreateNew(Class, InParent, Name, Flags, Context, Warn);
71 Записывает в NewNaniteDisplacedMesh->bIsEditable значение !bCreateReadOnlyAsset
72 Вызывает NewNaniteDisplacedMesh->MarkPackageDirty()
73 Возвращает NewNaniteDisplacedMesh
```

<a id="sym-302308"></a>

## LinkDisplacedMeshAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 76 · function

```
UNaniteDisplacedMesh * LinkDisplacedMeshAsset(UNaniteDisplacedMesh * ExistingDisplacedMesh,const FNaniteDisplacedMeshParams & InParameters,const FString & DisplacedMeshFolder,ELinkDisplacedMeshAssetSetting LinkDisplacedMeshAssetSetting,bool * bOutCreatedNewMesh)
```

AST · строки 76–83

```
78 Объявляет — FNaniteDisplacedMeshLinkParameters LinkParameters;
79 Записывает в LinkParameters.DisplacedMeshFolder значение MakeStringView(DisplacedMeshFolder)
80 Записывает в LinkParameters.LinkDisplacedMeshAssetSetting значение LinkDisplacedMeshAssetSetting
81 Записывает в LinkParameters.bOutCreatedNewMesh значение bOutCreatedNewMesh
82 Возвращает LinkDisplacedMeshAsset(ExistingDisplacedMesh, FValidatedNaniteDisplacedMeshParams(InParameters), LinkParameters)
```

<a id="sym-302309"></a>

## LinkDisplacedMeshAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 85 · function

```
UNaniteDisplacedMesh * LinkDisplacedMeshAsset(UNaniteDisplacedMesh * ExistingDisplacedMesh,FValidatedNaniteDisplacedMeshParams && InParameters,const FNaniteDisplacedMeshLinkParameters & InLinkParameters)
```

AST с фрагментами · строки 85–292

```
87 Вызывает checkf(GEditor, TEXT("There is no need to run that code if we don't have the editor"))
89 Если (InLinkParameters.bOutCreatedNewMesh)
91   Записывает в *InLinkParameters.bOutCreatedNewMesh значение false
94 Если (!InParameters.IsDisplacementRequired())
96   Возвращает nullptr
99 Объявляет — FNaniteDisplacedMeshEditorModule& NaniteDisplacedMeshEditorModule = FNaniteDisplacedMeshEditorModule::GetModule();
100 Если (NaniteDisplacedMeshEditorModule.OverrideNaniteDisplacedMeshLink.IsBound())
102   Возвращает NaniteDisplacedMeshEditorModule.OverrideNaniteDisplacedMeshLink.Execute(ExistingDisplacedMesh, MoveTemp(InParameters), InLinkParameters)
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (NaniteDisplacedMeshEditorModule.OnLinkDisplacedMeshOverride.IsBound())
108 Возвращает NaniteDisplacedMeshEditorModule.OnLinkDisplacedMeshOverride.Execute(InParameters.ConvertToNaniteDisplacedMeshParams(), FString(InLinkParameters.DisplacedMeshFolder), InLinkParameters.LinkDisplacedMeshAssetSetting)
110 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS using namespace UE::NaniteDisplacedMesh;
114 Объявляет — const bool bCanLinkAgainstPresistentAsset = Private::Factory::CanLinkAgainstPersistentAsset(InLinkParameters.LinkDisplacedMeshAssetSetting);
115 Объявляет — const bool bCanLinkAgainstTransientAsset = Private::Factory::CanLinkAgainstTransientAsset(InLinkParameters.LinkDisplacedMeshAssetSetting);
116 Объявляет — const bool bCanLinkAgainstNewAsset = Private::Factory::CanLinkAgainstNewAsset(InLinkParameters.LinkDisplacedMeshAssetSetting);
120 Если (IsValid(ExistingDisplacedMesh))
122   Если (!ExistingDisplacedMesh->HasAnyFlags(RF_Transient) && ExistingDisplacedMesh->HasAnyFlags(RF_Public))
125     Если (bCanLinkAgainstPresistentAsset)
127       Если (ExistingDisplacedMesh->Parameters.IsEquivalent(InParameters))
129         Возвращает ExistingDisplacedMesh
133   Иначе
136     Если (bCanLinkAgainstTransientAsset)
138       Если (ExistingDisplacedMesh->Parameters.IsEquivalent(InParameters))
140         Возвращает ExistingDisplacedMesh
148 Объявляет — FString DisplacedMeshName = GenerateLinkedDisplacedMeshAssetName(InParameters);
151 Объявляет — FString DisplacedAssetPath = FPaths::Combine(InLinkParameters.DisplacedMeshFolder, DisplacedMeshName);
153 Если (bCanLinkAgainstPresistentAsset)
156   Объявляет — FCookLoadScope EditorOnlyScope(ECookLoadType::EditorOnly);
157   Если (UNaniteDisplacedMesh* LoadedDisplacedMesh = LoadObject<UNaniteDisplacedMesh>(nullptr, *DisplacedAssetPath, nullptr, LOAD_Quiet))
160     Вызывает LoadedDisplacedMesh->GetPackage()->FullyLoad()
164     Если (LoadedDisplacedMesh->Parameters.IsEquivalent(InParameters))
166       Возвращает LoadedDisplacedMesh
168     Иначе
170       Объявляет — FString LoadedDisplacedMeshId = GetAggregatedIdString(LoadedDisplacedMesh->Parameters);
172       Вызывает UE_LOGF( LogNaniteDisplacedMesh, Error, "The NaniteDisplacementMesh parameters doesn't match the guid from its name (Current parameters: %ls). Updating parameters of (%ls). Consider saving the displaced mesh again to remove this error.", *LoadedDisplacedMeshId, *(LoadedDisplacedMesh->GetPathName()) )
181       Вызывает ensure(LoadedDisplacedMeshId != GetAggregatedIdString(InParameters))
183       Если (UPackage* LoadedDisplacedMeshPackage = LoadedDisplacedMesh->GetPackage())
185         Вызывает LoadedDisplacedMeshPackage->SetAssetAccessSpecifier(EAssetAccessSpecifier::Public)
188       Вызывает LoadedDisplacedMesh->PreEditChange(nullptr)
189       Записывает в LoadedDisplacedMesh->Parameters значение InParameters.ConvertToNaniteDisplacedMeshParams()
190       Записывает в LoadedDisplacedMesh->bIsEditable значение false
191       Вызывает LoadedDisplacedMesh->PostEditChange()
194       Возвращает LoadedDisplacedMesh
199 Если (bCanLinkAgainstTransientAsset)
203   Объявляет — UPackage* NaniteDisplacedMeshTransientPackage = NaniteDisplacedMeshEditorModule.GetNaniteDisplacementMeshTransientPackage();
207   Объявляет — UObject* PotentialTempAsset = FindObject<UObject>(NaniteDisplacedMeshTransientPackage, *DisplacedMeshName);
209   Если (IsValid(PotentialTempAsset))
211     Если (UNaniteDisplacedMesh* TempNaniteDisplacedMesh = Cast<UNaniteDisplacedMesh>(PotentialTempAsset))
213       Возвращает TempNaniteDisplacedMesh
217   Если (!bCanLinkAgainstNewAsset)
219     Возвращает nullptr
223   Если (PotentialTempAsset)
225     Вызывает PotentialTempAsset->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
230   Объявляет — UNaniteDisplacedMesh* TempNaniteDisplacedMesh = UNaniteDisplacedMeshFactory::StaticFactoryCreateNew( UNaniteDisplacedMesh::StaticClass(), NaniteDisplacedMeshTransientPackage, *DisplacedMeshName, RF_Transactional | RF_Transient, nullptr, nullptr );
240   Вызывает TempNaniteDisplacedMesh->ClearFlags(RF_Standalone)
241   Записывает в TempNaniteDisplacedMesh->bIsEditable значение false
242   Записывает в TempNaniteDisplacedMesh->Parameters значение InParameters.ConvertToNaniteDisplacedMeshParams()
243   Вызывает TempNaniteDisplacedMesh->PostEditChange()
245   Если (InLinkParameters.bOutCreatedNewMesh)
247     Записывает в *InLinkParameters.bOutCreatedNewMesh значение true
250   Возвращает TempNaniteDisplacedMesh
252 Иначе
252   Если (bCanLinkAgainstNewAsset)
255     Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
257     Объявляет — TStrongObjectPtr<UNaniteDisplacedMeshFactory> DisplacedMeshFactory(NewObject<UNaniteDisplacedMeshFactory>());
258     Записывает в DisplacedMeshFactory->bCreateReadOnlyAsset значение true
259     Если (UObject* Asset = AssetTools.CreateAsset(DisplacedMeshName, FString(InLinkParameters.DisplacedMeshFolder), UNaniteDisplacedMesh::StaticClass(), DisplacedMeshFactory.Get()))
261       Объявляет — UNaniteDisplacedMesh* NewDisplacedMesh = CastChecked<UNaniteDisplacedMesh>(Asset);
262       Записывает в NewDisplacedMesh->Parameters значение InParameters.ConvertToNaniteDisplacedMeshParams()
263       Объявляет — UPackage* NewDisplacedMeshPackage = NewDisplacedMesh->GetPackage();
265       Если (InLinkParameters.bForcePackageToBePublic)
267         Вызывает NewDisplacedMeshPackage->SetAssetAccessSpecifier(EAssetAccessSpecifier::Public)
270       Если (InLinkParameters.bOutCreatedNewMesh)
272         Записывает в *InLinkParameters.bOutCreatedNewMesh значение true
275       Вызывает NewDisplacedMesh->PostEditChange()
276       Возвращает NewDisplacedMesh
278     Иначе
280       Вызывает UE_LOGF( LogNaniteDisplacedMesh, Error, "Failed to create asset for %ls in folder %.*ls. Consult log for more details", *DisplacedMeshName, InLinkParameters.DisplacedMeshFolder.Len(), InLinkParameters.DisplacedMeshFolder.GetData() )
291 Возвращает nullptr
```

<a id="sym-302310"></a>

## GetSuggestedDisplacedMeshFolder

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 294 · function

```
FString GetSuggestedDisplacedMeshFolder(const FStringView & InSubPathForDisplacedMesh,const FValidatedNaniteDisplacedMeshParams & InParameters)
```

AST · строки 294–337

```
296 Если (InParameters.IsDisplacementRequired())
298   Объявляет — const FNaniteDisplacedMeshParams& Params = InParameters;
299   Если (const UPackage* Package = Params.BaseMesh->GetPackage())
301     Объявляет — const FString Path = Package->GetName();
302     Объявляет — FStringView MountPath = FPathViews::GetMountPointNameFromPath(Path, nullptr, false);
303     Если (MountPath.Len() < Path.Len())
305       Записывает в MountPath значение FStringView(MountPath.GetData(), MountPath.Len() + 1)
308     Перебор — for (const FNaniteDisplacedMeshDisplacementMap& DisplacementMap : Params.DisplacementMaps)
310       Если (DisplacementMap.Texture)
312         Если (const UPackage* TexturePackage = DisplacementMap.Texture->GetPackage())
314           Объявляет — const FString TexturePackagePath = TexturePackage->GetPathName();
315           Если (!FStringView(TexturePackagePath).StartsWith(MountPath))
317             Вызывает MountPath.Reset()
318             Выходит из ближайшего цикла или switch — break;
324     Если (!MountPath.IsEmpty())
326       Объявляет — FString Output;
327       Вызывает Output.Reserve(MountPath.Len() + InSubPathForDisplacedMesh.Len())
328       Вызывает Output.Append(MountPath)
329       Вызывает Output.Append(InSubPathForDisplacedMesh)
330       Возвращает Output
336 Возвращает FString()
```

<a id="sym-302311"></a>

## GenerateLinkedDisplacedMeshAssetName

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 341 · function

```
FString GenerateLinkedDisplacedMeshAssetName(const FNaniteDisplacedMeshParams & InParameters)
```

AST · строки 341–348

```
343 Объявляет — TStringBuilder<512> StringBuilder;
345 Вызывает StringBuilder.Append(LinkedDisplacedMeshAssetNamePrefix)
346 Вызывает StringBuilder.Append(GetAggregatedIdString(InParameters))
347 Возвращает StringBuilder.ToString()
```

<a id="sym-302312"></a>

## GetAggregatedId

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 350 · function

```
FGuid GetAggregatedId(const FNaniteDisplacedMeshParams & DisplacedMeshParams)
```

AST · строки 350–412

```
352 Объявляет — UE::DerivedData::FBuildVersionBuilder IdBuilder;
354 Если (UE::NaniteDisplacedMesh::Private::Factory::CVarUseNewAggregateID->GetBool())
356   Операция — IdBuilder << NANITE_DISPLACED_MESH_ID_VERSION
358   Операция — IdBuilder << DisplacedMeshParams.RelativeError
360   Если (IsValid(DisplacedMeshParams.BaseMesh))
362     Операция — IdBuilder << DisplacedMeshParams.BaseMesh->GetPathName()
365   Цикл — for (int32 Index = 0; Index < DisplacedMeshParams.DisplacementMaps.Num(); ++Index)
367     Объявляет — const FNaniteDisplacedMeshDisplacementMap& DisplacementMap = DisplacedMeshParams.DisplacementMaps[Index];
368     Если (IsValid(DisplacementMap.Texture) && DisplacementMap.Magnitude > 0.f)
370       Операция — IdBuilder << Index
371       Операция — IdBuilder << DisplacementMap.Texture->GetPathName()
372       Операция — IdBuilder << DisplacementMap.Magnitude
373       Операция — IdBuilder << DisplacementMap.Center
374       Если (DisplacementMap.UVChannel != 0 || DisplacementMap.MaskUVChannel != 1)
378         Объявляет — FString CustomUVChannelIdentifier = TEXT("CustomUVChannel");
379         Операция — IdBuilder << CustomUVChannelIdentifier
380         Операция — IdBuilder << DisplacementMap.UVChannel
381         Операция — IdBuilder << DisplacementMap.MaskUVChannel
386 Иначе
388   Объявляет — constexpr int32 OldNaniteDisplacedMeshIdVersion = 1;
389   Операция — IdBuilder << OldNaniteDisplacedMeshIdVersion
390   Операция — IdBuilder << DisplacedMeshParams.RelativeError
392   Если (IsValid(DisplacedMeshParams.BaseMesh))
394     Операция — IdBuilder << DisplacedMeshParams.BaseMesh->GetPackage()->GetPersistentGuid()
397   Перебор — for (auto& DisplacementMap : DisplacedMeshParams.DisplacementMaps)
399     Если (IsValid(DisplacementMap.Texture))
401       Операция — IdBuilder << DisplacementMap.Texture->GetPackage()->GetPersistentGuid()
402       Операция — IdBuilder << DisplacementMap.Texture->AddressX
403       Операция — IdBuilder << DisplacementMap.Texture->AddressY
406     Операция — IdBuilder << DisplacementMap.Magnitude
407     Операция — IdBuilder << DisplacementMap.Center
411 Возвращает IdBuilder.Build()
```

<a id="sym-302313"></a>

## GetAggregatedId

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 414 · function

```
FGuid GetAggregatedId(const UNaniteDisplacedMesh & DisplacedMesh)
```

Возвращает результат GetAggregatedId с аргументами DisplacedMesh.Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает GetAggregatedId(DisplacedMesh.Parameters)
```

<a id="sym-302314"></a>

## GetAggregatedIdString

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 419 · function

```
FString GetAggregatedIdString(const FNaniteDisplacedMeshParams & DisplacedMeshParams)
```

AST · строки 419–422

```
421 Возвращает GetAggregatedId(DisplacedMeshParams).ToString()
```

<a id="sym-302315"></a>

## GetAggregatedIdString

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Private/NaniteDisplacedMeshFactory.cpp, строка 424 · function

```
FString GetAggregatedIdString(const UNaniteDisplacedMesh & DisplacedMesh)
```

AST · строки 424–427

```
426 Возвращает GetAggregatedId(DisplacedMesh).ToString()
```

<a id="sym-302316"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetName

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/AssetTypeActions_NaniteDisplacedMesh.h, строка 10 · prototype

```
FText FAssetTypeActions_NaniteDisplacedMesh::GetName() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302221)

<a id="sym-302317"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetSupportedClass

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/AssetTypeActions_NaniteDisplacedMesh.h, строка 11 · prototype

```
UClass * FAssetTypeActions_NaniteDisplacedMesh::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302222)

<a id="sym-302318"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetTypeColor

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/AssetTypeActions_NaniteDisplacedMesh.h, строка 12 · prototype

```
FColor FAssetTypeActions_NaniteDisplacedMesh::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302223)

<a id="sym-302319"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetActions

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/AssetTypeActions_NaniteDisplacedMesh.h, строка 13 · prototype

```
void FAssetTypeActions_NaniteDisplacedMesh::GetActions(const TArray<UObject * > & InObjects,class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0303.md#sym-302224)

<a id="sym-302320"></a>

## FAssetTypeActions_NaniteDisplacedMesh::OpenAssetEditor

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/AssetTypeActions_NaniteDisplacedMesh.h, строка 14 · prototype

```
void FAssetTypeActions_NaniteDisplacedMesh::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0303.md#sym-302225)

<a id="sym-302321"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetCategories

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/AssetTypeActions_NaniteDisplacedMesh.h, строка 15 · prototype

```
uint32 FAssetTypeActions_NaniteDisplacedMesh::GetCategories()
```

[Разбор связанной реализации](symbols-0303.md#sym-302226)

<a id="sym-302322"></a>

## FAssetTypeActions_NaniteDisplacedMesh::GetAssetDescription

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/AssetTypeActions_NaniteDisplacedMesh.h, строка 16 · prototype

```
FText FAssetTypeActions_NaniteDisplacedMesh::GetAssetDescription(const struct FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302227)

<a id="sym-302323"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::RegisterClassHandler

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 45 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::RegisterClassHandler(const TSubclassOf<AActor> & ActorClass,FActorClassHandler && ActorClassHandler)
```

[Разбор связанной реализации](symbols-0303.md#sym-302252)

Комментарий исходника

```
Tell the system what to callback when a dependency was changed for an actor the specified type.
```

<a id="sym-302324"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UnregisterClassHandler

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 46 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::UnregisterClassHandler(const TSubclassOf<AActor> & ActorClass)
```

[Разбор связанной реализации](symbols-0303.md#sym-302253)

<a id="sym-302325"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateActorDependencies

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 52 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateActorDependencies(AActor * Actor,TArray<TObjectKey<UObject>> && Dependencies)
```

[Разбор связанной реализации](symbols-0303.md#sym-302254)

Комментарий исходника

```
Tell the system to track for change to the dependencies of the actor.
The system will invoke a callback after a change to any asset that this actor has a dependency.
```

<a id="sym-302326"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::RemoveActor

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 57 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::RemoveActor(const AActor * ActorToRemove)
```

[Разбор связанной реализации](symbols-0303.md#sym-302256)

Комментарий исходника

```
Tell the system to stop tracking stuff for this actor.
```

<a id="sym-302327"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::Initialize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 60 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0303.md#sym-302257)

<a id="sym-302328"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::Deinitialize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 61 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0303.md#sym-302258)

<a id="sym-302329"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPreEditChange

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 64 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPreEditChange(UObject * Object,const class FEditPropertyChain & EditPropertyChain)
```

[Разбор связанной реализации](symbols-0303.md#sym-302259)

<a id="sym-302330"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPostEditChange

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 65 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0303.md#sym-302260)

<a id="sym-302331"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectsReplaced

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 66 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0303.md#sym-302261)

<a id="sym-302332"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnLevelActorDeleted

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 67 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0303.md#sym-302262)

<a id="sym-302333"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPreImport

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 69 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPreImport(UFactory * InFactory,UClass * InClass,UObject * InParent,const FName & Name,const TCHAR * Type)
```

[Разбор связанной реализации](symbols-0303.md#sym-302263)

<a id="sym-302334"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPostImport

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 70 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnAssetPostImport(UFactory * InFactory,UObject * InCreatedObject)
```

[Разбор связанной реализации](symbols-0303.md#sym-302264)

<a id="sym-302335"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::CanObjectBeTracked

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 72 · prototype

```
UE_API bool UGeneratedNaniteDisplacedMeshEditorSubsystem::CanObjectBeTracked(UObject * InObject)
```

[Разбор связанной реализации](symbols-0303.md#sym-302265)

<a id="sym-302336"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::RemoveActor

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 73 · prototype

```
UE_API bool UGeneratedNaniteDisplacedMeshEditorSubsystem::RemoveActor(TObjectKey<AActor> InActorToRemove,uint32 InWeakActorHash)
```

[Разбор связанной реализации](symbols-0303.md#sym-302266)

<a id="sym-302337"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FindClassHandler

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 75 · prototype

```
UE_API FActorClassHandler * UGeneratedNaniteDisplacedMeshEditorSubsystem::FindClassHandler(UClass * Class)
```

[Разбор связанной реализации](symbols-0303.md#sym-302267)

<a id="sym-302338"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::ShouldCallback

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 76 · prototype

```
UE_API bool UGeneratedNaniteDisplacedMeshEditorSubsystem::ShouldCallback(UClass * AssetClass,const FActorClassHandler & ClassHandler,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0303.md#sym-302268)

<a id="sym-302339"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacedMeshesDueToAssetChanges

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 78 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacedMeshesDueToAssetChanges(UObject * Asset)
```

[Разбор связанной реализации](symbols-0303.md#sym-302269)

<a id="sym-302340"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacementMeshToAssets

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 79 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateDisplacementMeshToAssets(UNaniteDisplacedMesh * DisplacementMesh)
```

[Разбор связанной реализации](symbols-0303.md#sym-302270)

<a id="sym-302341"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::WaitForDependentDisplacedMeshesToFinishTheirCompilation

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 80 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::WaitForDependentDisplacedMeshesToFinishTheirCompilation(UObject * AssetAboutToChange)
```

[Разбор связанной реализации](symbols-0303.md#sym-302271)

<a id="sym-302342"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::RemoveDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 91 · prototype

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::RemoveDisplacedMesh(UNaniteDisplacedMesh * DisplacedMesh)
```

[Разбор связанной реализации](symbols-0303.md#sym-302277)

<a id="sym-302343"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::RemoveAssetForReimportTracking

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 92 · prototype

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::RemoveAssetForReimportTracking(UObject * Object)
```

[Разбор связанной реализации](symbols-0303.md#sym-302278)

<a id="sym-302344"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::AddDisplacedMesh

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 94 · prototype

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::AddDisplacedMesh(UNaniteDisplacedMesh * Mesh,TSet<UObject * > && AssetsToTrack)
```

[Разбор связанной реализации](symbols-0303.md#sym-302279)

<a id="sym-302345"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetMeshesThatUseAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 96 · prototype

```
const TArray<TObjectKey<UNaniteDisplacedMesh>> UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetMeshesThatUseAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0303.md#sym-302280)

<a id="sym-302346"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetMeshesThatUseAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 97 · prototype

```
const TArray<TObjectKey<UNaniteDisplacedMesh>> UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetMeshesThatUseAsset(UObject * Object,uint32 Hash)
```

[Разбор связанной реализации](symbols-0303.md#sym-302281)

<a id="sym-302347"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::ReplaceObject

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 99 · prototype

```
void UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::ReplaceObject(UObject * OldObject,UObject * NewObject)
```

[Разбор связанной реализации](symbols-0303.md#sym-302282)

<a id="sym-302348"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetAllocatedSize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 101 · prototype

```
SIZE_T UGeneratedNaniteDisplacedMeshEditorSubsystem::FBidirectionalAssetsAndDisplacementMeshMap::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302274)

<a id="sym-302349"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::NotifyUObjectDeleted

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 125 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

[Разбор связанной реализации](symbols-0303.md#sym-302272)

Комментарий исходника

```
Begin FUObjectArray::FUObjectDeleteListener Api
```

<a id="sym-302350"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::OnUObjectArrayShutdown

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 126 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::OnUObjectArrayShutdown()
```

[Разбор связанной реализации](symbols-0303.md#sym-302273)

<a id="sym-302351"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::GetAllocatedSize

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 127 · prototype

```
UE_API SIZE_T UGeneratedNaniteDisplacedMeshEditorSubsystem::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302275)

<a id="sym-302352"></a>

## UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateIsEngineCollectingGarbage

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/GeneratedNaniteDisplacedMeshEditorSubsystem.h, строка 130 · prototype

```
UE_API void UGeneratedNaniteDisplacedMeshEditorSubsystem::UpdateIsEngineCollectingGarbage(bool bIsCollectingGarbage)
```

[Разбор связанной реализации](symbols-0303.md#sym-302276)

<a id="sym-302353"></a>

## FNaniteDisplacedMeshDetails::MakeInstance

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FNaniteDisplacedMeshDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0303.md#sym-302283)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-302354"></a>

## FNaniteDisplacedMeshDetails::CustomizeDetails

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshCustomization.h, строка 26 · prototype

```
void FNaniteDisplacedMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0303.md#sym-302284)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-302355"></a>

## FNaniteDisplacedMeshDetails::ApplyNaniteDisplacedMeshParams

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshCustomization.h, строка 29 · prototype

```
FReply FNaniteDisplacedMeshDetails::ApplyNaniteDisplacedMeshParams()
```

[Разбор связанной реализации](symbols-0303.md#sym-302285)

<a id="sym-302356"></a>

## FNaniteDisplacedMeshDetails::IsApplyNaniteDisplacedMeshParamsNeeded

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshCustomization.h, строка 31 · prototype

```
bool FNaniteDisplacedMeshDetails::IsApplyNaniteDisplacedMeshParamsNeeded() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302286)

<a id="sym-302357"></a>

## FNaniteDisplacedMeshDetails::DoesParamDifferFromOriginalValue

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshCustomization.h, строка 33 · prototype

```
bool FNaniteDisplacedMeshDetails::DoesParamDifferFromOriginalValue(TSharedPtr<IPropertyHandle> Handle,int32 ObjectIndex)
```

[Разбор связанной реализации](symbols-0303.md#sym-302287)

<a id="sym-302358"></a>

## FNaniteDisplacedMeshDetails::ResetParamToOriginalValue

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshCustomization.h, строка 35 · prototype

```
void FNaniteDisplacedMeshDetails::ResetParamToOriginalValue(TSharedPtr<IPropertyHandle> Handle,int32 ObjectIndex)
```

[Разбор связанной реализации](symbols-0303.md#sym-302288)

<a id="sym-302359"></a>

## FNaniteDisplacedMeshDetails::GetCanEditAttribute

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshCustomization.h, строка 37 · prototype

```
TAttribute<bool> FNaniteDisplacedMeshDetails::GetCanEditAttribute(int32 ObjectIndex)
```

[Разбор связанной реализации](symbols-0303.md#sym-302289)

<a id="sym-302360"></a>

## UNaniteDisplacedMeshFactory::UNaniteDisplacedMeshFactory

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 22 · prototype

```
UE_API UNaniteDisplacedMeshFactory::UNaniteDisplacedMeshFactory()
```

[Разбор связанной реализации](symbols-0303.md#sym-302305)

<a id="sym-302361"></a>

## UNaniteDisplacedMeshFactory::FactoryCreateNew

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 25 · prototype

```
UE_API UObject * UNaniteDisplacedMeshFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0303.md#sym-302307)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-302362"></a>

## UNaniteDisplacedMeshFactory::StaticFactoryCreateNew

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 26 · prototype

```
UE_API UNaniteDisplacedMesh * UNaniteDisplacedMeshFactory::StaticFactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0303.md#sym-302306)

<a id="sym-302363"></a>

## LinkDisplacedMeshAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 48 · prototype

```
UNaniteDisplacedMesh * LinkDisplacedMeshAsset(UNaniteDisplacedMesh * ExistingDisplacedMesh,const FNaniteDisplacedMeshParams & InParameters,const FString & DisplacedMeshFolder,ELinkDisplacedMeshAssetSetting LinkDisplacedMeshAssetSetting=ELinkDisplacedMeshAssetSetting::LinkAgainstPersistentAsset,bool * bOutCreatedNewMesh=nullptr)
```

[Разбор связанной реализации](symbols-0303.md#sym-302308)

<a id="sym-302364"></a>

## LinkDisplacedMeshAsset

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 56 · prototype

```
UNaniteDisplacedMesh * LinkDisplacedMeshAsset(UNaniteDisplacedMesh * ExistingDisplacedMesh,FValidatedNaniteDisplacedMeshParams && InParameters,const FNaniteDisplacedMeshLinkParameters & InLinkParameters)
```

[Разбор связанной реализации](symbols-0303.md#sym-302309)

<a id="sym-302365"></a>

## GetSuggestedDisplacedMeshFolder

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 66 · prototype

```
FString GetSuggestedDisplacedMeshFolder(const FStringView & InSubPathForDisplacedMesh,const FValidatedNaniteDisplacedMeshParams & InParameters)
```

[Разбор связанной реализации](symbols-0303.md#sym-302310)

Комментарий исходника

```
Suggest a path to store the displaced base on if the asset used to generate the mesh all live in the same plugin.
@return A non empty string if it has a folder suggestion for the displaced mesh
```

<a id="sym-302366"></a>

## GenerateLinkedDisplacedMeshAssetName

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 70 · prototype

```
FString GenerateLinkedDisplacedMeshAssetName(const FNaniteDisplacedMeshParams & InParameters)
```

[Разбор связанной реализации](symbols-0303.md#sym-302311)

<a id="sym-302367"></a>

## GetAggregatedId

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 72 · prototype

```
FGuid GetAggregatedId(const FNaniteDisplacedMeshParams & DisplacedMeshParams)
```

[Разбор связанной реализации](symbols-0303.md#sym-302312)

<a id="sym-302368"></a>

## GetAggregatedId

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 73 · prototype

```
FGuid GetAggregatedId(const UNaniteDisplacedMesh & DisplacedMesh)
```

[Разбор связанной реализации](symbols-0303.md#sym-302313)

<a id="sym-302369"></a>

## GetAggregatedIdString

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 75 · prototype

```
FString GetAggregatedIdString(const FNaniteDisplacedMeshParams & DisplacedMeshParams)
```

[Разбор связанной реализации](symbols-0303.md#sym-302314)

<a id="sym-302370"></a>

## GetAggregatedIdString

Plugins/Experimental/NaniteDisplacedMesh/Source/NaniteDisplacedMeshEditor/Public/NaniteDisplacedMeshFactory.h, строка 76 · prototype

```
FString GetAggregatedIdString(const UNaniteDisplacedMesh & DisplacedMesh)
```

[Разбор связанной реализации](symbols-0303.md#sym-302315)

<a id="sym-302371"></a>

## FNetworkServiceDiscoveryAndroid::FNetworkServiceDiscoveryAndroid

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 14 · function

```
FNetworkServiceDiscoveryAndroid::FNetworkServiceDiscoveryAndroid()
```

AST · строки 14–18

```
16 Записывает в Instance значение this
17 Вызывает InitJNI()
```

<a id="sym-302372"></a>

## FNetworkServiceDiscoveryAndroid::~FNetworkServiceDiscoveryAndroid

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 20 · function

```
FNetworkServiceDiscoveryAndroid::~FNetworkServiceDiscoveryAndroid()
```

AST · строки 20–48

```
22 Если (bJNIInitialized)
24   Вызывает UnregisterService(FString())
25   Вызывает StopDiscovery()
29 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
30 Если (Env)
32   Если (HelperInstance)
34     Вызывает Env->DeleteGlobalRef(HelperInstance)
35     Записывает в HelperInstance значение nullptr
37   Если (HelperClass)
39     Вызывает Env->DeleteGlobalRef(HelperClass)
40     Записывает в HelperClass значение nullptr
44 Если (Instance == this)
46   Записывает в Instance значение nullptr
```

<a id="sym-302373"></a>

## FNetworkServiceDiscoveryAndroid::InitJNI

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 50 · function

```
bool FNetworkServiceDiscoveryAndroid::InitJNI()
```

AST · строки 50–136

```
52 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
53 Если (!Env)
55   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Android: Failed to get JNI environment")
56   Возвращает false
60 Объявляет — jclass LocalClass = FAndroidApplication::FindJavaClass("com/epicgames/unreal/NetworkServiceDiscoveryHelper");
61 Если (!LocalClass)
63   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Android: Failed to find NetworkServiceDiscoveryHelper class")
64   Вызывает Env->ExceptionClear()
65   Возвращает false
67 Записывает в HelperClass значение (jclass)Env->NewGlobalRef(LocalClass)
68 Вызывает Env->DeleteLocalRef(LocalClass)
71 Объявляет — jmethodID InitMethod = Env->GetStaticMethodID(HelperClass, "Initialize", "(Landroid/content/Context;)V");
72 Вызывает Env->ExceptionClear()
73 Если (InitMethod)
75   Объявляет — jobject Activity = FAndroidApplication::GetGameActivityThis();
76   Вызывает Env->CallStaticVoidMethod(HelperClass, InitMethod, Activity)
77   Вызывает Env->ExceptionClear()
81 Объявляет — jmethodID GetInstanceMethod = Env->GetStaticMethodID(HelperClass, "GetInstance", "()Lcom/epicgames/unreal/NetworkServiceDiscoveryHelper;");
82 Вызывает Env->ExceptionClear()
83 Если (GetInstanceMethod)
85   Объявляет — jobject LocalInstance = Env->CallStaticObjectMethod(HelperClass, GetInstanceMethod);
86   Вызывает Env->ExceptionClear()
87   Если (LocalInstance)
89     Записывает в HelperInstance значение Env->NewGlobalRef(LocalInstance)
90     Вызывает Env->DeleteLocalRef(LocalInstance)
94 Если (!HelperInstance)
96   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Android: Failed to get helper instance")
98   Вызывает Env->DeleteGlobalRef(HelperClass)
99   Записывает в HelperClass значение nullptr
100   Возвращает false
104 Записывает в RegisterServiceMethod значение Env->GetMethodID(HelperClass, "registerService", "(Ljava/lang/String;Ljava/lang/String;I[Ljava/lang/String;[Ljava/lang/String;)Z")
106 Вызывает Env->ExceptionClear()
107 Записывает в UnregisterServiceMethod значение Env->GetMethodID(HelperClass, "unregisterService", "(Ljava/lang/String;)V")
108 Вызывает Env->ExceptionClear()
109 Записывает в StartDiscoveryMethod значение Env->GetMethodID(HelperClass, "startDiscovery", "(Ljava/lang/String;)Z")
110 Вызывает Env->ExceptionClear()
111 Записывает в StopDiscoveryMethod значение Env->GetMethodID(HelperClass, "stopDiscovery", "()V")
112 Вызывает Env->ExceptionClear()
113 Записывает в ResolveServiceMethod значение Env->GetMethodID(HelperClass, "resolveService", "(Ljava/lang/String;Ljava/lang/String;)V")
115 Вызывает Env->ExceptionClear()
116 Записывает в IsServiceRegisteredMethod значение Env->GetMethodID(HelperClass, "isServiceRegistered", "(Ljava/lang/String;)Z")
117 Вызывает Env->ExceptionClear()
118 Записывает в IsDiscoveringMethod значение Env->GetMethodID(HelperClass, "isDiscovering", "()Z")
119 Вызывает Env->ExceptionClear()
121 Если (!RegisterServiceMethod || !UnregisterServiceMethod || !StartDiscoveryMethod || !StopDiscoveryMethod || !ResolveServiceMethod || !IsServiceRegisteredMethod || !IsDiscoveringMethod)
124   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Android: Failed to resolve one or more JNI method IDs. Check ProGuard rules and Java method signatures.")
126   Вызывает Env->DeleteGlobalRef(HelperInstance)
127   Записывает в HelperInstance значение nullptr
128   Вызывает Env->DeleteGlobalRef(HelperClass)
129   Записывает в HelperClass значение nullptr
130   Возвращает false
133 Записывает в bJNIInitialized значение true
134 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Android: JNI initialized successfully")
135 Возвращает true
```

<a id="sym-302374"></a>

## FNetworkServiceDiscoveryAndroid::RegisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 140 · function

```
bool FNetworkServiceDiscoveryAndroid::RegisterService(const FString & ServiceName,const FString & ServiceType,int32 Port,const TMap<FString,FString> & TxtRecord)
```

AST · строки 140–201

```
142 Если (!bJNIInitialized)
144   Возвращает false
147 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
148 Если (!Env)
150   Возвращает false
153 Объявляет — jstring JName = Env->NewStringUTF(TCHAR_TO_UTF8(*ServiceName));
154 Объявляет — jstring JType = Env->NewStringUTF(TCHAR_TO_UTF8(*ServiceType));
157 Объявляет — jobjectArray JKeys = nullptr;
158 Объявляет — jobjectArray JValues = nullptr;
160 Если (TxtRecord.Num() > 0)
162   Объявляет — jclass StringClass = Env->FindClass("java/lang/String");
163   Если (StringClass)
165     Записывает в JKeys значение Env->NewObjectArray(TxtRecord.Num(), StringClass, nullptr)
166     Записывает в JValues значение Env->NewObjectArray(TxtRecord.Num(), StringClass, nullptr)
168     Если (JKeys && JValues)
170       Объявляет — int32 Index = 0;
171       Перебор — for (const auto& Pair : TxtRecord)
173         Объявляет — jstring JKey = Env->NewStringUTF(TCHAR_TO_UTF8(*Pair.Key));
174         Объявляет — jstring JValue = Env->NewStringUTF(TCHAR_TO_UTF8(*Pair.Value));
175         Вызывает Env->SetObjectArrayElement(JKeys, Index, JKey)
176         Вызывает Env->SetObjectArrayElement(JValues, Index, JValue)
177         Вызывает Env->DeleteLocalRef(JKey)
178         Вызывает Env->DeleteLocalRef(JValue)
179         Операция — Index++
182     Вызывает Env->DeleteLocalRef(StringClass)
186 Объявляет — jboolean Result = Env->CallBooleanMethod(HelperInstance, RegisterServiceMethod, JName, JType, (jint)Port, JKeys, JValues);
188 Если (Env->ExceptionCheck())
190   Вызывает Env->ExceptionClear()
191   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Android: Exception in RegisterService")
192   Записывает в Result значение JNI_FALSE
195 Вызывает Env->DeleteLocalRef(JName)
196 Вызывает Env->DeleteLocalRef(JType)
197 Если (JKeys)
197   Вызывает Env->DeleteLocalRef(JKeys)
198 Если (JValues)
198   Вызывает Env->DeleteLocalRef(JValues)
200 Возвращает (bool)Result
```

<a id="sym-302375"></a>

## FNetworkServiceDiscoveryAndroid::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 203 · function

```
void FNetworkServiceDiscoveryAndroid::UnregisterService(const FString & ServiceName)
```

AST · строки 203–222

```
205 Если (!bJNIInitialized)
207   Завершает вызов без значения
210 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
211 Если (Env)
213   Объявляет — jstring JName = Env->NewStringUTF(TCHAR_TO_UTF8(*ServiceName));
214   Вызывает Env->CallVoidMethod(HelperInstance, UnregisterServiceMethod, JName)
215   Если (Env->ExceptionCheck())
217     Вызывает Env->ExceptionClear()
218     Вызывает UE_LOGF(LogNetworkServiceDiscovery, Warning, "Android: Exception in UnregisterService")
220   Вызывает Env->DeleteLocalRef(JName)
```

<a id="sym-302376"></a>

## FNetworkServiceDiscoveryAndroid::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 224 · function

```
bool FNetworkServiceDiscoveryAndroid::IsServiceRegistered(const FString & ServiceName) const
```

AST · строки 224–240

```
226 Если (!bJNIInitialized)
228   Возвращает false
231 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
232 Если (Env)
234   Объявляет — jstring JName = Env->NewStringUTF(TCHAR_TO_UTF8(*ServiceName));
235   Объявляет — jboolean Result = Env->CallBooleanMethod(HelperInstance, IsServiceRegisteredMethod, JName);
236   Вызывает Env->DeleteLocalRef(JName)
237   Возвращает (bool)Result
239 Возвращает false
```

<a id="sym-302377"></a>

## FNetworkServiceDiscoveryAndroid::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 244 · function

```
bool FNetworkServiceDiscoveryAndroid::StartDiscovery(const FString & ServiceType)
```

AST · строки 244–269

```
246 Если (!bJNIInitialized)
248   Возвращает false
251 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
252 Если (!Env)
254   Возвращает false
257 Объявляет — jstring JType = Env->NewStringUTF(TCHAR_TO_UTF8(*ServiceType));
258 Объявляет — jboolean Result = Env->CallBooleanMethod(HelperInstance, StartDiscoveryMethod, JType);
260 Если (Env->ExceptionCheck())
262   Вызывает Env->ExceptionClear()
263   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Android: Exception in StartDiscovery")
264   Записывает в Result значение JNI_FALSE
266 Вызывает Env->DeleteLocalRef(JType)
268 Возвращает (bool)Result
```

<a id="sym-302378"></a>

## FNetworkServiceDiscoveryAndroid::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 271 · function

```
void FNetworkServiceDiscoveryAndroid::StopDiscovery()
```

AST · строки 271–291

```
273 Если (!bJNIInitialized)
275   Завершает вызов без значения
278 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
279 Если (Env)
281   Вызывает Env->CallVoidMethod(HelperInstance, StopDiscoveryMethod)
282   Если (Env->ExceptionCheck())
284     Вызывает Env->ExceptionClear()
285     Вызывает UE_LOGF(LogNetworkServiceDiscovery, Warning, "Android: Exception in StopDiscovery")
289 Объявляет — FScopeLock Lock(&ServicesLock);
290 Вызывает DiscoveredServices.Empty()
```

<a id="sym-302379"></a>

## FNetworkServiceDiscoveryAndroid::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 293 · function

```
bool FNetworkServiceDiscoveryAndroid::IsDiscovering() const
```

AST · строки 293–306

```
295 Если (!bJNIInitialized)
297   Возвращает false
300 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
301 Если (Env)
303   Возвращает (bool)Env->CallBooleanMethod(HelperInstance, IsDiscoveringMethod)
305 Возвращает false
```

<a id="sym-302380"></a>

## FNetworkServiceDiscoveryAndroid::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 308 · function

```
void FNetworkServiceDiscoveryAndroid::ResolveService(const FNetworkServiceInfo & Service)
```

AST · строки 308–331

```
310 Если (!bJNIInitialized)
312   Завершает вызов без значения
315 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
316 Если (!Env)
318   Завершает вызов без значения
321 Объявляет — jstring JName = Env->NewStringUTF(TCHAR_TO_UTF8(*Service.ServiceName));
322 Объявляет — jstring JType = Env->NewStringUTF(TCHAR_TO_UTF8(*Service.ServiceType));
323 Вызывает Env->CallVoidMethod(HelperInstance, ResolveServiceMethod, JName, JType)
324 Если (Env->ExceptionCheck())
326   Вызывает Env->ExceptionClear()
327   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Warning, "Android: Exception in ResolveService")
329 Вызывает Env->DeleteLocalRef(JName)
330 Вызывает Env->DeleteLocalRef(JType)
```

<a id="sym-302381"></a>

## FNetworkServiceDiscoveryAndroid::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 333 · function

```
TArray<FNetworkServiceInfo> FNetworkServiceDiscoveryAndroid::GetDiscoveredServices() const
```

AST · строки 333–337

```
335 Объявляет — FScopeLock Lock(&ServicesLock);
336 Возвращает DiscoveredServices
```

<a id="sym-302382"></a>

## FNetworkServiceDiscoveryAndroid::HandleServiceFound

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 341 · function

```
void FNetworkServiceDiscoveryAndroid::HandleServiceFound(const FString & ServiceName,const FString & ServiceType)
```

AST · строки 341–352

```
343 Объявляет — FNetworkServiceInfo Info;
344 Записывает в Info.ServiceName значение ServiceName
345 Записывает в Info.ServiceType значение ServiceType
348 Объявляет — FScopeLock Lock(&ServicesLock);
349 Вызывает DiscoveredServices.Add(Info)
351 Вызывает OnServiceFoundDelegate.Broadcast(Info)
```

<a id="sym-302383"></a>

## FNetworkServiceDiscoveryAndroid::HandleServiceLost

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 354 · function

```
void FNetworkServiceDiscoveryAndroid::HandleServiceLost(const FString & ServiceName,const FString & ServiceType)
```

AST · строки 354–368

```
356 Объявляет — FNetworkServiceInfo Info;
357 Записывает в Info.ServiceName значение ServiceName
358 Записывает в Info.ServiceType значение ServiceType
361 Объявляет — FScopeLock Lock(&ServicesLock);
362 Вызывает DiscoveredServices.RemoveAll([&ServiceName, &ServiceType](const FNetworkServiceInfo& Existing) { return Existing.ServiceName == ServiceName && Existing.ServiceType == ServiceType; })
367 Вызывает OnServiceLostDelegate.Broadcast(Info)
```

<a id="sym-302384"></a>

## FNetworkServiceDiscoveryAndroid::HandleServiceLost::__anon18853fd60102

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 363 · function

```
FNetworkServiceDiscoveryAndroid::HandleServiceLost::__anon18853fd60102(const FNetworkServiceInfo& Existing)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [&ServiceName, &ServiceType]
364 Возвращает Existing.ServiceName == ServiceName && Existing.ServiceType == ServiceType
```

<a id="sym-302385"></a>

## FNetworkServiceDiscoveryAndroid::HandleServiceResolved

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 370 · function

```
void FNetworkServiceDiscoveryAndroid::HandleServiceResolved(const FNetworkServiceInfo & Service)
```

AST · строки 370–384

```
373 Объявляет — FScopeLock Lock(&ServicesLock);
374 Перебор — for (FNetworkServiceInfo& Existing : DiscoveredServices)
376   Если (Existing.ServiceName == Service.ServiceName && Existing.ServiceType == Service.ServiceType)
378     Записывает в Existing значение Service
379     Выходит из ближайшего цикла или switch — break;
383 Вызывает OnServiceResolvedDelegate.Broadcast(Service)
```

<a id="sym-302386"></a>

## FNetworkServiceDiscoveryAndroid::HandleServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 386 · function

```
void FNetworkServiceDiscoveryAndroid::HandleServiceRegistered(const FString & ServiceName,const FString & ServiceType,int32 Port)
```

AST · строки 386–394

```
388 Объявляет — FNetworkServiceInfo Info;
389 Записывает в Info.ServiceName значение ServiceName
390 Записывает в Info.ServiceType значение ServiceType
391 Записывает в Info.Port значение Port
392 Записывает в Info.bIsResolved значение true
393 Вызывает OnServiceRegisteredDelegate.Broadcast(Info)
```

<a id="sym-302387"></a>

## FNetworkServiceDiscoveryAndroid::HandleError

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 396 · function

```
void FNetworkServiceDiscoveryAndroid::HandleError(const FString & ErrorMessage)
```

Передаёт управление OnDiscoveryErrorDelegate.Broadcast с аргументами ErrorMessage. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает OnDiscoveryErrorDelegate.Broadcast(ErrorMessage)
```

<a id="sym-302388"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceFound

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 408 · function

```
JNIEXPORT void JNICALL Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceFound(JNIEnv * Env,jclass Clazz,jstring JServiceName,jstring JServiceType)
```

AST · строки 408–425

```
411 Объявляет — const char* NameChars = Env->GetStringUTFChars(JServiceName, nullptr);
412 Объявляет — const char* TypeChars = Env->GetStringUTFChars(JServiceType, nullptr);
413 Объявляет — FString ServiceName = UTF8_TO_TCHAR(NameChars);
414 Объявляет — FString ServiceType = UTF8_TO_TCHAR(TypeChars);
415 Вызывает Env->ReleaseStringUTFChars(JServiceName, NameChars)
416 Вызывает Env->ReleaseStringUTFChars(JServiceType, TypeChars)
418 Вызывает AsyncTask(ENamedThreads::GameThread, [ServiceName, ServiceType]() { if (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance()) { Impl->HandleServiceFound(ServiceName, ServiceType); } })
```

<a id="sym-302389"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceFound::__anon18853fd60202

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 419 · function

```
Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceFound::__anon18853fd60202()
```

Лямбда AST · строки 419–424

```
418 Захват лямбды — [ServiceName, ServiceType]
420 Если (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance())
422   Вызывает Impl->HandleServiceFound(ServiceName, ServiceType)
```

<a id="sym-302390"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceLost

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 427 · function

```
JNIEXPORT void JNICALL Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceLost(JNIEnv * Env,jclass Clazz,jstring JServiceName,jstring JServiceType)
```

AST · строки 427–444

```
430 Объявляет — const char* NameChars = Env->GetStringUTFChars(JServiceName, nullptr);
431 Объявляет — const char* TypeChars = Env->GetStringUTFChars(JServiceType, nullptr);
432 Объявляет — FString ServiceName = UTF8_TO_TCHAR(NameChars);
433 Объявляет — FString ServiceType = UTF8_TO_TCHAR(TypeChars);
434 Вызывает Env->ReleaseStringUTFChars(JServiceName, NameChars)
435 Вызывает Env->ReleaseStringUTFChars(JServiceType, TypeChars)
437 Вызывает AsyncTask(ENamedThreads::GameThread, [ServiceName, ServiceType]() { if (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance()) { Impl->HandleServiceLost(ServiceName, ServiceType); } })
```

<a id="sym-302391"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceLost::__anon18853fd60302

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 438 · function

```
Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceLost::__anon18853fd60302()
```

Лямбда AST · строки 438–443

```
437 Захват лямбды — [ServiceName, ServiceType]
439 Если (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance())
441   Вызывает Impl->HandleServiceLost(ServiceName, ServiceType)
```

<a id="sym-302392"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceResolved

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 446 · function

```
JNIEXPORT void JNICALL Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceResolved(JNIEnv * Env,jclass Clazz,jstring JServiceName,jstring JServiceType,jstring JHostAddress,jint JPort,jobjectArray JTxtKeys,jobjectArray JTxtValues)
```

AST · строки 446–499

```
450 Объявляет — const char* NameChars = Env->GetStringUTFChars(JServiceName, nullptr);
451 Объявляет — const char* TypeChars = Env->GetStringUTFChars(JServiceType, nullptr);
452 Объявляет — const char* AddrChars = Env->GetStringUTFChars(JHostAddress, nullptr);
454 Объявляет — FNetworkServiceInfo Info;
455 Записывает в Info.ServiceName значение UTF8_TO_TCHAR(NameChars)
456 Записывает в Info.ServiceType значение UTF8_TO_TCHAR(TypeChars)
457 Записывает в Info.Address значение UTF8_TO_TCHAR(AddrChars)
458 Записывает в Info.Port значение (int32)JPort
459 Записывает в Info.bIsResolved значение true
461 Вызывает Env->ReleaseStringUTFChars(JServiceName, NameChars)
462 Вызывает Env->ReleaseStringUTFChars(JServiceType, TypeChars)
463 Вызывает Env->ReleaseStringUTFChars(JHostAddress, AddrChars)
466 Если (JTxtKeys && JTxtValues)
468   Объявляет — int32 Count = Env->GetArrayLength(JTxtKeys);
469   Цикл — for (int32 i = 0; i < Count; i++)
471     Объявляет — jstring JKey = (jstring)Env->GetObjectArrayElement(JTxtKeys, i);
472     Объявляет — jstring JValue = (jstring)Env->GetObjectArrayElement(JTxtValues, i);
474     Если (JKey && JValue)
476       Объявляет — const char* KeyChars = Env->GetStringUTFChars(JKey, nullptr);
477       Объявляет — const char* ValueChars = Env->GetStringUTFChars(JValue, nullptr);
479       Если (KeyChars && ValueChars)
481         Вызывает Info.TxtRecord.Add(UTF8_TO_TCHAR(KeyChars), UTF8_TO_TCHAR(ValueChars))
484       Если (KeyChars)
484         Вызывает Env->ReleaseStringUTFChars(JKey, KeyChars)
485       Если (ValueChars)
485         Вызывает Env->ReleaseStringUTFChars(JValue, ValueChars)
487     Если (JKey)
487       Вызывает Env->DeleteLocalRef(JKey)
488     Если (JValue)
488       Вызывает Env->DeleteLocalRef(JValue)
492 Вызывает AsyncTask(ENamedThreads::GameThread, [Info]() { if (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance()) { Impl->HandleServiceResolved(Info); } })
```

<a id="sym-302393"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceResolved::__anon18853fd60402

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 493 · function

```
Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceResolved::__anon18853fd60402()
```

Лямбда AST · строки 493–498

```
492 Захват лямбды — [Info]
494 Если (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance())
496   Вызывает Impl->HandleServiceResolved(Info)
```

<a id="sym-302394"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 501 · function

```
JNIEXPORT void JNICALL Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceRegistered(JNIEnv * Env,jclass Clazz,jstring JServiceName,jstring JServiceType,jint JPort)
```

AST · строки 501–519

```
504 Объявляет — const char* NameChars = Env->GetStringUTFChars(JServiceName, nullptr);
505 Объявляет — const char* TypeChars = Env->GetStringUTFChars(JServiceType, nullptr);
506 Объявляет — FString ServiceName = UTF8_TO_TCHAR(NameChars);
507 Объявляет — FString ServiceType = UTF8_TO_TCHAR(TypeChars);
508 Объявляет — int32 Port = (int32)JPort;
509 Вызывает Env->ReleaseStringUTFChars(JServiceName, NameChars)
510 Вызывает Env->ReleaseStringUTFChars(JServiceType, TypeChars)
512 Вызывает AsyncTask(ENamedThreads::GameThread, [ServiceName, ServiceType, Port]() { if (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance()) { Impl->HandleServiceRegistered(ServiceName, ServiceType, Port); } })
```

<a id="sym-302395"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceRegistered::__anon18853fd60502

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 513 · function

```
Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnServiceRegistered::__anon18853fd60502()
```

Лямбда AST · строки 513–518

```
512 Захват лямбды — [ServiceName, ServiceType, Port]
514 Если (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance())
516   Вызывает Impl->HandleServiceRegistered(ServiceName, ServiceType, Port)
```

<a id="sym-302396"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnError

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 521 · function

```
JNIEXPORT void JNICALL Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnError(JNIEnv * Env,jclass Clazz,jstring JErrorMessage)
```

AST · строки 521–535

```
524 Объявляет — const char* MsgChars = Env->GetStringUTFChars(JErrorMessage, nullptr);
525 Объявляет — FString ErrorMessage = UTF8_TO_TCHAR(MsgChars);
526 Вызывает Env->ReleaseStringUTFChars(JErrorMessage, MsgChars)
528 Вызывает AsyncTask(ENamedThreads::GameThread, [ErrorMessage]() { if (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance()) { Impl->HandleError(ErrorMessage); } })
```

<a id="sym-302397"></a>

## Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnError::__anon18853fd60602

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.cpp, строка 529 · function

```
Java_com_epicgames_unreal_NetworkServiceDiscoveryHelper_nativeOnError::__anon18853fd60602()
```

Лямбда AST · строки 529–534

```
528 Захват лямбды — [ErrorMessage]
530 Если (FNetworkServiceDiscoveryAndroid* Impl = FNetworkServiceDiscoveryAndroid::GetInstance())
532   Вызывает Impl->HandleError(ErrorMessage)
```

<a id="sym-302398"></a>

## FNetworkServiceDiscoveryAndroid::FNetworkServiceDiscoveryAndroid

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 17 · prototype

```
FNetworkServiceDiscoveryAndroid::FNetworkServiceDiscoveryAndroid()
```

[Разбор связанной реализации](symbols-0303.md#sym-302371)

<a id="sym-302399"></a>

## FNetworkServiceDiscoveryAndroid::~FNetworkServiceDiscoveryAndroid

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 18 · prototype

```
FNetworkServiceDiscoveryAndroid::~FNetworkServiceDiscoveryAndroid()
```

[Разбор связанной реализации](symbols-0303.md#sym-302372)

<a id="sym-302400"></a>

## FNetworkServiceDiscoveryAndroid::FNetworkServiceDiscoveryAndroid

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 21 · prototype

```
FNetworkServiceDiscoveryAndroid::FNetworkServiceDiscoveryAndroid(const FNetworkServiceDiscoveryAndroid &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-302401"></a>

## FNetworkServiceDiscoveryAndroid::operator =

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 22 · prototype

```
FNetworkServiceDiscoveryAndroid & FNetworkServiceDiscoveryAndroid::operator =(const FNetworkServiceDiscoveryAndroid &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-302402"></a>

## FNetworkServiceDiscoveryAndroid::RegisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 25 · prototype

```
bool FNetworkServiceDiscoveryAndroid::RegisterService(const FString & ServiceName,const FString & ServiceType,int32 Port,const TMap<FString,FString> & TxtRecord)
```

[Разбор связанной реализации](symbols-0303.md#sym-302374)

Комментарий исходника

```
Registration
```

<a id="sym-302403"></a>

## FNetworkServiceDiscoveryAndroid::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 26 · prototype

```
void FNetworkServiceDiscoveryAndroid::UnregisterService(const FString & ServiceName)
```

[Разбор связанной реализации](symbols-0303.md#sym-302375)

<a id="sym-302404"></a>

## FNetworkServiceDiscoveryAndroid::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 27 · prototype

```
bool FNetworkServiceDiscoveryAndroid::IsServiceRegistered(const FString & ServiceName) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302376)

<a id="sym-302405"></a>

## FNetworkServiceDiscoveryAndroid::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 30 · prototype

```
bool FNetworkServiceDiscoveryAndroid::StartDiscovery(const FString & ServiceType)
```

[Разбор связанной реализации](symbols-0303.md#sym-302377)

Комментарий исходника

```
Discovery
```

<a id="sym-302406"></a>

## FNetworkServiceDiscoveryAndroid::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 31 · prototype

```
void FNetworkServiceDiscoveryAndroid::StopDiscovery()
```

[Разбор связанной реализации](symbols-0303.md#sym-302378)

<a id="sym-302407"></a>

## FNetworkServiceDiscoveryAndroid::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 32 · prototype

```
bool FNetworkServiceDiscoveryAndroid::IsDiscovering() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302379)

<a id="sym-302408"></a>

## FNetworkServiceDiscoveryAndroid::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 33 · prototype

```
void FNetworkServiceDiscoveryAndroid::ResolveService(const FNetworkServiceInfo & Service)
```

[Разбор связанной реализации](symbols-0303.md#sym-302380)

<a id="sym-302409"></a>

## FNetworkServiceDiscoveryAndroid::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 34 · prototype

```
TArray<FNetworkServiceInfo> FNetworkServiceDiscoveryAndroid::GetDiscoveredServices() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302381)

<a id="sym-302410"></a>

## FNetworkServiceDiscoveryAndroid::HandleServiceFound

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 37 · prototype

```
void FNetworkServiceDiscoveryAndroid::HandleServiceFound(const FString & ServiceName,const FString & ServiceType)
```

[Разбор связанной реализации](symbols-0303.md#sym-302382)

Комментарий исходника

```
Called from JNI callbacks (on game thread)
```

<a id="sym-302411"></a>

## FNetworkServiceDiscoveryAndroid::HandleServiceLost

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 38 · prototype

```
void FNetworkServiceDiscoveryAndroid::HandleServiceLost(const FString & ServiceName,const FString & ServiceType)
```

[Разбор связанной реализации](symbols-0303.md#sym-302383)

<a id="sym-302412"></a>

## FNetworkServiceDiscoveryAndroid::HandleServiceResolved

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 39 · prototype

```
void FNetworkServiceDiscoveryAndroid::HandleServiceResolved(const FNetworkServiceInfo & Service)
```

[Разбор связанной реализации](symbols-0303.md#sym-302385)

<a id="sym-302413"></a>

## FNetworkServiceDiscoveryAndroid::HandleServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 40 · prototype

```
void FNetworkServiceDiscoveryAndroid::HandleServiceRegistered(const FString & ServiceName,const FString & ServiceType,int32 Port)
```

[Разбор связанной реализации](symbols-0303.md#sym-302386)

<a id="sym-302414"></a>

## FNetworkServiceDiscoveryAndroid::HandleError

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 41 · prototype

```
void FNetworkServiceDiscoveryAndroid::HandleError(const FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-0303.md#sym-302387)

<a id="sym-302415"></a>

## FNetworkServiceDiscoveryAndroid::GetInstance

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 44 · function

```
FNetworkServiceDiscoveryAndroid * FNetworkServiceDiscoveryAndroid::GetInstance()
```

AST · строки 44–44

```
44 Возвращает Instance
```

<a id="sym-302416"></a>

## FNetworkServiceDiscoveryAndroid::InitJNI

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Android/NetworkServiceDiscoveryAndroid.h, строка 47 · prototype

```
bool FNetworkServiceDiscoveryAndroid::InitJNI()
```

[Разбор связанной реализации](symbols-0303.md#sym-302373)

<a id="sym-302417"></a>

## FNetworkServiceDiscoveryApple::FNetworkServiceDiscoveryApple

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 17 · prototype

```
FNetworkServiceDiscoveryApple::FNetworkServiceDiscoveryApple()
```

Реализация для этой записи пока не установлена.

<a id="sym-302418"></a>

## FNetworkServiceDiscoveryApple::~FNetworkServiceDiscoveryApple

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 18 · prototype

```
FNetworkServiceDiscoveryApple::~FNetworkServiceDiscoveryApple()
```

Реализация для этой записи пока не установлена.

<a id="sym-302419"></a>

## FNetworkServiceDiscoveryApple::RegisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 21 · prototype

```
bool FNetworkServiceDiscoveryApple::RegisterService(const FString & ServiceName,const FString & ServiceType,int32 Port,const TMap<FString,FString> & TxtRecord)
```

Комментарий исходника

```
Registration
```

<a id="sym-302420"></a>

## FNetworkServiceDiscoveryApple::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 22 · prototype

```
void FNetworkServiceDiscoveryApple::UnregisterService(const FString & ServiceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-302421"></a>

## FNetworkServiceDiscoveryApple::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 23 · prototype

```
bool FNetworkServiceDiscoveryApple::IsServiceRegistered(const FString & ServiceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-302422"></a>

## FNetworkServiceDiscoveryApple::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 26 · prototype

```
bool FNetworkServiceDiscoveryApple::StartDiscovery(const FString & ServiceType)
```

Комментарий исходника

```
Discovery
```

<a id="sym-302423"></a>

## FNetworkServiceDiscoveryApple::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 27 · prototype

```
void FNetworkServiceDiscoveryApple::StopDiscovery()
```

Реализация для этой записи пока не установлена.

<a id="sym-302424"></a>

## FNetworkServiceDiscoveryApple::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 28 · prototype

```
bool FNetworkServiceDiscoveryApple::IsDiscovering() const
```

Реализация для этой записи пока не установлена.

<a id="sym-302425"></a>

## FNetworkServiceDiscoveryApple::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 29 · prototype

```
void FNetworkServiceDiscoveryApple::ResolveService(const FNetworkServiceInfo & Service)
```

Реализация для этой записи пока не установлена.

<a id="sym-302426"></a>

## FNetworkServiceDiscoveryApple::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 30 · prototype

```
TArray<FNetworkServiceInfo> FNetworkServiceDiscoveryApple::GetDiscoveredServices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-302427"></a>

## FNetworkServiceDiscoveryApple::HandleServiceFound

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 33 · prototype

```
void FNetworkServiceDiscoveryApple::HandleServiceFound(const FNetworkServiceInfo & Service)
```

Комментарий исходника

```
Called from Objective-C delegates
```

<a id="sym-302428"></a>

## FNetworkServiceDiscoveryApple::HandleServiceLost

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 34 · prototype

```
void FNetworkServiceDiscoveryApple::HandleServiceLost(const FNetworkServiceInfo & Service)
```

Реализация для этой записи пока не установлена.

<a id="sym-302429"></a>

## FNetworkServiceDiscoveryApple::HandleServiceResolved

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 35 · prototype

```
void FNetworkServiceDiscoveryApple::HandleServiceResolved(const FNetworkServiceInfo & Service)
```

Реализация для этой записи пока не установлена.

<a id="sym-302430"></a>

## FNetworkServiceDiscoveryApple::HandleServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 36 · prototype

```
void FNetworkServiceDiscoveryApple::HandleServiceRegistered(const FNetworkServiceInfo & Service)
```

Реализация для этой записи пока не установлена.

<a id="sym-302431"></a>

## FNetworkServiceDiscoveryApple::HandleError

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Apple/NetworkServiceDiscoveryApple.h, строка 37 · prototype

```
void FNetworkServiceDiscoveryApple::HandleError(const FString & ErrorMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-302432"></a>

## INetworkServiceDiscoveryPlatform::~INetworkServiceDiscoveryPlatform

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/INetworkServiceDiscoveryPlatform.h, строка 14 · prototype

```
INetworkServiceDiscoveryPlatform::~INetworkServiceDiscoveryPlatform()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-302433"></a>

## INetworkServiceDiscoveryPlatform::RegisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/INetworkServiceDiscoveryPlatform.h, строка 17 · prototype

```
bool INetworkServiceDiscoveryPlatform::RegisterService(const FString & ServiceName,const FString & ServiceType,int32 Port,const TMap<FString,FString> & TxtRecord)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302434"></a>

## INetworkServiceDiscoveryPlatform::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/INetworkServiceDiscoveryPlatform.h, строка 18 · prototype

```
void INetworkServiceDiscoveryPlatform::UnregisterService(const FString & ServiceName)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302435"></a>

## INetworkServiceDiscoveryPlatform::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/INetworkServiceDiscoveryPlatform.h, строка 19 · prototype

```
bool INetworkServiceDiscoveryPlatform::IsServiceRegistered(const FString & ServiceName) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302436"></a>

## INetworkServiceDiscoveryPlatform::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/INetworkServiceDiscoveryPlatform.h, строка 22 · prototype

```
bool INetworkServiceDiscoveryPlatform::StartDiscovery(const FString & ServiceType)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302437"></a>

## INetworkServiceDiscoveryPlatform::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/INetworkServiceDiscoveryPlatform.h, строка 23 · prototype

```
void INetworkServiceDiscoveryPlatform::StopDiscovery()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302438"></a>

## INetworkServiceDiscoveryPlatform::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/INetworkServiceDiscoveryPlatform.h, строка 24 · prototype

```
bool INetworkServiceDiscoveryPlatform::IsDiscovering() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302439"></a>

## INetworkServiceDiscoveryPlatform::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/INetworkServiceDiscoveryPlatform.h, строка 25 · prototype

```
void INetworkServiceDiscoveryPlatform::ResolveService(const FNetworkServiceInfo & Service)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302440"></a>

## INetworkServiceDiscoveryPlatform::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/INetworkServiceDiscoveryPlatform.h, строка 26 · prototype

```
TArray<FNetworkServiceInfo> INetworkServiceDiscoveryPlatform::GetDiscoveredServices() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302441"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogNetworkServiceDiscovery)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-302442"></a>

## FNetworkServiceDiscoveryModule::StartupModule

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 21 · function

```
void FNetworkServiceDiscoveryModule::StartupModule()
```

AST · строки 21–25

```
23 Записывает в PlatformImpl значение CreatePlatformImpl()
24 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "NetworkServiceDiscovery module started.")
```

<a id="sym-302443"></a>

## FNetworkServiceDiscoveryModule::ShutdownModule

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 27 · function

```
void FNetworkServiceDiscoveryModule::ShutdownModule()
```

AST · строки 27–36

```
29 Если (PlatformImpl)
31   Вызывает PlatformImpl->UnregisterService(FString())
32   Вызывает PlatformImpl->StopDiscovery()
33   Вызывает PlatformImpl.Reset()
35 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "NetworkServiceDiscovery module shut down.")
```

<a id="sym-302444"></a>

## FNetworkServiceDiscoveryModule::CreatePlatformImpl

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 38 · function

```
TUniquePtr<INetworkServiceDiscoveryPlatform> FNetworkServiceDiscoveryModule::CreatePlatformImpl()
```

AST · строки 38–61

```
40 Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_MAC
41   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Using Apple (NSNetService) implementation.")
42   Возвращает MakeUnique<FNetworkServiceDiscoveryApple>()
43   Ветка препроцессора — #elif PLATFORM_ANDROID
44     Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Using Android (NsdManager) implementation.")
45     Возвращает MakeUnique<FNetworkServiceDiscoveryAndroid>()
46     Ветка препроцессора — #elif WITH_WINDOWS_DNSSD
47       Если (FNetworkServiceDiscoveryWindows::LoadDnsApi())
49         Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Using Windows (native DNS-SD) implementation.")
50         Возвращает MakeUnique<FNetworkServiceDiscoveryWindows>()
52       Иначе
54         Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows DNS-SD APIs not available, falling back to Null implementation.")
55         Возвращает MakeUnique<FNetworkServiceDiscoveryNull>()
57       Ветка препроцессора — #else
58         Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Using Null implementation - mDNS not supported on this platform.")
59         Возвращает MakeUnique<FNetworkServiceDiscoveryNull>()
```

<a id="sym-302445"></a>

## FNetworkServiceDiscoveryModule::RegisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 65 · function

```
bool FNetworkServiceDiscoveryModule::RegisterService(const FString & ServiceName,const FString & ServiceType,int32 Port,const TMap<FString,FString> & TxtRecord)
```

AST · строки 65–70

```
67 Вызывает check(PlatformImpl)
68 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "RegisterService: Name='%ls' Type='%ls' Port=%d", *ServiceName, *ServiceType, Port)
69 Возвращает PlatformImpl->RegisterService(ServiceName, ServiceType, Port, TxtRecord)
```

<a id="sym-302446"></a>

## FNetworkServiceDiscoveryModule::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 72 · function

```
void FNetworkServiceDiscoveryModule::UnregisterService(const FString & ServiceName)
```

AST · строки 72–77

```
74 Вызывает check(PlatformImpl)
75 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "UnregisterService: Name='%ls'", ServiceName.IsEmpty() ? TEXT("(all)") : *ServiceName)
76 Вызывает PlatformImpl->UnregisterService(ServiceName)
```

<a id="sym-302447"></a>

## FNetworkServiceDiscoveryModule::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 79 · function

```
bool FNetworkServiceDiscoveryModule::IsServiceRegistered(const FString & ServiceName) const
```

AST · строки 79–83

```
81 Вызывает check(PlatformImpl)
82 Возвращает PlatformImpl->IsServiceRegistered(ServiceName)
```

<a id="sym-302448"></a>

## FNetworkServiceDiscoveryModule::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 87 · function

```
bool FNetworkServiceDiscoveryModule::StartDiscovery(const FString & ServiceType)
```

AST · строки 87–92

```
89 Вызывает check(PlatformImpl)
90 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "StartDiscovery: Type='%ls'", *ServiceType)
91 Возвращает PlatformImpl->StartDiscovery(ServiceType)
```

<a id="sym-302449"></a>

## FNetworkServiceDiscoveryModule::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 94 · function

```
void FNetworkServiceDiscoveryModule::StopDiscovery()
```

AST · строки 94–99

```
96 Вызывает check(PlatformImpl)
97 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "StopDiscovery")
98 Вызывает PlatformImpl->StopDiscovery()
```

<a id="sym-302450"></a>

## FNetworkServiceDiscoveryModule::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 101 · function

```
bool FNetworkServiceDiscoveryModule::IsDiscovering() const
```

AST · строки 101–105

```
103 Вызывает check(PlatformImpl)
104 Возвращает PlatformImpl->IsDiscovering()
```

<a id="sym-302451"></a>

## FNetworkServiceDiscoveryModule::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 107 · function

```
void FNetworkServiceDiscoveryModule::ResolveService(const FNetworkServiceInfo & Service)
```

AST · строки 107–112

```
109 Вызывает check(PlatformImpl)
110 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "ResolveService: Name='%ls'", *Service.ServiceName)
111 Вызывает PlatformImpl->ResolveService(Service)
```

<a id="sym-302452"></a>

## FNetworkServiceDiscoveryModule::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 114 · function

```
TArray<FNetworkServiceInfo> FNetworkServiceDiscoveryModule::GetDiscoveredServices() const
```

AST · строки 114–118

```
116 Вызывает check(PlatformImpl)
117 Возвращает PlatformImpl->GetDiscoveredServices()
```

<a id="sym-302453"></a>

## FNetworkServiceDiscoveryModule::OnServiceFound

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 122 · function

```
FOnServiceFound & FNetworkServiceDiscoveryModule::OnServiceFound()
```

Границы Ctags · строки 122–126

```
124 Вызывает check(PlatformImpl)
125 Возвращает PlatformImpl->OnServiceFoundDelegate
```

<a id="sym-302454"></a>

## FNetworkServiceDiscoveryModule::OnServiceLost

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 128 · function

```
FOnServiceLost & FNetworkServiceDiscoveryModule::OnServiceLost()
```

Границы Ctags · строки 128–132

```
130 Вызывает check(PlatformImpl)
131 Возвращает PlatformImpl->OnServiceLostDelegate
```

<a id="sym-302455"></a>

## FNetworkServiceDiscoveryModule::OnServiceResolved

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 134 · function

```
FOnServiceResolved & FNetworkServiceDiscoveryModule::OnServiceResolved()
```

Границы Ctags · строки 134–138

```
136 Вызывает check(PlatformImpl)
137 Возвращает PlatformImpl->OnServiceResolvedDelegate
```

<a id="sym-302456"></a>

## FNetworkServiceDiscoveryModule::OnServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 140 · function

```
FOnServiceRegistered & FNetworkServiceDiscoveryModule::OnServiceRegistered()
```

Границы Ctags · строки 140–144

```
142 Вызывает check(PlatformImpl)
143 Возвращает PlatformImpl->OnServiceRegisteredDelegate
```

<a id="sym-302457"></a>

## FNetworkServiceDiscoveryModule::OnDiscoveryError

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.cpp, строка 146 · function

```
FOnDiscoveryError & FNetworkServiceDiscoveryModule::OnDiscoveryError()
```

Границы Ctags · строки 146–150

```
148 Вызывает check(PlatformImpl)
149 Возвращает PlatformImpl->OnDiscoveryErrorDelegate
```

<a id="sym-302458"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetworkServiceDiscovery,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-302459"></a>

## FNetworkServiceDiscoveryModule::StartupModule

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 16 · prototype

```
void FNetworkServiceDiscoveryModule::StartupModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302442)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-302460"></a>

## FNetworkServiceDiscoveryModule::ShutdownModule

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 17 · prototype

```
void FNetworkServiceDiscoveryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302443)

<a id="sym-302461"></a>

## FNetworkServiceDiscoveryModule::RegisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 20 · prototype

```
bool FNetworkServiceDiscoveryModule::RegisterService(const FString & ServiceName,const FString & ServiceType,int32 Port,const TMap<FString,FString> & TxtRecord)
```

[Разбор связанной реализации](symbols-0303.md#sym-302445)

Комментарий исходника

```
INetworkServiceDiscoveryModule - Registration
```

<a id="sym-302462"></a>

## FNetworkServiceDiscoveryModule::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 21 · prototype

```
void FNetworkServiceDiscoveryModule::UnregisterService(const FString & ServiceName=FString ())
```

[Разбор связанной реализации](symbols-0303.md#sym-302446)

<a id="sym-302463"></a>

## FNetworkServiceDiscoveryModule::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 22 · prototype

```
bool FNetworkServiceDiscoveryModule::IsServiceRegistered(const FString & ServiceName=FString ()) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302447)

<a id="sym-302464"></a>

## FNetworkServiceDiscoveryModule::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 25 · prototype

```
bool FNetworkServiceDiscoveryModule::StartDiscovery(const FString & ServiceType)
```

[Разбор связанной реализации](symbols-0303.md#sym-302448)

Комментарий исходника

```
INetworkServiceDiscoveryModule - Discovery
```

<a id="sym-302465"></a>

## FNetworkServiceDiscoveryModule::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 26 · prototype

```
void FNetworkServiceDiscoveryModule::StopDiscovery()
```

[Разбор связанной реализации](symbols-0303.md#sym-302449)

<a id="sym-302466"></a>

## FNetworkServiceDiscoveryModule::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 27 · prototype

```
bool FNetworkServiceDiscoveryModule::IsDiscovering() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302450)

<a id="sym-302467"></a>

## FNetworkServiceDiscoveryModule::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 28 · prototype

```
void FNetworkServiceDiscoveryModule::ResolveService(const FNetworkServiceInfo & Service)
```

[Разбор связанной реализации](symbols-0303.md#sym-302451)

<a id="sym-302468"></a>

## FNetworkServiceDiscoveryModule::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 29 · prototype

```
TArray<FNetworkServiceInfo> FNetworkServiceDiscoveryModule::GetDiscoveredServices() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302452)

<a id="sym-302469"></a>

## FNetworkServiceDiscoveryModule::OnServiceFound

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 32 · prototype

```
FOnServiceFound & FNetworkServiceDiscoveryModule::OnServiceFound()
```

[Разбор связанной реализации](symbols-0303.md#sym-302453)

Комментарий исходника

```
INetworkServiceDiscoveryModule - Delegates
```

<a id="sym-302470"></a>

## FNetworkServiceDiscoveryModule::OnServiceLost

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 33 · prototype

```
FOnServiceLost & FNetworkServiceDiscoveryModule::OnServiceLost()
```

[Разбор связанной реализации](symbols-0303.md#sym-302454)

<a id="sym-302471"></a>

## FNetworkServiceDiscoveryModule::OnServiceResolved

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 34 · prototype

```
FOnServiceResolved & FNetworkServiceDiscoveryModule::OnServiceResolved()
```

[Разбор связанной реализации](symbols-0303.md#sym-302455)

<a id="sym-302472"></a>

## FNetworkServiceDiscoveryModule::OnServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 35 · prototype

```
FOnServiceRegistered & FNetworkServiceDiscoveryModule::OnServiceRegistered()
```

[Разбор связанной реализации](symbols-0303.md#sym-302456)

<a id="sym-302473"></a>

## FNetworkServiceDiscoveryModule::OnDiscoveryError

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 36 · prototype

```
FOnDiscoveryError & FNetworkServiceDiscoveryModule::OnDiscoveryError()
```

[Разбор связанной реализации](symbols-0303.md#sym-302457)

<a id="sym-302474"></a>

## FNetworkServiceDiscoveryModule::CreatePlatformImpl

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/NetworkServiceDiscoveryModule.h, строка 44 · prototype

```
TUniquePtr<INetworkServiceDiscoveryPlatform> FNetworkServiceDiscoveryModule::CreatePlatformImpl()
```

[Разбор связанной реализации](symbols-0303.md#sym-302444)

Комментарий исходника

```
Create the appropriate platform implementation
```

<a id="sym-302475"></a>

## FNetworkServiceDiscoveryNull::RegisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Null/NetworkServiceDiscoveryNull.h, строка 16 · function

```
bool FNetworkServiceDiscoveryNull::RegisterService(const FString & ServiceName,const FString & ServiceType,int32 Port,const TMap<FString,FString> & TxtRecord)
```

AST · строки 16–20

```
18 Вызывает LogUnsupported()
19 Возвращает false
```

<a id="sym-302476"></a>

## FNetworkServiceDiscoveryNull::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Null/NetworkServiceDiscoveryNull.h, строка 22 · function

```
void FNetworkServiceDiscoveryNull::UnregisterService(const FString & ServiceName)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-302477"></a>

## FNetworkServiceDiscoveryNull::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Null/NetworkServiceDiscoveryNull.h, строка 24 · function

```
bool FNetworkServiceDiscoveryNull::IsServiceRegistered(const FString & ServiceName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-302478"></a>

## FNetworkServiceDiscoveryNull::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Null/NetworkServiceDiscoveryNull.h, строка 26 · function

```
bool FNetworkServiceDiscoveryNull::StartDiscovery(const FString & ServiceType)
```

AST · строки 26–30

```
28 Вызывает LogUnsupported()
29 Возвращает false
```

<a id="sym-302479"></a>

## FNetworkServiceDiscoveryNull::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Null/NetworkServiceDiscoveryNull.h, строка 32 · function

```
void FNetworkServiceDiscoveryNull::StopDiscovery()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-302480"></a>

## FNetworkServiceDiscoveryNull::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Null/NetworkServiceDiscoveryNull.h, строка 34 · function

```
bool FNetworkServiceDiscoveryNull::IsDiscovering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-302481"></a>

## FNetworkServiceDiscoveryNull::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Null/NetworkServiceDiscoveryNull.h, строка 36 · function

```
void FNetworkServiceDiscoveryNull::ResolveService(const FNetworkServiceInfo & Service)
```

Передаёт управление LogUnsupported без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает LogUnsupported()
```

<a id="sym-302482"></a>

## FNetworkServiceDiscoveryNull::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Null/NetworkServiceDiscoveryNull.h, строка 41 · function

```
TArray<FNetworkServiceInfo> FNetworkServiceDiscoveryNull::GetDiscoveredServices() const
```

AST · строки 41–44

```
43 Возвращает TArray<FNetworkServiceInfo>()
```

<a id="sym-302483"></a>

## FNetworkServiceDiscoveryNull::LogUnsupported

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Null/NetworkServiceDiscoveryNull.h, строка 48 · function

```
void FNetworkServiceDiscoveryNull::LogUnsupported()
```

AST · строки 48–56

```
50 Объявляет — static bool bWarned = false;
51 Если (!bWarned)
53   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Warning, "mDNS/DNS-SD is not supported on this platform.")
54   Записывает в bWarned значение true
```

<a id="sym-302484"></a>

## FNetworkServiceDiscoveryWindows::LoadDnsApi

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 49 · function

```
bool FNetworkServiceDiscoveryWindows::LoadDnsApi()
```

AST с фрагментами · строки 49–93

```
51 Объявляет — static bool bAttempted = false;
52 Если (bAttempted)
54   Возвращает bDnsApiLoaded
56 Записывает в bAttempted значение true
58 Объявляет — HMODULE hDnsApi = LoadLibraryW(L"dnsapi.dll");
59 Если (!hDnsApi)
61   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: Failed to load dnsapi.dll - DNS-SD will not be available")
62   Возвращает false
65 Операция — #define NSD_LOAD_FUNC(Name) \ __pragma(warning(suppress: 4191)) /* FARPROC to typed function pointer cast is expected */ \ p##Name = reinterpret_cast<Fn##Name>(GetProcAddress(hDnsApi, #Name)); \ if (!p##Name) \ { \ UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: dnsapi.dll missing export '%ls' - DNS-SD will not be available", TEXT(#Name)); \ FreeLibrary(hDnsApi); \ return false; \ }
75 Вызывает NSD_LOAD_FUNC(DnsServiceConstructInstance)
76 Вызывает NSD_LOAD_FUNC(DnsServiceFreeInstance)
77 Вызывает NSD_LOAD_FUNC(DnsServiceRegister)
78 Вызывает NSD_LOAD_FUNC(DnsServiceDeRegister)
79 Вызывает NSD_LOAD_FUNC(DnsServiceRegisterCancel)
80 Вызывает NSD_LOAD_FUNC(DnsServiceBrowse)
81 Вызывает NSD_LOAD_FUNC(DnsServiceBrowseCancel)
82 Вызывает NSD_LOAD_FUNC(DnsServiceResolve)
83 Вызывает NSD_LOAD_FUNC(DnsServiceResolveCancel)
84 Вызывает NSD_LOAD_FUNC(DnsRecordListFree)
86 Операция — #undef NSD_LOAD_FUNC
90 Записывает в bDnsApiLoaded значение true
91 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: dnsapi.dll loaded successfully")
92 Возвращает true
```

<a id="sym-302485"></a>

## LoadIpHlpApi

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 109 · function

```
bool LoadIpHlpApi()
```

AST с фрагментами · строки 109–138

```
111 Объявляет — static bool bAttempted = false;
112 Если (bAttempted)
114   Возвращает bIpHlpApiLoaded
116 Записывает в bAttempted значение true
118 Объявляет — HMODULE hIpHlpApi = LoadLibraryW(L"iphlpapi.dll");
119 Если (!hIpHlpApi)
121   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: Failed to load iphlpapi.dll - mDNS will use system-default IPv4")
122   Возвращает false
125 Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS pGetAdaptersAddresses = reinterpret_cast<FnGetAdaptersAddresses>(GetProcAddress(hIpHlpApi, "GetAdaptersAddresses"));
127 Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS if (!pGetAdaptersAddresses)
130 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: iphlpapi.dll missing 'GetAdaptersAddresses' - mDNS will use system-default IPv4")
131 Вызывает FreeLibrary(hIpHlpApi)
132 Возвращает false
136 Записывает в bIpHlpApiLoaded значение true
137 Возвращает true
```

<a id="sym-302486"></a>

## BuildInstanceName

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 144 · function

```
FString BuildInstanceName(const FString & ServiceName,const FString & ServiceType)
```

AST · строки 144–149

```
146 Объявляет — FString CleanType = ServiceType;
147 Вызывает CleanType.RemoveFromEnd(TEXT("."))
148 Возвращает FString::Printf(TEXT("%s.%s.local"), *ServiceName, *CleanType)
```

<a id="sym-302487"></a>

## IsLinkLocalIPv4

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 152 · function

```
bool IsLinkLocalIPv4(uint32 AddressHostOrder)
```

AST · строки 152–155

```
154 Возвращает ((AddressHostOrder >> 16) & 0xFFFFu) == 0xA9FEu
```

<a id="sym-302488"></a>

## IsLinkLocalIPv6

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 160 · function

```
bool IsLinkLocalIPv6(const BYTE * AddressBytes16)
```

AST · строки 160–163

```
162 Возвращает AddressBytes16[0] == 0xFE && (AddressBytes16[1] & 0xC0) == 0x80
```

<a id="sym-302489"></a>

## FindPublishableAdapters

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 186 · function

```
TArray<FPublishableAdapter> FindPublishableAdapters()
```

AST · строки 186–340

```
188 Объявляет — TArray<FPublishableAdapter> Result;
190 Если (!LoadIpHlpApi())
192   Возвращает Result
195 Объявляет — ULONG BufLen = 16 * 1024;
196 Объявляет — TArray<uint8> Buffer;
197 Объявляет — DWORD GaaResult = ERROR_BUFFER_OVERFLOW;
198 Объявляет — PIP_ADAPTER_ADDRESSES Adapters = nullptr;
199 Объявляет — const ULONG Flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER | GAA_FLAG_SKIP_FRIENDLY_NAME;
202 Цикл — for (int32 Attempt = 0; Attempt < 3 && GaaResult == ERROR_BUFFER_OVERFLOW; ++Attempt)
204   Вызывает Buffer.SetNumUninitialized(BufLen)
205   Записывает в Adapters значение reinterpret_cast<PIP_ADAPTER_ADDRESSES>(Buffer.GetData())
206   Записывает в GaaResult значение pGetAdaptersAddresses(AF_UNSPEC, Flags, nullptr, Adapters, &BufLen)
209 Если (GaaResult != ERROR_SUCCESS)
211   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Warning, "Windows: GetAdaptersAddresses failed with %u - mDNS will use system-default address", GaaResult)
212   Возвращает Result
218 Объявляет — TSet<uint64> SeenIPv4Subnets;
220 Цикл — for (PIP_ADAPTER_ADDRESSES Adapter = Adapters; Adapter != nullptr; Adapter = Adapter->Next)
228   Если (Adapter->IfType != IF_TYPE_ETHERNET_CSMACD && Adapter->IfType != IF_TYPE_IEEE80211)
230     Переходит к следующей итерации — continue;
232   Если (Adapter->OperStatus != IfOperStatusUp)
234     Переходит к следующей итерации — continue;
242   Объявляет — bool bHasDnsEligibleV4 = false;
243   Объявляет — bool bHasDnsEligibleV6 = false;
244   Цикл — for (PIP_ADAPTER_UNICAST_ADDRESS U = Adapter->FirstUnicastAddress; U != nullptr; U = U->Next)
246     Если (U->Address.lpSockaddr == nullptr || (U->Flags & IP_ADAPTER_ADDRESS_DNS_ELIGIBLE) == 0)
248       Переходит к следующей итерации — continue;
250     Если (U->Address.lpSockaddr->sa_family == AF_INET)
252       Записывает в bHasDnsEligibleV4 значение true
254     Иначе
254       Если (U->Address.lpSockaddr->sa_family == AF_INET6)
256         Записывает в bHasDnsEligibleV6 значение true
260   Объявляет — FPublishableAdapter Entry;
261   Записывает в Entry.InterfaceIndex значение Adapter->IfIndex
262   Записывает в Entry.Description значение Adapter->Description ? FString(Adapter->Description) : FString()
263   Объявляет — bool bPickedV4 = false;
264   Объявляет — bool bPickedV6 = false;
266   Цикл — for (PIP_ADAPTER_UNICAST_ADDRESS U = Adapter->FirstUnicastAddress; U != nullptr; U = U->Next)
268     Если (U->Address.lpSockaddr == nullptr)
270       Переходит к следующей итерации — continue;
272     Объявляет — const bool bDnsEligible = (U->Flags & IP_ADAPTER_ADDRESS_DNS_ELIGIBLE) != 0;
274     Если (!bPickedV4 && U->Address.lpSockaddr->sa_family == AF_INET)
276       Объявляет — const SOCKADDR_IN* Sin = reinterpret_cast<const SOCKADDR_IN*>(U->Address.lpSockaddr);
277       Объявляет — const uint32 HostOrder = ntohl(Sin->sin_addr.S_un.S_addr);
278       Объявляет — const bool bLinkLocal = IsLinkLocalIPv4(HostOrder);
281       Если (!bDnsEligible && !(bLinkLocal && !bHasDnsEligibleV4))
283         Переходит к следующей итерации — continue;
288       Объявляет — const uint8 PrefixLen = (U->OnLinkPrefixLength > 0 && U->OnLinkPrefixLength <= 32) ? U->OnLinkPrefixLength : 32;
290       Объявляет — const uint32 Mask = (PrefixLen == 32) ? 0xFFFFFFFFu : ~((1u << (32 - PrefixLen)) - 1u);
291       Объявляет — const uint64 SubnetKey = (static_cast<uint64>(HostOrder & Mask) << 8) | PrefixLen;
292       Объявляет — bool bAlreadySeen = false;
293       Вызывает SeenIPv4Subnets.Add(SubnetKey, &bAlreadySeen)
294       Если (bAlreadySeen)
296         Объявляет — IN_ADDR Addr;
297         Записывает в Addr.S_un.S_addr значение Sin->sin_addr.S_un.S_addr
298         Объявляет — WCHAR AddrStr[INET_ADDRSTRLEN];
299         Вызывает InetNtopW(AF_INET, &Addr, AddrStr, INET_ADDRSTRLEN)
300         Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: skipping IPv4 %ls on %ls - subnet already covered by another adapter", AddrStr, Adapter->Description ? Adapter->Description : L"")
303         Переходит к следующей итерации — continue;
306       Записывает в Entry.Address4 значение Sin->sin_addr.S_un.S_addr
307       Записывает в bPickedV4 значение true
309     Иначе
309       Если (!bPickedV6 && U->Address.lpSockaddr->sa_family == AF_INET6)
311         Объявляет — const SOCKADDR_IN6* Sin6 = reinterpret_cast<const SOCKADDR_IN6*>(U->Address.lpSockaddr);
312         Объявляет — const bool bLinkLocal = IsLinkLocalIPv6(Sin6->sin6_addr.u.Byte);
316         Если (!bDnsEligible && !(bLinkLocal && !bHasDnsEligibleV6))
318           Переходит к следующей итерации — continue;
321         Вызывает FMemory::Memcpy(Entry.Address6.IP6Byte, Sin6->sin6_addr.u.Byte, 16)
322         Записывает в Entry.bHasAddress6 значение true
323         Записывает в bPickedV6 значение true
328   Если (bPickedV4 || bPickedV6)
330     Вызывает Result.Add(MoveTemp(Entry))
334 Если (Result.Num() == 0)
336   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Warning, "Windows: No usable adapter found - mDNS will use system-default address")
339 Возвращает Result
```

<a id="sym-302490"></a>

## NSD_RegisterCallback

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 384 · function

```
void WINAPI NSD_RegisterCallback(DWORD Status,PVOID Context,PDNS_SERVICE_INSTANCE pInstance)
```

AST · строки 384–535

```
386 Объявляет — FRegisterContext* Ctx = static_cast<FRegisterContext*>(Context);
387 Объявляет — FNetworkServiceDiscoveryWindows* Self = Ctx->Self;
388 Объявляет — TSharedPtr<TAtomic<bool>> AliveFlag = Ctx->AliveFlag;
389 Объявляет — FString ServiceName = MoveTemp(Ctx->ServiceName);
390 Объявляет — uint64 Generation = Ctx->Generation;
391 Объявляет — FString InterfaceName = MoveTemp(Ctx->InterfaceName);
392 Объявляет — uint32 InterfaceIndex = Ctx->InterfaceIndex;
398 Объявляет — bool bIsDeregister = Ctx->bIsDeregister;
399 Объявляет — PDNS_SERVICE_INSTANCE FreedInstance = Ctx->ServiceInstanceToFree;
400 Если (FreedInstance)
402   Вызывает pDnsServiceFreeInstance(FreedInstance)
404 Операция — delete Ctx
406 Если (bIsDeregister)
412   Если (pInstance && pInstance != FreedInstance)
414     Вызывает pDnsServiceFreeInstance(pInstance)
416   Завершает вызов без значения
419 Если (Status == ERROR_SUCCESS)
421   Объявляет — FNetworkServiceInfo Info;
422   Записывает в Info.bIsResolved значение true
423   Если (pInstance)
425     Если (pInstance->pszInstanceName)
427       Записывает в Info.ServiceName значение FString(pInstance->pszInstanceName)
429     Записывает в Info.Port значение pInstance->wPort
435   Записывает в Info.InterfaceName значение InterfaceName
436   Записывает в Info.InterfaceIndex значение InterfaceIndex
438   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: Service registered '%ls' on %ls", *Info.ServiceName, *Info.InterfaceName)
448   Вызывает AsyncTask(ENamedThreads::GameThread, [Self, AliveFlag, ServiceName, Generation, Info, pInstance]() { if (AliveFlag->Load()) { bool bStored = false; if (!ServiceName.IsEmpty()) { TArray<FNetworkServiceDiscoveryWindows::FRegistration>* RegArray = Self->Registrations.Find(ServiceName); if (RegArray) { for (FNetworkServiceDiscoveryWindows::FRegistration& Reg : *RegArray) { if (Reg.Generation == Generation) { // This callback matches the current registration entry if (Reg.OriginalInstance) { pDnsServiceFreeInstance(static_cast<PDNS_SERVICE_INSTANCE>(Reg.OriginalInstance)); Reg.OriginalInstance = nullptr; } Reg.ActualInstance = pInstance; bStored = true; break; } } } } if (!bStored) { // Stale callback - the registration was unregistered or replaced before // this completion fired. Free the orphaned instance and drop the broadcast, // matching the error path's behaviour for the same race - otherwise consumers
					// would see a phantom "registered" event for a service that's already gone. if (pInstance) { pDnsServiceFreeInstance(pInstance); } return; } Self->OnServiceRegisteredDelegate.Broadcast(Info); } else if (pInstance) { pDnsServiceFreeInstance(pInstance); } })
495 Иначе
497   Объявляет — FString ErrorMsg = FString::Printf(TEXT("Windows: Registration failed with error %u"), Status);
498   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "%ls", *ErrorMsg)
504   Вызывает AsyncTask(ENamedThreads::GameThread, [Self, AliveFlag, ServiceName, Generation, ErrorMsg]() { if (!AliveFlag->Load()) { return; } const TArray<FNetworkServiceDiscoveryWindows::FRegistration>* RegArray = Self->Registrations.Find(ServiceName); if (RegArray) { bool bStillCurrent = false; for (const FNetworkServiceDiscoveryWindows::FRegistration& Reg : *RegArray) { if (Reg.Generation == Generation) { bStillCurrent = true; break; } } if (!bStillCurrent) { return; } } else if (!ServiceName.IsEmpty()) { // Map entry has been removed entirely - the registration is gone. return; } Self->OnDiscoveryErrorDelegate.Broadcast(ErrorMsg); })
```

<a id="sym-302491"></a>

## NSD_RegisterCallback::__anonb26de6aa0102

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 449 · function

```
NSD_RegisterCallback::__anonb26de6aa0102()
```

Лямбда AST · строки 449–493

```
448 Захват лямбды — [Self, AliveFlag, ServiceName, Generation, Info, pInstance]
450 Если (AliveFlag->Load())
452   Объявляет — bool bStored = false;
453   Если (!ServiceName.IsEmpty())
455     Объявляет — TArray<FNetworkServiceDiscoveryWindows::FRegistration>* RegArray = Self->Registrations.Find(ServiceName);
456     Если (RegArray)
458       Перебор — for (FNetworkServiceDiscoveryWindows::FRegistration& Reg : *RegArray)
460         Если (Reg.Generation == Generation)
463           Если (Reg.OriginalInstance)
465             Вызывает pDnsServiceFreeInstance(static_cast<PDNS_SERVICE_INSTANCE>(Reg.OriginalInstance))
466             Записывает в Reg.OriginalInstance значение nullptr
468           Записывает в Reg.ActualInstance значение pInstance
469           Записывает в bStored значение true
470           Выходит из ближайшего цикла или switch — break;
475   Если (!bStored)
481     Если (pInstance)
483       Вызывает pDnsServiceFreeInstance(pInstance)
485     Завершает вызов без значения
487   Вызывает Self->OnServiceRegisteredDelegate.Broadcast(Info)
489 Иначе
489   Если (pInstance)
491     Вызывает pDnsServiceFreeInstance(pInstance)
```

<a id="sym-302492"></a>

## NSD_RegisterCallback::__anonb26de6aa0202

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 505 · function

```
NSD_RegisterCallback::__anonb26de6aa0202()
```

Лямбда AST · строки 505–533

```
504 Захват лямбды — [Self, AliveFlag, ServiceName, Generation, ErrorMsg]
506 Если (!AliveFlag->Load())
508   Завершает вызов без значения
510 Объявляет — const TArray<FNetworkServiceDiscoveryWindows::FRegistration>* RegArray = Self->Registrations.Find(ServiceName);
511 Если (RegArray)
513   Объявляет — bool bStillCurrent = false;
514   Перебор — for (const FNetworkServiceDiscoveryWindows::FRegistration& Reg : *RegArray)
516     Если (Reg.Generation == Generation)
518       Записывает в bStillCurrent значение true
519       Выходит из ближайшего цикла или switch — break;
522   Если (!bStillCurrent)
524     Завершает вызов без значения
527 Иначе
527   Если (!ServiceName.IsEmpty())
530     Завершает вызов без значения
532 Вызывает Self->OnDiscoveryErrorDelegate.Broadcast(ErrorMsg)
```

<a id="sym-302493"></a>

## NSD_BrowseCallback

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 537 · function

```
void WINAPI NSD_BrowseCallback(DWORD Status,PVOID Context,PDNS_RECORD pDnsRecord)
```

AST · строки 537–611

```
542 Объявляет — TSharedPtr<FBrowseContext>* pSharedCtx = static_cast<TSharedPtr<FBrowseContext>*>(Context);
543 Объявляет — TSharedPtr<FBrowseContext> Ctx = *pSharedCtx;
544 Операция — delete pSharedCtx
546 Объявляет — FNetworkServiceDiscoveryWindows* Self = Ctx->Self;
547 Объявляет — TSharedPtr<TAtomic<bool>> AliveFlag = Ctx->AliveFlag;
549 Если (Status != ERROR_SUCCESS || !pDnsRecord)
551   Если (Status != ERROR_SUCCESS && Status != ERROR_CANCELLED)
553     Объявляет — FString ErrorMsg = FString::Printf(TEXT("Windows: Browse callback error %u"), Status);
554     Вызывает UE_LOGF(LogNetworkServiceDiscovery, Warning, "%ls", *ErrorMsg)
556     Вызывает AsyncTask(ENamedThreads::GameThread, [Self, AliveFlag, ErrorMsg]() { if (AliveFlag->Load()) { Self->OnDiscoveryErrorDelegate.Broadcast(ErrorMsg); } })
561   Завершает вызов без значения
565 Объявляет — TArray<FNetworkServiceInfo> FoundServices;
566 Цикл — for (PDNS_RECORD pRecord = pDnsRecord; pRecord != nullptr; pRecord = pRecord->pNext)
568   Если (pRecord->wType == DNS_TYPE_PTR && pRecord->Data.PTR.pNameHost)
570     Объявляет — FNetworkServiceInfo Info;
571     Записывает в Info.ServiceName значение FString(pRecord->Data.PTR.pNameHost)
572     Вызывает FoundServices.Add(Info)
574     Вызывает UE_LOGF(LogNetworkServiceDiscovery, Verbose, "Windows: Browse found '%ls'", *Info.ServiceName)
578 Вызывает pDnsRecordListFree(pDnsRecord, DnsFreeRecordList)
580 Вызывает AsyncTask(ENamedThreads::GameThread, [Self, AliveFlag, FoundServices]() { if (!AliveFlag->Load()) { return; } // Track which services were seen in this cycle for removal detection for (const FNetworkServiceInfo& Info : FoundServices) { Self->CurrentBrowseCycleServices.Add(Info.ServiceName); bool bAlreadyKnown = false; { FScopeLock Lock(&Self->ServicesLock); for (const FNetworkServiceInfo& Existing : Self->DiscoveredServices) { if (Existing.ServiceName == Info.ServiceName) { bAlreadyKnown = true; break; } } if (!bAlreadyKnown) { Self->DiscoveredServices.Add(Info); } } if (!bAlreadyKnown) { Self->OnServiceFoundDelegate.Broadcast(Info); } } })
```

<a id="sym-302494"></a>

## NSD_BrowseCallback::__anonb26de6aa0302

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 557 · function

```
NSD_BrowseCallback::__anonb26de6aa0302()
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — [Self, AliveFlag, ErrorMsg]
558 Если (AliveFlag->Load())
558   Вызывает Self->OnDiscoveryErrorDelegate.Broadcast(ErrorMsg)
```

<a id="sym-302495"></a>

## NSD_BrowseCallback::__anonb26de6aa0402

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 581 · function

```
NSD_BrowseCallback::__anonb26de6aa0402()
```

Лямбда AST · строки 581–610

```
580 Захват лямбды — [Self, AliveFlag, FoundServices]
582 Если (!AliveFlag->Load())
582   Завершает вызов без значения
584 Перебор — for (const FNetworkServiceInfo& Info : FoundServices)
586   Вызывает Self->CurrentBrowseCycleServices.Add(Info.ServiceName)
588   Объявляет — bool bAlreadyKnown = false;
590   Объявляет — FScopeLock Lock(&Self->ServicesLock);
591   Перебор — for (const FNetworkServiceInfo& Existing : Self->DiscoveredServices)
593     Если (Existing.ServiceName == Info.ServiceName)
595       Записывает в bAlreadyKnown значение true
596       Выходит из ближайшего цикла или switch — break;
599   Если (!bAlreadyKnown)
601     Вызывает Self->DiscoveredServices.Add(Info)
605   Если (!bAlreadyKnown)
607     Вызывает Self->OnServiceFoundDelegate.Broadcast(Info)
```

<a id="sym-302496"></a>

## NSD_ResolveCallback

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 622 · function

```
void WINAPI NSD_ResolveCallback(DWORD Status,PVOID Context,PDNS_SERVICE_INSTANCE pInstance)
```

AST · строки 622–714

```
624 Объявляет — FResolveContext* Ctx = static_cast<FResolveContext*>(Context);
625 Объявляет — FNetworkServiceDiscoveryWindows* Self = Ctx->Self;
626 Объявляет — TSharedPtr<TAtomic<bool>> AliveFlag = Ctx->AliveFlag;
629 Операция — delete[] Ctx->QueryNameBuf
630 Если (AliveFlag->Load())
632   Объявляет — FScopeLock Lock(&Self->ResolveLock);
633   Вызывает Self->PendingResolveCancels.Remove(Ctx->CancelHandle)
635 Операция — delete Ctx->CancelHandle
636 Операция — delete Ctx
638 Если (Status != ERROR_SUCCESS || !pInstance)
640   Если (Status != ERROR_SUCCESS && Status != ERROR_CANCELLED)
642     Объявляет — FString ErrorMsg = FString::Printf(TEXT("Windows: Resolve failed with error %u"), Status);
643     Вызывает UE_LOGF(LogNetworkServiceDiscovery, Warning, "%ls", *ErrorMsg)
645     Вызывает AsyncTask(ENamedThreads::GameThread, [Self, AliveFlag, ErrorMsg]() { if (AliveFlag->Load()) { Self->OnDiscoveryErrorDelegate.Broadcast(ErrorMsg); } })
650   Завершает вызов без значения
653 Объявляет — FNetworkServiceInfo Info;
654 Записывает в Info.ServiceName значение pInstance->pszInstanceName ? FString(pInstance->pszInstanceName) : FString()
655 Записывает в Info.HostName значение pInstance->pszHostName ? FString(pInstance->pszHostName) : FString()
656 Записывает в Info.Port значение pInstance->wPort
657 Записывает в Info.bIsResolved значение true
659 Если (pInstance->ip4Address)
661   Объявляет — IN_ADDR Addr;
662   Записывает в Addr.S_un.S_addr значение *pInstance->ip4Address
663   Объявляет — WCHAR AddrStr[INET_ADDRSTRLEN];
664   Вызывает InetNtopW(AF_INET, &Addr, AddrStr, INET_ADDRSTRLEN)
665   Записывает в Info.Address значение FString(AddrStr)
667 Иначе
667   Если (pInstance->ip6Address)
669     Объявляет — WCHAR AddrStr[INET6_ADDRSTRLEN];
670     Вызывает InetNtopW(AF_INET6, pInstance->ip6Address, AddrStr, INET6_ADDRSTRLEN)
676     Если (IsLinkLocalIPv6(pInstance->ip6Address->IP6Byte) && pInstance->dwInterfaceIndex != 0)
678       Записывает в Info.Address значение FString::Printf(TEXT("%ls%%%u"), AddrStr, pInstance->dwInterfaceIndex)
680     Иначе
682       Записывает в Info.Address значение FString(AddrStr)
686 Цикл — for (DWORD i = 0; i < pInstance->dwPropertyCount; i++)
688   Если (pInstance->keys[i])
690     Объявляет — FString Key = FString(pInstance->keys[i]);
691     Объявляет — FString Value = pInstance->values[i] ? FString(pInstance->values[i]) : FString();
692     Вызывает Info.TxtRecord.Add(Key, Value)
696 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: Resolved '%ls' -> %ls:%d", *Info.ServiceName, *Info.Address, Info.Port)
698 Вызывает AsyncTask(ENamedThreads::GameThread, [Self, AliveFlag, Info]() { if (!AliveFlag->Load()) { return; } { FScopeLock Lock(&Self->ServicesLock); for (FNetworkServiceInfo& Existing : Self->DiscoveredServices) { if (Existing.ServiceName == Info.ServiceName) { Existing = Info; break; } } } Self->OnServiceResolvedDelegate.Broadcast(Info); })
```

<a id="sym-302497"></a>

## NSD_ResolveCallback::__anonb26de6aa0502

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 646 · function

```
NSD_ResolveCallback::__anonb26de6aa0502()
```

Лямбда AST · строки 646–648

```
645 Захват лямбды — [Self, AliveFlag, ErrorMsg]
647 Если (AliveFlag->Load())
647   Вызывает Self->OnDiscoveryErrorDelegate.Broadcast(ErrorMsg)
```

<a id="sym-302498"></a>

## NSD_ResolveCallback::__anonb26de6aa0602

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 699 · function

```
NSD_ResolveCallback::__anonb26de6aa0602()
```

Лямбда AST · строки 699–713

```
698 Захват лямбды — [Self, AliveFlag, Info]
700 Если (!AliveFlag->Load())
700   Завершает вызов без значения
702 Объявляет — FScopeLock Lock(&Self->ServicesLock);
703 Перебор — for (FNetworkServiceInfo& Existing : Self->DiscoveredServices)
705   Если (Existing.ServiceName == Info.ServiceName)
707     Записывает в Existing значение Info
708     Выходит из ближайшего цикла или switch — break;
712 Вызывает Self->OnServiceResolvedDelegate.Broadcast(Info)
```

<a id="sym-302499"></a>

## FNetworkServiceDiscoveryWindows::FNetworkServiceDiscoveryWindows

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 720 · function

```
FNetworkServiceDiscoveryWindows::FNetworkServiceDiscoveryWindows()
```

AST · строки 720–722

```
721 Пустое тело функции.
```

<a id="sym-302500"></a>

## FNetworkServiceDiscoveryWindows::~FNetworkServiceDiscoveryWindows

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 724 · function

```
FNetworkServiceDiscoveryWindows::~FNetworkServiceDiscoveryWindows()
```

AST · строки 724–741

```
727 Вызывает bIsAlive->Store(false)
729 Вызывает UnregisterService(FString())
730 Вызывает StopDiscovery()
734 Объявляет — FScopeLock Lock(&ResolveLock);
735 Перебор — for (void* Handle : PendingResolveCancels)
737   Вызывает pDnsServiceResolveCancel(static_cast<PDNS_SERVICE_CANCEL>(Handle))
740 Вызывает PendingResolveCancels.Empty()
```

<a id="sym-302501"></a>

## FNetworkServiceDiscoveryWindows::RegisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 747 · function

```
bool FNetworkServiceDiscoveryWindows::RegisterService(const FString & ServiceName,const FString & ServiceType,int32 Port,const TMap<FString,FString> & TxtRecord)
```

AST · строки 747–901

```
749 Вызывает UnregisterService(ServiceName)
751 Объявляет — FString InstanceName = BuildInstanceName(ServiceName, ServiceType);
752 Объявляет — FString HostName = FString::Printf(TEXT("%s.local"), FPlatformProcess::ComputerName());
755 Объявляет — TArray<FString> TxtKeyStrings;
756 Объявляет — TArray<FString> TxtValueStrings;
757 Перебор — for (const auto& Pair : TxtRecord)
759   Вызывает TxtKeyStrings.Add(Pair.Key)
760   Вызывает TxtValueStrings.Add(Pair.Value)
763 Объявляет — TArray<PCWSTR> TxtKeyPtrs;
764 Объявляет — TArray<PCWSTR> TxtValuePtrs;
765 Цикл — for (int32 i = 0; i < TxtKeyStrings.Num(); i++)
767   Вызывает TxtKeyPtrs.Add(*TxtKeyStrings[i])
768   Вызывает TxtValuePtrs.Add(*TxtValueStrings[i])
779 Объявляет — TArray<FPublishableAdapter> Adapters = FindPublishableAdapters();
781 Объявляет — TArray<FRegistration>& RegArray = Registrations.FindOrAdd(ServiceName);
783 Объявляет — auto TryRegisterOnAdapter = [&](PIP4_ADDRESS pIp4, PIP6_ADDRESS pIp6, ULONG InterfaceIndex, const TCHAR* AdapterDescription) { // Generation increments per FRegistration entry (not per RegisterService call), giving // each entry a unique identifier the callback can use to match itself back to a slot. const uint64 ThisGeneration = ++RegistrationGeneration; PDNS_SERVICE_INSTANCE pInstance = pDnsServiceConstructInstance( *InstanceName, *HostName, pIp4, pIp6, (WORD)Port, 0, 0, (DWORD)TxtKeyPtrs.Num(), TxtKeyPtrs.GetData(), TxtValuePtrs.GetData() ); if (!pInstance) { UE_LOGF(LogNetworkServiceDiscovery, Error, "Windows: DnsServiceConstructInstance failed for adapter ifIndex=%u", InterfaceIndex); return; } PDNS_SERVICE_CANCEL pCancel = new DNS_SERVICE_CANCEL; FMemory::Memzero(pCancel, sizeof(DNS_SERVICE_CANCEL)); DNS_SERVICE_REGISTER_REQUEST Request; FMemory::Memzero(&Request, sizeof(Request)); Request.Version = DNS_QUERY_REQUEST_VERSION1; Request.InterfaceIndex = InterfaceIndex; Request.pServiceInstance = pInstance; Request.pRegisterCompletionCallback = &NSD_RegisterCallback; Request.unicastEnabled = false; FRegisterContext* RegCtx = new FRegisterContext; RegCtx->Self = this; RegCtx->AliveFlag = bIsAlive; RegCtx->ServiceName = ServiceName; RegCtx->Generation = ThisGeneration; RegCtx->InterfaceName = AdapterDescription ? FString(AdapterDescription) : FString(); RegCtx->InterfaceIndex = InterfaceIndex; Request.pQueryContext = RegCtx; DWORD Result = pDnsServiceRegister(&Request, pCancel); if (Result != DNS_REQUEST_PENDING && Result != ERROR_SUCCESS) { UE_LOGF(LogNetworkServiceDiscovery, Error, "Windows: DnsServiceRegister failed with error %u (adapter ifIndex=%u)", Result, InterfaceIndex); pDnsServiceFreeInstance(pInstance); delete pCancel; delete RegCtx; return; } FRegistration Reg; Reg.OriginalInstance = pInstance; Reg.ActualInstance = nullptr; Reg.CancelHandle = pCancel; Reg.Generation = ThisGeneration; Reg.InterfaceIndex = InterfaceIndex; RegArray.Add(MoveTemp(Reg)); // Build a single "addresses" string for the log so dual-stack adapters get one line // like "192.168.0.53 + [2001:db8::1]". Either side may be absent (v4-only, v6-only, // or system-default fallback). FString AddressesStr; if (pIp4) { IN_ADDR Addr; Addr.S_un.S_addr = *pIp4; WCHAR AddrStr[INET_ADDRSTRLEN]; InetNtopW(AF_INET, &Addr, AddrStr, INET_ADDRSTRLEN); AddressesStr = FString(AddrStr); } if (pIp6) { IN6_ADDR Addr; FMemory::Memcpy(Addr.u.Byte, pIp6->IP6Byte, 16); WCHAR AddrStr[INET6_ADDRSTRLEN]; InetNtopW(AF_INET6, &Addr, AddrStr, INET6_ADDRSTRLEN); if (!AddressesStr.IsEmpty()) { AddressesStr += TEXT(" + "); } AddressesStr += FString::Printf(TEXT("[%ls]"), AddrStr); } if (AddressesStr.IsEmpty()) { AddressesStr = TEXT("system-default"); } UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: Registering '%ls' on %ls (%ls, ifIndex=%u) port %d", *InstanceName, *AddressesStr, AdapterDescription ? AdapterDescription : L"", InterfaceIndex, Port); };
876 Если (Adapters.Num() == 0)
879   Вызывает TryRegisterOnAdapter(nullptr, nullptr, 0, nullptr)
881 Иначе
883   Перебор — for (const FPublishableAdapter& Adapter : Adapters)
885     Объявляет — IP4_ADDRESS Ip4Copy = Adapter.Address4;
886     Объявляет — IP6_ADDRESS Ip6Copy = Adapter.Address6;
887     Объявляет — PIP4_ADDRESS pIp4 = (Adapter.Address4 != 0) ? &Ip4Copy : nullptr;
888     Объявляет — PIP6_ADDRESS pIp6 = Adapter.bHasAddress6 ? &Ip6Copy : nullptr;
889     Вызывает TryRegisterOnAdapter(pIp4, pIp6, Adapter.InterfaceIndex, *Adapter.Description)
893 Если (RegArray.Num() == 0)
896   Вызывает Registrations.Remove(ServiceName)
897   Возвращает false
900 Возвращает true
```

<a id="sym-302502"></a>

## FNetworkServiceDiscoveryWindows::RegisterService::__anonb26de6aa0702

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 784 · function

```
FNetworkServiceDiscoveryWindows::RegisterService::__anonb26de6aa0702(PIP4_ADDRESS pIp4, PIP6_ADDRESS pIp6, ULONG InterfaceIndex, const TCHAR* AdapterDescription)
```

Лямбда AST · строки 784–874

```
783 Захват лямбды — [&]
787 Объявляет — const uint64 ThisGeneration = ++RegistrationGeneration;
789 Объявляет — PDNS_SERVICE_INSTANCE pInstance = pDnsServiceConstructInstance( *InstanceName, *HostName, pIp4, pIp6, (WORD)Port, 0, 0, (DWORD)TxtKeyPtrs.Num(), TxtKeyPtrs.GetData(), TxtValuePtrs.GetData() );
800 Если (!pInstance)
802   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Windows: DnsServiceConstructInstance failed for adapter ifIndex=%u", InterfaceIndex)
803   Завершает вызов без значения
806 Объявляет — PDNS_SERVICE_CANCEL pCancel = new DNS_SERVICE_CANCEL;
807 Вызывает FMemory::Memzero(pCancel, sizeof(DNS_SERVICE_CANCEL))
809 Объявляет — DNS_SERVICE_REGISTER_REQUEST Request;
810 Вызывает FMemory::Memzero(&Request, sizeof(Request))
811 Записывает в Request.Version значение DNS_QUERY_REQUEST_VERSION1
812 Записывает в Request.InterfaceIndex значение InterfaceIndex
813 Записывает в Request.pServiceInstance значение pInstance
814 Записывает в Request.pRegisterCompletionCallback значение &NSD_RegisterCallback
815 Записывает в Request.unicastEnabled значение false
817 Объявляет — FRegisterContext* RegCtx = new FRegisterContext;
818 Записывает в RegCtx->Self значение this
819 Записывает в RegCtx->AliveFlag значение bIsAlive
820 Записывает в RegCtx->ServiceName значение ServiceName
821 Записывает в RegCtx->Generation значение ThisGeneration
822 Записывает в RegCtx->InterfaceName значение AdapterDescription ? FString(AdapterDescription) : FString()
823 Записывает в RegCtx->InterfaceIndex значение InterfaceIndex
824 Записывает в Request.pQueryContext значение RegCtx
826 Объявляет — DWORD Result = pDnsServiceRegister(&Request, pCancel);
827 Если (Result != DNS_REQUEST_PENDING && Result != ERROR_SUCCESS)
829   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Windows: DnsServiceRegister failed with error %u (adapter ifIndex=%u)", Result, InterfaceIndex)
830   Вызывает pDnsServiceFreeInstance(pInstance)
831   Операция — delete pCancel
832   Операция — delete RegCtx
833   Завершает вызов без значения
836 Объявляет — FRegistration Reg;
837 Записывает в Reg.OriginalInstance значение pInstance
838 Записывает в Reg.ActualInstance значение nullptr
839 Записывает в Reg.CancelHandle значение pCancel
840 Записывает в Reg.Generation значение ThisGeneration
841 Записывает в Reg.InterfaceIndex значение InterfaceIndex
842 Вызывает RegArray.Add(MoveTemp(Reg))
847 Объявляет — FString AddressesStr;
848 Если (pIp4)
850   Объявляет — IN_ADDR Addr;
851   Записывает в Addr.S_un.S_addr значение *pIp4
852   Объявляет — WCHAR AddrStr[INET_ADDRSTRLEN];
853   Вызывает InetNtopW(AF_INET, &Addr, AddrStr, INET_ADDRSTRLEN)
854   Записывает в AddressesStr значение FString(AddrStr)
856 Если (pIp6)
858   Объявляет — IN6_ADDR Addr;
859   Вызывает FMemory::Memcpy(Addr.u.Byte, pIp6->IP6Byte, 16)
860   Объявляет — WCHAR AddrStr[INET6_ADDRSTRLEN];
861   Вызывает InetNtopW(AF_INET6, &Addr, AddrStr, INET6_ADDRSTRLEN)
862   Если (!AddressesStr.IsEmpty())
864     Обновляет AddressesStr операцией += с TEXT(" + ")
866   Обновляет AddressesStr операцией += с FString::Printf(TEXT("[%ls]"), AddrStr)
868 Если (AddressesStr.IsEmpty())
870   Записывает в AddressesStr значение TEXT("system-default")
872 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: Registering '%ls' on %ls (%ls, ifIndex=%u) port %d", *InstanceName, *AddressesStr, AdapterDescription ? AdapterDescription : L"", InterfaceIndex, Port)
```

<a id="sym-302503"></a>

## FNetworkServiceDiscoveryWindows::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 903 · function

```
void FNetworkServiceDiscoveryWindows::UnregisterService(const FString & ServiceName)
```

AST · строки 903–980

```
905 Объявляет — auto DeregisterOne = [this](FRegistration& Reg) { if (Reg.ActualInstance) { // Case A: Registration completed - deregister with the actual instance (correct name). // DnsServiceDeRegister matches by instance name, so we must use the instance from // the callback which has the real registered name (possibly renamed by conflict resolution). // InterfaceIndex must mirror what was used at register time: when we bind a registration // to a specific adapter, deregistering with InterfaceIndex=0 fails to match and the live // service stays advertised - the next register then sees a name collision and Windows // renames it to "MyService (2)", "(3)", etc. DNS_SERVICE_REGISTER_REQUEST Request; FMemory::Memzero(&Request, sizeof(Request)); Request.Version = DNS_QUERY_REQUEST_VERSION1; Request.InterfaceIndex = Reg.InterfaceIndex; Request.pServiceInstance = static_cast<PDNS_SERVICE_INSTANCE>(Reg.ActualInstance); Request.pRegisterCompletionCallback = &NSD_RegisterCallback; FRegisterContext* DeregCtx = new FRegisterContext; DeregCtx->Self = this; DeregCtx->AliveFlag = bIsAlive; DeregCtx->ServiceInstanceToFree = static_cast<PDNS_SERVICE_INSTANCE>(Reg.ActualInstance); DeregCtx->bIsDeregister = true; Request.pQueryContext = DeregCtx; pDnsServiceDeRegister(&Request, nullptr); // Don't free the instance here - DnsServiceDeRegister is async. // The callback will free it once deregistration actually completes. Reg.ActualInstance = nullptr; } else if (Reg.OriginalInstance) { // Case B: Registration still pending - cancel by handle (no name needed). // DnsServiceRegisterCancel uses the cancel handle to identify the registration, // so it works regardless of what name the system would have assigned. if (Reg.CancelHandle) { pDnsServiceRegisterCancel(static_cast<PDNS_SERVICE_CANCEL>(Reg.CancelHandle)); } pDnsServiceFreeInstance(static_cast<PDNS_SERVICE_INSTANCE>(Reg.OriginalInstance)); Reg.OriginalInstance = nullptr; // Zero the generation so the pending callback (if it still fires) sees a // mismatch and discards its pInstance instead of storing it. Reg.Generation = 0; } if (Reg.CancelHandle) { delete static_cast<PDNS_SERVICE_CANCEL>(Reg.CancelHandle); Reg.CancelHandle = nullptr; } };
957 Если (ServiceName.IsEmpty())
959   Перебор — for (auto& Pair : Registrations)
961     Перебор — for (FRegistration& Reg : Pair.Value)
963       Вызывает DeregisterOne(Reg)
966   Вызывает Registrations.Empty()
968 Иначе
970   Объявляет — TArray<FRegistration>* Found = Registrations.Find(ServiceName);
971   Если (Found)
973     Перебор — for (FRegistration& Reg : *Found)
975       Вызывает DeregisterOne(Reg)
977     Вызывает Registrations.Remove(ServiceName)
```

<a id="sym-302504"></a>

## FNetworkServiceDiscoveryWindows::UnregisterService::__anonb26de6aa0802

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 906 · function

```
FNetworkServiceDiscoveryWindows::UnregisterService::__anonb26de6aa0802(FRegistration& Reg)
```

Лямбда AST · строки 906–955

```
905 Захват лямбды — [this]
907 Если (Reg.ActualInstance)
916   Объявляет — DNS_SERVICE_REGISTER_REQUEST Request;
917   Вызывает FMemory::Memzero(&Request, sizeof(Request))
918   Записывает в Request.Version значение DNS_QUERY_REQUEST_VERSION1
919   Записывает в Request.InterfaceIndex значение Reg.InterfaceIndex
920   Записывает в Request.pServiceInstance значение static_cast<PDNS_SERVICE_INSTANCE>(Reg.ActualInstance)
921   Записывает в Request.pRegisterCompletionCallback значение &NSD_RegisterCallback
923   Объявляет — FRegisterContext* DeregCtx = new FRegisterContext;
924   Записывает в DeregCtx->Self значение this
925   Записывает в DeregCtx->AliveFlag значение bIsAlive
926   Записывает в DeregCtx->ServiceInstanceToFree значение static_cast<PDNS_SERVICE_INSTANCE>(Reg.ActualInstance)
927   Записывает в DeregCtx->bIsDeregister значение true
928   Записывает в Request.pQueryContext значение DeregCtx
930   Вызывает pDnsServiceDeRegister(&Request, nullptr)
933   Записывает в Reg.ActualInstance значение nullptr
935 Иначе
935   Если (Reg.OriginalInstance)
940     Если (Reg.CancelHandle)
942       Вызывает pDnsServiceRegisterCancel(static_cast<PDNS_SERVICE_CANCEL>(Reg.CancelHandle))
944     Вызывает pDnsServiceFreeInstance(static_cast<PDNS_SERVICE_INSTANCE>(Reg.OriginalInstance))
945     Записывает в Reg.OriginalInstance значение nullptr
948     Записывает в Reg.Generation значение 0
950 Если (Reg.CancelHandle)
952   Операция — delete static_cast<PDNS_SERVICE_CANCEL>(Reg.CancelHandle)
953   Записывает в Reg.CancelHandle значение nullptr
```

<a id="sym-302505"></a>

## FNetworkServiceDiscoveryWindows::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 982 · function

```
bool FNetworkServiceDiscoveryWindows::IsServiceRegistered(const FString & ServiceName) const
```

AST · строки 982–997

```
984 Если (ServiceName.IsEmpty())
986   Перебор — for (const auto& Pair : Registrations)
988     Если (Pair.Value.Num() > 0)
990       Возвращает true
993   Возвращает false
995 Объявляет — const TArray<FRegistration>* Found = Registrations.Find(ServiceName);
996 Возвращает Found != nullptr && Found->Num() > 0
```

<a id="sym-302506"></a>

## FNetworkServiceDiscoveryWindows::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 1003 · function

```
bool FNetworkServiceDiscoveryWindows::StartDiscovery(const FString & ServiceType)
```

AST · строки 1003–1052

```
1005 Вызывает StopDiscovery()
1007 Записывает в BrowseServiceType значение ServiceType
1010 Объявляет — FString CleanType = ServiceType;
1011 Вызывает CleanType.RemoveFromEnd(TEXT("."))
1012 Записывает в BrowseQueryName значение FString::Printf(TEXT("%s.local"), *CleanType)
1014 Объявляет — PDNS_SERVICE_CANCEL pCancel = new DNS_SERVICE_CANCEL;
1015 Вызывает FMemory::Memzero(pCancel, sizeof(DNS_SERVICE_CANCEL))
1017 Объявляет — DNS_SERVICE_BROWSE_REQUEST Request;
1018 Вызывает FMemory::Memzero(&Request, sizeof(Request))
1019 Записывает в Request.Version значение DNS_QUERY_REQUEST_VERSION1
1020 Записывает в Request.InterfaceIndex значение 0
1021 Записывает в Request.QueryName значение const_cast<PWSTR>(*BrowseQueryName)
1022 Записывает в Request.pBrowseCallback значение &NSD_BrowseCallback
1024 Объявляет — TSharedPtr<FBrowseContext> BrowseCtx = MakeShared<FBrowseContext>();
1025 Записывает в BrowseCtx->Self значение this
1026 Записывает в BrowseCtx->AliveFlag значение bIsAlive
1027 Записывает в Request.pQueryContext значение new TSharedPtr<FBrowseContext>(BrowseCtx)
1029 Объявляет — DWORD Result = pDnsServiceBrowse(&Request, pCancel);
1031 Если (Result != DNS_REQUEST_PENDING && Result != ERROR_SUCCESS)
1033   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Windows: DnsServiceBrowse failed with error %u", Result)
1034   Операция — delete pCancel
1035   Операция — delete static_cast<TSharedPtr<FBrowseContext>*>(Request.pQueryContext)
1036   Возвращает false
1039 Записывает в BrowseCancelHandle значение pCancel
1040 Записывает в BrowseCallbackContext значение BrowseCtx
1041 Записывает в bIsDiscovering значение true
1045 Записывает в ReBrowseTickerHandle значение FTSTicker::GetCoreTicker().AddTicker( TEXT("NetworkServiceDiscoveryReBrowse"), ReBrowseIntervalSeconds, [this](float DeltaTime) { return OnReBrowseTick(DeltaTime); })
1050 Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: Started browsing for '%ls'", *BrowseQueryName)
1051 Возвращает true
```

<a id="sym-302507"></a>

## FNetworkServiceDiscoveryWindows::StartDiscovery::__anonb26de6aa0902

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 1048 · function

```
FNetworkServiceDiscoveryWindows::StartDiscovery::__anonb26de6aa0902(float DeltaTime)
```

Лямбда AST · строки 1048–1048

```
1048 Захват лямбды — [this]
1048 Возвращает OnReBrowseTick(DeltaTime)
```

<a id="sym-302508"></a>

## FNetworkServiceDiscoveryWindows::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 1054 · function

```
void FNetworkServiceDiscoveryWindows::StopDiscovery()
```

AST · строки 1054–1078

```
1056 Если (ReBrowseTickerHandle.IsValid())
1058   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(ReBrowseTickerHandle)
1059   Вызывает ReBrowseTickerHandle.Reset()
1062 Если (BrowseCancelHandle)
1064   Вызывает pDnsServiceBrowseCancel(static_cast<PDNS_SERVICE_CANCEL>(BrowseCancelHandle))
1065   Операция — delete static_cast<PDNS_SERVICE_CANCEL>(BrowseCancelHandle)
1066   Записывает в BrowseCancelHandle значение nullptr
1068 Вызывает BrowseCallbackContext.Reset()
1069 Записывает в bIsDiscovering значение false
1070 Вызывает BrowseServiceType.Empty()
1071 Вызывает BrowseQueryName.Empty()
1072 Вызывает CurrentBrowseCycleServices.Empty()
1073 Вызывает PreviousBrowseCycleServices.Empty()
1074 Записывает в bFirstBrowseCycleComplete значение false
1076 Объявляет — FScopeLock Lock(&ServicesLock);
1077 Вызывает DiscoveredServices.Empty()
```

<a id="sym-302509"></a>

## FNetworkServiceDiscoveryWindows::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 1080 · function

```
bool FNetworkServiceDiscoveryWindows::IsDiscovering() const
```

AST · строки 1080–1083

```
1082 Возвращает bIsDiscovering
```

<a id="sym-302510"></a>

## FNetworkServiceDiscoveryWindows::OnReBrowseTick

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 1085 · function

```
bool FNetworkServiceDiscoveryWindows::OnReBrowseTick(float DeltaTime)
```

AST · строки 1085–1162

```
1087 Если (!bIsDiscovering || BrowseServiceType.IsEmpty())
1089   Возвращает true
1094 Записывает в PreviousBrowseCycleServices значение MoveTemp(CurrentBrowseCycleServices)
1095 Вызывает CurrentBrowseCycleServices.Empty()
1099 Если (bFirstBrowseCycleComplete)
1101   Объявляет — TArray<FNetworkServiceInfo> LostServices;
1103   Объявляет — FScopeLock Lock(&ServicesLock);
1104   Цикл — for (int32 i = DiscoveredServices.Num() - 1; i >= 0; --i)
1106     Если (!PreviousBrowseCycleServices.Contains(DiscoveredServices[i].ServiceName))
1108       Вызывает LostServices.Add(DiscoveredServices[i])
1109       Вызывает DiscoveredServices.RemoveAtSwap(i)
1114   Перебор — for (const FNetworkServiceInfo& Lost : LostServices)
1116     Вызывает UE_LOGF(LogNetworkServiceDiscovery, Log, "Windows: Service lost '%ls' (not seen in re-browse)", *Lost.ServiceName)
1117     Вызывает OnServiceLostDelegate.Broadcast(Lost)
1120 Иначе
1122   Записывает в bFirstBrowseCycleComplete значение true
1126 Если (BrowseCancelHandle)
1128   Вызывает pDnsServiceBrowseCancel(static_cast<PDNS_SERVICE_CANCEL>(BrowseCancelHandle))
1129   Операция — delete static_cast<PDNS_SERVICE_CANCEL>(BrowseCancelHandle)
1130   Записывает в BrowseCancelHandle значение nullptr
1132 Вызывает BrowseCallbackContext.Reset()
1134 Объявляет — PDNS_SERVICE_CANCEL pCancel = new DNS_SERVICE_CANCEL;
1135 Вызывает FMemory::Memzero(pCancel, sizeof(DNS_SERVICE_CANCEL))
1137 Объявляет — TSharedPtr<FBrowseContext> BrowseCtx = MakeShared<FBrowseContext>();
1138 Записывает в BrowseCtx->Self значение this
1139 Записывает в BrowseCtx->AliveFlag значение bIsAlive
1141 Объявляет — DNS_SERVICE_BROWSE_REQUEST Request;
1142 Вызывает FMemory::Memzero(&Request, sizeof(Request))
1143 Записывает в Request.Version значение DNS_QUERY_REQUEST_VERSION1
1144 Записывает в Request.InterfaceIndex значение 0
1145 Записывает в Request.QueryName значение const_cast<PWSTR>(*BrowseQueryName)
1146 Записывает в Request.pBrowseCallback значение &NSD_BrowseCallback
1147 Записывает в Request.pQueryContext значение new TSharedPtr<FBrowseContext>(BrowseCtx)
1149 Объявляет — DWORD Result = pDnsServiceBrowse(&Request, pCancel);
1150 Если (Result == DNS_REQUEST_PENDING || Result == ERROR_SUCCESS)
1152   Записывает в BrowseCancelHandle значение pCancel
1153   Записывает в BrowseCallbackContext значение BrowseCtx
1155 Иначе
1157   Операция — delete pCancel
1158   Операция — delete static_cast<TSharedPtr<FBrowseContext>*>(Request.pQueryContext)
1161 Возвращает true
```

<a id="sym-302511"></a>

## FNetworkServiceDiscoveryWindows::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 1168 · function

```
void FNetworkServiceDiscoveryWindows::ResolveService(const FNetworkServiceInfo & Service)
```

AST · строки 1168–1209

```
1172 Объявляет — WCHAR* QueryNameBuf = new WCHAR[Service.ServiceName.Len() + 1];
1173 Вызывает FCString::Strncpy(QueryNameBuf, *Service.ServiceName, Service.ServiceName.Len() + 1)
1175 Объявляет — PDNS_SERVICE_CANCEL pCancel = new DNS_SERVICE_CANCEL;
1176 Вызывает FMemory::Memzero(pCancel, sizeof(DNS_SERVICE_CANCEL))
1179 Объявляет — FScopeLock Lock(&ResolveLock);
1180 Вызывает PendingResolveCancels.Add(pCancel)
1183 Объявляет — FResolveContext* Ctx = new FResolveContext;
1184 Записывает в Ctx->Self значение this
1185 Записывает в Ctx->AliveFlag значение bIsAlive
1186 Записывает в Ctx->QueryNameBuf значение QueryNameBuf
1187 Записывает в Ctx->CancelHandle значение pCancel
1189 Объявляет — DNS_SERVICE_RESOLVE_REQUEST Request;
1190 Вызывает FMemory::Memzero(&Request, sizeof(Request))
1191 Записывает в Request.Version значение DNS_QUERY_REQUEST_VERSION1
1192 Записывает в Request.InterfaceIndex значение 0
1193 Записывает в Request.QueryName значение QueryNameBuf
1194 Записывает в Request.pResolveCompletionCallback значение &NSD_ResolveCallback
1195 Записывает в Request.pQueryContext значение Ctx
1197 Объявляет — DWORD Result = pDnsServiceResolve(&Request, pCancel);
1199 Если (Result != DNS_REQUEST_PENDING && Result != ERROR_SUCCESS)
1201   Вызывает UE_LOGF(LogNetworkServiceDiscovery, Error, "Windows: DnsServiceResolve failed with error %u", Result)
1203   Объявляет — FScopeLock Lock(&ResolveLock);
1204   Вызывает PendingResolveCancels.Remove(pCancel)
1205   Операция — delete pCancel
1206   Операция — delete[] QueryNameBuf
1207   Операция — delete Ctx
```

<a id="sym-302512"></a>

## FNetworkServiceDiscoveryWindows::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.cpp, строка 1211 · function

```
TArray<FNetworkServiceInfo> FNetworkServiceDiscoveryWindows::GetDiscoveredServices() const
```

AST · строки 1211–1215

```
1213 Объявляет — FScopeLock Lock(&ServicesLock);
1214 Возвращает DiscoveredServices
```

<a id="sym-302513"></a>

## FNetworkServiceDiscoveryWindows::FNetworkServiceDiscoveryWindows

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 26 · prototype

```
FNetworkServiceDiscoveryWindows::FNetworkServiceDiscoveryWindows()
```

[Разбор связанной реализации](symbols-0303.md#sym-302499)

<a id="sym-302514"></a>

## FNetworkServiceDiscoveryWindows::~FNetworkServiceDiscoveryWindows

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 27 · prototype

```
FNetworkServiceDiscoveryWindows::~FNetworkServiceDiscoveryWindows()
```

[Разбор связанной реализации](symbols-0303.md#sym-302500)

<a id="sym-302515"></a>

## FNetworkServiceDiscoveryWindows::LoadDnsApi

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 33 · prototype

```
bool FNetworkServiceDiscoveryWindows::LoadDnsApi()
```

[Разбор связанной реализации](symbols-0303.md#sym-302484)

Комментарий исходника

```
Try to load dnsapi.dll and resolve all required function pointers. Returns true on success.
```

<a id="sym-302516"></a>

## FNetworkServiceDiscoveryWindows::RegisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 39 · prototype

```
bool FNetworkServiceDiscoveryWindows::RegisterService(const FString & ServiceName,const FString & ServiceType,int32 Port,const TMap<FString,FString> & TxtRecord)
```

[Разбор связанной реализации](symbols-0303.md#sym-302501)

Комментарий исходника

```
Registration
```

<a id="sym-302517"></a>

## FNetworkServiceDiscoveryWindows::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 40 · prototype

```
void FNetworkServiceDiscoveryWindows::UnregisterService(const FString & ServiceName)
```

[Разбор связанной реализации](symbols-0303.md#sym-302503)

<a id="sym-302518"></a>

## FNetworkServiceDiscoveryWindows::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 41 · prototype

```
bool FNetworkServiceDiscoveryWindows::IsServiceRegistered(const FString & ServiceName) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302505)

<a id="sym-302519"></a>

## FNetworkServiceDiscoveryWindows::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 44 · prototype

```
bool FNetworkServiceDiscoveryWindows::StartDiscovery(const FString & ServiceType)
```

[Разбор связанной реализации](symbols-0303.md#sym-302506)

Комментарий исходника

```
Discovery
```

<a id="sym-302520"></a>

## FNetworkServiceDiscoveryWindows::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 45 · prototype

```
void FNetworkServiceDiscoveryWindows::StopDiscovery()
```

[Разбор связанной реализации](symbols-0303.md#sym-302508)

<a id="sym-302521"></a>

## FNetworkServiceDiscoveryWindows::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 46 · prototype

```
bool FNetworkServiceDiscoveryWindows::IsDiscovering() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302509)

<a id="sym-302522"></a>

## FNetworkServiceDiscoveryWindows::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 47 · prototype

```
void FNetworkServiceDiscoveryWindows::ResolveService(const FNetworkServiceInfo & Service)
```

[Разбор связанной реализации](symbols-0303.md#sym-302511)

<a id="sym-302523"></a>

## FNetworkServiceDiscoveryWindows::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 48 · prototype

```
TArray<FNetworkServiceInfo> FNetworkServiceDiscoveryWindows::GetDiscoveredServices() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302512)

<a id="sym-302524"></a>

## FNetworkServiceDiscoveryWindows::OnReBrowseTick

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Private/Windows/NetworkServiceDiscoveryWindows.h, строка 86 · prototype

```
bool FNetworkServiceDiscoveryWindows::OnReBrowseTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0303.md#sym-302510)

<a id="sym-302525"></a>

## INetworkServiceDiscoveryModule::Get

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 27 · function

```
INetworkServiceDiscoveryModule * INetworkServiceDiscoveryModule::Get()
```

AST · строки 27–30

```
29 Возвращает FModuleManager::LoadModulePtr<INetworkServiceDiscoveryModule>("NetworkServiceDiscovery")
```

<a id="sym-302526"></a>

## INetworkServiceDiscoveryModule::UnregisterService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 56 · prototype

```
void INetworkServiceDiscoveryModule::UnregisterService(const FString & ServiceName=FString ())
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302527"></a>

## INetworkServiceDiscoveryModule::IsServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 59 · prototype

```
bool INetworkServiceDiscoveryModule::IsServiceRegistered(const FString & ServiceName=FString ()) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302528"></a>

## INetworkServiceDiscoveryModule::StartDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 71 · prototype

```
bool INetworkServiceDiscoveryModule::StartDiscovery(const FString & ServiceType)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302529"></a>

## INetworkServiceDiscoveryModule::StopDiscovery

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 74 · prototype

```
void INetworkServiceDiscoveryModule::StopDiscovery()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302530"></a>

## INetworkServiceDiscoveryModule::IsDiscovering

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 77 · prototype

```
bool INetworkServiceDiscoveryModule::IsDiscovering() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302531"></a>

## INetworkServiceDiscoveryModule::ResolveService

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 85 · prototype

```
void INetworkServiceDiscoveryModule::ResolveService(const FNetworkServiceInfo & Service)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302532"></a>

## INetworkServiceDiscoveryModule::GetDiscoveredServices

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 88 · prototype

```
TArray<FNetworkServiceInfo> INetworkServiceDiscoveryModule::GetDiscoveredServices() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302533"></a>

## INetworkServiceDiscoveryModule::OnServiceFound

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 94 · prototype

```
FOnServiceFound & INetworkServiceDiscoveryModule::OnServiceFound()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302534"></a>

## INetworkServiceDiscoveryModule::OnServiceLost

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 95 · prototype

```
FOnServiceLost & INetworkServiceDiscoveryModule::OnServiceLost()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302535"></a>

## INetworkServiceDiscoveryModule::OnServiceResolved

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 96 · prototype

```
FOnServiceResolved & INetworkServiceDiscoveryModule::OnServiceResolved()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302536"></a>

## INetworkServiceDiscoveryModule::OnServiceRegistered

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 105 · prototype

```
FOnServiceRegistered & INetworkServiceDiscoveryModule::OnServiceRegistered()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302537"></a>

## INetworkServiceDiscoveryModule::OnDiscoveryError

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/INetworkServiceDiscovery.h, строка 107 · prototype

```
FOnDiscoveryError & INetworkServiceDiscoveryModule::OnDiscoveryError()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302538"></a>

## FNetworkServiceInfo::operator ==

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/NetworkServiceDiscoveryTypes.h, строка 45 · function

```
bool FNetworkServiceInfo::operator ==(const FNetworkServiceInfo & Other) const
```

AST · строки 45–48

```
47 Возвращает ServiceName == Other.ServiceName && ServiceType == Other.ServiceType
```

<a id="sym-302539"></a>

## GetTypeHash

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/NetworkServiceDiscoveryTypes.h, строка 50 · function

```
uint32 GetTypeHash(const FNetworkServiceInfo & Info)
```

AST · строки 50–53

```
52 Возвращает HashCombine(GetTypeHash(Info.ServiceName), GetTypeHash(Info.ServiceType))
```

<a id="sym-302540"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/NetworkServiceDiscoveryTypes.h, строка 57 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnServiceFound,const FNetworkServiceInfo &)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServiceFound,const FNetworkServiceInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-302541"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/NetworkServiceDiscoveryTypes.h, строка 60 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnServiceLost,const FNetworkServiceInfo &)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServiceLost,const FNetworkServiceInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-302542"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/NetworkServiceDiscoveryTypes.h, строка 63 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnServiceResolved,const FNetworkServiceInfo &)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServiceResolved,const FNetworkServiceInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-302543"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/NetworkServiceDiscoveryTypes.h, строка 66 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnServiceRegistered,const FNetworkServiceInfo &)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServiceRegistered,const FNetworkServiceInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-302544"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/NetworkServiceDiscovery/Source/NetworkServiceDiscovery/Public/NetworkServiceDiscoveryTypes.h, строка 69 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDiscoveryError,const FString &)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDiscoveryError,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-302545"></a>

## CreateNNEModelInstance

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 8 · function

```
TSharedPtr<UE::NNE::IModelInstanceRDG> CreateNNEModelInstance(UNNEModelData * NNEModelData,FString RuntimeName)
```

AST · строки 8–48

```
10 Вызывает check(NNEModelData)
12 Объявляет — TWeakInterfacePtr<INNERuntime> Runtime = UE::NNE::GetRuntime<INNERuntime>(RuntimeName);
13 Объявляет — TWeakInterfacePtr<INNERuntimeRDG> RuntimeRDG = UE::NNE::GetRuntime<INNERuntimeRDG>(RuntimeName);
14 Если (!Runtime.IsValid())
16   Ветка препроцессора — #if WITH_EDITOR
17     Вызывает UE_LOGF(LogNeuralPostProcessing, Error, "Can't get %ls runtime.", *RuntimeName)
19   Возвращает nullptr
22 Если (!RuntimeRDG.IsValid())
24   Ветка препроцессора — #if WITH_EDITOR
25     Вызывает UE_LOGF(LogNeuralPostProcessing, Log, "No RDG runtime '%ls' found", *RuntimeName)
27   Возвращает nullptr
30 Если (RuntimeRDG->CanCreateModelRDG(NNEModelData) != INNERuntimeRDG::ECanCreateModelRDGStatus::Ok)
32   Ветка препроцессора — #if WITH_EDITOR
33     Вызывает UE_LOGF(LogNeuralPostProcessing, Error, "Cannot create model RDG for Model = %ls, Runtime = %ls", *NNEModelData->GetName(), *RuntimeName)
35   Возвращает nullptr
38 Объявляет — TSharedPtr<UE::NNE::IModelRDG> ModelRDG = RuntimeRDG->CreateModelRDG(NNEModelData);
39 Если (!ModelRDG.IsValid())
41   Ветка препроцессора — #if WITH_EDITOR
42     Вызывает UE_LOGF(LogNeuralPostProcessing, Error, "CreateModelRDG failed for Model = %ls, Runtime = %ls", *NNEModelData->GetName(), *RuntimeName)
44   Возвращает nullptr
47 Возвращает ModelRDG->CreateModelInstanceRDG()
```

<a id="sym-302546"></a>

## UNeuralPostProcessModelInstance::UNeuralPostProcessModelInstance

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 50 · function

```
UNeuralPostProcessModelInstance::UNeuralPostProcessModelInstance(FObjectInitializer const & ObjectInitializer)
```

AST · строки 50–61

```
51 Инициализирует — :Super(ObjectInitializer)
53 Записывает в RDGInputBuffer значение nullptr
54 Записывает в RDGOutputBuffer значение nullptr
55 Записывает в RDGTiledInputBuffer значение nullptr
56 Записывает в RDGTiledOutputBuffer значение nullptr
57 Записывает в DispatchSize значение 1
58 Записывает в ModelTileSize значение ENeuralModelTileType::OneByOne
59 Записывает в DimensionOverride значение FIntVector4(-1)
60 Записывает в TileOverlap значение FIntPoint(0)
```

<a id="sym-302547"></a>

## UNeuralPostProcessModelInstance::Update

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 63 · function

```
void UNeuralPostProcessModelInstance::Update(UNNEModelData * NNEModelData,FString RuntimeName)
```

Передаёт управление this->CreateDefaultNNEModel с аргументами NNEModelData, RuntimeName. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает this->CreateDefaultNNEModel(NNEModelData, RuntimeName)
```

<a id="sym-302548"></a>

## UNeuralPostProcessModelInstance::Execute

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 68 · function

```
void UNeuralPostProcessModelInstance::Execute(FRDGBuilder & GraphBuilder)
```

AST · строки 68–115

```
70 Объявляет — TArray<UE::NNE::FTensorBindingRDG> InputBindings;
71 Объявляет — TArray<UE::NNE::FTensorBindingRDG> OutputBindings;
72 Объявляет — UE::NNE::FTensorBindingRDG& Input = InputBindings.Emplace_GetRef();
73 Объявляет — UE::NNE::FTensorBindingRDG& Output = OutputBindings.Emplace_GetRef();
75 Объявляет — UE::NNE::FTensorShape InputShape = GetResolvedInputTensorShape();
76 Объявляет — int32 InputBatchSize = InputShape.GetData()[0];
78 Объявляет — auto RunSingleDispatch = [&](bool bAddFence = true) { Input.Buffer = RDGInputBuffer; Output.Buffer = RDGOutputBuffer; UE::NNE::IModelInstanceRDG::EEnqueueRDGStatus Status = ModelInstanceRDG->EnqueueRDG(GraphBuilder, InputBindings, OutputBindings); checkf(Status == UE::NNE::IModelInstanceRDG::EEnqueueRDGStatus::Ok, TEXT("EnqueueRDG failed: %d"), static_cast<int>(Status)); if (bAddFence) { AddPass(GraphBuilder, RDG_EVENT_NAME("EnqueueRDGFence"), [this](FRHICommandListImmediate& RHICmdList) { // Need to wait until the output buffer, RDGOutputBuffer, is ready. RHICmdList.SubmitAndBlockUntilGPUIdle(); }); } };
95 Если (DispatchSize == 1)
97   Вызывает RunSingleDispatch()
99 Иначе
99   Если (DispatchSize > 1)
103     Объявляет — int32 NumOfDispatch = DispatchSize;
104     Объявляет — int32 InputBufferSize = RDGInputBuffer->Desc.GetSize();
105     Объявляет — int32 OutputBufferSize = RDGOutputBuffer->Desc.GetSize();
107     Цикл — for (int i = 0; i < NumOfDispatch; ++i)
109       Объявляет — bool bAddFence = i == NumOfDispatch - 1;
110       Вызывает AddCopyBufferPass(GraphBuilder, RDGInputBuffer, 0, RDGTiledInputBuffer, InputBufferSize * i, InputBufferSize)
111       Вызывает RunSingleDispatch(bAddFence)
112       Вызывает AddCopyBufferPass(GraphBuilder, RDGTiledOutputBuffer, OutputBufferSize * i, RDGOutputBuffer, 0, OutputBufferSize)
```

<a id="sym-302549"></a>

## UNeuralPostProcessModelInstance::Execute::__anon91a5aded0102

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 78 · function

```
UNeuralPostProcessModelInstance::Execute::__anon91a5aded0102(bool bAddFence = true)
```

Лямбда AST · строки 78–93

```
78 Захват лямбды — [&]
79 Записывает в Input.Buffer значение RDGInputBuffer
80 Записывает в Output.Buffer значение RDGOutputBuffer
81 Объявляет — UE::NNE::IModelInstanceRDG::EEnqueueRDGStatus Status = ModelInstanceRDG->EnqueueRDG(GraphBuilder, InputBindings, OutputBindings);
83 Вызывает checkf(Status == UE::NNE::IModelInstanceRDG::EEnqueueRDGStatus::Ok, TEXT("EnqueueRDG failed: %d"), static_cast<int>(Status))
85 Если (bAddFence)
87   Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("EnqueueRDGFence"), [this](FRHICommandListImmediate& RHICmdList) { // Need to wait until the output buffer, RDGOutputBuffer, is ready. RHICmdList.SubmitAndBlockUntilGPUIdle(); })
```

<a id="sym-302550"></a>

## UNeuralPostProcessModelInstance::Execute::__anon91a5aded0102::__anon91a5aded0202

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 88 · function

```
UNeuralPostProcessModelInstance::Execute::__anon91a5aded0102::__anon91a5aded0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [this]
90 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
```

<a id="sym-302551"></a>

## UNeuralPostProcessModelInstance::GetResolvedInputTensorShape

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 117 · function

```
UE::NNE::FTensorShape UNeuralPostProcessModelInstance::GetResolvedInputTensorShape()
```

AST · строки 117–120

```
119 Возвращает ResolvedInputTensorShape
```

<a id="sym-302552"></a>

## UNeuralPostProcessModelInstance::GetResolvedOutputTensorShape

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 122 · function

```
UE::NNE::FTensorShape UNeuralPostProcessModelInstance::GetResolvedOutputTensorShape()
```

AST · строки 122–125

```
124 Возвращает ResolvedOutputTensorShape
```

<a id="sym-302553"></a>

## UNeuralPostProcessModelInstance::GetInputBuffer

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 127 · function

```
FRDGBufferRef UNeuralPostProcessModelInstance::GetInputBuffer()
```

AST · строки 127–130

```
129 Возвращает RDGInputBuffer
```

<a id="sym-302554"></a>

## UNeuralPostProcessModelInstance::GetOutputBuffer

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 132 · function

```
FRDGBufferRef UNeuralPostProcessModelInstance::GetOutputBuffer()
```

AST · строки 132–135

```
134 Возвращает RDGOutputBuffer
```

<a id="sym-302555"></a>

## UNeuralPostProcessModelInstance::GetTiledInputBuffer

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 137 · function

```
FRDGBufferRef UNeuralPostProcessModelInstance::GetTiledInputBuffer()
```

AST · строки 137–140

```
139 Возвращает RDGTiledInputBuffer
```

<a id="sym-302556"></a>

## UNeuralPostProcessModelInstance::GetTiledOutputBuffer

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 142 · function

```
FRDGBufferRef UNeuralPostProcessModelInstance::GetTiledOutputBuffer()
```

AST · строки 142–145

```
144 Возвращает RDGTiledOutputBuffer
```

<a id="sym-302557"></a>

## UNeuralPostProcessModelInstance::ModifyInputShape

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 147 · function

```
bool UNeuralPostProcessModelInstance::ModifyInputShape(int Dim,int Size)
```

AST · строки 147–192

```
150 Объявляет — TConstArrayView<UE::NNE::FTensorDesc> InputTensorDescs = ModelInstanceRDG->GetInputTensorDescs();
152 Объявляет — UE::NNE::FSymbolicTensorShape InputShapeTemplate = InputTensorDescs[0].GetShape();
153 Вызывает checkf(InputShapeTemplate.Rank() == 4, TEXT("Post Processing requires models with input shape batch x channel x height x width!"))
156 Объявляет — UE::NNE::FTensorShape CurrentResolvedInputTensorShape = GetResolvedInputTensorShape();
158 Объявляет — uint32 Batch = (Dim == 0) && (InputShapeTemplate.GetData()[0] < 0) ? Size : CurrentResolvedInputTensorShape.GetData()[0];
159 Объявляет — uint32 Channel = (Dim == 1) && (InputShapeTemplate.GetData()[1] < 0) ? Size : CurrentResolvedInputTensorShape.GetData()[1];
160 Объявляет — uint32 Height = (Dim == 2) && (InputShapeTemplate.GetData()[2] < 0) ? Size : CurrentResolvedInputTensorShape.GetData()[2];
161 Объявляет — uint32 Width = (Dim == 3) && (InputShapeTemplate.GetData()[3] < 0) ? Size : CurrentResolvedInputTensorShape.GetData()[3];
163 Объявляет — TArray<uint32> NewResolvedInputShape = {Batch,Channel,Height,Width};
165 Если (NewResolvedInputShape[Dim] != Size)
167   Ветка препроцессора — #if WITH_EDITOR
168     Вызывает UE_LOGF(LogNeuralPostProcessing, Error, "Cannot set dimension %d to %d. It is not dynamic. revert back to %d",Dim, Size, NewResolvedInputShape[Dim])
170   Возвращает false
173 Записывает в ResolvedInputTensorShape значение UE::NNE::FTensorShape::Make(NewResolvedInputShape)
175 Вызывает ModelInstanceRDG->SetInputTensorShapes({ ResolvedInputTensorShape })
179 Объявляет — TConstArrayView<UE::NNE::FTensorShape> ResolvedOutputTensorShapes = ModelInstanceRDG->GetOutputTensorShapes();
180 Если (ResolvedOutputTensorShapes.Num() < 1)
182   Ветка препроцессора — #if WITH_EDITOR
183     Вызывает UE_LOGF(LogNeuralPostProcessing, Error, "Cannot set dimension %d to %d due to NNE error. Revert back to %d", Dim, Size, CurrentResolvedInputTensorShape.GetData()[Dim])
185   Вызывает ModelInstanceRDG->SetInputTensorShapes({ CurrentResolvedInputTensorShape })
186   Возвращает false
189 Записывает в ResolvedOutputTensorShape значение ResolvedOutputTensorShapes[0]
191 Возвращает true
```

<a id="sym-302558"></a>

## UNeuralPostProcessModelInstance::CreateRDGBuffers

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 194 · function

```
void UNeuralPostProcessModelInstance::CreateRDGBuffers(class FRDGBuilder & GraphBuilder)
```

AST · строки 194–240

```
197 Объявляет — UE::NNE::FTensorShape InputShape = GetResolvedInputTensorShape();
198 Объявляет — FIntPoint NeuralNetworkInputSize = { (int32) InputShape.GetData()[3], (int32) InputShape.GetData()[2] };
199 Объявляет — int32 InputBatch = InputShape.GetData()[0];
200 Объявляет — int32 InputChannels = InputShape.GetData()[1];
202 Объявляет — FRDGBufferDesc InputBufferDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), NeuralNetworkInputSize.X * NeuralNetworkInputSize.Y * InputChannels * InputBatch);
204 Записывает в RDGInputBuffer значение GraphBuilder.CreateBuffer(InputBufferDesc, TEXT("NeuralPostProcessing.InputBuffer"))
207 Вызывает checkf(ModelInstanceRDG->GetOutputTensorShapes().Num() >= 1, TEXT("Post Processing requires models with a single output tensor!"))
209 Записывает в ResolvedOutputTensorShape значение ModelInstanceRDG->GetOutputTensorShapes()[0]
210 Вызывает checkf(ResolvedOutputTensorShape.Rank() == 4, TEXT("Neural Post Processing requires models dim = 4 [static/dynamic x C x height x width]!"))
211 Вызывает checkf(ResolvedOutputTensorShape.GetData()[0] != 0 , TEXT("Neural Post Processing requires models with output shape BatchSize != 0"))
212 Вызывает checkf(ResolvedOutputTensorShape.GetData()[1] >= 1, TEXT("Neural Post Processing requires models with output shape channel C >= 1!"))
213 Вызывает checkf(ResolvedOutputTensorShape.GetData()[2] > 0, TEXT("Neural Post Processing requires models with output height > 0!"))
214 Вызывает checkf(ResolvedOutputTensorShape.GetData()[3] > 0, TEXT("Neural Post Processing requires models with output width > 0!"))
215 Объявляет — FIntPoint NeuralNetworkOutputSize = { (int32)ResolvedOutputTensorShape.GetData()[3], (int32)ResolvedOutputTensorShape.GetData()[2] };
216 Объявляет — int32 OutputBatch = ResolvedOutputTensorShape.GetData()[0];
217 Объявляет — int32 OutputChannels = ResolvedOutputTensorShape.GetData()[1];
219 Объявляет — FRDGBufferDesc OutputBufferDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), NeuralNetworkOutputSize.X * NeuralNetworkOutputSize.Y * OutputChannels * OutputBatch);
222 Записывает в RDGOutputBuffer значение GraphBuilder.CreateBuffer(OutputBufferDesc, *FString("SubsurfacePostProcessing.OutputBuffer"))
224 Если (DispatchSize <= 1)
226   Записывает в RDGTiledInputBuffer значение RDGInputBuffer
227   Записывает в RDGTiledOutputBuffer значение RDGOutputBuffer
229 Иначе
231   Объявляет — FRDGBufferDesc InputTiledBufferDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), NeuralNetworkInputSize.X * NeuralNetworkInputSize.Y * InputChannels * InputBatch * DispatchSize);
233   Записывает в RDGTiledInputBuffer значение GraphBuilder.CreateBuffer(InputTiledBufferDesc, TEXT("NeuralPostProcessing.TiledInputBuffer"))
235   Объявляет — FRDGBufferDesc OutputTiledBufferDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), NeuralNetworkOutputSize.X * NeuralNetworkOutputSize.Y * OutputChannels * OutputBatch * DispatchSize);
237   Записывает в RDGTiledOutputBuffer значение GraphBuilder.CreateBuffer(OutputTiledBufferDesc, TEXT("NeuralPostProcessing.TiledOutputBuffer"))
```

<a id="sym-302559"></a>

## UNeuralPostProcessModelInstance::CreateRDGBuffersIfNeeded

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 242 · function

```
void UNeuralPostProcessModelInstance::CreateRDGBuffersIfNeeded(FRDGBuilder & GraphBuilder,bool bForceCreate)
```

AST · строки 242–248

```
244 Если (!RDGInputBuffer || !RDGOutputBuffer || bForceCreate)
246   Вызывает this->CreateRDGBuffers(GraphBuilder)
```

<a id="sym-302560"></a>

## UNeuralPostProcessModelInstance::CreateDefaultNNEModel

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.cpp, строка 250 · function

```
void UNeuralPostProcessModelInstance::CreateDefaultNNEModel(UNNEModelData * NNEModelData,FString RuntimeName)
```

AST · строки 250–286

```
252 Записывает в ModelInstanceRDG значение CreateNNEModelInstance(NNEModelData, RuntimeName)
254 Если (ModelInstanceRDG)
257   Объявляет — TConstArrayView<UE::NNE::FTensorDesc> InputTensorDescs = ModelInstanceRDG->GetInputTensorDescs();
260   Вызывает checkf(InputTensorDescs.Num() >= 1, TEXT("Post Processing requires models with a single input tensor!"))
262   Объявляет — UE::NNE::FSymbolicTensorShape InputShape = InputTensorDescs[0].GetShape();
263   Вызывает checkf(InputShape.Rank() == 4, TEXT("Post Processing requires models with input shape 1 x N(N>=1) x height x width!"))
264   Вызывает checkf(InputShape.GetData()[0] != 0, TEXT("Post Processing requires models with input shape ? x N(N>=1) x height x width!"))
265   Вызывает checkf(InputShape.GetData()[1] >= 1, TEXT("Post Processing requires models with input shape ? x N(N>=1) x height x width!"))
269   Записывает в ResolvedInputTensorShape значение UE::NNE::FTensorShape::MakeFromSymbolic(InputShape)
271   Если (ModelInstanceRDG->SetInputTensorShapes({ ResolvedInputTensorShape }) != UE::NNE::IModelInstanceRDG::ESetInputTensorShapesStatus::Ok)
273     Вызывает ModelInstanceRDG.Reset()
274     Ветка препроцессора — #if WITH_EDITOR
275       Вызывает UE_LOGF(LogNeuralPostProcessing, Warning, "SetInputTensorShapes Failed for NNE RDG Model = %ls, Runtime = %ls", *NNEModelData->GetName(), *RuntimeName)
280 Иначе
282   Ветка препроцессора — #if WITH_EDITOR
283     Вызывает UE_LOGF(LogNeuralPostProcessing, Log, "Failed to create NNE RDG Model.")
```

<a id="sym-302561"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNeuralPostProcessing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-302562"></a>

## CreateNNEModelInstance

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 17 · prototype

```
TSharedPtr<UE::NNE::IModelInstanceRDG> CreateNNEModelInstance(UNNEModelData * NNEModelData,FString RuntimeName)
```

[Разбор связанной реализации](symbols-0303.md#sym-302545)

Комментарий исходника

```
Util functions
```

<a id="sym-302563"></a>

## UNeuralPostProcessModelInstance::Update

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 31 · prototype

```
void UNeuralPostProcessModelInstance::Update(UNNEModelData * NNEModelData,FString RuntimeName)
```

[Разбор связанной реализации](symbols-0303.md#sym-302547)

Комментарий исходника

```
Engine thread
If the model data and the Runtime name is different, recreate
the model
```

<a id="sym-302564"></a>

## UNeuralPostProcessModelInstance::CreateRDGBuffers

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 34 · prototype

```
void UNeuralPostProcessModelInstance::CreateRDGBuffers(class FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0303.md#sym-302558)

Комментарий исходника

```
Render thread functions
```

<a id="sym-302565"></a>

## UNeuralPostProcessModelInstance::CreateRDGBuffersIfNeeded

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 38 · prototype

```
void UNeuralPostProcessModelInstance::CreateRDGBuffersIfNeeded(class FRDGBuilder & GraphBuilder,bool bForceCreate=false)
```

[Разбор связанной реализации](symbols-0303.md#sym-302559)

Комментарий исходника

```
Create the input and output buffer on demand
useful to use multiple post processing material to read/write
```

<a id="sym-302566"></a>

## UNeuralPostProcessModelInstance::Execute

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 40 · prototype

```
void UNeuralPostProcessModelInstance::Execute(class FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0303.md#sym-302548)

<a id="sym-302567"></a>

## UNeuralPostProcessModelInstance::GetResolvedInputTensorShape

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 42 · prototype

```
UE::NNE::FTensorShape UNeuralPostProcessModelInstance::GetResolvedInputTensorShape()
```

[Разбор связанной реализации](symbols-0303.md#sym-302551)

<a id="sym-302568"></a>

## UNeuralPostProcessModelInstance::GetResolvedOutputTensorShape

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 44 · prototype

```
UE::NNE::FTensorShape UNeuralPostProcessModelInstance::GetResolvedOutputTensorShape()
```

[Разбор связанной реализации](symbols-0303.md#sym-302552)

<a id="sym-302569"></a>

## UNeuralPostProcessModelInstance::GetInputBuffer

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 47 · prototype

```
FRDGBufferRef UNeuralPostProcessModelInstance::GetInputBuffer()
```

[Разбор связанной реализации](symbols-0303.md#sym-302553)

Комментарий исходника

```
TODO: different type support
```

<a id="sym-302570"></a>

## UNeuralPostProcessModelInstance::GetOutputBuffer

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 48 · prototype

```
FRDGBufferRef UNeuralPostProcessModelInstance::GetOutputBuffer()
```

[Разбор связанной реализации](symbols-0303.md#sym-302554)

<a id="sym-302571"></a>

## UNeuralPostProcessModelInstance::GetTiledInputBuffer

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 50 · prototype

```
FRDGBufferRef UNeuralPostProcessModelInstance::GetTiledInputBuffer()
```

[Разбор связанной реализации](symbols-0303.md#sym-302555)

<a id="sym-302572"></a>

## UNeuralPostProcessModelInstance::GetTiledOutputBuffer

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 51 · prototype

```
FRDGBufferRef UNeuralPostProcessModelInstance::GetTiledOutputBuffer()
```

[Разбор связанной реализации](symbols-0303.md#sym-302556)

<a id="sym-302573"></a>

## UNeuralPostProcessModelInstance::UpdateDispatchSize

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 53 · function

```
void UNeuralPostProcessModelInstance::UpdateDispatchSize(int InDispatchSize)
```

Выполняет присваивание DispatchSize из InDispatchSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в DispatchSize значение InDispatchSize
```

<a id="sym-302574"></a>

## UNeuralPostProcessModelInstance::GetDispatchSize

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 54 · function

```
int UNeuralPostProcessModelInstance::GetDispatchSize() const
```

AST · строки 54–54

```
54 Возвращает DispatchSize
```

<a id="sym-302575"></a>

## UNeuralPostProcessModelInstance::UpdateTileDimension

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 55 · function

```
void UNeuralPostProcessModelInstance::UpdateTileDimension(FIntPoint InTileDim)
```

Выполняет присваивание TileDim из InTileDim. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в TileDim значение InTileDim
```

<a id="sym-302576"></a>

## UNeuralPostProcessModelInstance::GetTileDimension

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 56 · function

```
FIntPoint UNeuralPostProcessModelInstance::GetTileDimension() const
```

AST · строки 56–56

```
56 Возвращает TileDim
```

<a id="sym-302577"></a>

## UNeuralPostProcessModelInstance::UpdateModelTileType

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 57 · function

```
void UNeuralPostProcessModelInstance::UpdateModelTileType(ENeuralModelTileType InTileType)
```

Выполняет присваивание ModelTileSize из InTileType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в ModelTileSize значение InTileType
```

<a id="sym-302578"></a>

## UNeuralPostProcessModelInstance::GetModelTileType

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 58 · function

```
ENeuralModelTileType UNeuralPostProcessModelInstance::GetModelTileType() const
```

AST · строки 58–58

```
58 Возвращает ModelTileSize
```

<a id="sym-302579"></a>

## UNeuralPostProcessModelInstance::UpdateTileOverlap

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 59 · function

```
void UNeuralPostProcessModelInstance::UpdateTileOverlap(FIntPoint InTileOverlap)
```

Выполняет присваивание TileOverlap из InTileOverlap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в TileOverlap значение InTileOverlap
```

<a id="sym-302580"></a>

## UNeuralPostProcessModelInstance::GetTileOverlap

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 60 · function

```
FIntPoint UNeuralPostProcessModelInstance::GetTileOverlap() const
```

AST · строки 60–60

```
60 Возвращает TileOverlap
```

<a id="sym-302581"></a>

## UNeuralPostProcessModelInstance::UpdateTileOverlapResolveType

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 61 · function

```
void UNeuralPostProcessModelInstance::UpdateTileOverlapResolveType(ETileOverlapResolveType InTileOverlapResolveType)
```

Выполняет присваивание TileOverlapResolveType из InTileOverlapResolveType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в TileOverlapResolveType значение InTileOverlapResolveType
```

<a id="sym-302582"></a>

## UNeuralPostProcessModelInstance::GetTileOverlapResolveType

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 62 · function

```
ETileOverlapResolveType UNeuralPostProcessModelInstance::GetTileOverlapResolveType() const
```

AST · строки 62–62

```
62 Возвращает TileOverlapResolveType
```

<a id="sym-302583"></a>

## UNeuralPostProcessModelInstance::IsValid

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 64 · function

```
bool UNeuralPostProcessModelInstance::IsValid()
```

Возвращает результат ModelInstanceRDG.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает ModelInstanceRDG.IsValid()
```

<a id="sym-302584"></a>

## UNeuralPostProcessModelInstance::ModifyInputShape

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 66 · prototype

```
bool UNeuralPostProcessModelInstance::ModifyInputShape(int Dim,int Size)
```

[Разбор связанной реализации](symbols-0303.md#sym-302557)

<a id="sym-302585"></a>

## UNeuralPostProcessModelInstance::CreateDefaultNNEModel

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessModelInstance.h, строка 69 · prototype

```
void UNeuralPostProcessModelInstance::CreateDefaultNNEModel(UNNEModelData * NNEModelData,FString RuntimeName)
```

[Разбор связанной реализации](symbols-0303.md#sym-302560)

<a id="sym-302586"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogNeuralPostProcessing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-302587"></a>

## __anon8be863450111::DECLARE_GPU_STAT

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 59 · prototype

```
__anon8be863450111::DECLARE_GPU_STAT(NeuralPostProcessing)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-302588"></a>

## ClampOverlap

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 62 · function

```
FIntPoint ClampOverlap(FIntPoint TileOverlap,FIntPoint BufferSizeXY)
```

AST · строки 62–78

```
65 Объявляет — int32 OverlapFromCVar = GNeuralPostProcessTileOverlap;
66 Объявляет — bool ShouldOverrideOverlapWithCVar = OverlapFromCVar >= 0;
67 Если (ShouldOverrideOverlapWithCVar)
69   Записывает в TileOverlap значение FIntPoint(OverlapFromCVar)
73 Объявляет — FIntPoint MaxTileOverlap = BufferSizeXY / 4;
74 Записывает в TileOverlap.X значение FMath::Clamp(TileOverlap.X, 0, MaxTileOverlap.X)
75 Записывает в TileOverlap.Y значение FMath::Clamp(TileOverlap.Y, 0, MaxTileOverlap.Y)
77 Возвращает TileOverlap
```

<a id="sym-302589"></a>

## FNeuralPostProcessModelInstanceManager::Get

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 104 · function

```
FNeuralPostProcessModelInstanceManager * FNeuralPostProcessModelInstanceManager::Get()
```

AST · строки 104–108

```
106 Объявляет — static FNeuralPostProcessModelInstanceManager Manager;
107 Возвращает &Manager
```

<a id="sym-302590"></a>

## FNeuralPostProcessModelInstanceManager::GetModelInstance

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 110 · function

```
UNeuralPostProcessModelInstance * FNeuralPostProcessModelInstanceManager::GetModelInstance(int32 ProfileId)
```

AST · строки 110–120

```
112 Если (NeuralPostProcessModelInstances.Contains(ProfileId))
114   Возвращает NeuralPostProcessModelInstances[ProfileId]
116 Иначе
118   Возвращает nullptr
```

<a id="sym-302591"></a>

## FNeuralPostProcessModelInstanceManager::SetModelInstance

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 122 · function

```
void FNeuralPostProcessModelInstanceManager::SetModelInstance(int32 ProfileId,UNeuralPostProcessModelInstance * Instance)
```

Передаёт управление NeuralPostProcessModelInstances.Emplace с аргументами ProfileId, Instance. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает NeuralPostProcessModelInstances.Emplace(ProfileId, Instance)
```

<a id="sym-302592"></a>

## FNeuralPostProcessModelInstanceManager::Remove

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 127 · function

```
UNeuralPostProcessModelInstance * FNeuralPostProcessModelInstanceManager::Remove(int32 ProfileId)
```

Возвращает результат NeuralPostProcessModelInstances.FindAndRemoveChecked с аргументами ProfileId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает NeuralPostProcessModelInstances.FindAndRemoveChecked(ProfileId)
```

<a id="sym-302593"></a>

## FNeuralPostProcessModelInstanceManager::~FNeuralPostProcessModelInstanceManager

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 132 · function

```
FNeuralPostProcessModelInstanceManager::~FNeuralPostProcessModelInstanceManager()
```

Передаёт управление NeuralPostProcessModelInstances.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает NeuralPostProcessModelInstances.Reset()
```

<a id="sym-302594"></a>

## FNeuralProfileManager::FNeuralProfileManager

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 143 · function

```
FNeuralProfileManager::FNeuralProfileManager()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-302595"></a>

## FNeuralProfileManager::UpdateModel

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 145 · function

```
void FNeuralProfileManager::UpdateModel(int32 AllocationId,UObject * NNEModelData,FString RuntimeName)
```

AST с фрагментами · строки 145–168

```
147 Объявляет — check(IsInRenderingThread())
149 Объявляет — UNNEModelData* RawNNEModelData = Cast<UNNEModelData>(NNEModelData);
151 Если (!IsValid(RawNNEModelData))
153   Ветка препроцессора — #if WITH_EDITOR
154     Вызывает UE_LOGF(LogNeuralPostProcessing, Error, "NNEModelData is invalid at Slot %d.", AllocationId)
156   Вызывает FNeuralPostProcessModelInstanceManager::Get()->SetModelInstance(AllocationId, nullptr)
157   Завершает вызов без значения
160 Объявляет — UNeuralPostProcessModelInstance* ModelInstance = nullptr;
162 Объявляет — FGCScopeGuard GCScopeGuard;
163 Записывает в ModelInstance значение NewObject<UNeuralPostProcessModelInstance>()
165 Вызывает ModelInstance->Update(RawNNEModelData, RuntimeName)
167 Вызывает FNeuralPostProcessModelInstanceManager::Get()->SetModelInstance(AllocationId, ModelInstance->IsValid()? ModelInstance : nullptr)
```

<a id="sym-302596"></a>

## FNeuralProfileManager::UpdateTileType

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 170 · function

```
void FNeuralProfileManager::UpdateTileType(int32 AllocationId,ENeuralModelTileType ModelTileType)
```

AST · строки 170–177

```
172 Объявляет — UNeuralPostProcessModelInstance* Instance = FNeuralPostProcessModelInstanceManager::Get()->GetModelInstance(AllocationId);
173 Если (Instance)
175   Вызывает Instance->UpdateModelTileType(ModelTileType)
```

<a id="sym-302597"></a>

## FNeuralProfileManager::UpdateBatchSize

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 179 · function

```
bool FNeuralProfileManager::UpdateBatchSize(int32 AllocationId,int32 BatchSize)
```

AST · строки 179–188

```
181 Объявляет — UNeuralPostProcessModelInstance* Instance = FNeuralPostProcessModelInstanceManager::Get()->GetModelInstance(AllocationId);
182 Если (Instance)
184   Возвращает Instance->ModifyInputShape(0, BatchSize)
187 Возвращает false
```

<a id="sym-302598"></a>

## FNeuralProfileManager::UpdateTileOverlap

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 190 · function

```
void FNeuralProfileManager::UpdateTileOverlap(int32 AllocationId,FIntPoint TileOverlap)
```

AST · строки 190–199

```
192 Объявляет — UNeuralPostProcessModelInstance* Instance = FNeuralPostProcessModelInstanceManager::Get()->GetModelInstance(AllocationId);
193 Если (Instance)
195   Объявляет — UE::NNE::FTensorShape InputShape = Instance->GetResolvedInputTensorShape();
196   Объявляет — FIntPoint BufferSizeXY = FIntPoint((int32)InputShape.GetData()[3], (int32)InputShape.GetData()[2]);
197   Вызывает Instance->UpdateTileOverlap(ClampOverlap(TileOverlap, BufferSizeXY))
```

<a id="sym-302599"></a>

## FNeuralProfileManager::UpdateTileOverlapResolveType

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 201 · function

```
void FNeuralProfileManager::UpdateTileOverlapResolveType(int32 AllocationId,ETileOverlapResolveType TileOverlapResolveType)
```

AST · строки 201–208

```
203 Объявляет — UNeuralPostProcessModelInstance* Instance = FNeuralPostProcessModelInstanceManager::Get()->GetModelInstance(AllocationId);
204 Если (Instance)
206   Вызывает Instance->UpdateTileOverlapResolveType(TileOverlapResolveType)
```

<a id="sym-302600"></a>

## FNeuralProfileManager::RemoveModel

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 210 · function

```
void FNeuralProfileManager::RemoveModel(int32 AllocationId)
```

AST · строки 210–213

```
212 Вызывает FNeuralPostProcessModelInstanceManager::Get()->Remove(AllocationId)
```

<a id="sym-302601"></a>

## FNeuralProfileManager::GetInputDimension

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 215 · function

```
FIntVector4 FNeuralProfileManager::GetInputDimension(UObject * NNEModelData,FString RuntimeName)
```

AST · строки 215–244

```
217 Объявляет — UE::NNE::FTensorShape TensorShape;
218 Объявляет — FIntVector4 InputDimension = FIntVector4(-1, -1, -1, -1);
220 Если (UNNEModelData* ModelData = Cast<UNNEModelData>(NNEModelData))
224   Объявляет — TSharedPtr<UE::NNE::IModelInstanceRDG> ModelInstance = CreateNNEModelInstance(ModelData, RuntimeName);
226   Если (ModelInstance)
228     Объявляет — TConstArrayView<UE::NNE::FTensorDesc> InputTensorDescs = ModelInstance->GetInputTensorDescs();
229     Объявляет — UE::NNE::FSymbolicTensorShape InputTensorShape = InputTensorDescs[0].GetShape();
232     Вызывает checkf(InputTensorShape.Rank() == 4, TEXT("Neural Post Processing requires models with input shape N x channel x height x width!"))
234     Записывает в InputDimension значение FIntVector4( InputTensorShape.GetData()[0], InputTensorShape.GetData()[1], InputTensorShape.GetData()[2], InputTensorShape.GetData()[3])
240   Вызывает ModelInstance.Reset()
243 Возвращает InputDimension
```

<a id="sym-302602"></a>

## FNeuralProfileManager::GetOutputDimension

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 246 · function

```
FIntVector4 FNeuralProfileManager::GetOutputDimension(UObject * NNEModelData,FString RuntimeName)
```

AST · строки 246–272

```
248 Объявляет — UE::NNE::FTensorShape TensorShape;
249 Объявляет — FIntVector4 OutputDimension = FIntVector4(-1,-1,-1,-1);
251 Если (UNNEModelData* ModelData = Cast<UNNEModelData>(NNEModelData))
253   Объявляет — TSharedPtr<UE::NNE::IModelInstanceRDG> ModelInstance = CreateNNEModelInstance(ModelData, RuntimeName);
255   Если (ModelInstance)
257     Объявляет — TConstArrayView<UE::NNE::FTensorDesc> OutputTensorDescs = ModelInstance->GetOutputTensorDescs();
258     Объявляет — UE::NNE::FSymbolicTensorShape OutputTensorShape = OutputTensorDescs[0].GetShape();
260     Вызывает checkf(OutputTensorShape.Rank() == 4, TEXT("Neural Post Processing requires models with output shape N x channel x height x width!"))
262     Записывает в OutputDimension значение FIntVector4( OutputTensorShape.GetData()[0], OutputTensorShape.GetData()[1], OutputTensorShape.GetData()[2], OutputTensorShape.GetData()[3])
269   Вызывает ModelInstance.Reset()
271 Возвращает OutputDimension
```

<a id="sym-302603"></a>

## FNeuralProfileManager::~FNeuralProfileManager

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 274 · function

```
FNeuralProfileManager::~FNeuralProfileManager()
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-302604"></a>

## GetTotalModelTileCount

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 278 · function

```
int32 GetTotalModelTileCount(ENeuralModelTileType ModelTileSize)
```

AST · строки 278–303

```
280 Объявляет — int TotalTileCount = 1;
283 Выбор ветви — switch (ModelTileSize)
285   Ветка ENeuralModelTileType::TwoByTwo
286     Записывает в TotalTileCount значение 2 * 2
287     Выходит из ближайшего цикла или switch — break;
288   Ветка ENeuralModelTileType::FourByFour
289     Записывает в TotalTileCount значение 4 * 4
290     Выходит из ближайшего цикла или switch — break;
291   Ветка ENeuralModelTileType::EightByEight
292     Записывает в TotalTileCount значение 8 * 8
293     Выходит из ближайшего цикла или switch — break;
294   Ветка ENeuralModelTileType::Auto
295     Записывает в TotalTileCount значение -1
296     Выходит из ближайшего цикла или switch — break;
297   Ветка ENeuralModelTileType::OneByOne
298   Ветка default
299     Выходит из ближайшего цикла или switch — break;
302 Возвращает TotalTileCount
```

<a id="sym-302605"></a>

## AllocateInputBuffer_RenderingThread

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 305 · function

```
void AllocateInputBuffer_RenderingThread(FRDGBuilder & GraphBuilder,const FScreenPassTextureViewport & Viewport,int32 ProfileId,FRDGBufferRef & InputNeuralBuffer,FVector4f & InputBufferDimension)
```

AST с фрагментами · строки 305–371

```
312 Объявляет — check(IsInRenderingThread())
313 Вызывает check(ProfileId >= 0)
315 Объявляет — UNeuralPostProcessModelInstance* Model = FNeuralPostProcessModelInstanceManager::Get()->GetModelInstance(ProfileId);
317 Если (!IsValid(Model))
319   Записывает в InputNeuralBuffer значение nullptr
320   Завершает вызов без значения
323 Объявляет — UE::NNE::FTensorShape InputShape = Model->GetResolvedInputTensorShape();
324 Записывает в InputBufferDimension значение FVector4f(InputShape.GetData()[0], InputShape.GetData()[1], InputShape.GetData()[2], InputShape.GetData()[3])
325 Объявляет — ENeuralModelTileType ModelTileType = Model->GetModelTileType();
326 Объявляет — FScreenPassTextureViewportParameters ViewportParameters = GetScreenPassTextureViewportParameters(Viewport);
327 Объявляет — int32 BatchDim = InputBufferDimension.X;
330 Объявляет — int NumDispatches = 1;
331 Объявляет — FIntPoint TileDimension = FIntPoint(1, 1);
333 Если (ModelTileType == ENeuralModelTileType::Auto)
336   Объявляет — FIntPoint InputBufferSizeXY = FIntPoint(InputBufferDimension.W, InputBufferDimension.Z);
337   Объявляет — FIntPoint TileOvelapBorder = ClampOverlap(Model->GetTileOverlap(), InputBufferSizeXY);
338   Объявляет — FIntPoint EffectiveBufferWH = InputBufferSizeXY - TileOvelapBorder * 2;
339   Объявляет — FVector2f TileSizeWH = FMath::DivideAndRoundUp(ViewportParameters.ViewportSize.IntPoint(), EffectiveBufferWH);
340   Записывает в TileDimension значение FIntPoint(TileSizeWH.X,TileSizeWH.Y)
341   Записывает в NumDispatches значение FMath::DivideAndRoundUp(TileDimension.X * TileDimension.Y, BatchDim)
343 Иначе
346   Объявляет — int32 TileCount = GetTotalModelTileCount(ModelTileType);
347   Объявляет — int32 SideLength = (int32)FMath::Sqrt((float)TileCount);
348   Записывает в TileDimension значение FIntPoint(SideLength, SideLength)
349   Записывает в NumDispatches значение FMath::DivideAndRoundUp(TileCount, BatchDim)
352 Вызывает Model->UpdateDispatchSize(NumDispatches)
353 Вызывает Model->UpdateTileDimension(TileDimension)
357 Вызывает Model->CreateRDGBuffersIfNeeded(GraphBuilder, true)
361 Записывает в InputNeuralBuffer значение Model->GetTiledInputBuffer()
362 Обновляет InputBufferDimension.X операцией *= с NumDispatches
366 Если (ModelTileType == ENeuralModelTileType::Auto)
369   Вызывает AddClearUAVPass(GraphBuilder,GraphBuilder.CreateUAV(InputNeuralBuffer,PF_R32_FLOAT),0)
```

<a id="sym-302606"></a>

## GetOverlapResolveType

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 373 · function

```
FCopyBetweenTextureAndOverlappedTileBufferCS::EOverlapResolveType GetOverlapResolveType(FIntPoint TileOverlap,ETileOverlapResolveType TileOverlapResolveType)
```

AST · строки 373–408

```
375 Операция — typedef FCopyBetweenTextureAndOverlappedTileBufferCS SHADER;
377 Объявляет — SHADER::EOverlapResolveType OverlapResolveType = SHADER::EOverlapResolveType::Ignore;
380 Выбор ветви — switch (TileOverlapResolveType)
382   Ветка ETileOverlapResolveType::Feathering
383     Записывает в OverlapResolveType значение SHADER::EOverlapResolveType::Feathering
384     Выходит из ближайшего цикла или switch — break;
385   Ветка ETileOverlapResolveType::Ignore
386   Ветка default
387     Выходит из ближайшего цикла или switch — break;
391 Если (OverlapResolveType == SHADER::EOverlapResolveType::Feathering && (TileOverlap.X == 0 && TileOverlap.Y == 0))
393   Записывает в OverlapResolveType значение SHADER::EOverlapResolveType::Ignore
397 Объявляет — int32 OverlapResolveTypeOverride = CVarNeuralPostProcessTileOverlapResolveType.GetValueOnRenderThread();
398 Если (OverlapResolveTypeOverride == 0)
400   Записывает в OverlapResolveType значение SHADER::EOverlapResolveType::Ignore
402 Иначе
402   Если (OverlapResolveTypeOverride > 0)
404     Записывает в OverlapResolveType значение SHADER::EOverlapResolveType::Feathering
407 Возвращает OverlapResolveType
```

<a id="sym-302607"></a>

## ScaleValueFromSourceToTargetSize

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 410 · function

```
FIntPoint ScaleValueFromSourceToTargetSize(FIntPoint Value,FIntPoint SourceSize,FIntPoint TargetSize)
```

AST · строки 410–414

```
412 Объявляет — FVector2f ScaledValue = FVector2f(Value.X * TargetSize.X * 1.0f / SourceSize.X, Value.Y * TargetSize.Y * 1.0f / SourceSize.Y);
413 Возвращает FIntPoint(FMath::CeilToInt(ScaledValue.X), FMath::CeilToInt(ScaledValue.Y))
```

<a id="sym-302608"></a>

## GetScaledTileOverlap

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 416 · function

```
FIntPoint GetScaledTileOverlap(FIntPoint TileOverlap,FIntPoint SourceSize,FIntPoint TargetSize)
```

Возвращает результат ScaleValueFromSourceToTargetSize с аргументами TileOverlap, SourceSize, TargetSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–420

```
419 Возвращает ScaleValueFromSourceToTargetSize(TileOverlap, SourceSize, TargetSize)
```

<a id="sym-302609"></a>

## ApplyNeuralNetworks_RenderingThread

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 422 · function

```
void ApplyNeuralNetworks_RenderingThread(FRDGBuilder & GraphBuilder,int32 ProfileId,FRDGTextureRef NeuralTexture,FIntRect ViewRect,FRDGBufferRef InputSourceType,FRDGBufferRef & OutputNeuralBuffer,FVector4f & BufferDimension)
```

AST с фрагментами · строки 422–729

```
431 Объявляет — check(IsInRenderingThread())
432 Вызывает check(ProfileId >= 0)
434 Объявляет — UNeuralPostProcessModelInstance* Model = FNeuralPostProcessModelInstanceManager::Get()->GetModelInstance(ProfileId);
436 Если (!IsValid(Model))
438   Завершает вызов без значения
441 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, NeuralPostProcessing, "NeuralPostProcessing")
443 Объявляет — FIntPoint TextureSize = NeuralTexture->Desc.Extent;
444 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
445 Объявляет — float Scale = 1.0;
447 Объявляет — UE::NNE::FTensorShape InputShape = Model->GetResolvedInputTensorShape();
449 Объявляет — FIntPoint NeuralNetworkInputSize = { (int32)InputShape.GetData()[3], (int32)InputShape.GetData()[2] };
450 Объявляет — FIntPoint TileOverlap = ClampOverlap(Model->GetTileOverlap(), NeuralNetworkInputSize);
451 Объявляет — FIntPoint TileDimension = Model->GetTileDimension();
453 Объявляет — const FScreenPassTextureViewport NeuralPostProcessViewport(NeuralTexture, ViewRect);
454 Объявляет — const FScreenPassTextureViewportParameters InputViewportParameters = GetScreenPassTextureViewportParameters(NeuralPostProcessViewport);
456 Объявляет — const ENeuralModelTileType ModelTileType = Model->GetModelTileType();
457 Объявляет — const bool bRequireInputBufferScale = ModelTileType != ENeuralModelTileType::Auto;
458 Объявляет — const ETileOverlapResolveType TileOverlapResolveType = Model->GetTileOverlapResolveType();
460 Операция — struct FIntermediateTexture { FRDGTextureRef Texture; FIntPoint Extent; }
466 Объявляет — auto GetIntermediateTexture = [&](FIntPoint InNetworkSize, FIntPoint InOverLap, bool bRequireBufferScale, const TCHAR* Name)->FIntermediateTexture { FIntermediateTexture InputIntermediateTexture; if (bRequireBufferScale) { FIntPoint IntermediateTextureExtent = (InNetworkSize - InOverLap * 2) * TileDimension; FRDGTextureDesc IntermediateTextureDesc = NeuralTexture->Desc; IntermediateTextureDesc.Extent = IntermediateTextureExtent; // @TODO: conditionally create the intermediate buffer texture InputIntermediateTexture.Texture = GraphBuilder.CreateTexture(IntermediateTextureDesc, Name); InputIntermediateTexture.Extent = IntermediateTextureExtent; } else { InputIntermediateTexture.Texture = NeuralTexture; InputIntermediateTexture.Extent = InputViewportParameters.ViewportSize.IntPoint(); } return InputIntermediateTexture; };
490 Объявляет — FRDGBufferRef IndirectDispatchBuffer = GraphBuilder.CreateBuffer( FRDGBufferDesc::CreateIndirectDesc<FRHIDispatchIndirectParameters>(1), TEXT("NeuralPostProcessing.IndirectDispatchBuffer"));
493 Объявляет — FIntermediateTexture IntermediateTexture = GetIntermediateTexture(NeuralNetworkInputSize, TileOverlap, bRequireInputBufferScale, TEXT("NeuralPostProcessing.IntermediateBufferTexture"));
497 Если (bRequireInputBufferScale)
501   Операция — typedef FNeuralPostProcessingBuildIndirectDispatchArgsCS ARGSETUPSHADER;
502   Объявляет — ARGSETUPSHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<ARGSETUPSHADER::FParameters>();
503   Записывает в PassParameters->TargetDimension значение IntermediateTexture.Extent
504   Записывает в PassParameters->SourceType значение GraphBuilder.CreateSRV(InputSourceType, EPixelFormat::PF_R32_UINT)
505   Записывает в PassParameters->RWIndirectDispatchArgsBuffer значение GraphBuilder.CreateUAV(IndirectDispatchBuffer, EPixelFormat::PF_R32_UINT)
506   Объявляет — TShaderMapRef<ARGSETUPSHADER> ComputeShader(GlobalShaderMap);
507   Вызывает FComputeShaderUtils::AddPass(GraphBuilder, FRDGEventName(TEXT("NeuralPostProcessing::BuildIndirectArgs(Dispatch)")), ComputeShader, PassParameters, FIntVector(1, 1, 1))
510   Операция — typedef FDownScaleTextureCS SHADER;
511   Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
513   Записывает в PassParameters->Source значение GetNeuralPostProcessInput(NeuralTexture, InputViewportParameters)
514   Записывает в PassParameters->SourceTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
515   Записывает в PassParameters->TargetWidth значение IntermediateTexture.Extent.X
516   Записывает в PassParameters->TargetHeight значение IntermediateTexture.Extent.Y
517   Записывает в PassParameters->TargetTexture значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(IntermediateTexture.Texture))
518   Записывает в PassParameters->IndirectDispatchArgsBuffer значение IndirectDispatchBuffer
520   Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap);
521   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NeuralPostProcessing::DownScale (%dx%d -> %dx%d)", (int32)InputViewportParameters.ViewportSize.X, (int32)InputViewportParameters.ViewportSize.Y, IntermediateTexture.Extent.X, IntermediateTexture.Extent.Y), ERDGPassFlags::Compute, //| ERDGPassFlags::NeverCull ComputeShader, PassParameters, PassParameters->IndirectDispatchArgsBuffer, 0)
536 Объявляет — int32 NumOfChannel = (int32)InputShape.GetData()[1];
539 Операция — typedef FNeuralPostProcessingBuildIndirectDispatchArgsCS ARGSETUPSHADER;
540 Объявляет — ARGSETUPSHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<ARGSETUPSHADER::FParameters>();
541 Записывает в PassParameters->TargetDimension значение NeuralNetworkInputSize * TileDimension
542 Записывает в PassParameters->SourceType значение GraphBuilder.CreateSRV(InputSourceType, EPixelFormat::PF_R32_UINT)
543 Записывает в PassParameters->RWIndirectDispatchArgsBuffer значение GraphBuilder.CreateUAV(IndirectDispatchBuffer, EPixelFormat::PF_R32_UINT)
544 Объявляет — TShaderMapRef<ARGSETUPSHADER> ComputeShader(GlobalShaderMap);
545 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, FRDGEventName(TEXT("NeuralPostProcessing::BuildIndirectArgs(Dispatch)")), ComputeShader, PassParameters, FIntVector(1, 1, 1))
548 Операция — typedef FCopyBetweenTextureAndOverlappedTileBufferCS SHADER;
549 Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
551 Записывает в PassParameters->SourceWidth значение IntermediateTexture.Extent.X
552 Записывает в PassParameters->SourceHeight значение IntermediateTexture.Extent.Y
553 Записывает в PassParameters->RWSourceTexture значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(IntermediateTexture.Texture))
554 Записывает в PassParameters->SourceTextureSampler значение TStaticSamplerState<SF_Point, AM_Mirror, AM_Mirror, AM_Mirror>::GetRHI()
556 Записывает в PassParameters->TargetOverlappedTileWidth значение NeuralNetworkInputSize.X
557 Записывает в PassParameters->TargetOverlappedTileHeight значение NeuralNetworkInputSize.Y
558 Записывает в PassParameters->ViewTileDimension значение TileDimension
559 Записывает в PassParameters->TileOverlap значение FVector2f(TileOverlap.X,TileOverlap.Y)
560 Записывает в PassParameters->NumOfChannel значение NumOfChannel
561 Записывает в PassParameters->TargetBuffer значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(Model->GetTiledInputBuffer(), PF_R32_FLOAT))
562 Записывает в PassParameters->IndirectDispatchArgsBuffer значение IndirectDispatchBuffer
565 Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
566 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionCopyDirection>(SHADER::EDirection::ToOverlappedTiles)
567 Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionOverlapResolveType>(SHADER::EOverlapResolveType::Ignore)
568 Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap,ComputeShaderPermutationVector);
570 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NeuralPostProcessing::CopyToTiledBuffer (TileOverlap=%d,%d)",TileOverlap.X,TileOverlap.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, PassParameters->IndirectDispatchArgsBuffer, 0)
582 Объявляет — const bool bNeuralPostProcessApply = CVarNeuralPostProcessApply.GetValueOnRenderThread() > 0;
583 Если (bNeuralPostProcessApply)
585   Вызывает Model->Execute(GraphBuilder)
591 Объявляет — auto ShouldUpdateNeuralTexture = [&]()->bool { UE::NNE::FTensorShape OutputShape = Model->GetResolvedOutputTensorShape(); UE::NNE::FTensorShape InputShape = Model->GetResolvedInputTensorShape(); return OutputShape.GetData()[0] == InputShape.GetData()[0] && OutputShape.GetData()[1] == InputShape.GetData()[1] && Model->GetDispatchSize() >= 1; };
600 Если (ShouldUpdateNeuralTexture())
602   Объявляет — FRDGBufferRef OutputBuffer = bNeuralPostProcessApply ? Model->GetTiledOutputBuffer() : Model->GetTiledInputBuffer();
603   Объявляет — FRDGBufferUAVRef OutputBufferUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(OutputBuffer, PF_R32_FLOAT));
605   Объявляет — UE::NNE::FTensorShape OutputShape = bNeuralPostProcessApply ? Model->GetResolvedOutputTensorShape() : Model->GetResolvedInputTensorShape();
606   Объявляет — FIntPoint NeuralNetworkOutputSize = { (int32)OutputShape.GetData()[3], (int32)OutputShape.GetData()[2] };
608   Объявляет — FIntPoint ScaledTileOverlap = GetScaledTileOverlap(TileOverlap, NeuralNetworkInputSize, NeuralNetworkOutputSize);
611   Объявляет — const bool bRequireOutputBufferScale = ModelTileType != ENeuralModelTileType::Auto || (NeuralNetworkOutputSize.X != NeuralNetworkInputSize.X || NeuralNetworkOutputSize.Y != NeuralNetworkInputSize.Y);
614   Объявляет — FIntermediateTexture IntermediateTexture = GetIntermediateTexture(NeuralNetworkOutputSize, ScaledTileOverlap, bRequireOutputBufferScale, TEXT("NeuralPostProcessing.IntermediateOutputBufferTexture"));
619   Объявляет — int32 NumOfChannel = (int32)InputShape.GetData()[1];
621   Операция — typedef FCopyBetweenTextureAndOverlappedTileBufferCS SHADER;
622   Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
624   Записывает в PassParameters->SourceWidth значение IntermediateTexture.Extent.X
625   Записывает в PassParameters->SourceHeight значение IntermediateTexture.Extent.Y
626   Записывает в PassParameters->RWSourceTexture значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(IntermediateTexture.Texture))
627   Записывает в PassParameters->SourceTextureSampler значение TStaticSamplerState<SF_Point, AM_Mirror, AM_Mirror, AM_Mirror>::GetRHI()
629   Записывает в PassParameters->TargetOverlappedTileWidth значение NeuralNetworkOutputSize.X
630   Записывает в PassParameters->TargetOverlappedTileHeight значение NeuralNetworkOutputSize.Y
631   Записывает в PassParameters->ViewTileDimension значение TileDimension
632   Записывает в PassParameters->TileOverlap значение FVector2f(ScaledTileOverlap.X, ScaledTileOverlap.Y)
633   Записывает в PassParameters->NumOfChannel значение NumOfChannel
634   Записывает в PassParameters->bVisualizeOverlap значение CVarNeuralPostProcessTileOverlapVisualize.GetValueOnRenderThread() != 0
635   Записывает в PassParameters->OverlapVisualizeIntensity значение FMath::Max(0.0001, CVarNeuralPostProcessTileOverlapVisualizeIntensity.GetValueOnRenderThread())
636   Записывает в PassParameters->TargetBuffer значение OutputBufferUAV
639   Объявляет — SHADER::FPermutationDomain ComputeShaderPermutationVector;
640   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionCopyDirection>(SHADER::EDirection::FromOverlappedTiles)
641   Вызывает ComputeShaderPermutationVector.Set<SHADER::FDimensionOverlapResolveType>(GetOverlapResolveType(TileOverlap, TileOverlapResolveType))
642   Объявляет — TShaderMapRef<SHADER> ComputeShader(GlobalShaderMap, ComputeShaderPermutationVector);
644   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("NeuralPostProcessing::CopyFromTiledBuffer (TileOverlap=%d,%d)", TileOverlap.X,TileOverlap.Y), ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(NeuralNetworkOutputSize * TileDimension, NEURAL_POST_PROCESSING_THREAD_GROUP_SIZE))
654   Если (bRequireOutputBufferScale)
656     Объявляет — FIntPoint SourceExtent = IntermediateTexture.Extent;
659     Если (ModelTileType == ENeuralModelTileType::Auto)
661       Объявляет — int ModX = InputViewportParameters.ViewportSize.IntPoint().X % (NeuralNetworkInputSize.X - 2 * TileOverlap.X);
662       Объявляет — int ModY = InputViewportParameters.ViewportSize.IntPoint().Y % (NeuralNetworkInputSize.Y - 2 * TileOverlap.Y);
663       Объявляет — FIntPoint ScaledSize = ScaleValueFromSourceToTargetSize(FIntPoint(ModX, ModY), NeuralNetworkInputSize, NeuralNetworkOutputSize);
664       Записывает в SourceExtent значение (NeuralNetworkOutputSize - ScaledTileOverlap * 2 )* (TileDimension - 1) + ScaledSize
667     Объявляет — const bool bUpScale = SourceExtent[0] < ViewRect.Size()[0] && SourceExtent[1] < ViewRect.Size()[1];
669     Если (bUpScale)
671       Операция — typedef FUpscaleTexture SHADER;
672       Объявляет — SHADER::FParameters* ProcessOutputParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
673       Записывает в ProcessOutputParameters->Source_Texture значение IntermediateTexture.Texture
674       Записывает в ProcessOutputParameters->ViewportSize значение InputViewportParameters.ViewportSize.IntPoint()
675       Записывает в ProcessOutputParameters->SourceWidth значение SourceExtent.X
676       Записывает в ProcessOutputParameters->SourceHeight значение SourceExtent.Y
677       Записывает в ProcessOutputParameters->RenderTargets[0] значение FRenderTargetBinding(NeuralTexture, ERenderTargetLoadAction::ELoad)
679       Объявляет — TShaderMapRef<SHADER> WriteOutputShader(GlobalShaderMap);
681       Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("NeuralPostProcessing::Upscale (%dx%d -> %dx%d)", SourceExtent.X, SourceExtent.Y, (int32)InputViewportParameters.ViewportSize.X, (int32)InputViewportParameters.ViewportSize.Y), WriteOutputShader, ProcessOutputParameters, ViewRect)
693     Иначе
695       Объявляет — FScreenPassTextureViewport IntermediateTextureViewport(IntermediateTexture.Texture, FIntRect(0, 0, SourceExtent.X, SourceExtent.Y));
696       Объявляет — FScreenPassTextureViewportParameters IntermediateTextureViewportParameters = GetScreenPassTextureViewportParameters(IntermediateTextureViewport);
698       Операция — typedef FDownScaleTexture SHADER;
699       Объявляет — SHADER::FParameters* PassParameters = GraphBuilder.AllocParameters<SHADER::FParameters>();
701       Записывает в PassParameters->Source значение GetNeuralPostProcessInput(IntermediateTexture.Texture, IntermediateTextureViewportParameters)
702       Записывает в PassParameters->SourceTextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
703       Записывает в PassParameters->TargetWidth значение InputViewportParameters.ViewportSize.X
704       Записывает в PassParameters->TargetHeight значение InputViewportParameters.ViewportSize.Y
705       Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(NeuralTexture, ERenderTargetLoadAction::ELoad)
707       Объявляет — TShaderMapRef<SHADER> WriteOutputShader(GlobalShaderMap);
709       Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("NeuralPostProcessing::Downscale (%dx%d -> %dx%d)", SourceExtent.X, SourceExtent.Y, (int32)InputViewportParameters.ViewportSize.X, (int32)InputViewportParameters.ViewportSize.Y), WriteOutputShader, PassParameters, ViewRect)
725 Записывает в OutputNeuralBuffer значение bNeuralPostProcessApply ? Model->GetTiledOutputBuffer() : Model->GetTiledInputBuffer()
726 Объявляет — UE::NNE::FTensorShape OutputShape = bNeuralPostProcessApply ? Model->GetResolvedOutputTensorShape() : Model->GetResolvedInputTensorShape();
727 Записывает в BufferDimension значение FVector4f(OutputShape.GetData()[0], OutputShape.GetData()[1], OutputShape.GetData()[2], OutputShape.GetData()[3])
728 Обновляет BufferDimension.X операцией *= с Model->GetDispatchSize()
```

<a id="sym-302610"></a>

## ApplyNeuralNetworks_RenderingThread::__anon8be863450202

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 466 · function

```
FIntermediateTexture ApplyNeuralNetworks_RenderingThread::__anon8be863450202(FIntPoint InNetworkSize, FIntPoint InOverLap, bool bRequireBufferScale, const TCHAR* Name)
```

Лямбда AST · строки 466–485

```
466 Захват лямбды — [&]
467 Объявляет — FIntermediateTexture InputIntermediateTexture;
469 Если (bRequireBufferScale)
471   Объявляет — FIntPoint IntermediateTextureExtent = (InNetworkSize - InOverLap * 2) * TileDimension;
472   Объявляет — FRDGTextureDesc IntermediateTextureDesc = NeuralTexture->Desc;
473   Записывает в IntermediateTextureDesc.Extent значение IntermediateTextureExtent
476   Записывает в InputIntermediateTexture.Texture значение GraphBuilder.CreateTexture(IntermediateTextureDesc, Name)
477   Записывает в InputIntermediateTexture.Extent значение IntermediateTextureExtent
479 Иначе
481   Записывает в InputIntermediateTexture.Texture значение NeuralTexture
482   Записывает в InputIntermediateTexture.Extent значение InputViewportParameters.ViewportSize.IntPoint()
484 Возвращает InputIntermediateTexture
```

<a id="sym-302611"></a>

## ApplyNeuralNetworks_RenderingThread::__anon8be863450302

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 591 · function

```
bool ApplyNeuralNetworks_RenderingThread::__anon8be863450302()
```

Лямбда AST · строки 591–598

```
591 Захват лямбды — [&]
592 Объявляет — UE::NNE::FTensorShape OutputShape = Model->GetResolvedOutputTensorShape();
593 Объявляет — UE::NNE::FTensorShape InputShape = Model->GetResolvedInputTensorShape();
595 Возвращает OutputShape.GetData()[0] == InputShape.GetData()[0] && OutputShape.GetData()[1] == InputShape.GetData()[1] && Model->GetDispatchSize() >= 1
```

<a id="sym-302612"></a>

## FNeuralPostProcess::Apply

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 734 · function

```
void FNeuralPostProcess::Apply(FRDGBuilder & GraphBuilder,int32 NeuralProfileId,FRDGTexture * NeuralTexture,FIntRect ViewRect,FRDGBufferRef InputSourceType,FRDGBufferRef & OutputNeuralBuffer,FVector4f & BufferDimension)
```

Передаёт управление ApplyNeuralNetworks_RenderingThread с аргументами  GraphBuilder, NeuralProfileId, NeuralTexture, ViewRect, InputSourceType, OutputNeuralBuffer, BufferDimension. Сам вызов записан как отдельная инструкция.

AST · строки 734–746

```
738 Вызывает ApplyNeuralNetworks_RenderingThread( GraphBuilder, NeuralProfileId, NeuralTexture, ViewRect, InputSourceType, OutputNeuralBuffer, BufferDimension)
```

<a id="sym-302613"></a>

## FNeuralPostProcess::AllocateBuffer

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 748 · function

```
void FNeuralPostProcess::AllocateBuffer(FRDGBuilder & GraphBuilder,const FScreenPassTextureViewport & Viewport,int32 NeuralProfileId,FRDGBufferRef & InputNeuralBuffer,FVector4f & InputBufferDimension)
```

Передаёт управление AllocateInputBuffer_RenderingThread с аргументами  GraphBuilder, Viewport, NeuralProfileId, InputNeuralBuffer, InputBufferDimension. Сам вызов записан как отдельная инструкция.

AST · строки 748–757

```
751 Вызывает AllocateInputBuffer_RenderingThread( GraphBuilder, Viewport, NeuralProfileId, InputNeuralBuffer, InputBufferDimension)
```

<a id="sym-302614"></a>

## FNeuralPostProcessingModule::StartupModule

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 760 · function

```
void FNeuralPostProcessingModule::StartupModule()
```

AST · строки 760–781

```
762 Ветка препроцессора — #if WITH_EDITOR
763   Вызывает UE_LOGF(LogNeuralPostProcessing, Log, "NeuralPostProcessing starting up")
766 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("NeuralRendering"));
767 Если (Plugin.IsValid())
769   Объявляет — FString ModuleDir = Plugin->GetBaseDir() + TEXT("/Source/NeuralPostProcessing");
770   Вызывает AddShaderSourceDirectoryMapping(TEXT("/NeuralRendering"), FPaths::Combine(ModuleDir, TEXT("Shaders")))
772 Иначе
774   Ветка препроцессора — #if WITH_EDITOR
775     Вызывает UE_LOGF(LogNeuralPostProcessing, Error, "Shaders directory not added. Failed to find NeuralPostProcessing plugin")
779 Вызывает GNeuralProfileManager.Reset(new FNeuralProfileManager())
780 Вызывает GNeuralPostProcess.Reset(new FNeuralPostProcess())
```

<a id="sym-302615"></a>

## FNeuralPostProcessingModule::ShutdownModule

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessing.cpp, строка 783 · function

```
void FNeuralPostProcessingModule::ShutdownModule()
```

AST · строки 783–791

```
785 Ветка препроцессора — #if WITH_EDITOR
786   Вызывает UE_LOGF(LogNeuralPostProcessing, Log, "NeuralPostProcessing function shutting down")
789 Вызывает GNeuralProfileManager.Reset(nullptr)
790 Вызывает GNeuralPostProcess.Reset(nullptr)
```

<a id="sym-302616"></a>

## NeuralPostProcessng::GetNeuralPostProcessInput

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.cpp, строка 9 · function

```
FNueralPostProcessInput NeuralPostProcessng::GetNeuralPostProcessInput(FRDGTextureRef Texture,const FScreenPassTextureViewportParameters & ViewportParameters)
```

AST · строки 9–15

```
11 Объявляет — FNueralPostProcessInput Input;
12 Записывает в Input.Texture значение Texture
13 Записывает в Input.Viewport значение ViewportParameters
14 Возвращает Input
```

<a id="sym-302617"></a>

## NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::ModifyCompilationEnvironment

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.cpp, строка 17 · function

```
void NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 17–21

```
19 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
20 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NEURAL_POST_PROCESSING_THREAD_GROUP_SIZE)
```

<a id="sym-302618"></a>

## NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::ShouldCompilePermutation

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.cpp, строка 23 · function

```
bool NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-302619"></a>

## NeuralPostProcessng::FDownScaleTextureCS::ModifyCompilationEnvironment

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.cpp, строка 28 · function

```
void NeuralPostProcessng::FDownScaleTextureCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 28–32

```
30 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
31 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NEURAL_POST_PROCESSING_THREAD_GROUP_SIZE)
```

<a id="sym-302620"></a>

## NeuralPostProcessng::FDownScaleTexture::ModifyCompilationEnvironment

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.cpp, строка 34 · function

```
void NeuralPostProcessng::FDownScaleTexture::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами InParameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
```

<a id="sym-302621"></a>

## NeuralPostProcessng::FUpscaleTexture::ModifyCompilationEnvironment

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.cpp, строка 39 · function

```
void NeuralPostProcessng::FUpscaleTexture::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 39–43

```
41 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
42 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NEURAL_POST_PROCESSING_THREAD_GROUP_SIZE)
```

<a id="sym-302622"></a>

## NeuralPostProcessng::FCopyBetweenTextureAndOverlappedTileBufferCS::ModifyCompilationEnvironment

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.cpp, строка 45 · function

```
void NeuralPostProcessng::FCopyBetweenTextureAndOverlappedTileBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 45–50

```
47 Вызывает FGlobalShader::ModifyCompilationEnvironment(InParameters, OutEnvironment)
48 Вызывает OutEnvironment.SetDefine(TEXT("THREAD_GROUP_SIZE"), NEURAL_POST_PROCESSING_THREAD_GROUP_SIZE)
49 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
```

<a id="sym-302623"></a>

## NeuralPostProcessng::SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.h, строка 16 · prototype

```
FNueralPostProcessInput, NeuralPostProcessng::SHADER_PARAMETER_STRUCT_INCLUDE(FScreenPassTextureViewportParameters,Viewport)
```

[Одноимённые определения макроса](macros.md#macro-1789)

<a id="sym-302624"></a>

## NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.h, строка 25 · prototype

```
NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::DECLARE_GLOBAL_SHADER(FNeuralPostProcessingBuildIndirectDispatchArgsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-302625"></a>

## NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.h, строка 26 · prototype

```
NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::SHADER_USE_PARAMETER_STRUCT(FNeuralPostProcessingBuildIndirectDispatchArgsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-302626"></a>

## NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::SHADER_PARAMETER_RDG_BUFFER_UAV

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.h, строка 31 · prototype

```
FParameters, NeuralPostProcessng::FNeuralPostProcessingBuildIndirectDispatchArgsCS::SHADER_PARAMETER_RDG_BUFFER_UAV(RWBuffer<uint>,RWIndirectDispatchArgsBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1781)

<a id="sym-302627"></a>

## NeuralPostProcessng::FDownScaleTextureCS::SHADER_PARAMETER_STRUCT

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.h, строка 47 · prototype

```
FParameters, NeuralPostProcessng::FDownScaleTextureCS::SHADER_PARAMETER_STRUCT(FNueralPostProcessInput,Source)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-302628"></a>

## NeuralPostProcessng::FDownScaleTexture::SHADER_PARAMETER_STRUCT

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.h, строка 66 · prototype

```
FParameters, NeuralPostProcessng::FDownScaleTexture::SHADER_PARAMETER_STRUCT(FNueralPostProcessInput,Source)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-302629"></a>

## NeuralPostProcessng::FUpscaleTexture::SHADER_PARAMETER_RDG_TEXTURE

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.h, строка 82 · prototype

```
FParameters, NeuralPostProcessng::FUpscaleTexture::SHADER_PARAMETER_RDG_TEXTURE(Texture2D<float4>,Source_Texture)
```

[Одноимённые определения макроса](macros.md#macro-1782)

<a id="sym-302630"></a>

## NeuralPostProcessng::FCopyBetweenTextureAndOverlappedTileBufferCS::SHADER_PARAMETER

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Private/NeuralPostProcessingCS.h, строка 100 · prototype

```
FParameters, NeuralPostProcessng::FCopyBetweenTextureAndOverlappedTileBufferCS::SHADER_PARAMETER(int32,SourceWidth)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-302631"></a>

## FNeuralPostProcessingModule::StartupModule

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Public/NeuralPostProcessing.h, строка 13 · prototype

```
void FNeuralPostProcessingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302614)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-302632"></a>

## FNeuralPostProcessingModule::ShutdownModule

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Public/NeuralPostProcessing.h, строка 14 · prototype

```
void FNeuralPostProcessingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302615)

<a id="sym-302633"></a>

## ConvertGridPos2UV

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 24 · function

```
float2 ConvertGridPos2UV(uint2 GridPosition,float2 ExtentInverse)
```

AST · строки 24–28

```
26 Объявляет — float2 GripPositionF = float2(GridPosition);
27 Возвращает ExtentInverse * (GripPositionF + 0.5f)
```

<a id="sym-302634"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 38 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Source)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-302635"></a>

## BilinearInterpolate

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 68 · function

```
float3 BilinearInterpolate(float3 V00,float3 V10,float3 V01,float3 V11,float2 LerpFactors)
```

AST · строки 68–74

```
70 Объявляет — float Alpha = LerpFactors.x;
71 Объявляет — float Beta = LerpFactors.y;
73 Возвращает (1.0 - Beta) * ((1.0 - Alpha) * V00 + Alpha * V10) + Beta * ((1.0 - Alpha) * V01 + Alpha * V11)
```

<a id="sym-302636"></a>

## BilinearInterpolate

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 76 · function

```
float4 BilinearInterpolate(float4 V00,float4 V10,float4 V01,float4 V11,float2 LerpFactors)
```

AST · строки 76–82

```
78 Объявляет — float Alpha = LerpFactors.x;
79 Объявляет — float Beta = LerpFactors.y;
81 Возвращает (1.0 - Beta) * ((1.0 - Alpha) * V00 + Alpha * V10) + Beta * ((1.0 - Alpha) * V01 + Alpha * V11)
```

<a id="sym-302637"></a>

## IsInRect

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 165 · function

```
bool IsInRect(int2 Position,int2 MinPosition,int2 MaxPosition)
```

AST · строки 165–168

```
167 Возвращает all(Position >= MinPosition) && all(Position < MaxPosition)
```

<a id="sym-302638"></a>

## FTiledPosition::ToPosition

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 187 · function

```
TPVector2 FTiledPosition::ToPosition(int2 TileDimension,TPVector2 Overlaps)
```

AST · строки 187–191

```
189 Объявляет — const TPVector2 SourceTextureOffset = Index * TileDimension - Overlaps;
190 Возвращает SourceTextureOffset + Position
```

<a id="sym-302639"></a>

## FTiledPosition::TransformBy

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 194 · function

```
FTiledPosition FTiledPosition::TransformBy(int2 Offset,int2 TileDimension,TPVector2 Overlaps)
```

AST · строки 194–203

```
196 Объявляет — FTiledPosition Neighbor = (FTiledPosition)0;
197 Записывает в Neighbor.Index значение Index + Offset
198 Объявляет — TPVector2 AbsoluteNeighborPosition = Neighbor.ToPosition(TileDimension, Overlaps);
199 Объявляет — TPVector2 AbsolutePosition = ToPosition(TileDimension, Overlaps);
200 Записывает в Neighbor.Position значение AbsolutePosition - AbsoluteNeighborPosition
202 Возвращает Neighbor
```

<a id="sym-302640"></a>

## FTiledPosition::IsLeftEdge

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 205 · function

```
bool FTiledPosition::IsLeftEdge()
```

Результат определяет оператор == для левого операнда Index.x и правого операнда 0.

AST · строки 205–208

```
207 Возвращает Index.x == 0
```

<a id="sym-302641"></a>

## FTiledPosition::IsRightEdge

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 210 · function

```
bool FTiledPosition::IsRightEdge()
```

AST · строки 210–213

```
212 Возвращает Index.x == (ViewTileDimension.x - 1)
```

<a id="sym-302642"></a>

## FTiledPosition::IsTopEdge

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 215 · function

```
bool FTiledPosition::IsTopEdge()
```

Результат определяет оператор == для левого операнда Index.y и правого операнда 0.

AST · строки 215–218

```
217 Возвращает Index.y == 0
```

<a id="sym-302643"></a>

## FTiledPosition::IsBottomEdge

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 220 · function

```
bool FTiledPosition::IsBottomEdge()
```

AST · строки 220–223

```
222 Возвращает Index.y == (ViewTileDimension.y - 1)
```

<a id="sym-302644"></a>

## GetTiledPosition

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 226 · function

```
FTiledPosition GetTiledPosition(int2 Position,int2 TileDimension)
```

AST · строки 226–233

```
228 Объявляет — FTiledPosition TiledPosition = (FTiledPosition)0;
229 Записывает в TiledPosition.Index значение Position / TileDimension
230 Записывает в TiledPosition.Position значение Position % TileDimension
232 Возвращает TiledPosition
```

<a id="sym-302645"></a>

## SampleSourceTexture

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 235 · function

```
float4 SampleSourceTexture(TPVector2 SamplePosition,int2 TextureSize)
```

AST · строки 235–249

```
237 Ветка препроцессора — #if 0
238   Объявляет — const float2 ExtentInverse = 1.0f/float2(SourceWidth, SourceHeight);
239   Объявляет — float2 UV = ConvertGridPos2UV(SamplePosition, ExtentInverse);
240   Возвращает RWSourceTexture.SampleLevel(SourceTextureSampler, UV, 0)
242 Объявляет — TPVector2 TextureSizeMax = TextureSize -1;
243 Объявляет — TPVector2 MirrorPosition = abs(TextureSizeMax - abs(SamplePosition - TextureSizeMax));
248 Возвращает RWSourceTexture[(uint2)MirrorPosition]
```

<a id="sym-302646"></a>

## GetBufferLocation

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 258 · function

```
FBufferLocation GetBufferLocation(FTiledPosition TiledPosition,int2 TargetOverlappedTileDim)
```

AST · строки 258–281

```
260 Объявляет — FBufferLocation BufferLocation = (FBufferLocation)0;
261 Записывает в BufferLocation.Valid значение all(TiledPosition.Position >= 0) && all(TiledPosition.Position < TargetOverlappedTileDim)&& all(TiledPosition.Index >= 0) && all(TiledPosition.Index< ViewTileDimension)
266 Если (BufferLocation.Valid)
268   Объявляет — const int ChannelSize = TargetOverlappedTileDim.x * TargetOverlappedTileDim.y;
269   Объявляет — const int BatchSize = ChannelSize * NumOfChannel;
271   Объявляет — const int BatchIndex = TiledPosition.Index.x + TiledPosition.Index.y * ViewTileDimension.x;
272   Объявляет — const int BatchOffset = BatchIndex * BatchSize;
273   Объявляет — const int Offset = BatchOffset + (uint(TiledPosition.Position.x) + uint(TiledPosition.Position.y) * TargetOverlappedTileDim.x);
276   Записывает в BufferLocation.ChannelSize значение ChannelSize
277   Записывает в BufferLocation.Offset значение Offset
280 Возвращает BufferLocation
```

<a id="sym-302647"></a>

## SetTargetBufferValue

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 284 · function

```
void SetTargetBufferValue(FBufferLocation BufferLocation,float4 Value)
```

AST · строки 284–290

```
286 Цикл — for (int i = 0; i < NumOfChannel; ++i)
288   Записывает в TargetBuffer[BufferLocation.Offset + i * BufferLocation.ChannelSize] значение Value[i]
```

<a id="sym-302648"></a>

## GetTargetBufferValue

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 293 · function

```
float4 GetTargetBufferValue(FBufferLocation BufferLocation,float4 DefaultValue)
```

AST · строки 293–306

```
295 Объявляет — float4 Value = DefaultValue;
297 Если (BufferLocation.Valid)
299   Цикл — for (int i = 0; i < NumOfChannel; ++i)
301     Записывает в Value[i] значение TargetBuffer[BufferLocation.Offset + i * BufferLocation.ChannelSize]
305 Возвращает Value
```

<a id="sym-302649"></a>

## GetValueFromTransformedTile

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 308 · function

```
float4 GetValueFromTransformedTile(FTiledPosition TiledPosition,int2 Offset,int2 TileDimension,TPVector2 InOverlap,float4 DefaultValue)
```

AST · строки 308–314

```
311 Объявляет — FTiledPosition TransformedPosition = TiledPosition.TransformBy(Offset, TileDimension, InOverlap);
312 Объявляет — FBufferLocation TransformedBufferLocation = GetBufferLocation(TransformedPosition, TileDimension + 2 * InOverlap);
313 Возвращает GetTargetBufferValue(TransformedBufferLocation, DefaultValue)
```

<a id="sym-302650"></a>

## EmbedDebugValue

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 316 · function

```
float4 EmbedDebugValue(float4 Value,float4 DebugValue,bool ForceDebug)
```

AST · строки 316–320

```
319 Возвращает (bVisualizeOverlap||ForceDebug) ? (OverlapVisualizeIntensity*DebugValue) : Value
```

<a id="sym-302651"></a>

## SetTargetBufferValue

Plugins/Experimental/NeuralRendering/Source/NeuralPostProcessing/Shaders/NeuralPostProcessing.usf, строка 348 · prototype

```
SetTargetBufferValue(BufferLocation,Value)
```

Вхождение вызова · строки 348–348

```
348 В теле другой функции вызывается SetTargetBufferValue(BufferLocation, Value). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-302652"></a>

## FOpenImageDenoiseModule::StartupModule

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 29 · prototype

```
void FOpenImageDenoiseModule::StartupModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302667)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-302653"></a>

## FOpenImageDenoiseModule::ShutdownModule

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 30 · prototype

```
void FOpenImageDenoiseModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302668)

<a id="sym-302654"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOpenImageDenoise,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-302655"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY(LogOpenImageDenoise)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-302656"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FOpenImageDenoiseModule,OpenImageDenoise)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-302657"></a>

## FDenoiseSettings::operator ==

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 74 · prototype

```
bool FDenoiseSettings::operator ==(const FDenoiseSettings & Other) const
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-302658"></a>

## FDenoiseSettings::operator !=

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 75 · prototype

```
bool FDenoiseSettings::operator !=(const FDenoiseSettings & Other) const
```

Явное объявление · строки 75–75

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-302659"></a>

## GetCurrentSettings

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 78 · function

```
FDenoiseSettings GetCurrentSettings()
```

AST · строки 78–86

```
80 Объявляет — FDenoiseSettings Settings = {};
81 Записывает в Settings.DenoiseAlpha значение CVarOIDNDenoiseAlpha.GetValueOnRenderThread()
82 Записывает в Settings.UseAux значение CVarOIDNUseAux.GetValueOnRenderThread()
83 Записывает в Settings.DenoiseAux значение CVarOIDNDenoiseAux.GetValueOnRenderThread()
85 Возвращает Settings
```

<a id="sym-302660"></a>

## OIDNState::UpdateFilter

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 105 · function

```
void OIDNState::UpdateFilter(FIntPoint Size,FDenoiseSettings Settings)
```

AST · строки 105–184

```
107 Объявляет — int NewSize = Size.X * Size.Y;
108 Если (RawPixels.Num() != NewSize)
110   Вызывает RawPixels.SetNumUninitialized(NewSize)
111   Вызывает RawAlbedo.SetNumUninitialized(NewSize)
112   Вызывает RawNormal.SetNumUninitialized(NewSize)
114   Записывает в AlbedoFilter значение oidn::FilterRef()
115   Записывает в NormalFilter значение oidn::FilterRef()
116   Записывает в PixelsFilter значение oidn::FilterRef()
117   Записывает в AlphaFilter значение oidn::FilterRef()
119 Если (!OIDNDevice)
121   Записывает в OIDNDevice значение oidn::newDevice()
122   Вызывает OIDNDevice.commit()
124 Если (!PixelsFilter || CurrentSettings != Settings || CurrentSize != Size)
126   Ветка препроцессора — #if WITH_EDITOR
127     Вызывает UE_LOGF(LogOpenImageDenoise, Log, "Updating filter configuration for (%d x %d) with denoise_alpha=%s, denoise_aux=%s, use_aux=%s)", Size.X, Size.Y, Settings.DenoiseAlpha ? "on" : "off", Settings.DenoiseAux ? "on" : "off", Settings.UseAux ? "on" : "off")
132   Записывает в CurrentSettings значение Settings
133   Записывает в CurrentSize значение Size
134   Если (CurrentSettings.DenoiseAux)
136     Записывает в AlbedoFilter значение OIDNDevice.newFilter("RT")
137     Вызывает AlbedoFilter.setImage("albedo", RawAlbedo.GetData(), oidn::Format::Half3, Size.X, Size.Y, 0, sizeof(FColor16), sizeof(FColor16) * Size.X)
138     Вызывает AlbedoFilter.setImage("output", RawAlbedo.GetData(), oidn::Format::Half3, Size.X, Size.Y, 0, sizeof(FColor16), sizeof(FColor16) * Size.X)
139     Вызывает AlbedoFilter.set("quality", oidn::Quality::High)
140     Вызывает AlbedoFilter.commit()
141     Записывает в NormalFilter значение OIDNDevice.newFilter("RT")
142     Вызывает NormalFilter.setImage("normal", RawNormal.GetData(), oidn::Format::Half3, Size.X, Size.Y, 0, sizeof(FColor16), sizeof(FColor16) * Size.X)
143     Вызывает NormalFilter.setImage("output", RawNormal.GetData(), oidn::Format::Half3, Size.X, Size.Y, 0, sizeof(FColor16), sizeof(FColor16) * Size.X)
144     Вызывает NormalFilter.set("quality", oidn::Quality::High)
145     Вызывает NormalFilter.commit()
147   Иначе
149     Записывает в AlbedoFilter значение oidn::FilterRef()
150     Записывает в NormalFilter значение oidn::FilterRef()
152   Записывает в PixelsFilter значение OIDNDevice.newFilter("RT")
153   Вызывает PixelsFilter.setImage("color" , RawPixels.GetData(), oidn::Format::Float3, Size.X, Size.Y, 0, sizeof(FColor32), sizeof(FColor32) * Size.X)
154   Вызывает PixelsFilter.setImage("output", RawPixels.GetData(), oidn::Format::Float3, Size.X, Size.Y, 0, sizeof(FColor32), sizeof(FColor32) * Size.X)
156   Если (CurrentSettings.UseAux)
159     Вызывает PixelsFilter.setImage("albedo", RawAlbedo.GetData(), oidn::Format::Half3, Size.X, Size.Y, 0, sizeof(FColor16), sizeof(FColor16) * Size.X)
160     Вызывает PixelsFilter.setImage("normal", RawNormal.GetData(), oidn::Format::Half3, Size.X, Size.Y, 0, sizeof(FColor16), sizeof(FColor16) * Size.X)
162   Если (CurrentSettings.DenoiseAux && CurrentSettings.UseAux)
165     Вызывает PixelsFilter.set("cleanAux", true)
166     Вызывает PixelsFilter.set("quality", oidn::Quality::High)
168   Вызывает PixelsFilter.set("hdr", true)
169   Вызывает PixelsFilter.commit()
171   Если (CurrentSettings.DenoiseAlpha)
173     Записывает в AlphaFilter значение OIDNDevice.newFilter("RT")
174     Вызывает AlphaFilter.setImage("color" , RawPixels.GetData(), oidn::Format::Float, Size.X, Size.Y, sizeof(float) * 3, sizeof(FColor32), sizeof(FColor32) * Size.X)
175     Вызывает AlphaFilter.setImage("output", RawPixels.GetData(), oidn::Format::Float, Size.X, Size.Y, sizeof(float) * 3, sizeof(FColor32), sizeof(FColor32) * Size.X)
176     Вызывает AlphaFilter.set("hdr", true)
177     Вызывает AlphaFilter.commit()
179   Иначе
181     Записывает в AlphaFilter значение oidn::FilterRef()
```

<a id="sym-302661"></a>

## CopyTextureFromGPUToCPU

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 188 · function

```
void CopyTextureFromGPUToCPU(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FIntPoint Size,TArray<PixelType> & DstArray)
```

AST · строки 188–204

```
190 Объявляет — FRHIGPUTextureReadback Readback(TEXT("DenoiserReadback"));
191 Вызывает Readback.EnqueueCopy(RHICmdList, SrcTexture, FIntVector::ZeroValue, 0, FIntVector(Size.X, Size.Y, 1))
192 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
194 Объявляет — int32_t SrcStride = 0;
195 Объявляет — const PixelType* SrcBuffer = static_cast<PixelType*>(Readback.Lock(SrcStride, nullptr));
197 Объявляет — PixelType* DstBuffer = DstArray.GetData();
198 Цикл — for (int Y = 0; Y < Size.Y; Y++, DstBuffer += Size.X, SrcBuffer += SrcStride)
200   Вызывает FPlatformMemory::Memcpy(DstBuffer, SrcBuffer, Size.X * sizeof(PixelType))
203 Вызывает Readback.Unlock()
```

<a id="sym-302662"></a>

## CopyTextureFromCPUToGPU

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 207 · function

```
void CopyTextureFromCPUToGPU(FRHICommandListImmediate & RHICmdList,const TArray<PixelType> & SrcArray,FIntPoint Size,FRHITexture * DstTexture)
```

AST · строки 207–218

```
209 Объявляет — uint32_t DestStride;
210 Объявляет — PixelType* DstBuffer = static_cast<PixelType*>(RHICmdList.LockTexture2D(DstTexture, 0, RLM_WriteOnly, DestStride, false));
211 Обновляет DestStride операцией /= с sizeof(PixelType)
212 Объявляет — const PixelType* SrcBuffer = SrcArray.GetData();
213 Цикл — for (int Y = 0; Y < Size.Y; Y++, SrcBuffer += Size.X, DstBuffer += DestStride)
215   Вызывает FPlatformMemory::Memcpy(DstBuffer, SrcBuffer, Size.X * sizeof(PixelType))
217 Вызывает RHICmdList.UnlockTexture2D(DstTexture, 0, false)
```

<a id="sym-302663"></a>

## Denoise

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 220 · function

```
void Denoise(OIDNState & DenoiserState,FRHICommandListImmediate & RHICmdList,FRHITexture * ColorTex,FRHITexture * AlbedoTex,FRHITexture * NormalTex,FRHITexture * OutputTex,FRHIGPUMask GPUMask)
```

AST · строки 220–272

```
222 Объявляет — FDenoiseSettings Settings = GetCurrentSettings();
224 Ветка препроцессора — #if WITH_EDITOR
226   Объявляет — uint64 FilterExecuteTime = 0;
227   Обновляет FilterExecuteTime операцией -= с FPlatformTime::Cycles64()
230 Объявляет — FIntPoint Size = ColorTex->GetSizeXY();
231 Объявляет — FIntRect Rect = FIntRect(0, 0, Size.X, Size.Y);
233 Вызывает DenoiserState.UpdateFilter(Size, Settings)
234 Вызывает CopyTextureFromGPUToCPU(RHICmdList, ColorTex, Size, DenoiserState.RawPixels)
235 Если (Settings.UseAux || Settings.DenoiseAux)
237   Вызывает CopyTextureFromGPUToCPU(RHICmdList, AlbedoTex, Size, DenoiserState.RawAlbedo)
238   Вызывает CopyTextureFromGPUToCPU(RHICmdList, NormalTex, Size, DenoiserState.RawNormal)
240 Вызывает check(DenoiserState.RawPixels.Num() == Size.X * Size.Y)
242 Если (Settings.DenoiseAux)
244   Вызывает check(DenoiserState.AlbedoFilter)
245   Вызывает check(DenoiserState.NormalFilter)
246   Вызывает DenoiserState.AlbedoFilter.execute()
247   Вызывает DenoiserState.NormalFilter.execute()
250 Вызывает check(DenoiserState.PixelsFilter)
251 Вызывает DenoiserState.PixelsFilter.execute()
252 Если (Settings.DenoiseAlpha)
254   Вызывает check(DenoiserState.AlphaFilter)
255   Вызывает DenoiserState.AlphaFilter.execute()
258 Вызывает CopyTextureFromCPUToGPU(RHICmdList, DenoiserState.RawPixels, Size, OutputTex)
260 Ветка препроцессора — #if WITH_EDITOR
261   Объявляет — const char* errorMessage;
262   Если (DenoiserState.OIDNDevice.getError(errorMessage) != oidn::Error::None)
264     Вызывает UE_LOGF(LogOpenImageDenoise, Warning, "Denoiser failed: %s", errorMessage)
265     Завершает вызов без значения
268   Обновляет FilterExecuteTime операцией += с FPlatformTime::Cycles64()
269   Объявляет — const double FilterExecuteTimeMS = 1000.0 * FPlatformTime::ToSeconds64(FilterExecuteTime);
270   Вызывает UE_LOGF(LogOpenImageDenoise, Log, "Denoised %d x %d pixels in %.2f ms", Size.X, Size.Y, FilterExecuteTimeMS)
```

<a id="sym-302664"></a>

## FOIDNDenoiser::~FOIDNDenoiser

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 281 · function

```
FOIDNDenoiser::~FOIDNDenoiser()
```

AST · строки 281–281

```
281 Пустое тело функции.
```

<a id="sym-302665"></a>

## FOIDNDenoiser::AddPasses

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 283 · function

```
void FOIDNDenoiser::AddPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs) const
```

AST · строки 283–303

```
285 Объявляет — FDenoiseTextureParameters* DenoiseParameters = GraphBuilder.AllocParameters<FDenoiseTextureParameters>();
286 Записывает в DenoiseParameters->InputTexture значение Inputs.ColorTex
287 Записывает в DenoiseParameters->InputAlbedo значение Inputs.AlbedoTex
288 Записывает в DenoiseParameters->InputNormal значение Inputs.NormalTex
289 Записывает в DenoiseParameters->OutputTexture значение Inputs.OutputTex
292 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("OIDN Denoiser Plugin"), DenoiseParameters, ERDGPassFlags::Readback, [DenoiseParameters, GPUMask = View.GPUMask, this](FRHICommandListImmediate& RHICmdList) { Denoise(DenoiserState, RHICmdList, DenoiseParameters->InputTexture->GetRHI()->GetTexture2D(), DenoiseParameters->InputAlbedo->GetRHI()->GetTexture2D(), DenoiseParameters->InputNormal->GetRHI()->GetTexture2D(), DenoiseParameters->OutputTexture->GetRHI()->GetTexture2D(), GPUMask); })
```

<a id="sym-302666"></a>

## FOIDNDenoiser::AddPasses::__anone70056930102

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 294 · function

```
FOIDNDenoiser::AddPasses::__anone70056930102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 294–302

```
293 Захват лямбды — [DenoiseParameters, GPUMask = View.GPUMask, this]
295 Вызывает Denoise(DenoiserState, RHICmdList, DenoiseParameters->InputTexture->GetRHI()->GetTexture2D(), DenoiseParameters->InputAlbedo->GetRHI()->GetTexture2D(), DenoiseParameters->InputNormal->GetRHI()->GetTexture2D(), DenoiseParameters->OutputTexture->GetRHI()->GetTexture2D(), GPUMask)
```

<a id="sym-302667"></a>

## FOpenImageDenoiseModule::StartupModule

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 306 · function

```
void FOpenImageDenoiseModule::StartupModule()
```

AST · строки 306–313

```
308 Ветка препроцессора — #if WITH_EDITOR
309   Вызывает UE_LOGF(LogOpenImageDenoise, Log, "OIDN starting up (built with OIDN %s", OIDN_VERSION_STRING)
312 Вызывает RegisterSpatialDenoiser(MakeUnique<FOIDNDenoiser>(),TEXT("OIDN"))
```

<a id="sym-302668"></a>

## FOpenImageDenoiseModule::ShutdownModule

Plugins/Experimental/OpenImageDenoise/Source/OpenImageDenoise/Private/Plugin.cpp, строка 315 · function

```
void FOpenImageDenoiseModule::ShutdownModule()
```

AST · строки 315–323

```
317 Ветка препроцессора — #if WITH_EDITOR
318   Вызывает UE_LOGF(LogOpenImageDenoise, Log, "OIDN shutting down")
322 Вызывает UnregisterDenoiser(TEXT("OIDN"))
```

<a id="sym-302669"></a>

## UE::OptiXDenoiser::ContextLogCallback

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 22 · function

```
void UE::OptiXDenoiser::ContextLogCallback(uint32_t Level,const char * Tag,const char * Message,void *)
```

AST · строки 22–29

```
24 Если (Level < LOG_CALLBACK_LEVEL)
26   Вызывает UE_LOGF(LogOptiXDenoise, Log, "[%d][%ls]: %ls", Level, *FString(ANSI_TO_TCHAR(Tag)), *FString(ANSI_TO_TCHAR(Message)))
```

<a id="sym-302670"></a>

## UE::OptiXDenoiser::FOptiXImage2D::~FOptiXImage2D

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 31 · function

```
UE::OptiXDenoiser::FOptiXImage2D::~FOptiXImage2D()
```

AST · строки 31–35

```
33 Вызывает ReleaseCUDABuffer()
34 Вызывает DestroyCUDAIntermediateMemory()
```

<a id="sym-302671"></a>

## UE::OptiXDenoiser::FOptiXImage2D::ReleaseCUDABuffer

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 37 · function

```
void UE::OptiXDenoiser::FOptiXImage2D::ReleaseCUDABuffer()
```

AST · строки 37–54

```
39 Ветка препроцессора — #if PLATFORM_WINDOWS
40   Если (CudaBuffer.Handle)
42     Вызывает CloseHandle(CudaBuffer.Handle)
43     Записывает в CudaBuffer.Handle значение nullptr
46 Если (CudaBuffer.SurfaceObject && CudaBuffer.DestroyFunc)
48   Вызывает CudaBuffer.DestroyFunc(CudaBuffer.SurfaceObject)
49   Записывает в CudaBuffer.SurfaceObject значение 0
52 Записывает в CudaBuffer.DestroyFunc значение nullptr
53 Записывает в CudaBuffer.CopyCallback значение nullptr
```

<a id="sym-302672"></a>

## UE::OptiXDenoiser::FOptiXImage2D::DestroyCUDAIntermediateMemory

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 55 · function

```
void UE::OptiXDenoiser::FOptiXImage2D::DestroyCUDAIntermediateMemory()
```

AST · строки 55–66

```
57 Если (CudaBuffer.CudaPtr)
59   Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext())
60   Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemFree((CUdeviceptr)CudaBuffer.CudaPtr))
61   Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
63   Записывает в CudaBuffer.CudaPtr значение nullptr
64   Записывает в CudaBuffer.CudaMemorySize значение 0
```

<a id="sym-302673"></a>

## UE::OptiXDenoiser::FOptiXImage2D::GetRawImage

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 68 · function

```
FOptiXImageData & UE::OptiXDenoiser::FOptiXImage2D::GetRawImage()
```

Границы Ctags · строки 68–83

```
70 Вызывает check(Format == EOptiXImageFormat::CUDA_A32B32G32R32_F || Format == EOptiXImageFormat::CUDA_FloatRGBA)
72 Объявляет — uint32_t PixelSize = Format == EOptiXImageFormat::CUDA_A32B32G32R32_F ? (4 * static_cast<uint32_t>(sizeof(float))) : (4 * static_cast<uint32_t>(sizeof(uint16_t)));
73 Объявляет — uint32_t RowStrideInBytes = PixelSize * Width;
75 Записывает в Image.Data значение (CUdeviceptr)CudaBuffer.CudaPtr
76 Записывает в Image.Width значение Width
77 Записывает в Image.Height значение Height
78 Записывает в Image.RowStrideInBytes значение RowStrideInBytes
79 Записывает в Image.PixelStrideInBytes значение PixelSize
80 Записывает в Image.Format значение Format
82 Возвращает Image
```

<a id="sym-302674"></a>

## UE::OptiXDenoiser::FOptiXImage2D::SetTexture

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 85 · function

```
void UE::OptiXDenoiser::FOptiXImage2D::SetTexture(TSurfaceObject InTexture,EUnderlyingRHI UnderlyingRHI,void * SharedHandle,FReleaseCUDATextureCallback InOnReleaseCUDATextureCallback,FCUDASurfaceTextureCopyCallback InCopyCallback)
```

AST · строки 85–123

```
88 Если (Format == EOptiXImageFormat::CUDA_A32B32G32R32_F || Format == EOptiXImageFormat::CUDA_FloatRGBA)
90   Вызывает check(CudaBuffer.Handle == nullptr)
91   Вызывает check(CudaBuffer.SurfaceObject == 0)
93   Записывает в CudaBuffer.UnderlyingRHI значение UnderlyingRHI
94   Записывает в CudaBuffer.Handle значение SharedHandle
95   Записывает в CudaBuffer.SurfaceObject значение InTexture
96   Записывает в CudaBuffer.DestroyFunc значение InOnReleaseCUDATextureCallback
97   Записывает в CudaBuffer.CopyCallback значение InCopyCallback
100   Если (CudaBuffer.SurfaceObject)
102     Объявляет — const size_t NewDeviceMemorySize = (Format == EOptiXImageFormat::CUDA_A32B32G32R32_F ? sizeof(float) : sizeof(uint16_t)) * 4 * Width * Height;
104     Если (CudaBuffer.CudaPtr && CudaBuffer.CudaMemorySize != NewDeviceMemorySize)
106       Вызывает DestroyCUDAIntermediateMemory()
109     Если (!CudaBuffer.CudaPtr)
111       Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext())
112       Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemAlloc(reinterpret_cast<CUdeviceptr*>(&CudaBuffer.CudaPtr), NewDeviceMemorySize))
113       Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
115       Записывает в CudaBuffer.CudaMemorySize значение NewDeviceMemorySize
118   Иначе
120     Вызывает UE_LOGF(LogOptiXDenoise, Warning, "SetTexture | Cuda surface object is null")
```

<a id="sym-302675"></a>

## UE::OptiXDenoiser::FOptiXImage2D::Flush

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 125 · function

```
void UE::OptiXDenoiser::FOptiXImage2D::Flush(ECUDASurfaceCopyType CopyType,CUstream CudaStream)
```

AST · строки 125–135

```
127 Вызывает check(CudaBuffer.CopyCallback)
128 Если (CudaBuffer.CopyCallback)
130   Вызывает check(CudaBuffer.SurfaceObject)
131   Вызывает check(CudaBuffer.CudaPtr)
133   Вызывает CudaBuffer.CopyCallback(CudaBuffer.SurfaceObject, *this, CudaStream, CopyType)
```

<a id="sym-302676"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::FOptiXImageFactory

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 137 · function

```
UE::OptiXDenoiser::FOptiXImageFactory::FOptiXImageFactory()
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-302677"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::~FOptiXImageFactory

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 141 · function

```
UE::OptiXDenoiser::FOptiXImageFactory::~FOptiXImageFactory()
```

Передаёт управление FlushImages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает FlushImages()
```

<a id="sym-302678"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::FlushImages

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 146 · function

```
void UE::OptiXDenoiser::FOptiXImageFactory::FlushImages()
```

Передаёт управление TextureToOptiXImage2DMapping.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает TextureToOptiXImage2DMapping.Empty()
```

<a id="sym-302679"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::RemoveStaleTextures

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 151 · function

```
void UE::OptiXDenoiser::FOptiXImageFactory::RemoveStaleTextures()
```

AST · строки 151–163

```
153 Объявляет — TMap<FTextureRHIRef, TSharedPtr<FOptiXImage2D>>::TIterator Iter = TextureToOptiXImage2DMapping.CreateIterator();
154 Цикл — for (; Iter; ++Iter)
156   Объявляет — FTextureRHIRef& Tex = Iter.Key();
158   Если (Tex.GetRefCount() == 1)
160     Вызывает Iter.RemoveCurrent()
```

<a id="sym-302680"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::GetOrCreateImage

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 165 · function

```
TSharedPtr<FOptiXImage2D> UE::OptiXDenoiser::FOptiXImageFactory::GetOrCreateImage(const FTextureRHIRef InTexture)
```

AST · строки 165–208

```
167 Вызывает check(InTexture.IsValid())
169 Вызывает RemoveStaleTextures()
171 Объявляет — TSharedPtr<FOptiXImage2D> OutImage;
173 Если (TextureToOptiXImage2DMapping.Contains(InTexture))
175   Записывает в OutImage значение *(TextureToOptiXImage2DMapping.Find(InTexture))
176   Вызывает OutImage->SetWidth(InTexture->GetDesc().Extent.X)
177   Вызывает OutImage->SetHeight(InTexture->GetDesc().Extent.Y)
179 Иначе
181   Объявляет — TSharedPtr<FOptiXImage2D> NewImage = MakeShareable(new FOptiXImage2D());
183   Объявляет — EPixelFormat Format = InTexture->GetFormat();
184   Вызывает NewImage->SetWidth(InTexture->GetDesc().Extent.X)
185   Вызывает NewImage->SetHeight(InTexture->GetDesc().Extent.Y)
188   Выбор ветви — switch (Format)
190     Ветка EPixelFormat::PF_A32B32G32R32F
191       Вызывает NewImage->SetFormat(EOptiXImageFormat::CUDA_A32B32G32R32_F)
192       Выходит из ближайшего цикла или switch — break;
193     Ветка EPixelFormat::PF_FloatRGBA
194       Вызывает NewImage->SetFormat(EOptiXImageFormat::CUDA_FloatRGBA)
195       Выходит из ближайшего цикла или switch — break;
196     Ветка default
197       Вызывает check(false)
198       Выходит из ближайшего цикла или switch — break;
201   Записывает в OutImage значение MoveTemp(NewImage)
203   Вызывает SetTexture(OutImage, InTexture)
204   Вызывает TextureToOptiXImage2DMapping.Add(InTexture, OutImage)
207 Возвращает OutImage
```

<a id="sym-302681"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::GetOptiXImage2DAndSetTexture

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 210 · function

```
TSharedPtr<FOptiXImage2D> UE::OptiXDenoiser::FOptiXImageFactory::GetOptiXImage2DAndSetTexture(FTextureRHIRef InTexture)
```

AST · строки 210–214

```
212 Объявляет — TSharedPtr<FOptiXImage2D> Image = GetOrCreateImage(InTexture);
213 Возвращает Image
```

<a id="sym-302682"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::SetTexture

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 216 · function

```
void UE::OptiXDenoiser::FOptiXImageFactory::SetTexture(TSharedPtr<FOptiXImage2D> FOptiXImageData,const FTextureRHIRef & Texture)
```

AST с фрагментами · строки 216–245

```
218 Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
220 Если (RHIType == ERHIInterfaceType::Vulkan)
222   Вызывает SetTextureCUDAVulkan(FOptiXImageData, Texture)
224 Ветка препроцессора — #if PLATFORM_WINDOWS
225   Объявляет — else if (RHIType == ERHIInterfaceType::D3D11)
227   Вызывает UE_LOGF(LogOptiXDenoise, Error, "OptiX Denoiser does not support D3D11. Please use other RHI.")
229   Объявляет — else if (RHIType == ERHIInterfaceType::D3D12)
231   Если (IsRHIDeviceNVIDIA())
233     Вызывает this->SetTextureCUDAD3D12(FOptiXImageData, Texture)
235   Иначе
237     Вызывает UE_LOGF(LogOptiXDenoise, Error, "OptiX Denoiser is only supported on NVIDIA device. Current RHI - %ls", GDynamicRHI->GetName())
241 Операция — else { UE_LOGF(LogOptiXDenoise, Error, "OptiX Denoiser is only supported on NVIDIA device. Current RHI - %ls", GDynamicRHI->GetName()); }
```

<a id="sym-302683"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAVulkan

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 247 · function

```
void UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAVulkan(TSharedPtr<FOptiXImage2D> FOptiXImageData,const FTextureRHIRef & Texture)
```

Передаёт управление UE_LOGF с аргументами LogOptiXDenoise, Error, "OptiX Denoiser is not supported on Vulkan Yet.". Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает UE_LOGF(LogOptiXDenoise, Error, "OptiX Denoiser is not supported on Vulkan Yet.")
```

<a id="sym-302684"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAD3D12

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 253 · function

```
void UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAD3D12(TSharedPtr<FOptiXImage2D> FOptiXImageData,const FTextureRHIRef & Texture)
```

AST · строки 253–410

```
255 Объявляет — ID3D12Resource* NativeD3D12Resource = GetID3D12DynamicRHI()->RHIGetResource(Texture);
256 Объявляет — const int64 TextureMemorySize = GetID3D12DynamicRHI()->RHIGetResourceMemorySize(Texture);
260 Вызывает check(!GetID3D12DynamicRHI()->RHIIsResourcePlaced(Texture))
262 Объявляет — TRefCountPtr<ID3D12Device> OwnerDevice;
263 Объявляет — HRESULT QueryResult;
264 Если ((QueryResult = NativeD3D12Resource->GetDevice(IID_PPV_ARGS(OwnerDevice.GetInitReference()))) != S_OK)
266   Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to get DX texture handle for importing memory to CUDA: %d (Get Device)", QueryResult)
272 Объявляет — HANDLE D3D12TextureHandle;
273 Если ((QueryResult = OwnerDevice->CreateSharedHandle(NativeD3D12Resource, NULL, GENERIC_ALL, NULL, &D3D12TextureHandle)) != S_OK)
275   Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to get DX texture handle for importing memory to CUDA: %d", QueryResult)
278 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext())
280 Объявляет — CUexternalMemory MappedExternalMemory = nullptr;
284 Объявляет — CUDA_EXTERNAL_MEMORY_HANDLE_DESC CudaExtMemHandleDesc = {};
285 Записывает в CudaExtMemHandleDesc.type значение CU_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE
286 Записывает в CudaExtMemHandleDesc.handle.win32.name значение NULL
287 Записывает в CudaExtMemHandleDesc.handle.win32.handle значение D3D12TextureHandle
288 Записывает в CudaExtMemHandleDesc.size значение TextureMemorySize
290 Обновляет CudaExtMemHandleDesc.flags операцией |= с CUDA_EXTERNAL_MEMORY_DEDICATED
293 Объявляет — CUresult Result = FCUDAModule::CUDA().cuImportExternalMemory(&MappedExternalMemory, &CudaExtMemHandleDesc);
294 Если (Result != CUDA_SUCCESS)
296   Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to import external memory error: %d", Result)
300 Объявляет — CUmipmappedArray MappedMipArray = nullptr;
301 Объявляет — CUarray MappedArray = nullptr;
304 Объявляет — CUDA_EXTERNAL_MEMORY_MIPMAPPED_ARRAY_DESC MipmapDesc = {};
305 Записывает в MipmapDesc.numLevels значение 1
306 Записывает в MipmapDesc.offset значение 0
307 Записывает в MipmapDesc.arrayDesc.Width значение Texture->GetDesc().Extent.X
308 Записывает в MipmapDesc.arrayDesc.Height значение Texture->GetDesc().Extent.Y
309 Записывает в MipmapDesc.arrayDesc.Depth значение 1
310 Записывает в MipmapDesc.arrayDesc.NumChannels значение 4
311 Выбор ветви — switch (Texture->GetDesc().Format)
313   Ветка PF_A32B32G32R32F
313     Записывает в MipmapDesc.arrayDesc.Format значение CU_AD_FORMAT_FLOAT
313     Выходит из ближайшего цикла или switch — break;
314   Ветка PF_FloatRGBA
314     Записывает в MipmapDesc.arrayDesc.Format значение CU_AD_FORMAT_HALF
314     Выходит из ближайшего цикла или switch — break;
315   Ветка default
315     Вызывает check(false)
317 Записывает в MipmapDesc.arrayDesc.Flags значение CUDA_ARRAY3D_SURFACE_LDST
320 Объявляет — CUresult Result = FCUDAModule::CUDA().cuExternalMemoryGetMappedMipmappedArray(&MappedMipArray, MappedExternalMemory, &MipmapDesc);
321 Если (Result != CUDA_SUCCESS)
323   Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to bind mipmappedArray error: %d", Result)
328 Объявляет — CUresult MipMapArrGetLevelErr = FCUDAModule::CUDA().cuMipmappedArrayGetLevel(&MappedArray, MappedMipArray, 0);
329 Если (MipMapArrGetLevelErr != CUDA_SUCCESS)
331   Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to bind to mip 0.")
335 Объявляет — CUsurfObject CuSurfaceObject;
337 Объявляет — CUDA_RESOURCE_DESC CudaResourceDesc = {};
338 Записывает в CudaResourceDesc.resType значение CU_RESOURCE_TYPE_ARRAY
339 Записывает в CudaResourceDesc.res.array.hArray значение MappedArray
341 Объявляет — CUresult Result = FCUDAModule::CUDA().cuSurfObjectCreate(&CuSurfaceObject, &CudaResourceDesc);
342 Если (Result != CUDA_SUCCESS)
344   Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to create surface object error: %d", Result)
348 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
350 Вызывает FOptiXImageData->SetTexture(CuSurfaceObject, FOptiXImage2D::EUnderlyingRHI::D3D12, D3D12TextureHandle, // Destroy Callback [MappedArray, MappedMipArray, MappedExternalMemory](TSurfaceObject CuSurfaceObject) { // free the cuda types FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext()); if (CuSurfaceObject) { CUresult Result = FCUDAModule::CUDA().cuSurfObjectDestroy(CuSurfaceObject); if (Result != CUDA_SUCCESS) { UE_LOGF(LogOptiXDenoise, Error, "Failed to destroy Surface Object: %d", Result); } } if (MappedArray) { CUresult Result = FCUDAModule::CUDA().cuArrayDestroy(MappedArray); if (Result != CUDA_SUCCESS) { UE_LOGF(LogOptiXDenoise, Error, "Failed to destroy MappedArray: %d", Result); } } if (MappedMipArray) { CUresult Result = FCUDAModule::CUDA().cuMipmappedArrayDestroy(MappedMipArray); if (Result != CUDA_SUCCESS) { UE_LOGF(LogOptiXDenoise, Error, "Failed to destroy MappedMipArray: %d", Result); } } if (MappedExternalMemory) { CUresult Result = FCUDAModule::CUDA().cuDestroyExternalMemory(MappedExternalMemory); if (Result != CUDA_SUCCESS) { UE_LOGF(LogOptiXDenoise, Error, "Failed to destroy MappedExternalMemoryArray: %d", Result); } } FCUDAModule::CUDA().cuCtxPopCurrent(NULL); }, // Copy callback [this](TSurfaceObject SurfaceObject, FOptiXImage2D& Image, CUstream Stream, ECUDASurfaceCopyType CopyType) { check(SurfaceObject); if (CopyType == ECUDASurfaceCopyType::SurfaceToBuffer) { FOptiXCudaFunctionList::Get().CopySurfaceToCudaBuffer(SurfaceObject, Image.GetRawImage(), Stream); } else if (CopyType == ECUDASurfaceCopyType::BufferToSurface) { FOptiXCudaFunctionList::Get().CopyCudaBufferToSurface(SurfaceObject, Image.GetRawImage(), Stream); } })
```

<a id="sym-302685"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAD3D12::__anonc95fa70f0102

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 352 · function

```
UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAD3D12::__anonc95fa70f0102(TSurfaceObject CuSurfaceObject)
```

Лямбда AST · строки 352–394

```
352 Захват лямбды — [MappedArray, MappedMipArray, MappedExternalMemory]
354 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext())
356 Если (CuSurfaceObject)
358   Объявляет — CUresult Result = FCUDAModule::CUDA().cuSurfObjectDestroy(CuSurfaceObject);
360   Если (Result != CUDA_SUCCESS)
362     Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to destroy Surface Object: %d", Result)
366 Если (MappedArray)
368   Объявляет — CUresult Result = FCUDAModule::CUDA().cuArrayDestroy(MappedArray);
369   Если (Result != CUDA_SUCCESS)
371     Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to destroy MappedArray: %d", Result)
375 Если (MappedMipArray)
377   Объявляет — CUresult Result = FCUDAModule::CUDA().cuMipmappedArrayDestroy(MappedMipArray);
378   Если (Result != CUDA_SUCCESS)
380     Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to destroy MappedMipArray: %d", Result)
384 Если (MappedExternalMemory)
386   Объявляет — CUresult Result = FCUDAModule::CUDA().cuDestroyExternalMemory(MappedExternalMemory);
387   Если (Result != CUDA_SUCCESS)
389     Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to destroy MappedExternalMemoryArray: %d", Result)
393 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302686"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAD3D12::__anonc95fa70f0202

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 397 · function

```
UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAD3D12::__anonc95fa70f0202(TSurfaceObject SurfaceObject, FOptiXImage2D& Image, CUstream Stream, ECUDASurfaceCopyType CopyType)
```

Лямбда AST · строки 397–409

```
397 Захват лямбды — [this]
399 Вызывает check(SurfaceObject)
401 Если (CopyType == ECUDASurfaceCopyType::SurfaceToBuffer)
403   Вызывает FOptiXCudaFunctionList::Get().CopySurfaceToCudaBuffer(SurfaceObject, Image.GetRawImage(), Stream)
405 Иначе
405   Если (CopyType == ECUDASurfaceCopyType::BufferToSurface)
407     Вызывает FOptiXCudaFunctionList::Get().CopyCudaBufferToSurface(SurfaceObject, Image.GetRawImage(), Stream)
```

<a id="sym-302687"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::~FOptiXFlowEstimator

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 413 · function

```
UE::OptiXDenoiser::FOptiXFlowEstimator::~FOptiXFlowEstimator()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает Destroy()
```

<a id="sym-302688"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Init

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 418 · function

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Init(uint32_t InWidth,uint32_t InHeight,EOptiXImageFormat InPixelFormat)
```

AST · строки 418–453

```
423 Вызывает checkf(InWidth > 0 && InHeight > 0, TEXT("Image size should be larger than 0"))
426 Если (Width == InWidth && Height == InHeight && PixelFormat == InPixelFormat && OptixFlow)
428   Завершает вызов без значения
430 Иначе
432   Вызывает Destroy()
435 Записывает в Width значение InWidth
436 Записывает в Height значение InHeight
437 Записывает в PixelFormat значение InPixelFormat
440 Вызывает check(PixelFormat == EOptiXImageFormat::CUDA_A32B32G32R32_F)
443 Объявляет — CUcontext CUContext = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext();
444 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(CUContext)
447 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuStreamCreate(&CudaStream, CU_STREAM_DEFAULT))
448 Записывает в OptixFlow значение MakeUnique<FOpticalFlowContext>()
449 Вызывает OPTIX_CHECK(OptixFlow->Init(CUContext, CudaStream, Width, Height))
452 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302689"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Commit

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 455 · function

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Commit()
```

AST · строки 455–459

```
457 Вызывает Update()
458 Вызывает Execute()
```

<a id="sym-302690"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Update

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 461 · function

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Update()
```

AST · строки 461–463

```
462 Пустое тело функции.
```

<a id="sym-302691"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Execute

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 465 · function

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Execute()
```

AST · строки 465–482

```
467 Вызывает check(OptixFlow)
469 Объявляет — uint32_t FlowImageIndex = static_cast<uint32_t>(EOpticalFlowImageType::FLOWOUTPUT);
471 Объявляет — FOptiXImageData Flow = GetOptiXImage2D(EOpticalFlowImageType::FLOWOUTPUT)->GetRawImage();
473 Объявляет — const FOptiXImageData InputRefernceArray[2] = { GetOptiXImage2D(EOpticalFlowImageType::INPUTFRAME)->GetRawImage(), GetOptiXImage2D(EOpticalFlowImageType::REFERENCE)->GetRawImage(), };
478 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext()))
479 Вызывает OPTIX_CHECK(OptixFlow->ComputeFlow(Flow, (const FOptiXImageData*)&InputRefernceArray[0]))
480 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302692"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Destroy

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 484 · function

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Destroy()
```

AST · строки 484–493

```
486 Если (OptixFlow)
488   Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext()))
489   Вызывает OptixFlow->Destroy()
490   Вызывает OptixFlow.Reset()
491   Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302693"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::~FOptiXGPUDenoiser

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 495 · function

```
UE::OptiXDenoiser::FOptiXGPUDenoiser::~FOptiXGPUDenoiser()
```

Передаёт управление Finish без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 495–498

```
497 Вызывает Finish()
```

<a id="sym-302694"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::SetOptiXImage2D

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 500 · function

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::SetOptiXImage2D(EDenoisingImageType Type,TSharedPtr<FOptiXImage2D> Image)
```

AST · строки 500–503

```
502 Записывает в Images[static_cast<uint32_t>(Type)] значение Image
```

<a id="sym-302695"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Init

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 505 · function

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Init(uint32_t InWidth,uint32_t InHeight,EOptiXImageFormat InPixelFormat,uint32_t InTileWidth,uint32_t InTileHeight,bool InGuideAlbedo,bool InGuideNormal,bool KPMode,bool TemporalMode)
```

AST · строки 505–626

```
516 Записывает в GuideAlbedo значение InGuideAlbedo
517 Записывает в GuideNormal значение InGuideNormal
519 Вызывает checkf(!GuideNormal || GuideAlbedo, TEXT("Albedo is required when normal is given"))
521 Вызывает check((InTileHeight == 0 && InTileWidth == 0) || (InTileHeight > 0 && InTileWidth > 0))
523 Записывает в InternalDenoisedFrameId значение 0
525 Записывает в DenoiseDimension значение TemporalMode ? EDenoiseDimension::SPATIAL_TEMPORAL : EDenoiseDimension::SPATIAL
526 Записывает в TileHeight значение InTileHeight > 0 ? InTileHeight : InHeight
527 Записывает в TileWidth значение InTileWidth > 0 ? InTileWidth : InWidth
528 Записывает в Width значение InWidth
529 Записывает в Height значение InHeight
532 Записывает в PixelFormat значение InPixelFormat
534 Объявляет — CUcontext CUContext = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext();
535 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPushCurrent(CUContext))
539 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemFree((CUdeviceptr)nullptr))
540 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuStreamCreate(&CudaStream, CU_STREAM_DEFAULT))
542 Записывает в OptiXDenoiseContext значение MakeUnique<FOptiXDenoiseContext>()
544 Вызывает OPTIX_CHECK(OptiXDenoiseContext->InitOptiX())
545 Вызывает OPTIX_CHECK(OptiXDenoiseContext->CreateContext(CUContext, &ContextLogCallback, LOG_CALLBACK_LEVEL))
548 Вызывает OPTIX_CHECK(OptiXDenoiseContext->InitializeDenoiser(GuideNormal, GuideAlbedo, TemporalMode))
552 Вызывает OPTIX_CHECK(OptiXDenoiseContext->ComputeMemoryResource(TileWidth,TileHeight))
554 Если (InTileWidth == 0)
556   Записывает в CudaScratchSize значение static_cast<uint32_t>(OptiXDenoiseContext->GetWithoutOverlapScratchSizeInBytes())
557   Записывает в CudaOverlap значение 0
559 Иначе
561   Записывает в CudaScratchSize значение static_cast<uint32_t>(OptiXDenoiseContext->GetWithOverlapScratchSizeInBytes())
562   Записывает в CudaOverlap значение static_cast<uint32_t>(OptiXDenoiseContext->GetOverlapWindowSizeInPixels())
564 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemAlloc(reinterpret_cast<CUdeviceptr*>(&CudaScratch), CudaScratchSize))
566 Записывает в CudaStateSize значение static_cast<uint32_t>(OptiXDenoiseContext->GetStateSizeInBytes())
567 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemAlloc(reinterpret_cast<CUdeviceptr*>(&CudaState), CudaStateSize))
569 Вызывает check(KPMode == false)
570 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemAlloc(reinterpret_cast<CUdeviceptr*>(&Intensity), sizeof(float)))
571 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemAlloc(reinterpret_cast<CUdeviceptr*>(&AverageColor), 3 * sizeof(float)))
575 Ветка препроцессора — #if 0
576   Если (false /*DenoiseDimension == EDenoiseDimension::SPATIAL_TEMPORAL && ModelKind == OPTIX_DENOISER_MODEL_KIND_TEMPORAL_AOV*/)
578     Объявляет — size_t InternalSize = Width * Height * OptiXDenoiseContext->GetInternalGuideLayerPixelSizeInBytes();
579     Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemAlloc(&InternalMemIn, InternalSize))
580     Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemAlloc(&InternalMemOut, InternalSize))
581     Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemsetD8(InternalMemIn, 0, InternalSize))
583     Объявляет — FOptiXImageData PreviousOutputInternalGuideLayer;
585     Записывает в PreviousOutputInternalGuideLayer.Data значение InternalMemIn
586     Записывает в PreviousOutputInternalGuideLayer.Width значение Width
587     Записывает в PreviousOutputInternalGuideLayer.Height значение Height
588     Записывает в PreviousOutputInternalGuideLayer.PixelStrideInBytes значение unsigned(OptiXDenoiseContext->GetInternalGuideLayerPixelSizeInBytes())
589     Записывает в PreviousOutputInternalGuideLayer.RowStrideInBytes значение PreviousOutputInternalGuideLayer.Width * PreviousOutputInternalGuideLayer.PixelStrideInBytes
591     Записывает в PreviousOutputInternalGuideLayer.Format значение EOptiXImageFormat::INTERNAL_LAYER
593     Вызывает OptiXDenoiseContext->SetPreviousOutputInternalGuideLayer(PreviousOutputInternalGuideLayer)
595     Объявляет — FOptiXImageData OutputInternalGuideLayer = PreviousOutputInternalGuideLayer;
596     Записывает в OutputInternalGuideLayer.Data значение InternalMemOut
597     Вызывает OptiXDenoiseContext->SetOutputInternalGuideLayer(OutputInternalGuideLayer)
601 Вызывает OPTIX_CHECK(OptiXDenoiseContext->SetupDenoiser( CudaStream, TileWidth + 2 * CudaOverlap, TileHeight + 2 * CudaOverlap, CudaState, CudaStateSize, CudaScratch, CudaScratchSize))
611 Вызывает (*OptiXDenoiseContext) .SetDenoiseAlpha(EOptiXDenoiseAlphaMode::COPY) .SetHdrIntensity(Intensity) .SetHdrAverageColor(AverageColor) .SetBlendFactor(0.0f) .SetTemporalModeUsePreviousLayers(false)
625 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPopCurrent(NULL))
```

<a id="sym-302696"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Update

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 628 · function

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Update()
```

AST · строки 628–686

```
630 Если (DenoiseDimension == EDenoiseDimension::SPATIAL_TEMPORAL)
632   Вызывает check(InternalDenoisedFrameId == 0 || (InternalDenoisedFrameId > 0 && GetOptiXImage2D(EDenoisingImageType::FLOW)))
635 Объявляет — const bool bIsFirstFrame = InternalDenoisedFrameId == 0;
640 Вызывает OptiXDenoiseContext->SetLayerInput(GetOptiXImage2D(EDenoisingImageType::COLOR)->GetRawImage())
641 Вызывает OptiXDenoiseContext->SetLayerOutput(GetOptiXImage2D(EDenoisingImageType::OUTPUT)->GetRawImage())
644 Если (DenoiseDimension == EDenoiseDimension::SPATIAL_TEMPORAL)
647   Если (bIsFirstFrame)
649     Вызывает OptiXDenoiseContext->SetLayerPreviousOutput(GetOptiXImage2D(EDenoisingImageType::COLOR)->GetRawImage())
651   Иначе
653     Вызывает OptiXDenoiseContext->SetLayerPreviousOutput(GetOptiXImage2D(EDenoisingImageType::PREVOUTPUT)->GetRawImage())
660 Если (GuideAlbedo)
662   Вызывает OptiXDenoiseContext->SetGuideLayerAlbedo(GetOptiXImage2D(EDenoisingImageType::ALBEDO)->GetRawImage())
665 Если (GuideNormal)
667   Вызывает OptiXDenoiseContext->SetGuideLayerNormal(GetOptiXImage2D(EDenoisingImageType::NORMAL)->GetRawImage())
670 Если (DenoiseDimension == EDenoiseDimension::SPATIAL_TEMPORAL)
672   Вызывает OptiXDenoiseContext->SetGuideLayerFlow(GetOptiXImage2D(EDenoisingImageType::FLOW)->GetRawImage())
676 Если (DenoiseDimension == EDenoiseDimension::SPATIAL_TEMPORAL && InternalDenoisedFrameId > 0 && false /*@todo Add AOV denoising*/ )
```

<a id="sym-302697"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Execute

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 688 · function

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Execute()
```

AST · строки 688–744

```
691 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext()))
695 Вызывает OptiXDenoiseContext->SetTemporalModeUsePreviousLayers(InternalDenoisedFrameId != 0)
697 Если (Intensity)
699   Вызывает OPTIX_CHECK(OptiXDenoiseContext->ComputeIntensity( CudaStream, Intensity, CudaScratch, CudaScratchSize))
706 Если (AverageColor)
708   Вызывает OPTIX_CHECK(OptiXDenoiseContext->ComputeAverageColor( CudaStream, AverageColor, CudaScratch, CudaScratchSize ))
716 Если (CudaOverlap == 0)
718   Вызывает OPTIX_CHECK(OptiXDenoiseContext->InvokeOptiXDenoise( CudaStream, CudaState, CudaStateSize, 0, // input offset x 0, // input offset y CudaScratch, CudaScratchSize))
727 Иначе
729   Вызывает OPTIX_CHECK(OptiXDenoiseContext->InvokeOptiXDenoise( CudaStream, CudaState, CudaStateSize, CudaScratch, CudaScratchSize, CudaOverlap, TileWidth, TileHeight ))
741 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPopCurrent(NULL))
743 Операция — InternalDenoisedFrameId++
```

<a id="sym-302698"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Commit

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 746 · function

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Commit()
```

AST · строки 746–750

```
748 Вызывает Update()
749 Вызывает Execute()
```

<a id="sym-302699"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Finish

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.cpp, строка 752 · function

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Finish()
```

AST · строки 752–773

```
754 Если (OptiXDenoiseContext)
756   Вызывает OptiXDenoiseContext->Destroy()
759 Объявляет — FCUDAModule& CudaModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
760 Если (CudaModule.IsAvailable())
762   Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(CudaModule.GetCudaContext())
764   Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemFree(Intensity))
765   Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemFree(AverageColor))
766   Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemFree(CudaScratch))
767   Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemFree(CudaState))
768   Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemFree(InternalMemIn))
769   Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuMemFree(InternalMemOut))
771   Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302700"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOptiXDenoise,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-302701"></a>

## UE::OptiXDenoiser::FOptiXImage2D::IsValid

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 102 · function

```
bool UE::OptiXDenoiser::FOptiXImage2D::IsValid()
```

AST · строки 102–102

```
102 Возвращает CudaBuffer.CudaPtr && CudaBuffer.SurfaceObject
```

<a id="sym-302702"></a>

## UE::OptiXDenoiser::FOptiXImage2D::GetRawImage

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 103 · prototype

```
FOptiXImageData & UE::OptiXDenoiser::FOptiXImage2D::GetRawImage()
```

[Разбор связанной реализации](symbols-0303.md#sym-302673)

<a id="sym-302703"></a>

## UE::OptiXDenoiser::FOptiXImage2D::SetTexture

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 104 · prototype

```
void UE::OptiXDenoiser::FOptiXImage2D::SetTexture(TSurfaceObject InTexture,EUnderlyingRHI UnderlyingRHI,void * SharedHandle,FReleaseCUDATextureCallback InOnReleaseTexture,FCUDASurfaceTextureCopyCallback InCopyCallback)
```

[Разбор связанной реализации](symbols-0303.md#sym-302674)

<a id="sym-302704"></a>

## UE::OptiXDenoiser::FOptiXImage2D::Flush

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 108 · prototype

```
void UE::OptiXDenoiser::FOptiXImage2D::Flush(ECUDASurfaceCopyType CopyType,CUstream CudaStream)
```

[Разбор связанной реализации](symbols-0303.md#sym-302675)

<a id="sym-302705"></a>

## UE::OptiXDenoiser::FOptiXImage2D::SetFormat

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 109 · function

```
void UE::OptiXDenoiser::FOptiXImage2D::SetFormat(EOptiXImageFormat InFormat)
```

Выполняет присваивание Format из InFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в Format значение InFormat
```

<a id="sym-302706"></a>

## UE::OptiXDenoiser::FOptiXImage2D::GetCudaBuffer

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 110 · function

```
const FCudaBuffer & UE::OptiXDenoiser::FOptiXImage2D::GetCudaBuffer() const
```

Границы Ctags · строки 110–110

```
110 Возвращает CudaBuffer
```

<a id="sym-302707"></a>

## UE::OptiXDenoiser::FOptiXImage2D::GetCudaBuffer

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 111 · function

```
FCudaBuffer & UE::OptiXDenoiser::FOptiXImage2D::GetCudaBuffer()
```

Границы Ctags · строки 111–111

```
111 Возвращает CudaBuffer
```

<a id="sym-302708"></a>

## UE::OptiXDenoiser::FOptiXImage2D::SetWidth

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 112 · function

```
void UE::OptiXDenoiser::FOptiXImage2D::SetWidth(uint32 InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в Width значение InWidth
```

<a id="sym-302709"></a>

## UE::OptiXDenoiser::FOptiXImage2D::GetWidth

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 113 · function

```
uint32 UE::OptiXDenoiser::FOptiXImage2D::GetWidth() const
```

AST · строки 113–113

```
113 Возвращает Width
```

<a id="sym-302710"></a>

## UE::OptiXDenoiser::FOptiXImage2D::SetHeight

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 114 · function

```
void UE::OptiXDenoiser::FOptiXImage2D::SetHeight(uint32 InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в Height значение InHeight
```

<a id="sym-302711"></a>

## UE::OptiXDenoiser::FOptiXImage2D::GetHeight

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 115 · function

```
uint32 UE::OptiXDenoiser::FOptiXImage2D::GetHeight() const
```

AST · строки 115–115

```
115 Возвращает Height
```

<a id="sym-302712"></a>

## UE::OptiXDenoiser::FOptiXImage2D::~FOptiXImage2D

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 117 · prototype

```
UE::OptiXDenoiser::FOptiXImage2D::~FOptiXImage2D()
```

[Разбор связанной реализации](symbols-0303.md#sym-302670)

<a id="sym-302713"></a>

## UE::OptiXDenoiser::FOptiXImage2D::FOptiXImage2D

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 118 · function

```
UE::OptiXDenoiser::FOptiXImage2D::FOptiXImage2D()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-302714"></a>

## UE::OptiXDenoiser::FOptiXImage2D::DestroyCUDAIntermediateMemory

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 121 · prototype

```
void UE::OptiXDenoiser::FOptiXImage2D::DestroyCUDAIntermediateMemory()
```

[Разбор связанной реализации](symbols-0303.md#sym-302672)

<a id="sym-302715"></a>

## UE::OptiXDenoiser::FOptiXImage2D::ReleaseCUDABuffer

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 122 · prototype

```
void UE::OptiXDenoiser::FOptiXImage2D::ReleaseCUDABuffer()
```

[Разбор связанной реализации](symbols-0303.md#sym-302671)

<a id="sym-302716"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::FOptiXImageFactory

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 134 · prototype

```
UE::OptiXDenoiser::FOptiXImageFactory::FOptiXImageFactory()
```

[Разбор связанной реализации](symbols-0303.md#sym-302676)

<a id="sym-302717"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::~FOptiXImageFactory

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 135 · prototype

```
UE::OptiXDenoiser::FOptiXImageFactory::~FOptiXImageFactory()
```

[Разбор связанной реализации](symbols-0303.md#sym-302677)

<a id="sym-302718"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::GetOptiXImage2DAndSetTexture

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 137 · prototype

```
TSharedPtr<FOptiXImage2D> UE::OptiXDenoiser::FOptiXImageFactory::GetOptiXImage2DAndSetTexture(FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0303.md#sym-302681)

<a id="sym-302719"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::FlushImages

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 138 · prototype

```
void UE::OptiXDenoiser::FOptiXImageFactory::FlushImages()
```

[Разбор связанной реализации](symbols-0303.md#sym-302678)

<a id="sym-302720"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::GetOrCreateImage

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 140 · prototype

```
TSharedPtr<FOptiXImage2D> UE::OptiXDenoiser::FOptiXImageFactory::GetOrCreateImage(const FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0303.md#sym-302680)

<a id="sym-302721"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::SetTexture

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 142 · prototype

```
void UE::OptiXDenoiser::FOptiXImageFactory::SetTexture(TSharedPtr<FOptiXImage2D> FOptiXImageData,const FTextureRHIRef & Texture)
```

[Разбор связанной реализации](symbols-0303.md#sym-302682)

<a id="sym-302722"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAVulkan

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 144 · prototype

```
void UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAVulkan(TSharedPtr<FOptiXImage2D> FOptiXImageData,const FTextureRHIRef & Texture)
```

[Разбор связанной реализации](symbols-0303.md#sym-302683)

<a id="sym-302723"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAD3D12

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 146 · prototype

```
void UE::OptiXDenoiser::FOptiXImageFactory::SetTextureCUDAD3D12(TSharedPtr<FOptiXImage2D> FOptiXImageData,const FTextureRHIRef & Texture)
```

[Разбор связанной реализации](symbols-0303.md#sym-302684)

<a id="sym-302724"></a>

## UE::OptiXDenoiser::FOptiXImageFactory::RemoveStaleTextures

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 149 · prototype

```
void UE::OptiXDenoiser::FOptiXImageFactory::RemoveStaleTextures()
```

[Разбор связанной реализации](symbols-0303.md#sym-302679)

<a id="sym-302725"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::GetCudaStream

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 185 · function

```
CUstream UE::OptiXDenoiser::FOptiXFlowEstimator::GetCudaStream()
```

AST · строки 185–185

```
185 Возвращает CudaStream
```

<a id="sym-302726"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Init

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 187 · prototype

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Init(uint32_t InWidth,uint32_t InHeight,EOptiXImageFormat InPixelFormat=EOptiXImageFormat::CUDA_A32B32G32R32_F)
```

[Разбор связанной реализации](symbols-0303.md#sym-302688)

<a id="sym-302727"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::SetOptiXImage2D

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 191 · function

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::SetOptiXImage2D(EOpticalFlowImageType Type,TSharedPtr<FOptiXImage2D> Image)
```

AST · строки 191–191

```
191 Записывает в Images[static_cast<uint32_t>(Type)] значение Image
```

<a id="sym-302728"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::GetOptiXImage2D

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 192 · function

```
TSharedPtr<FOptiXImage2D> UE::OptiXDenoiser::FOptiXFlowEstimator::GetOptiXImage2D(EOpticalFlowImageType Type)
```

AST · строки 192–192

```
192 Возвращает Images[static_cast<uint32_t>(Type)]
```

<a id="sym-302729"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Commit

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 194 · prototype

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Commit()
```

[Разбор связанной реализации](symbols-0303.md#sym-302689)

<a id="sym-302730"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::~FOptiXFlowEstimator

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 195 · prototype

```
UE::OptiXDenoiser::FOptiXFlowEstimator::~FOptiXFlowEstimator()
```

[Разбор связанной реализации](symbols-0303.md#sym-302687)

<a id="sym-302731"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Update

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 198 · prototype

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Update()
```

[Разбор связанной реализации](symbols-0303.md#sym-302690)

<a id="sym-302732"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Execute

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 199 · prototype

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Execute()
```

[Разбор связанной реализации](symbols-0303.md#sym-302691)

<a id="sym-302733"></a>

## UE::OptiXDenoiser::FOptiXFlowEstimator::Destroy

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 200 · prototype

```
void UE::OptiXDenoiser::FOptiXFlowEstimator::Destroy()
```

[Разбор связанной реализации](symbols-0303.md#sym-302692)

<a id="sym-302734"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::FOptiXGPUDenoiser

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 236 · function

```
UE::OptiXDenoiser::FOptiXGPUDenoiser::FOptiXGPUDenoiser()
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-302735"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::FOptiXGPUDenoiser

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 237 · prototype

```
UE::OptiXDenoiser::FOptiXGPUDenoiser::FOptiXGPUDenoiser(const FOptiXGPUDenoiser &)
```

Явное объявление · строки 237–237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-302736"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::~FOptiXGPUDenoiser

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 238 · prototype

```
UE::OptiXDenoiser::FOptiXGPUDenoiser::~FOptiXGPUDenoiser()
```

[Разбор связанной реализации](symbols-0303.md#sym-302693)

<a id="sym-302737"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Init

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 240 · prototype

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Init(uint32_t Width,uint32_t Height,EOptiXImageFormat InPixelFormat=EOptiXImageFormat::CUDA_A32B32G32R32_F,uint32_t TileWidth=0u,uint32_t TileHeight=0u,bool GuildAlbedo=true,bool GuildNormal=true,bool KPMode=false,bool InTemporalMode=true)
```

[Разбор связанной реализации](symbols-0303.md#sym-302695)

<a id="sym-302738"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Finish

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 250 · prototype

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Finish()
```

[Разбор связанной реализации](symbols-0303.md#sym-302699)

<a id="sym-302739"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Commit

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 251 · prototype

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Commit()
```

[Разбор связанной реализации](symbols-0303.md#sym-302698)

<a id="sym-302740"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::SetOptiXImage2D

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 252 · prototype

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::SetOptiXImage2D(EDenoisingImageType Type,TSharedPtr<FOptiXImage2D> Image)
```

[Разбор связанной реализации](symbols-0303.md#sym-302694)

<a id="sym-302741"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::GetOptiXImage2D

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 253 · function

```
TSharedPtr<FOptiXImage2D> UE::OptiXDenoiser::FOptiXGPUDenoiser::GetOptiXImage2D(EDenoisingImageType Type)
```

AST · строки 253–253

```
253 Возвращает Images[static_cast<uint32_t>(Type)]
```

<a id="sym-302742"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::GetCudaStream

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 254 · function

```
CUstream UE::OptiXDenoiser::FOptiXGPUDenoiser::GetCudaStream() const
```

AST · строки 254–254

```
254 Возвращает CudaStream
```

<a id="sym-302743"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::IsImageSizeChanged

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 255 · function

```
bool UE::OptiXDenoiser::FOptiXGPUDenoiser::IsImageSizeChanged(uint32_t InWidth,uint32_t InHeight)
```

AST · строки 255–255

```
255 Возвращает InWidth != Width || InHeight != Height
```

<a id="sym-302744"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Update

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 259 · prototype

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Update()
```

[Разбор связанной реализации](symbols-0303.md#sym-302696)

<a id="sym-302745"></a>

## UE::OptiXDenoiser::FOptiXGPUDenoiser::Execute

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/OptiXDenoiser.h, строка 260 · prototype

```
void UE::OptiXDenoiser::FOptiXGPUDenoiser::Execute()
```

[Разбор связанной реализации](symbols-0303.md#sym-302697)

<a id="sym-302746"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogOptiXDenoise)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-302747"></a>

## FOptiXDenoiseModule::StartupModule

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 53 · prototype

```
void FOptiXDenoiseModule::StartupModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302764)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-302748"></a>

## FOptiXDenoiseModule::ShutdownModule

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 54 · prototype

```
void FOptiXDenoiseModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302765)

<a id="sym-302749"></a>

## OpticalFlow

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 67 · function

```
void OpticalFlow(FRHICommandListImmediate & RHICmdList,FRHITexture * InputTex,FRHITexture * ReferenceTex,FRHITexture * FlowOutputTex,float PreExposure,FRHIGPUMask GPUMask)
```

AST · строки 67–129

```
76 Вызывает FOptiXCudaFunctionList::Get().InitializeCudaModule()
78 Объявляет — FIntPoint Size = InputTex->GetSizeXY();
80 Объявляет — const CUstream& CudaStream = FOptiXDenoiseModule::FlowEstimator->GetCudaStream();
82 Объявляет — auto UploadTextureToDenoiser = [&CudaStream, &ImageFactory = FOptiXDenoiseModule::OptiXImageFactory, &FlowEstimator = FOptiXDenoiseModule::FlowEstimator, PreExposure] (FRHITexture* RHITexture, EOpticalFlowImageType ImageType, const TCHAR* Name) { if (RHITexture) { auto OptiXImage = ImageFactory->GetOptiXImage2DAndSetTexture(RHITexture); if (ImageType != EOpticalFlowImageType::FLOWOUTPUT) { FOptiXCudaFunctionList::Get(). CopySurfaceToCudaBuffer( OptiXImage->GetCudaBuffer().SurfaceObject, OptiXImage->GetRawImage(), CudaStream, false, PreExposure); } FlowEstimator->SetOptiXImage2D(ImageType, OptiXImage); } else { FlowEstimator->SetOptiXImage2D(ImageType, nullptr); } };
111 Вызывает UploadTextureToDenoiser(InputTex, EOpticalFlowImageType::INPUTFRAME, TEXT("InputFrameTex"))
112 Вызывает UploadTextureToDenoiser(ReferenceTex, EOpticalFlowImageType::REFERENCE, TEXT("ReferenceTex"))
113 Вызывает UploadTextureToDenoiser(FlowOutputTex, EOpticalFlowImageType::FLOWOUTPUT, TEXT("FlowOutputTex"))
116 Вызывает FOptiXDenoiseModule::FlowEstimator->Init(Size.X, Size.Y)
117 Вызывает FOptiXDenoiseModule::FlowEstimator->Commit()
119 Объявляет — auto OutputImage = FOptiXDenoiseModule::FlowEstimator->GetOptiXImage2D(EOpticalFlowImageType::FLOWOUTPUT);
120 Вызывает OutputImage->Flush(ECUDASurfaceCopyType::BufferToSurface, CudaStream)
122 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext()))
123 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuStreamSynchronize(CudaStream))
124 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPopCurrent(NULL))
126 Вызывает FOptiXDenoiseModule::OptiXImageFactory->FlushImages()
128 Вызывает UE_LOGF(LogOptiXDenoise, Log, "Estimate Optical Flow (%d x %d)", Size.X, Size.Y)
```

<a id="sym-302750"></a>

## OpticalFlow::__anon329f91510202

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 87 · function

```
OpticalFlow::__anon329f91510202(FRHITexture* RHITexture, EOpticalFlowImageType ImageType, const TCHAR* Name)
```

Лямбда AST · строки 87–109

```
82 Захват лямбды — [&CudaStream, &ImageFactory = FOptiXDenoiseModule::OptiXImageFactory, &FlowEstimator = FOptiXDenoiseModule::FlowEstimator, PreExposure]
88 Если (RHITexture)
90   Объявляет — auto OptiXImage = ImageFactory->GetOptiXImage2DAndSetTexture(RHITexture);
92   Если (ImageType != EOpticalFlowImageType::FLOWOUTPUT)
94     Вызывает FOptiXCudaFunctionList::Get(). CopySurfaceToCudaBuffer( OptiXImage->GetCudaBuffer().SurfaceObject, OptiXImage->GetRawImage(), CudaStream, false, PreExposure)
103   Вызывает FlowEstimator->SetOptiXImage2D(ImageType, OptiXImage)
105 Иначе
107   Вызывает FlowEstimator->SetOptiXImage2D(ImageType, nullptr)
```

<a id="sym-302751"></a>

## Denoise

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 131 · function

```
void Denoise(FRHICommandListImmediate & RHICmdList,FRHITexture * ColorTex,FRHITexture * AlbedoTex,FRHITexture * NormalTex,FRHITexture * OutputTex,FRHITexture * FlowTex,FRHITexture * PreviousOutputTex,int DenoisingFrameId,bool bForceSpatialDenoiserOnly,FRHIGPUMask GPUMask)
```

AST · строки 131–230

```
143 Вызывает FOptiXCudaFunctionList::Get().InitializeCudaModule()
145 Объявляет — FIntPoint Size = ColorTex->GetSizeXY();
147 Объявляет — static std::once_flag CallOnceFlag;
148 Вызывает std::call_once(CallOnceFlag, []() { CUcontext CudaContext = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext(); FCUDAModule::CUDA().cuCtxPushCurrent(CudaContext); unsigned int CUDAAPIVersion = 0; FCUDAModule::CUDA().cuCtxGetApiVersion(CudaContext, &CUDAAPIVersion); FCUDAModule::CUDA().cuCtxPopCurrent(NULL); UE_LOGF(LogOptiXDenoise, Log, "CUDA API Version:%d", CUDAAPIVersion); })
159 Если (bForceSpatialDenoiserOnly || FOptiXDenoiseModule::Denoiser->IsImageSizeChanged(Size.X, Size.Y))
162   Вызывает FOptiXDenoiseModule::Denoiser->Finish()
163   Вызывает FOptiXDenoiseModule::Denoiser->Init( Size.X, Size.Y, EOptiXImageFormat::CUDA_A32B32G32R32_F, CVarOptixDenoiseTileWidth.GetValueOnAnyThread(), CVarOptixDenoiseTileHeight.GetValueOnAnyThread())
170   Вызывает UE_LOGF(LogOptiXDenoise, Log, "Denoising Frame %d (%d x %d) Spatially", DenoisingFrameId, Size.X, Size.Y)
173 Иначе
175   Вызывает UE_LOGF(LogOptiXDenoise, Log, "Denoising Frame %d (%d x %d) temporally", DenoisingFrameId, Size.X, Size.Y)
179 Объявляет — const CUstream& CudaStream = FOptiXDenoiseModule::Denoiser->GetCudaStream();
181 Объявляет — auto UploadTextureToDenoiser = [&CudaStream, &ImageFactory = FOptiXDenoiseModule::OptiXImageFactory, &Denoiser = FOptiXDenoiseModule::Denoiser] (FRHITexture* RHITexture, EDenoisingImageType ImageType, const TCHAR* Name) { if (RHITexture) { auto OptiXImage = ImageFactory->GetOptiXImage2DAndSetTexture(RHITexture); if (ImageType == EDenoisingImageType::NORMAL) { const bool bIsNormalInUEViewSpace = true; FOptiXCudaFunctionList::Get(). CopySurfaceToCudaBuffer( OptiXImage->GetCudaBuffer().SurfaceObject, OptiXImage->GetRawImage(), CudaStream, bIsNormalInUEViewSpace); } else if (ImageType != EDenoisingImageType::OUTPUT) { OptiXImage->Flush(ECUDASurfaceCopyType::SurfaceToBuffer, CudaStream); } Denoiser->SetOptiXImage2D(ImageType, OptiXImage); } else { Denoiser->SetOptiXImage2D(ImageType, nullptr); } };
211 Вызывает UploadTextureToDenoiser(ColorTex, EDenoisingImageType::COLOR, TEXT("ColorTex"))
212 Вызывает UploadTextureToDenoiser(AlbedoTex, EDenoisingImageType::ALBEDO, TEXT("AlbedoTex"))
213 Вызывает UploadTextureToDenoiser(NormalTex, EDenoisingImageType::NORMAL, TEXT("NormalTex"))
214 Вызывает UploadTextureToDenoiser(FlowTex, EDenoisingImageType::FLOW, TEXT("FlowTex"))
215 Вызывает UploadTextureToDenoiser(PreviousOutputTex, EDenoisingImageType::PREVOUTPUT, TEXT("PreviousOutputTex"))
216 Вызывает UploadTextureToDenoiser(OutputTex, EDenoisingImageType::OUTPUT, TEXT("OutputTex"))
219 Вызывает FOptiXDenoiseModule::Denoiser->Commit()
221 Объявляет — auto OutputImage = FOptiXDenoiseModule::Denoiser->GetOptiXImage2D(EDenoisingImageType::OUTPUT);
222 Вызывает OutputImage->Flush(ECUDASurfaceCopyType::BufferToSurface, CudaStream)
225 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext()))
226 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuStreamSynchronize(CudaStream))
227 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPopCurrent(NULL))
229 Вызывает FOptiXDenoiseModule::OptiXImageFactory->FlushImages()
```

<a id="sym-302752"></a>

## Denoise::__anon329f91510302

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 148 · function

```
Denoise::__anon329f91510302()
```

Лямбда AST · строки 148–156

```
148 Захват лямбды — []
149 Объявляет — CUcontext CudaContext = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext();
150 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(CudaContext)
151 Объявляет — unsigned int CUDAAPIVersion = 0;
152 Вызывает FCUDAModule::CUDA().cuCtxGetApiVersion(CudaContext, &CUDAAPIVersion)
154 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
155 Вызывает UE_LOGF(LogOptiXDenoise, Log, "CUDA API Version:%d", CUDAAPIVersion)
```

<a id="sym-302753"></a>

## Denoise::__anon329f91510402

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 183 · function

```
Denoise::__anon329f91510402(FRHITexture* RHITexture, EDenoisingImageType ImageType, const TCHAR* Name)
```

Лямбда AST · строки 183–209

```
181 Захват лямбды — [&CudaStream, &ImageFactory = FOptiXDenoiseModule::OptiXImageFactory, &Denoiser = FOptiXDenoiseModule::Denoiser]
184 Если (RHITexture)
186   Объявляет — auto OptiXImage = ImageFactory->GetOptiXImage2DAndSetTexture(RHITexture);
188   Если (ImageType == EDenoisingImageType::NORMAL)
190     Объявляет — const bool bIsNormalInUEViewSpace = true;
192     Вызывает FOptiXCudaFunctionList::Get(). CopySurfaceToCudaBuffer( OptiXImage->GetCudaBuffer().SurfaceObject, OptiXImage->GetRawImage(), CudaStream, bIsNormalInUEViewSpace)
199   Иначе
199     Если (ImageType != EDenoisingImageType::OUTPUT)
201       Вызывает OptiXImage->Flush(ECUDASurfaceCopyType::SurfaceToBuffer, CudaStream)
203   Вызывает Denoiser->SetOptiXImage2D(ImageType, OptiXImage)
205 Иначе
207   Вызывает Denoiser->SetOptiXImage2D(ImageType, nullptr)
```

<a id="sym-302754"></a>

## FOptiXDenoiser::FHistory::FHistory

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 240 · function

```
FOptiXDenoiser::FHistory::FHistory(const TCHAR * DebugName)
```

AST · строки 240–240

```
240 Инициализирует — : DebugName(DebugName)
240 Пустое тело функции.
```

<a id="sym-302755"></a>

## FOptiXDenoiser::FHistory::~FHistory

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 242 · function

```
FOptiXDenoiser::FHistory::~FHistory()
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-302756"></a>

## FOptiXDenoiser::FHistory::GetDebugName

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 244 · function

```
const TCHAR * FOptiXDenoiser::FHistory::GetDebugName() const
```

AST · строки 244–244

```
244 Возвращает DebugName
```

<a id="sym-302757"></a>

## FOptiXDenoiser::~FOptiXDenoiser

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 250 · function

```
FOptiXDenoiser::~FOptiXDenoiser()
```

AST · строки 250–250

```
250 Пустое тело функции.
```

<a id="sym-302758"></a>

## FOptiXDenoiser::GetDebugName

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 252 · function

```
const TCHAR * FOptiXDenoiser::GetDebugName() const
```

AST · строки 252–252

```
252 Возвращает *DebugName
```

<a id="sym-302759"></a>

## FOptiXDenoiser::NeedTextureCreateExtraFlags

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 254 · function

```
bool FOptiXDenoiser::NeedTextureCreateExtraFlags() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 254–254

```
254 Возвращает true
```

<a id="sym-302760"></a>

## FOptiXDenoiser::AddPasses

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 256 · function

```
FOutputs FOptiXDenoiser::AddPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs) const
```

AST · строки 256–286

```
258 Объявляет — FDenoiseTextureExtParameters* DenoiseParameters = GraphBuilder.AllocParameters<FDenoiseTextureExtParameters>();
259 Записывает в DenoiseParameters->InputTexture значение Inputs.ColorTex
260 Записывает в DenoiseParameters->InputAlbedo значение Inputs.AlbedoTex
261 Записывает в DenoiseParameters->InputNormal значение Inputs.NormalTex
262 Записывает в DenoiseParameters->InputFlow значение Inputs.FlowTex
263 Записывает в DenoiseParameters->InputPreviousOutput значение Inputs.PreviousOutputTex
264 Записывает в DenoiseParameters->OutputTexture значение Inputs.OutputTex
266 Объявляет — const int DenoisingFrameId = Inputs.DenoisingFrameId;
267 Объявляет — const bool bForceSpatialDenoiserOnly = Inputs.bForceSpatialDenoiserOnly;
270 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("Path Tracer Denoiser Ext Plugin"), DenoiseParameters, ERDGPassFlags::Readback, [DenoiseParameters, DenoisingFrameId, bForceSpatialDenoiserOnly, GPUMask = View.GPUMask](FRHICommandListImmediate& RHICmdList) { Denoise(RHICmdList, DenoiseParameters->InputTexture->GetRHI()->GetTexture2D(), DenoiseParameters->InputAlbedo->GetRHI()->GetTexture2D(), DenoiseParameters->InputNormal->GetRHI()->GetTexture2D(), DenoiseParameters->OutputTexture->GetRHI()->GetTexture2D(), DenoiseParameters->InputFlow ? DenoiseParameters->InputFlow->GetRHI()->GetTexture2D() : nullptr, DenoiseParameters->InputPreviousOutput ? DenoiseParameters->InputPreviousOutput->GetRHI()->GetTexture2D() : nullptr, DenoisingFrameId, bForceSpatialDenoiserOnly, GPUMask); })
285 Возвращает {}
```

<a id="sym-302761"></a>

## FOptiXDenoiser::AddPasses::__anon329f91510502

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 272 · function

```
FOptiXDenoiser::AddPasses::__anon329f91510502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 272–283

```
271 Захват лямбды — [DenoiseParameters, DenoisingFrameId, bForceSpatialDenoiserOnly, GPUMask = View.GPUMask]
273 Вызывает Denoise(RHICmdList, DenoiseParameters->InputTexture->GetRHI()->GetTexture2D(), DenoiseParameters->InputAlbedo->GetRHI()->GetTexture2D(), DenoiseParameters->InputNormal->GetRHI()->GetTexture2D(), DenoiseParameters->OutputTexture->GetRHI()->GetTexture2D(), DenoiseParameters->InputFlow ? DenoiseParameters->InputFlow->GetRHI()->GetTexture2D() : nullptr, DenoiseParameters->InputPreviousOutput ? DenoiseParameters->InputPreviousOutput->GetRHI()->GetTexture2D() : nullptr, DenoisingFrameId, bForceSpatialDenoiserOnly, GPUMask)
```

<a id="sym-302762"></a>

## FOptiXDenoiser::AddMotionVectorPass

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 288 · function

```
void FOptiXDenoiser::AddMotionVectorPass(FRDGBuilder & GraphBuilder,const FSceneView & View,const FMotionVectorInputs & Inputs) const
```

AST · строки 288–308

```
290 Объявляет — FMotionVectorParameters* DenoiseParameters = GraphBuilder.AllocParameters<FMotionVectorParameters>();
291 Записывает в DenoiseParameters->InputFrameTexture значение Inputs.InputFrameTex
292 Записывает в DenoiseParameters->ReferenceFrameTexture значение Inputs.ReferenceFrameTex
293 Записывает в DenoiseParameters->OutputTexture значение Inputs.OutputTex
295 Объявляет — const float PreExposure = Inputs.PreExposure;
297 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("OptiX Motion Vector Pass"), DenoiseParameters, ERDGPassFlags::Readback, [DenoiseParameters, PreExposure, GPUMask = View.GPUMask](FRHICommandListImmediate& RHICmdList) { OpticalFlow(RHICmdList, DenoiseParameters->InputFrameTexture->GetRHI()->GetTexture2D(), DenoiseParameters->ReferenceFrameTexture->GetRHI()->GetTexture2D(), DenoiseParameters->OutputTexture->GetRHI()->GetTexture2D(), PreExposure, GPUMask); })
```

<a id="sym-302763"></a>

## FOptiXDenoiser::AddMotionVectorPass::__anon329f91510602

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 299 · function

```
FOptiXDenoiser::AddMotionVectorPass::__anon329f91510602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 299–307

```
298 Захват лямбды — [DenoiseParameters, PreExposure, GPUMask = View.GPUMask]
301 Вызывает OpticalFlow(RHICmdList, DenoiseParameters->InputFrameTexture->GetRHI()->GetTexture2D(), DenoiseParameters->ReferenceFrameTexture->GetRHI()->GetTexture2D(), DenoiseParameters->OutputTexture->GetRHI()->GetTexture2D(), PreExposure, GPUMask)
```

<a id="sym-302764"></a>

## FOptiXDenoiseModule::StartupModule

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 314 · function

```
void FOptiXDenoiseModule::StartupModule()
```

AST · строки 314–330

```
316 Ветка препроцессора — #if WITH_EDITOR
317   Вызывает UE_LOGF(LogOptiXDenoise, Log, "OptiXDenoise starting up")
321 Вызывает FModuleManager::LoadModuleChecked<FCUDAModule>("CUDA")
325 Объявляет — FString OptiXDenoiseBaseDllPath = IPluginManager::Get().FindPlugin("OptiXDenoise")->GetBaseDir() + "/Source/ThirdParty/OptiXDenoiseBase/lib/OptiXDenoiseBase.dll";
326 Записывает в OptiXDenoiseBaseDLLHandle значение FPlatformProcess::GetDllHandle(*OptiXDenoiseBaseDllPath)
327 Вызывает FOptiXCudaFunctionList::Get().RegisterFunctionInstance<FOptiXDenoiserFunctionInstance>()
329 Вызывает RegisterSpatialTemporalDenoiser(MakeUnique<FOptiXDenoiser>(), TEXT("OptiX"))
```

<a id="sym-302765"></a>

## FOptiXDenoiseModule::ShutdownModule

Plugins/Experimental/OptiXDenoise/Source/OptiXDenoise/Private/Plugin.cpp, строка 332 · function

```
void FOptiXDenoiseModule::ShutdownModule()
```

AST · строки 332–348

```
334 Ветка препроцессора — #if WITH_EDITOR
335   Вызывает UE_LOGF(LogOptiXDenoise, Log, "OptiXDenoise shutting down")
338 Вызывает UnregisterDenoiser(TEXT("OptiX"))
341 Вызывает Denoiser.Reset()
342 Вызывает FlowEstimator.Reset()
343 Вызывает OptiXImageFactory.Reset()
346 Вызывает FOptiXCudaFunctionList::Get().ShutDown()
347 Вызывает FPlatformProcess::FreeDllHandle(OptiXDenoiseBaseDLLHandle)
```

<a id="sym-302766"></a>

## FOptiXCudaFunctionList::Get

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXCudaFunctionList.cpp, строка 9 · function

```
FOptiXCudaFunctionList & FOptiXCudaFunctionList::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FOptiXCudaFunctionList OptiXCudaFunctionList;
12 Возвращает OptiXCudaFunctionList
```

<a id="sym-302767"></a>

## FOptiXCudaFunctionList::InitializeCudaModule

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXCudaFunctionList.cpp, строка 15 · function

```
void FOptiXCudaFunctionList::InitializeCudaModule()
```

Передаёт управление OptiXCudaFunctionInstance->InitializeCudaModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает OptiXCudaFunctionInstance->InitializeCudaModule()
```

<a id="sym-302768"></a>

## FOptiXCudaFunctionList::RegisterCUDAFunctionInstance

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXCudaFunctionList.cpp, строка 20 · function

```
bool FOptiXCudaFunctionList::RegisterCUDAFunctionInstance(FOptiXCudaFunctionInstance * InOptiXCudaFunctionInstance)
```

AST · строки 20–31

```
22 Объявляет — bool RegisterStatus = false;
24 Если (!OptiXCudaFunctionInstance)
26   Записывает в OptiXCudaFunctionInstance значение InOptiXCudaFunctionInstance
27   Записывает в RegisterStatus значение true
30 Возвращает RegisterStatus
```

<a id="sym-302769"></a>

## FOptiXCudaFunctionList::GetCUDAFunctionInstance

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXCudaFunctionList.cpp, строка 33 · function

```
FOptiXCudaFunctionInstance * FOptiXCudaFunctionList::GetCUDAFunctionInstance()
```

AST · строки 33–36

```
35 Возвращает OptiXCudaFunctionInstance
```

<a id="sym-302770"></a>

## FOptiXCudaFunctionList::ShutDown

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXCudaFunctionList.cpp, строка 38 · function

```
void FOptiXCudaFunctionList::ShutDown()
```

Передаёт управление OptiXCudaFunctionInstance->ShutDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает OptiXCudaFunctionInstance->ShutDown()
```

<a id="sym-302771"></a>

## FOptiXCudaFunctionList::CopySurfaceToCudaBuffer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXCudaFunctionList.cpp, строка 43 · function

```
void FOptiXCudaFunctionList::CopySurfaceToCudaBuffer(CUsurfObject Surface,FOptiXImageData & Result,CUstream Stream,bool bIsNormalInUEViewSpace,float PreExposure)
```

Передаёт управление OptiXCudaFunctionInstance->CopySurfaceToCudaBuffer с аргументами Surface, Result, Stream, bIsNormalInUEViewSpace, PreExposure. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает OptiXCudaFunctionInstance->CopySurfaceToCudaBuffer(Surface, Result, Stream, bIsNormalInUEViewSpace, PreExposure)
```

<a id="sym-302772"></a>

## FOptiXCudaFunctionList::CopyCudaBufferToSurface

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXCudaFunctionList.cpp, строка 48 · function

```
void FOptiXCudaFunctionList::CopyCudaBufferToSurface(CUsurfObject Surface,const FOptiXImageData & Input,CUstream Stream)
```

Передаёт управление OptiXCudaFunctionInstance->CopyCudaBufferToSurface с аргументами Surface, Input, Stream. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает OptiXCudaFunctionInstance->CopyCudaBufferToSurface(Surface, Input, Stream)
```

<a id="sym-302773"></a>

## FOptiXCudaFunctionList::ConvertRGBA

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXCudaFunctionList.cpp, строка 53 · function

```
void FOptiXCudaFunctionList::ConvertRGBA(unsigned char * result,const FOptiXImageData & Input,uint32_t inStrideXInBytes,CUstream Stream)
```

Передаёт управление OptiXCudaFunctionInstance->ConvertRGBA с аргументами result, Input, inStrideXInBytes, Stream. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает OptiXCudaFunctionInstance->ConvertRGBA(result, Input, inStrideXInBytes, Stream)
```

<a id="sym-302774"></a>

## FOptiXCudaFunctionList::ConvertFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXCudaFunctionList.cpp, строка 58 · function

```
void FOptiXCudaFunctionList::ConvertFlow(FOptiXImageData & Output,const int16_t * flow,uint32_t outStrideXInBytes,CUstream Stream)
```

Передаёт управление OptiXCudaFunctionInstance->ConvertFlow с аргументами Output, flow, outStrideXInBytes, Stream. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает OptiXCudaFunctionInstance->ConvertFlow(Output, flow, outStrideXInBytes, Stream)
```

<a id="sym-302775"></a>

## OptiXDenoiseResult

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 18 · function

```
EOptiXDenoiseResult OptiXDenoiseResult(OptixResult Result)
```

AST · строки 18–21

```
20 Возвращает static_cast<EOptiXDenoiseResult>(static_cast<uint32_t>(Result))
```

<a id="sym-302776"></a>

## GetOptiXImage2D

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 23 · function

```
OptixImage2D GetOptiXImage2D(const FOptiXImageData & OptiXImageData)
```

AST · строки 23–33

```
25 Объявляет — OptixImage2D Image;
26 Записывает в Image.data значение OptiXImageData.Data
27 Записывает в Image.width значение OptiXImageData.Width
28 Записывает в Image.height значение OptiXImageData.Height
29 Записывает в Image.rowStrideInBytes значение OptiXImageData.RowStrideInBytes
30 Записывает в Image.pixelStrideInBytes значение OptiXImageData.PixelStrideInBytes
31 Записывает в Image.format значение static_cast<OptixPixelFormat>(OptiXImageData.Format)
32 Возвращает Image
```

<a id="sym-302777"></a>

## FOpticalFlowContextImpl::FOpticalFlowContextImpl

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 38 · function

```
FOpticalFlowContextImpl::FOpticalFlowContextImpl()
```

AST · строки 38–38

```
38 Записывает в OpticalFlow значение new OptixUtilOpticalFlow()
```

<a id="sym-302778"></a>

## FOpticalFlowContextImpl::~FOpticalFlowContextImpl

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 39 · function

```
FOpticalFlowContextImpl::~FOpticalFlowContextImpl()
```

AST · строки 39–39

```
39 Если (OpticalFlow)
39   Операция — delete OpticalFlow
39   Записывает в OpticalFlow значение nullptr
```

<a id="sym-302779"></a>

## FOpticalFlowContextImpl::Init

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 41 · prototype

```
EOptiXDenoiseResult FOpticalFlowContextImpl::Init(CUcontext Context,CUstream Stream,unsigned int Width,unsigned int Height)
```

[Разбор связанной реализации](symbols-0303.md#sym-302782)

<a id="sym-302780"></a>

## FOpticalFlowContextImpl::ComputeFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 42 · prototype

```
EOptiXDenoiseResult FOpticalFlowContextImpl::ComputeFlow(FOptiXImageData & Flow,const FOptiXImageData * Input)
```

[Разбор связанной реализации](symbols-0303.md#sym-302783)

<a id="sym-302781"></a>

## FOpticalFlowContextImpl::Destroy

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 43 · prototype

```
void FOpticalFlowContextImpl::Destroy()
```

[Разбор связанной реализации](symbols-0303.md#sym-302784)

<a id="sym-302782"></a>

## FOpticalFlowContextImpl::Init

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 48 · function

```
EOptiXDenoiseResult FOpticalFlowContextImpl::Init(CUcontext Context,CUstream Stream,unsigned int Width,unsigned int Height)
```

AST · строки 48–52

```
50 Объявляет — OptixResult Result = OpticalFlow->init(Context, Stream, Width, Height);
51 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302783"></a>

## FOpticalFlowContextImpl::ComputeFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 54 · function

```
EOptiXDenoiseResult FOpticalFlowContextImpl::ComputeFlow(FOptiXImageData & Flow,const FOptiXImageData * Input)
```

AST · строки 54–59

```
56 Объявляет — OptixImage2D FlowRaw = GetOptiXImage2D(Flow);
57 Объявляет — OptixImage2D InputsRaw[2] = { GetOptiXImage2D(Input[0]), GetOptiXImage2D(Input[1]) };
58 Возвращает OpticalFlow->computeFlow(FlowRaw, (const OptixImage2D*)&InputsRaw[0])
```

<a id="sym-302784"></a>

## FOpticalFlowContextImpl::Destroy

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 61 · function

```
void FOpticalFlowContextImpl::Destroy()
```

Передаёт управление OpticalFlow->destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает OpticalFlow->destroy()
```

<a id="sym-302785"></a>

## FOpticalFlowContext::FOpticalFlowContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 66 · function

```
FOpticalFlowContext::FOpticalFlowContext()
```

AST · строки 66–69

```
68 Записывает в OpticalFlowContextImpl значение new FOpticalFlowContextImpl()
```

<a id="sym-302786"></a>

## FOpticalFlowContext::~FOpticalFlowContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 71 · function

```
FOpticalFlowContext::~FOpticalFlowContext()
```

AST · строки 71–78

```
73 Если (OpticalFlowContextImpl)
75   Операция — delete OpticalFlowContextImpl
76   Записывает в OpticalFlowContextImpl значение nullptr
```

<a id="sym-302787"></a>

## FOpticalFlowContext::Init

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 80 · function

```
EOptiXDenoiseResult FOpticalFlowContext::Init(CUcontext Context,CUstream Stream,unsigned int Width,unsigned int Height)
```

Возвращает результат OpticalFlowContextImpl->Init с аргументами Context, Stream, Width, Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает OpticalFlowContextImpl->Init(Context, Stream, Width, Height)
```

<a id="sym-302788"></a>

## FOpticalFlowContext::ComputeFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 85 · function

```
EOptiXDenoiseResult FOpticalFlowContext::ComputeFlow(FOptiXImageData & Flow,const FOptiXImageData * Input)
```

Возвращает результат OpticalFlowContextImpl->ComputeFlow с аргументами Flow, Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает OpticalFlowContextImpl->ComputeFlow(Flow, Input)
```

<a id="sym-302789"></a>

## FOpticalFlowContext::Destroy

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 90 · function

```
void FOpticalFlowContext::Destroy()
```

Передаёт управление OpticalFlowContextImpl->Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает OpticalFlowContextImpl->Destroy()
```

<a id="sym-302790"></a>

## FOptiXDenoiseContextImpl::InitializeDenoiser

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 98 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::InitializeDenoiser(bool GuildNormal,bool GuildAlbedo,bool TemporalMode)
```

[Разбор связанной реализации](symbols-0303.md#sym-302811)

<a id="sym-302791"></a>

## FOptiXDenoiseContextImpl::ComputeMemoryResource

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 99 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::ComputeMemoryResource(uint32_t OutputWidth,uint32_t OutputHeight)
```

[Разбор связанной реализации](symbols-0303.md#sym-302812)

<a id="sym-302792"></a>

## FOptiXDenoiseContextImpl::SetPreviousOutputInternalGuideLayer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 101 · prototype

```
void FOptiXDenoiseContextImpl::SetPreviousOutputInternalGuideLayer(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302813)

<a id="sym-302793"></a>

## FOptiXDenoiseContextImpl::SetOutputInternalGuideLayer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 102 · prototype

```
void FOptiXDenoiseContextImpl::SetOutputInternalGuideLayer(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302814)

<a id="sym-302794"></a>

## FOptiXDenoiseContextImpl::SetupDenoiser

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 104 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::SetupDenoiser(CUstream CudaStream,uint32_t InputWidth,uint32_t InputHeight,CUdeviceptr State,size_t StateSizeInBytes,CUdeviceptr Scratch,size_t ScratchSizeInBytes)
```

[Разбор связанной реализации](symbols-0303.md#sym-302815)

<a id="sym-302795"></a>

## FOptiXDenoiseContextImpl::SetDenoiseAlpha

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 106 · prototype

```
void FOptiXDenoiseContextImpl::SetDenoiseAlpha(EOptiXDenoiseAlphaMode inMode)
```

[Разбор связанной реализации](symbols-0303.md#sym-302816)

<a id="sym-302796"></a>

## FOptiXDenoiseContextImpl::SetHdrIntensity

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 107 · function

```
void FOptiXDenoiseContextImpl::SetHdrIntensity(CUdeviceptr Intensity)
```

Выполняет присваивание Params.hdrIntensity из Intensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в Params.hdrIntensity значение Intensity
```

<a id="sym-302797"></a>

## FOptiXDenoiseContextImpl::SetHdrAverageColor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 108 · function

```
void FOptiXDenoiseContextImpl::SetHdrAverageColor(CUdeviceptr AverageColor)
```

Выполняет присваивание Params.hdrAverageColor из AverageColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в Params.hdrAverageColor значение AverageColor
```

<a id="sym-302798"></a>

## FOptiXDenoiseContextImpl::SetBlendFactor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 109 · function

```
void FOptiXDenoiseContextImpl::SetBlendFactor(float BlendFactor)
```

Выполняет присваивание Params.blendFactor из BlendFactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в Params.blendFactor значение BlendFactor
```

<a id="sym-302799"></a>

## FOptiXDenoiseContextImpl::SetTemporalModeUsePreviousLayers

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 110 · function

```
void FOptiXDenoiseContextImpl::SetTemporalModeUsePreviousLayers(bool Use)
```

Выполняет присваивание Params.temporalModeUsePreviousLayers из Use. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в Params.temporalModeUsePreviousLayers значение Use
```

<a id="sym-302800"></a>

## FOptiXDenoiseContextImpl::SetLayerInput

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 112 · function

```
void FOptiXDenoiseContextImpl::SetLayerInput(const FOptiXImageData & OptiXImageData)
```

AST · строки 112–112

```
112 Записывает в Layer.input значение GetOptiXImage2D(OptiXImageData)
```

<a id="sym-302801"></a>

## FOptiXDenoiseContextImpl::SetLayerOutput

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 113 · function

```
void FOptiXDenoiseContextImpl::SetLayerOutput(const FOptiXImageData & OptiXImageData)
```

AST · строки 113–113

```
113 Записывает в Layer.output значение GetOptiXImage2D(OptiXImageData)
```

<a id="sym-302802"></a>

## FOptiXDenoiseContextImpl::SetLayerPreviousOutput

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 114 · function

```
void FOptiXDenoiseContextImpl::SetLayerPreviousOutput(const FOptiXImageData & OptiXImageData)
```

AST · строки 114–114

```
114 Записывает в Layer.previousOutput значение GetOptiXImage2D(OptiXImageData)
```

<a id="sym-302803"></a>

## FOptiXDenoiseContextImpl::SetGuideLayerNormal

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 116 · function

```
void FOptiXDenoiseContextImpl::SetGuideLayerNormal(const FOptiXImageData & OptiXImageData)
```

AST · строки 116–116

```
116 Записывает в GuideLayer.normal значение GetOptiXImage2D(OptiXImageData)
```

<a id="sym-302804"></a>

## FOptiXDenoiseContextImpl::SetGuideLayerAlbedo

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 117 · function

```
void FOptiXDenoiseContextImpl::SetGuideLayerAlbedo(const FOptiXImageData & OptiXImageData)
```

AST · строки 117–117

```
117 Записывает в GuideLayer.albedo значение GetOptiXImage2D(OptiXImageData)
```

<a id="sym-302805"></a>

## FOptiXDenoiseContextImpl::SetGuideLayerFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 118 · function

```
void FOptiXDenoiseContextImpl::SetGuideLayerFlow(const FOptiXImageData & OptiXImageData)
```

AST · строки 118–118

```
118 Записывает в GuideLayer.flow значение GetOptiXImage2D(OptiXImageData)
```

<a id="sym-302806"></a>

## FOptiXDenoiseContextImpl::ComputeIntensity

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 120 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::ComputeIntensity(CUstream CudaStream,CUdeviceptr Intensity,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

[Разбор связанной реализации](symbols-0303.md#sym-302817)

<a id="sym-302807"></a>

## FOptiXDenoiseContextImpl::ComputeAverageColor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 121 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::ComputeAverageColor(CUstream CudaStream,CUdeviceptr AverageColor,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

[Разбор связанной реализации](symbols-0303.md#sym-302818)

<a id="sym-302808"></a>

## FOptiXDenoiseContextImpl::InvokeOptiXDenoise

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 122 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::InvokeOptiXDenoise(CUstream CudaStream,CUdeviceptr CudaState,size_t CudaStateSize,uint32_t OffsetX,uint32_t OffsetY,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

[Разбор связанной реализации](symbols-0303.md#sym-302819)

<a id="sym-302809"></a>

## FOptiXDenoiseContextImpl::InvokeOptiXDenoise

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 123 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::InvokeOptiXDenoise(CUstream CudaStream,CUdeviceptr CudaState,size_t CudaStateSize,CUdeviceptr CudaScratch,size_t CudaScratchSize,uint32_t CudaOverlap,uint32_t TileWidth,uint32_t TileHeight)
```

[Разбор связанной реализации](symbols-0303.md#sym-302820)

<a id="sym-302810"></a>

## FOptiXDenoiseContextImpl::Destroy

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 125 · prototype

```
void FOptiXDenoiseContextImpl::Destroy()
```

[Разбор связанной реализации](symbols-0303.md#sym-302821)

<a id="sym-302811"></a>

## FOptiXDenoiseContextImpl::InitializeDenoiser

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 140 · function

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::InitializeDenoiser(bool GuildNormal,bool GuildAlbedo,bool TemporalMode)
```

AST · строки 140–154

```
142 Объявляет — OptixResult Result;
144 Записывает в Options значение {}
145 Записывает в Options.guideAlbedo значение GuildAlbedo ? 1 : 0
146 Записывает в Options.guideNormal значение GuildNormal ? 1 : 0
149 Записывает в ModelKind значение TemporalMode ? OPTIX_DENOISER_MODEL_KIND_TEMPORAL : OPTIX_DENOISER_MODEL_KIND_HDR
150 Записывает в Result значение optixDenoiserCreate(Context, ModelKind, &Options, &Denoiser)
153 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302812"></a>

## FOptiXDenoiseContextImpl::ComputeMemoryResource

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 156 · function

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::ComputeMemoryResource(uint32_t OutputWidth,uint32_t OutputHeight)
```

AST · строки 156–161

```
158 Объявляет — OptixResult Result;
159 Записывает в Result значение optixDenoiserComputeMemoryResources(Denoiser, OutputWidth, OutputHeight, &Sizes)
160 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302813"></a>

## FOptiXDenoiseContextImpl::SetPreviousOutputInternalGuideLayer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 163 · function

```
void FOptiXDenoiseContextImpl::SetPreviousOutputInternalGuideLayer(const FOptiXImageData & OptiXImageData)
```

AST · строки 163–172

```
165 Записывает в GuideLayer.previousOutputInternalGuideLayer.data значение OptiXImageData.Data
166 Записывает в GuideLayer.previousOutputInternalGuideLayer.width значение OptiXImageData.Width
167 Записывает в GuideLayer.previousOutputInternalGuideLayer.height значение OptiXImageData.Height
168 Записывает в GuideLayer.previousOutputInternalGuideLayer.pixelStrideInBytes значение unsigned(Sizes.internalGuideLayerPixelSizeInBytes)
169 Записывает в GuideLayer.previousOutputInternalGuideLayer.rowStrideInBytes значение GuideLayer.previousOutputInternalGuideLayer.width * GuideLayer.previousOutputInternalGuideLayer.pixelStrideInBytes
171 Записывает в GuideLayer.previousOutputInternalGuideLayer.format значение OPTIX_PIXEL_FORMAT_INTERNAL_GUIDE_LAYER
```

<a id="sym-302814"></a>

## FOptiXDenoiseContextImpl::SetOutputInternalGuideLayer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 174 · function

```
void FOptiXDenoiseContextImpl::SetOutputInternalGuideLayer(const FOptiXImageData & OptiXImageData)
```

AST · строки 174–183

```
176 Записывает в GuideLayer.outputInternalGuideLayer.data значение OptiXImageData.Data
177 Записывает в GuideLayer.outputInternalGuideLayer.width значение OptiXImageData.Width
178 Записывает в GuideLayer.outputInternalGuideLayer.height значение OptiXImageData.Height
179 Записывает в GuideLayer.outputInternalGuideLayer.pixelStrideInBytes значение unsigned(Sizes.internalGuideLayerPixelSizeInBytes)
180 Записывает в GuideLayer.outputInternalGuideLayer.rowStrideInBytes значение GuideLayer.outputInternalGuideLayer.width * GuideLayer.outputInternalGuideLayer.pixelStrideInBytes
182 Записывает в GuideLayer.outputInternalGuideLayer.format значение OPTIX_PIXEL_FORMAT_INTERNAL_GUIDE_LAYER
```

<a id="sym-302815"></a>

## FOptiXDenoiseContextImpl::SetupDenoiser

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 185 · function

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::SetupDenoiser(CUstream CudaStream,uint32_t InputWidth,uint32_t InputHeight,CUdeviceptr State,size_t StateSizeInBytes,CUdeviceptr Scratch,size_t ScratchSizeInBytes)
```

AST · строки 185–201

```
187 Объявляет — OptixResult Result;
188 Записывает в Result значение optixDenoiserSetup( Denoiser, CudaStream, //TileWidth + 2 * CudaOverlap, //TileHeight + 2 * CudaOverlap, InputWidth, InputHeight, State, StateSizeInBytes, Scratch, ScratchSizeInBytes)
200 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302816"></a>

## FOptiXDenoiseContextImpl::SetDenoiseAlpha

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 203 · function

```
void FOptiXDenoiseContextImpl::SetDenoiseAlpha(EOptiXDenoiseAlphaMode InMode)
```

AST · строки 203–224

```
206 Объявляет — OptixDenoiserAlphaMode Mode;
208 Выбор ветви — switch (InMode)
210   Ветка EOptiXDenoiseAlphaMode::COPY
211     Записывает в Mode значение OptixDenoiserAlphaMode::OPTIX_DENOISER_ALPHA_MODE_COPY
212     Выходит из ближайшего цикла или switch — break;
213   Ветка EOptiXDenoiseAlphaMode::ALPHA_AS_AOV
214     Записывает в Mode значение OptixDenoiserAlphaMode::OPTIX_DENOISER_ALPHA_MODE_ALPHA_AS_AOV
215     Выходит из ближайшего цикла или switch — break;
216   Ветка EOptiXDenoiseAlphaMode::FULL_DENOISE_PASS
217     Записывает в Mode значение OptixDenoiserAlphaMode::OPTIX_DENOISER_ALPHA_MODE_FULL_DENOISE_PASS
218     Выходит из ближайшего цикла или switch — break;
219   Ветка default
220     Выходит из ближайшего цикла или switch — break;
223 Записывает в Params.denoiseAlpha значение Mode
```

<a id="sym-302817"></a>

## FOptiXDenoiseContextImpl::ComputeIntensity

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 226 · function

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::ComputeIntensity(CUstream CudaStream,CUdeviceptr Intensity,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

AST · строки 226–237

```
228 Объявляет — OptixResult Result = optixDenoiserComputeIntensity( Denoiser, CudaStream, &Layer.input, Intensity, CudaScratch, CudaScratchSize);
236 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302818"></a>

## FOptiXDenoiseContextImpl::ComputeAverageColor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 239 · function

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::ComputeAverageColor(CUstream CudaStream,CUdeviceptr AverageColor,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

AST · строки 239–250

```
241 Объявляет — OptixResult Result = optixDenoiserComputeAverageColor( Denoiser, CudaStream, &Layer.input, AverageColor, CudaScratch, CudaScratchSize);
249 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302819"></a>

## FOptiXDenoiseContextImpl::InvokeOptiXDenoise

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 252 · function

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::InvokeOptiXDenoise(CUstream CudaStream,CUdeviceptr CudaState,size_t CudaStateSize,uint32_t OffsetX,uint32_t OffsetY,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

AST · строки 252–269

```
254 Объявляет — OptixResult Result = optixDenoiserInvoke( Denoiser, CudaStream, &Params, CudaState, CudaStateSize, &GuideLayer, &Layer, 1u, OffsetX, // input offset x OffsetY, // input offset y CudaScratch, CudaScratchSize);
268 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302820"></a>

## FOptiXDenoiseContextImpl::InvokeOptiXDenoise

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 271 · function

```
EOptiXDenoiseResult FOptiXDenoiseContextImpl::InvokeOptiXDenoise(CUstream CudaStream,CUdeviceptr CudaState,size_t CudaStateSize,CUdeviceptr CudaScratch,size_t CudaScratchSize,uint32_t CudaOverlap,uint32_t TileWidth,uint32_t TileHeight)
```

AST · строки 271–289

```
273 Объявляет — OptixResult Result = optixUtilDenoiserInvokeTiled( Denoiser, CudaStream, &Params, CudaState, CudaStateSize, &GuideLayer, &Layer, 1u, CudaScratch, CudaScratchSize, CudaOverlap, TileWidth, TileHeight);
288 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302821"></a>

## FOptiXDenoiseContextImpl::Destroy

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 291 · function

```
void FOptiXDenoiseContextImpl::Destroy()
```

AST · строки 291–303

```
293 Если (Denoiser)
295   Вызывает optixDenoiserDestroy(Denoiser)
296   Записывает в Denoiser значение nullptr
298 Если (Context)
300   Вызывает optixDeviceContextDestroy(Context)
301   Записывает в Context значение nullptr
```

<a id="sym-302822"></a>

## FOptiXDenoiseContext::FOptiXDenoiseContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 305 · function

```
FOptiXDenoiseContext::FOptiXDenoiseContext()
```

AST · строки 305–308

```
307 Записывает в OptiXDenoiseContextImpl значение new FOptiXDenoiseContextImpl()
```

<a id="sym-302823"></a>

## FOptiXDenoiseContext::~FOptiXDenoiseContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 310 · function

```
FOptiXDenoiseContext::~FOptiXDenoiseContext()
```

AST · строки 310–317

```
312 Если (OptiXDenoiseContextImpl)
314   Операция — delete OptiXDenoiseContextImpl
315   Записывает в OptiXDenoiseContextImpl значение nullptr
```

<a id="sym-302824"></a>

## FOptiXDenoiseContext::InitOptiX

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 319 · function

```
EOptiXDenoiseResult FOptiXDenoiseContext::InitOptiX()
```

AST · строки 319–325

```
321 Объявляет — OptixResult Result;
322 Записывает в Result значение optixInit()
324 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302825"></a>

## FOptiXDenoiseContext::CreateContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 327 · function

```
EOptiXDenoiseResult FOptiXDenoiseContext::CreateContext(CUcontext CudaContext,OptiXDenoiseLogCallback LogCallBackFunction,int logCallbackLevel)
```

AST · строки 327–337

```
329 Объявляет — OptixResult Result;
330 Объявляет — OptixDeviceContextOptions DeviceContexOptions = {};
331 Записывает в DeviceContexOptions.logCallbackFunction значение (OptixLogCallback)LogCallBackFunction
332 Записывает в DeviceContexOptions.logCallbackLevel значение logCallbackLevel
334 Записывает в Result значение optixDeviceContextCreate(CudaContext, &DeviceContexOptions, &OptiXDenoiseContextImpl->Context)
336 Возвращает OptiXDenoiseResult(Result)
```

<a id="sym-302826"></a>

## FOptiXDenoiseContext::InitializeDenoiser

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 339 · function

```
EOptiXDenoiseResult FOptiXDenoiseContext::InitializeDenoiser(bool GuildNormal,bool GuildAlbedo,bool TemporalMode)
```

Возвращает результат OptiXDenoiseContextImpl->InitializeDenoiser с аргументами GuildNormal, GuildAlbedo, TemporalMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает OptiXDenoiseContextImpl->InitializeDenoiser(GuildNormal, GuildAlbedo, TemporalMode)
```

<a id="sym-302827"></a>

## FOptiXDenoiseContext::ComputeMemoryResource

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 344 · function

```
EOptiXDenoiseResult FOptiXDenoiseContext::ComputeMemoryResource(uint32_t OutputWidth,uint32_t OutputHeight)
```

Возвращает результат OptiXDenoiseContextImpl->ComputeMemoryResource с аргументами OutputWidth, OutputHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает OptiXDenoiseContextImpl->ComputeMemoryResource(OutputWidth, OutputHeight)
```

<a id="sym-302828"></a>

## FOptiXDenoiseContext::GetWithoutOverlapScratchSizeInBytes

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 349 · function

```
size_t FOptiXDenoiseContext::GetWithoutOverlapScratchSizeInBytes() const
```

AST · строки 349–353

```
351 Объявляет — OptixDenoiserSizes& Sizes = OptiXDenoiseContextImpl->Sizes;
352 Возвращает Sizes.withoutOverlapScratchSizeInBytes
```

<a id="sym-302829"></a>

## FOptiXDenoiseContext::GetWithOverlapScratchSizeInBytes

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 355 · function

```
size_t FOptiXDenoiseContext::GetWithOverlapScratchSizeInBytes() const
```

AST · строки 355–359

```
357 Объявляет — OptixDenoiserSizes& Sizes = OptiXDenoiseContextImpl->Sizes;
358 Возвращает Sizes.withOverlapScratchSizeInBytes
```

<a id="sym-302830"></a>

## FOptiXDenoiseContext::GetOverlapWindowSizeInPixels

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 361 · function

```
size_t FOptiXDenoiseContext::GetOverlapWindowSizeInPixels() const
```

AST · строки 361–365

```
363 Объявляет — OptixDenoiserSizes& Sizes = OptiXDenoiseContextImpl->Sizes;
364 Возвращает Sizes.overlapWindowSizeInPixels
```

<a id="sym-302831"></a>

## FOptiXDenoiseContext::GetStateSizeInBytes

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 367 · function

```
size_t FOptiXDenoiseContext::GetStateSizeInBytes() const
```

AST · строки 367–371

```
369 Объявляет — OptixDenoiserSizes& Sizes = OptiXDenoiseContextImpl->Sizes;
370 Возвращает Sizes.stateSizeInBytes
```

<a id="sym-302832"></a>

## FOptiXDenoiseContext::GetInternalGuideLayerPixelSizeInBytes

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 373 · function

```
size_t FOptiXDenoiseContext::GetInternalGuideLayerPixelSizeInBytes() const
```

AST · строки 373–377

```
375 Объявляет — OptixDenoiserSizes& Sizes = OptiXDenoiseContextImpl->Sizes;
376 Возвращает Sizes.internalGuideLayerPixelSizeInBytes
```

<a id="sym-302833"></a>

## FOptiXDenoiseContext::SetPreviousOutputInternalGuideLayer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 379 · function

```
void FOptiXDenoiseContext::SetPreviousOutputInternalGuideLayer(const FOptiXImageData & OptiXImageData)
```

Передаёт управление OptiXDenoiseContextImpl->SetPreviousOutputInternalGuideLayer с аргументами OptiXImageData. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает OptiXDenoiseContextImpl->SetPreviousOutputInternalGuideLayer(OptiXImageData)
```

<a id="sym-302834"></a>

## FOptiXDenoiseContext::SetOutputInternalGuideLayer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 384 · function

```
void FOptiXDenoiseContext::SetOutputInternalGuideLayer(const FOptiXImageData & OptiXImageData)
```

Передаёт управление OptiXDenoiseContextImpl->SetOutputInternalGuideLayer с аргументами OptiXImageData. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает OptiXDenoiseContextImpl->SetOutputInternalGuideLayer(OptiXImageData)
```

<a id="sym-302835"></a>

## FOptiXDenoiseContext::SetupDenoiser

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 389 · function

```
EOptiXDenoiseResult FOptiXDenoiseContext::SetupDenoiser(CUstream CudaStream,uint32_t InputWidth,uint32_t InputHeight,CUdeviceptr State,size_t StateSizeInBytes,CUdeviceptr Scratch,size_t ScratchSizeInBytes)
```

Возвращает результат OptiXDenoiseContextImpl->SetupDenoiser с аргументами CudaStream, InputWidth, InputHeight, State, StateSizeInBytes, Scratch, ScratchSizeInBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает OptiXDenoiseContextImpl->SetupDenoiser(CudaStream, InputWidth, InputHeight, State, StateSizeInBytes, Scratch, ScratchSizeInBytes)
```

<a id="sym-302836"></a>

## FOptiXDenoiseContext::SetDenoiseAlpha

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 394 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetDenoiseAlpha(EOptiXDenoiseAlphaMode Mode)
```

Границы Ctags · строки 394–398

```
396 Вызывает OptiXDenoiseContextImpl->SetDenoiseAlpha(Mode)
397 Возвращает *this
```

<a id="sym-302837"></a>

## FOptiXDenoiseContext::SetHdrIntensity

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 400 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetHdrIntensity(CUdeviceptr Intensity)
```

Границы Ctags · строки 400–404

```
402 Вызывает OptiXDenoiseContextImpl->SetHdrIntensity(Intensity)
403 Возвращает *this
```

<a id="sym-302838"></a>

## FOptiXDenoiseContext::SetHdrAverageColor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 406 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetHdrAverageColor(CUdeviceptr AverageColor)
```

Границы Ctags · строки 406–410

```
408 Вызывает OptiXDenoiseContextImpl->SetHdrAverageColor(AverageColor)
409 Возвращает *this
```

<a id="sym-302839"></a>

## FOptiXDenoiseContext::SetBlendFactor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 412 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetBlendFactor(float BlendFactor)
```

Границы Ctags · строки 412–416

```
414 Вызывает OptiXDenoiseContextImpl->SetBlendFactor(BlendFactor)
415 Возвращает *this
```

<a id="sym-302840"></a>

## FOptiXDenoiseContext::SetTemporalModeUsePreviousLayers

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 418 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetTemporalModeUsePreviousLayers(bool Use)
```

Границы Ctags · строки 418–422

```
420 Вызывает OptiXDenoiseContextImpl->SetTemporalModeUsePreviousLayers(Use)
421 Возвращает *this
```

<a id="sym-302841"></a>

## FOptiXDenoiseContext::SetLayerInput

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 424 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetLayerInput(const FOptiXImageData & OptiXImageData)
```

Границы Ctags · строки 424–428

```
426 Вызывает OptiXDenoiseContextImpl->SetLayerInput(OptiXImageData)
427 Возвращает *this
```

<a id="sym-302842"></a>

## FOptiXDenoiseContext::SetLayerOutput

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 430 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetLayerOutput(const FOptiXImageData & OptiXImageData)
```

Границы Ctags · строки 430–434

```
432 Вызывает OptiXDenoiseContextImpl->SetLayerOutput(OptiXImageData)
433 Возвращает *this
```

<a id="sym-302843"></a>

## FOptiXDenoiseContext::SetLayerPreviousOutput

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 436 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetLayerPreviousOutput(const FOptiXImageData & OptiXImageData)
```

Границы Ctags · строки 436–440

```
438 Вызывает OptiXDenoiseContextImpl->SetLayerPreviousOutput(OptiXImageData)
439 Возвращает *this
```

<a id="sym-302844"></a>

## FOptiXDenoiseContext::SetGuideLayerNormal

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 442 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetGuideLayerNormal(const FOptiXImageData & OptiXImageData)
```

Границы Ctags · строки 442–446

```
444 Вызывает OptiXDenoiseContextImpl->SetGuideLayerNormal(OptiXImageData)
445 Возвращает *this
```

<a id="sym-302845"></a>

## FOptiXDenoiseContext::SetGuideLayerAlbedo

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 448 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetGuideLayerAlbedo(const FOptiXImageData & OptiXImageData)
```

Границы Ctags · строки 448–452

```
450 Вызывает OptiXDenoiseContextImpl->SetGuideLayerAlbedo(OptiXImageData)
451 Возвращает *this
```

<a id="sym-302846"></a>

## FOptiXDenoiseContext::SetGuideLayerFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 454 · function

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetGuideLayerFlow(const FOptiXImageData & OptiXImageData)
```

Границы Ctags · строки 454–458

```
456 Вызывает OptiXDenoiseContextImpl->SetGuideLayerFlow(OptiXImageData)
457 Возвращает *this
```

<a id="sym-302847"></a>

## FOptiXDenoiseContext::ComputeIntensity

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 460 · function

```
EOptiXDenoiseResult FOptiXDenoiseContext::ComputeIntensity(CUstream CudaStream,CUdeviceptr Intensity,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

Возвращает результат OptiXDenoiseContextImpl->ComputeIntensity с аргументами CudaStream,Intensity, CudaScratch,CudaScratchSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает OptiXDenoiseContextImpl->ComputeIntensity(CudaStream,Intensity, CudaScratch,CudaScratchSize)
```

<a id="sym-302848"></a>

## FOptiXDenoiseContext::ComputeAverageColor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 465 · function

```
EOptiXDenoiseResult FOptiXDenoiseContext::ComputeAverageColor(CUstream CudaStream,CUdeviceptr AverageColor,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

Возвращает результат OptiXDenoiseContextImpl->ComputeAverageColor с аргументами CudaStream, AverageColor, CudaScratch, CudaScratchSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает OptiXDenoiseContextImpl->ComputeAverageColor(CudaStream, AverageColor, CudaScratch, CudaScratchSize)
```

<a id="sym-302849"></a>

## FOptiXDenoiseContext::InvokeOptiXDenoise

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 470 · function

```
EOptiXDenoiseResult FOptiXDenoiseContext::InvokeOptiXDenoise(CUstream CudaStream,CUdeviceptr CudaState,size_t CudaStateSize,uint32_t OffsetX,uint32_t OffsetY,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

Возвращает результат OptiXDenoiseContextImpl->InvokeOptiXDenoise с аргументами CudaStream, CudaState, CudaStateSize, OffsetX, OffsetY, CudaScratch, CudaScratchSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает OptiXDenoiseContextImpl->InvokeOptiXDenoise(CudaStream, CudaState, CudaStateSize, OffsetX, OffsetY, CudaScratch, CudaScratchSize)
```

<a id="sym-302850"></a>

## FOptiXDenoiseContext::InvokeOptiXDenoise

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 475 · function

```
EOptiXDenoiseResult FOptiXDenoiseContext::InvokeOptiXDenoise(CUstream CudaStream,CUdeviceptr CudaState,size_t CudaStateSize,CUdeviceptr CudaScratch,size_t CudaScratchSize,uint32_t CudaOverlap,uint32_t TileWidth,uint32_t TileHeight)
```

Возвращает результат OptiXDenoiseContextImpl->InvokeOptiXDenoise с аргументами CudaStream, CudaState, CudaStateSize, CudaScratch, CudaScratchSize, CudaOverlap, TileWidth, TileHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает OptiXDenoiseContextImpl->InvokeOptiXDenoise(CudaStream, CudaState, CudaStateSize, CudaScratch, CudaScratchSize, CudaOverlap, TileWidth, TileHeight)
```

<a id="sym-302851"></a>

## FOptiXDenoiseContext::Destroy

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Private/OptiXDenoiseBase.cpp, строка 480 · function

```
void FOptiXDenoiseContext::Destroy()
```

Передаёт управление OptiXDenoiseContextImpl->Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 480–483

```
482 Вызывает OptiXDenoiseContextImpl->Destroy()
```

<a id="sym-302852"></a>

## FOptiXCudaFunctionInstance::InitializeCudaModule

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 44 · prototype

```
void FOptiXCudaFunctionInstance::InitializeCudaModule()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302853"></a>

## FOptiXCudaFunctionInstance::ShutDown

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 45 · prototype

```
void FOptiXCudaFunctionInstance::ShutDown()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302854"></a>

## FOptiXCudaFunctionInstance::CopySurfaceToCudaBuffer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 47 · prototype

```
void FOptiXCudaFunctionInstance::CopySurfaceToCudaBuffer(CUsurfObject Surface,FOptiXImageData & Result,CUstream Stream,bool bIsNormalInUEViewSpace=false,float PreExposure=1.0f)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302855"></a>

## FOptiXCudaFunctionInstance::CopyCudaBufferToSurface

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 48 · prototype

```
void FOptiXCudaFunctionInstance::CopyCudaBufferToSurface(CUsurfObject Surface,const FOptiXImageData & Input,CUstream Stream)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302856"></a>

## FOptiXCudaFunctionInstance::ConvertRGBA

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 49 · prototype

```
void FOptiXCudaFunctionInstance::ConvertRGBA(unsigned char * result,const FOptiXImageData & Input,uint32_t inStrideXInBytes,CUstream Stream)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302857"></a>

## FOptiXCudaFunctionInstance::ConvertFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 50 · prototype

```
void FOptiXCudaFunctionInstance::ConvertFlow(FOptiXImageData & Output,const int16_t * flow,uint32_t outStrideXInBytes,CUstream Stream)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-302858"></a>

## FOptiXCudaFunctionList::Get

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 57 · prototype

```
FOptiXCudaFunctionList & FOptiXCudaFunctionList::Get()
```

[Разбор связанной реализации](symbols-0303.md#sym-302766)

<a id="sym-302859"></a>

## FOptiXCudaFunctionList::ShutDown

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 59 · prototype

```
void FOptiXCudaFunctionList::ShutDown()
```

[Разбор связанной реализации](symbols-0303.md#sym-302770)

<a id="sym-302860"></a>

## FOptiXCudaFunctionList::CopySurfaceToCudaBuffer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 60 · prototype

```
void FOptiXCudaFunctionList::CopySurfaceToCudaBuffer(CUsurfObject Surface,FOptiXImageData & Result,CUstream Stream,bool bIsNormalInUEViewSpace=false,float PreExposure=1.0f)
```

[Разбор связанной реализации](symbols-0303.md#sym-302771)

<a id="sym-302861"></a>

## FOptiXCudaFunctionList::CopyCudaBufferToSurface

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 61 · prototype

```
void FOptiXCudaFunctionList::CopyCudaBufferToSurface(CUsurfObject Surface,const FOptiXImageData & Input,CUstream Stream)
```

[Разбор связанной реализации](symbols-0303.md#sym-302772)

<a id="sym-302862"></a>

## FOptiXCudaFunctionList::ConvertRGBA

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 62 · prototype

```
void FOptiXCudaFunctionList::ConvertRGBA(unsigned char * result,const FOptiXImageData & Input,uint32_t inStrideXInBytes,CUstream Stream)
```

[Разбор связанной реализации](symbols-0303.md#sym-302773)

<a id="sym-302863"></a>

## FOptiXCudaFunctionList::ConvertFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 63 · prototype

```
void FOptiXCudaFunctionList::ConvertFlow(FOptiXImageData & Output,const int16_t * flow,uint32_t outStrideXInBytes,CUstream Stream)
```

[Разбор связанной реализации](symbols-0303.md#sym-302774)

<a id="sym-302864"></a>

## FOptiXCudaFunctionList::InitializeCudaModule

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 64 · prototype

```
void FOptiXCudaFunctionList::InitializeCudaModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302767)

<a id="sym-302865"></a>

## FOptiXCudaFunctionList::RegisterFunctionInstance

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 67 · function

```
bool FOptiXCudaFunctionList::RegisterFunctionInstance()
```

AST · строки 67–69

```
68 Возвращает RegisterCUDAFunctionInstance(new T())
```

<a id="sym-302866"></a>

## FOptiXCudaFunctionList::RegisterCUDAFunctionInstance

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 71 · prototype

```
bool FOptiXCudaFunctionList::RegisterCUDAFunctionInstance(FOptiXCudaFunctionInstance * InOptiXCudaFunctionInstance)
```

[Разбор связанной реализации](symbols-0303.md#sym-302768)

<a id="sym-302867"></a>

## FOptiXCudaFunctionList::GetCUDAFunctionInstance

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXCudaFunctionList.h, строка 72 · prototype

```
FOptiXCudaFunctionInstance * FOptiXCudaFunctionList::GetCUDAFunctionInstance()
```

[Разбор связанной реализации](symbols-0303.md#sym-302769)

<a id="sym-302868"></a>

## FOpticalFlowContext::FOpticalFlowContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 33 · prototype

```
FOpticalFlowContext::FOpticalFlowContext()
```

[Разбор связанной реализации](symbols-0303.md#sym-302785)

<a id="sym-302869"></a>

## FOpticalFlowContext::~FOpticalFlowContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 34 · prototype

```
FOpticalFlowContext::~FOpticalFlowContext()
```

[Разбор связанной реализации](symbols-0303.md#sym-302786)

<a id="sym-302870"></a>

## FOpticalFlowContext::Init

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 35 · prototype

```
EOptiXDenoiseResult FOpticalFlowContext::Init(CUcontext Context,CUstream Stream,unsigned int Width,unsigned int Height)
```

[Разбор связанной реализации](symbols-0303.md#sym-302787)

<a id="sym-302871"></a>

## FOpticalFlowContext::ComputeFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 36 · prototype

```
EOptiXDenoiseResult FOpticalFlowContext::ComputeFlow(FOptiXImageData & Flow,const FOptiXImageData * Input)
```

[Разбор связанной реализации](symbols-0303.md#sym-302788)

<a id="sym-302872"></a>

## FOpticalFlowContext::Destroy

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 37 · prototype

```
void FOpticalFlowContext::Destroy()
```

[Разбор связанной реализации](symbols-0303.md#sym-302789)

<a id="sym-302873"></a>

## FOptiXDenoiseContext::FOptiXDenoiseContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 47 · prototype

```
FOptiXDenoiseContext::FOptiXDenoiseContext()
```

[Разбор связанной реализации](symbols-0303.md#sym-302822)

<a id="sym-302874"></a>

## FOptiXDenoiseContext::~FOptiXDenoiseContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 48 · prototype

```
FOptiXDenoiseContext::~FOptiXDenoiseContext()
```

[Разбор связанной реализации](symbols-0303.md#sym-302823)

<a id="sym-302875"></a>

## FOptiXDenoiseContext::InitOptiX

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 50 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContext::InitOptiX()
```

[Разбор связанной реализации](symbols-0303.md#sym-302824)

<a id="sym-302876"></a>

## FOptiXDenoiseContext::CreateContext

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 51 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContext::CreateContext(CUcontext CudaContext,OptiXDenoiseLogCallback LogCallBackFunction,int logCallbackLevel)
```

[Разбор связанной реализации](symbols-0303.md#sym-302825)

<a id="sym-302877"></a>

## FOptiXDenoiseContext::InitializeDenoiser

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 53 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContext::InitializeDenoiser(bool GuildNormal,bool GuildAlbedo,bool TemporalMode)
```

[Разбор связанной реализации](symbols-0303.md#sym-302826)

<a id="sym-302878"></a>

## FOptiXDenoiseContext::ComputeMemoryResource

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 54 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContext::ComputeMemoryResource(uint32_t OutputWidth,uint32_t OutputHeight)
```

[Разбор связанной реализации](symbols-0303.md#sym-302827)

<a id="sym-302879"></a>

## FOptiXDenoiseContext::GetWithoutOverlapScratchSizeInBytes

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 56 · prototype

```
size_t FOptiXDenoiseContext::GetWithoutOverlapScratchSizeInBytes() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302828)

<a id="sym-302880"></a>

## FOptiXDenoiseContext::GetWithOverlapScratchSizeInBytes

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 57 · prototype

```
size_t FOptiXDenoiseContext::GetWithOverlapScratchSizeInBytes() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302829)

<a id="sym-302881"></a>

## FOptiXDenoiseContext::GetOverlapWindowSizeInPixels

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 58 · prototype

```
size_t FOptiXDenoiseContext::GetOverlapWindowSizeInPixels() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302830)

<a id="sym-302882"></a>

## FOptiXDenoiseContext::GetStateSizeInBytes

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 59 · prototype

```
size_t FOptiXDenoiseContext::GetStateSizeInBytes() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302831)

<a id="sym-302883"></a>

## FOptiXDenoiseContext::GetInternalGuideLayerPixelSizeInBytes

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 60 · prototype

```
size_t FOptiXDenoiseContext::GetInternalGuideLayerPixelSizeInBytes() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302832)

<a id="sym-302884"></a>

## FOptiXDenoiseContext::SetPreviousOutputInternalGuideLayer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 62 · prototype

```
void FOptiXDenoiseContext::SetPreviousOutputInternalGuideLayer(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302833)

<a id="sym-302885"></a>

## FOptiXDenoiseContext::SetOutputInternalGuideLayer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 63 · prototype

```
void FOptiXDenoiseContext::SetOutputInternalGuideLayer(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302834)

<a id="sym-302886"></a>

## FOptiXDenoiseContext::SetupDenoiser

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 65 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContext::SetupDenoiser(CUstream CudaStream,uint32_t InputWidth,uint32_t InputHeight,CUdeviceptr State,size_t StateSizeInBytes,CUdeviceptr Scratch,size_t ScratchSizeInBytes)
```

[Разбор связанной реализации](symbols-0303.md#sym-302835)

<a id="sym-302887"></a>

## FOptiXDenoiseContext::SetDenoiseAlpha

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 67 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetDenoiseAlpha(EOptiXDenoiseAlphaMode Mode)
```

[Разбор связанной реализации](symbols-0303.md#sym-302836)

<a id="sym-302888"></a>

## FOptiXDenoiseContext::SetHdrIntensity

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 68 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetHdrIntensity(CUdeviceptr Intensity)
```

[Разбор связанной реализации](symbols-0303.md#sym-302837)

<a id="sym-302889"></a>

## FOptiXDenoiseContext::SetHdrAverageColor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 69 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetHdrAverageColor(CUdeviceptr AverageColor)
```

[Разбор связанной реализации](symbols-0303.md#sym-302838)

<a id="sym-302890"></a>

## FOptiXDenoiseContext::SetBlendFactor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 70 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetBlendFactor(float BlendFactor)
```

[Разбор связанной реализации](symbols-0303.md#sym-302839)

<a id="sym-302891"></a>

## FOptiXDenoiseContext::SetTemporalModeUsePreviousLayers

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 71 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetTemporalModeUsePreviousLayers(bool Use)
```

[Разбор связанной реализации](symbols-0303.md#sym-302840)

<a id="sym-302892"></a>

## FOptiXDenoiseContext::SetLayerInput

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 73 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetLayerInput(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302841)

<a id="sym-302893"></a>

## FOptiXDenoiseContext::SetLayerOutput

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 74 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetLayerOutput(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302842)

<a id="sym-302894"></a>

## FOptiXDenoiseContext::SetLayerPreviousOutput

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 75 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetLayerPreviousOutput(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302843)

<a id="sym-302895"></a>

## FOptiXDenoiseContext::SetGuideLayerNormal

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 77 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetGuideLayerNormal(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302844)

<a id="sym-302896"></a>

## FOptiXDenoiseContext::SetGuideLayerAlbedo

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 78 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetGuideLayerAlbedo(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302845)

<a id="sym-302897"></a>

## FOptiXDenoiseContext::SetGuideLayerFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 79 · prototype

```
FOptiXDenoiseContext & FOptiXDenoiseContext::SetGuideLayerFlow(const FOptiXImageData & OptiXImageData)
```

[Разбор связанной реализации](symbols-0303.md#sym-302846)

<a id="sym-302898"></a>

## FOptiXDenoiseContext::ComputeIntensity

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 81 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContext::ComputeIntensity(CUstream CudaStream,CUdeviceptr Intensity,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

[Разбор связанной реализации](symbols-0303.md#sym-302847)

<a id="sym-302899"></a>

## FOptiXDenoiseContext::ComputeAverageColor

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 82 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContext::ComputeAverageColor(CUstream CudaStream,CUdeviceptr AverageColor,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

[Разбор связанной реализации](symbols-0303.md#sym-302848)

<a id="sym-302900"></a>

## FOptiXDenoiseContext::InvokeOptiXDenoise

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 83 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContext::InvokeOptiXDenoise(CUstream CudaStream,CUdeviceptr CudaState,size_t CudaStateSize,uint32_t OffsetX,uint32_t OffsetY,CUdeviceptr CudaScratch,size_t CudaScratchSize)
```

[Разбор связанной реализации](symbols-0303.md#sym-302849)

<a id="sym-302901"></a>

## FOptiXDenoiseContext::InvokeOptiXDenoise

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 84 · prototype

```
EOptiXDenoiseResult FOptiXDenoiseContext::InvokeOptiXDenoise(CUstream CudaStream,CUdeviceptr CudaState,size_t CudaStateSize,CUdeviceptr CudaScratch,size_t CudaScratchSize,uint32_t CudaOverlap,uint32_t TileWidth,uint32_t TileHeight)
```

[Разбор связанной реализации](symbols-0303.md#sym-302850)

<a id="sym-302902"></a>

## FOptiXDenoiseContext::Destroy

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiseBase.h, строка 86 · prototype

```
void FOptiXDenoiseContext::Destroy()
```

[Разбор связанной реализации](symbols-0303.md#sym-302851)

<a id="sym-302903"></a>

## FOptiXDenoiserFunctionInstance::FOptiXDenoiserFunctionInstance

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 26 · function

```
FOptiXDenoiserFunctionInstance::FOptiXDenoiserFunctionInstance()
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-302904"></a>

## FOptiXDenoiserFunctionInstance::~FOptiXDenoiserFunctionInstance

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 31 · function

```
FOptiXDenoiserFunctionInstance::~FOptiXDenoiserFunctionInstance()
```

Передаёт управление ShutDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает ShutDown()
```

<a id="sym-302905"></a>

## FOptiXDenoiserFunctionInstance::InitializeCudaModule

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 36 · function

```
void FOptiXDenoiserFunctionInstance::InitializeCudaModule()
```

AST · строки 36–68

```
39 Если (OptixWrapperModule)
41   Завершает вызов без значения
44 Объявляет — FString OptiXDenoiserFunctionInstancePTX;
46 Записывает в PTXFilePathDirectory значение IPluginManager::Get().FindPlugin(TEXT("OptixDenoise"))->GetBaseDir()
48 Объявляет — FString OptiXDenoiserFunctionInstancePTXFileName = PTXFilePathDirectory + TEXT("/Source/ThirdParty/OptiXDenoiseBase/lib/OptiXDenoiserFunctionList.ptx");
51 Объявляет — uint32 ReadFlags = 0;
52 Если (!FFileHelper::LoadFileToString(OptiXDenoiserFunctionInstancePTX, *OptiXDenoiserFunctionInstancePTXFileName, FFileHelper::EHashOptions::None, ReadFlags))
54   Вызывает UE_LOGF(LogOptiXDenoise, Error, "Failed to load PTX file : %ls", *OptiXDenoiserFunctionInstancePTXFileName)
58 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext())
60 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuModuleLoadData(&OptixWrapperModule, TCHAR_TO_ANSI(*OptiXDenoiserFunctionInstancePTX)))
62 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuModuleGetFunction(&CopySurfaceToCudaBufferKernel, OptixWrapperModule, "_Z21k_CopySurfaceToBuffery17FFloatWriteAccessbf"))
63 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuModuleGetFunction(&CopyCudaBufferToSurfaceKernel, OptixWrapperModule, "_Z21k_CopyBufferToSurfacey16FFloatReadAccess"))
64 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuModuleGetFunction(&ConvertRGBAKernel, OptixWrapperModule, "_Z13k_ConvertRGBAPh16FFloatReadAccessi"))
65 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuModuleGetFunction(&ConvertFlowKernel, OptixWrapperModule, "_Z13k_ConvertFlow17FFloatWriteAccessPKsi"))
67 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302906"></a>

## FOptiXDenoiserFunctionInstance::ShutDown

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 70 · function

```
void FOptiXDenoiserFunctionInstance::ShutDown()
```

AST · строки 70–79

```
72 Если (OptixWrapperModule)
74   Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext())
75   Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuModuleUnload(OptixWrapperModule))
76   Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
77   Записывает в OptixWrapperModule значение nullptr
```

<a id="sym-302907"></a>

## FOptiXDenoiserFunctionInstance::FFloatReadAccess::FFloatReadAccess

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 87 · function

```
FOptiXDenoiserFunctionInstance::FFloatReadAccess::FFloatReadAccess(const FOptiXImageData & InImage)
```

AST · строки 87–93

```
88 Инициализирует — : Image(InImage) , PixelStrideInBytes(InImage.PixelStrideInBytes) , HalfFloat (InImage.Format == EOptiXImageFormat::CUDA_FloatRGBA)
92 Вызывает check(PixelStrideInBytes)
```

<a id="sym-302908"></a>

## FOptiXDenoiserFunctionInstance::FFloatWriteAccess::FFloatWriteAccess

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 101 · function

```
FOptiXDenoiserFunctionInstance::FFloatWriteAccess::FFloatWriteAccess(const FOptiXImageData & InImage)
```

AST · строки 101–104

```
102 Инициализирует — : Image(InImage) , PixelStrideInBytes(InImage.PixelStrideInBytes) , HalfFloat(InImage.Format == EOptiXImageFormat::CUDA_FloatRGBA)
104 Пустое тело функции.
```

<a id="sym-302909"></a>

## FOptiXDenoiserFunctionInstance::CopySurfaceToCudaBuffer

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 110 · function

```
void FOptiXDenoiserFunctionInstance::CopySurfaceToCudaBuffer(TSurfaceObject Surface,FOptiXImageData & Result,CUstream Stream,bool bIsNormalInUEViewSpace=false,float PreExposure=1.0f)
```

AST · строки 110–141

```
118 Вызывает check(Surface)
119 Вызывает check(Result.Data)
121 Объявляет — FFloatWriteAccess WriteAccess(Result);
123 Объявляет — uint32 BlockSize = 32;
124 Объявляет — FIntVector Grid = FIntVector( (Result.Width + BlockSize - 1) / BlockSize, (Result.Height + BlockSize - 1) / BlockSize, 1);
129 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext()))
131 Объявляет — void* Args[] = { &Surface, &WriteAccess, &bIsNormalInUEViewSpace, &PreExposure};
133 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuLaunchKernel(CopySurfaceToCudaBufferKernel, Grid.X, Grid.Y, Grid.Z, BlockSize, BlockSize, 1, 0, Stream, Args, NULL))
139 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302910"></a>

## FOptiXDenoiserFunctionInstance::CopyCudaBufferToSurface

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 142 · function

```
void FOptiXDenoiserFunctionInstance::CopyCudaBufferToSurface(TSurfaceObject Surface,const FOptiXImageData & Input,CUstream Stream)
```

AST · строки 142–169

```
150 Объявляет — FFloatReadAccess ReadAccess(Input);
152 Объявляет — uint32 BlockSize = 32;
153 Объявляет — FIntVector Grid = FIntVector( (Input.Width + BlockSize - 1) / BlockSize, (Input.Height + BlockSize - 1) / BlockSize, 1);
158 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext()))
160 Объявляет — void* Args[] = { &Surface, &ReadAccess };
162 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuLaunchKernel(CopyCudaBufferToSurfaceKernel, Grid.X, Grid.Y, Grid.Z, BlockSize, BlockSize, 1, 0, Stream, Args, NULL))
168 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302911"></a>

## FOptiXDenoiserFunctionInstance::ConvertRGBA

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 171 · function

```
void FOptiXDenoiserFunctionInstance::ConvertRGBA(unsigned char * result,const FOptiXImageData & Input,uint32_t inStrideXInBytes,CUstream Stream)
```

AST · строки 171–191

```
173 Объявляет — FFloatReadAccess ReadAccess(Input);
174 Объявляет — void* Args[] = { &result, &ReadAccess, &inStrideXInBytes };
176 Объявляет — uint32 BlockSize = 32;
177 Объявляет — FIntVector Grid = FIntVector( (Input.Width + BlockSize - 1) / BlockSize, (Input.Height + BlockSize - 1) / BlockSize, 1);
182 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext())
184 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuLaunchKernel(ConvertRGBAKernel, Grid.X, Grid.Y, Grid.Z, BlockSize, BlockSize, 1, 0, Stream, Args, NULL))
190 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302912"></a>

## FOptiXDenoiserFunctionInstance::ConvertFlow

Plugins/Experimental/OptiXDenoise/Source/ThirdParty/OptiXDenoiseBase/Public/OptiXDenoiserFunctionList.h, строка 193 · function

```
void FOptiXDenoiserFunctionInstance::ConvertFlow(FOptiXImageData & Output,const int16_t * flow,uint32_t outStrideXInBytes,CUstream Stream)
```

AST · строки 193–213

```
195 Объявляет — FFloatWriteAccess Result(Output);
196 Объявляет — void* Args[] = { &Result, &flow, &outStrideXInBytes };
198 Объявляет — uint32 BlockSize = 32;
199 Объявляет — FIntVector Grid = FIntVector( (Output.Width + BlockSize - 1) / BlockSize, (Output.Height + BlockSize - 1) / BlockSize, 1);
204 Вызывает FCUDAModule::CUDA().cuCtxPushCurrent(FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").GetCudaContext())
206 Вызывает CUDA_CHECK(FCUDAModule::CUDA().cuLaunchKernel(ConvertFlowKernel, Grid.X, Grid.Y, Grid.Z, BlockSize, BlockSize, 1, 0, Stream, Args, NULL))
212 Вызывает FCUDAModule::CUDA().cuCtxPopCurrent(NULL)
```

<a id="sym-302913"></a>

## FPCGBiomeCoreModule::StartupModule

Plugins/Experimental/PCGBiomeCore/Source/PCGBiomeCore/Private/PCGBiomeCore.cpp, строка 7 · function

```
void FPCGBiomeCoreModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-302914"></a>

## FPCGBiomeCoreModule::ShutdownModule

Plugins/Experimental/PCGBiomeCore/Source/PCGBiomeCore/Private/PCGBiomeCore.cpp, строка 12 · function

```
void FPCGBiomeCoreModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-302915"></a>

## FPCGBiomeCoreModule::StartupModule

Plugins/Experimental/PCGBiomeCore/Source/PCGBiomeCore/Public/PCGBiomeCore.h, строка 13 · prototype

```
void FPCGBiomeCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302913)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-302916"></a>

## FPCGBiomeCoreModule::ShutdownModule

Plugins/Experimental/PCGBiomeCore/Source/PCGBiomeCore/Public/PCGBiomeCore.h, строка 14 · prototype

```
void FPCGBiomeCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302914)

<a id="sym-302917"></a>

## UPCGManagedFastGeoContainer::Release

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Components/PCGManagedFastGeoContainer.cpp, строка 7 · function

```
bool UPCGManagedFastGeoContainer::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 7–19

```
9 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGManagedFastGeoContainer::Release)
11 Если (FastGeo)
13   Вызывает UFastGeoContainer::DestroyRuntime(FastGeo)
14   Записывает в FastGeo значение nullptr
18 Возвращает true
```

<a id="sym-302918"></a>

## UPCGManagedFastGeoContainer::Release

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Components/PCGManagedFastGeoContainer.h, строка 20 · prototype

```
bool UPCGManagedFastGeoContainer::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0303.md#sym-302917)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-302919"></a>

## UPCGManagedFastGeoContainer::ReleaseOnTeardown

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Components/PCGManagedFastGeoContainer.h, строка 21 · function

```
bool UPCGManagedFastGeoContainer::ReleaseOnTeardown() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-302920"></a>

## UPCGManagedFastGeoContainer::SetFastGeoContainer

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Components/PCGManagedFastGeoContainer.h, строка 24 · function

```
void UPCGManagedFastGeoContainer::SetFastGeoContainer(UFastGeoContainer * InFastGeo)
```

Выполняет присваивание FastGeo из InFastGeo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в FastGeo значение InFastGeo
```

<a id="sym-302921"></a>

## UPCGManagedFastGeoContainer::SetObjectReferences

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Components/PCGManagedFastGeoContainer.h, строка 27 · function

```
void UPCGManagedFastGeoContainer::SetObjectReferences(TArray<TObjectPtr<UObject>> && InObjectReferences)
```

AST · строки 27–27

```
27 Записывает в ObjectReferences значение MoveTemp(InObjectReferences)
```

<a id="sym-302922"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::IsRenderStateCreated

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 17 · function

```
bool FPCGPrimitiveFactoryFastGeoPISMC::IsRenderStateCreated() const
```

AST · строки 17–40

```
19 Если (Components.IsEmpty())
21   Возвращает true
25 Если (!*bFastGeoRegistered)
27   Возвращает false
30 Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < GetNumPrimitives(); ++PrimitiveIndex)
32   Объявляет — FPrimitiveSceneProxy* SceneProxy = GetSceneProxy(PrimitiveIndex);
33   Если (!SceneProxy || !SceneProxy->GetPrimitiveSceneInfo() || SceneProxy->GetPrimitiveSceneInfo()->GetInstanceSceneDataOffset() == -1)
35     Возвращает false
39 Возвращает true
```

<a id="sym-302923"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::IsAnyRenderStateDirty

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 42 · function

```
bool FPCGPrimitiveFactoryFastGeoPISMC::IsAnyRenderStateDirty() const
```

AST · строки 42–61

```
44 Если (!*bFastGeoRegistered)
46   Возвращает false
49 Перебор — for (const FWeakFastGeoComponent& WeakComp : Components)
51   Если (FFastGeoPrimitiveComponent* Comp = static_cast<FFastGeoPrimitiveComponent*>(WeakComp.Get()))
53     Если (Comp->IsRenderStateDirty())
55       Возвращает true
60 Возвращает false
```

<a id="sym-302924"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::GetSceneProxy

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 63 · function

```
FPrimitiveSceneProxy * FPCGPrimitiveFactoryFastGeoPISMC::GetSceneProxy(int32 InPrimitiveIndex) const
```

AST · строки 63–73

```
65 Если (ensure(Components.IsValidIndex(InPrimitiveIndex)) && Components[InPrimitiveIndex].Get())
67   Возвращает static_cast<FFastGeoPrimitiveComponent*>(Components[InPrimitiveIndex].Get())->GetSceneProxy()
69 Иначе
71   Возвращает nullptr
```

<a id="sym-302925"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::GetNumInstances

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 75 · function

```
int32 FPCGPrimitiveFactoryFastGeoPISMC::GetNumInstances(int32 InPrimitiveIndex,int32 InCellID) const
```

AST · строки 75–89

```
77 Если (ensure(PrimitiveInfos.IsValidIndex(InPrimitiveIndex)))
79   Перебор — for (const FPCGInstanceRange& PrimitiveInfo : PrimitiveInfos[InPrimitiveIndex].InstanceRanges)
81     Если (PrimitiveInfo.GetCellID() == InCellID)
83       Возвращает PrimitiveInfo.GetNumInstances()
88 Возвращает 0
```

<a id="sym-302926"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::GetNumInstancesTotal

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 91 · function

```
int32 FPCGPrimitiveFactoryFastGeoPISMC::GetNumInstancesTotal(int32 InPrimitiveIndex) const
```

AST · строки 91–104

```
93 Объявляет — int32 NumInstances = 0;
95 Если (ensure(PrimitiveInfos.IsValidIndex(InPrimitiveIndex)))
97   Перебор — for (const FPCGInstanceRange& PrimitiveInfo : PrimitiveInfos[InPrimitiveIndex].InstanceRanges)
99     Обновляет NumInstances операцией += с PrimitiveInfo.GetNumInstances()
103 Возвращает NumInstances
```

<a id="sym-302927"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::Initialize

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 106 · function

```
void FPCGPrimitiveFactoryFastGeoPISMC::Initialize(FParameters && InParameters)
```

AST · строки 106–110

```
108 Записывает в PrimitiveInfos значение MoveTemp(InParameters.PrimitiveInfos)
109 Записывает в CustomPrimitiveData значение MoveTemp(InParameters.CustomPrimitiveData)
```

<a id="sym-302928"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::Create

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 112 · function

```
bool FPCGPrimitiveFactoryFastGeoPISMC::Create(FPCGContext * InContext)
```

AST · строки 112–202

```
114 Объявляет — IPCGGraphExecutionSource* ExecutionSource = InContext->ExecutionSource.Get();
115 Если (!ExecutionSource)
117   Возвращает true
120 Объявляет — UWorld* World = ExecutionSource->GetExecutionState().GetWorld();
122 Объявляет — AActor* HitProxyTargetActor = nullptr;
123 Ветка препроцессора — #if WITH_EDITOR
124   Записывает в HitProxyTargetActor значение ExecutionSource->GetExecutionState().GetTypedTarget<AActor>()
127   Если (!HitProxyTargetActor)
129     Если (IPCGGraphExecutionSource* OriginalSource = ExecutionSource->GetExecutionState().GetOriginalSource())
131       Записывает в HitProxyTargetActor значение OriginalSource->GetExecutionState().GetTypedTarget<AActor>()
136 Объявляет — const FString DebugName = ExecutionSource->GetExecutionState().GetDebugName();
137 Объявляет — const int32 NumToCreate = FMath::Min(PrimitiveInfos.Num(), PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER);
138 Объявляет — const FBox ExecutionBounds = ExecutionSource->GetExecutionState().GetBounds();
140 Вызывает MeshBounds.SetNumUninitialized(NumToCreate)
142 Объявляет — FFastGeoCreateRuntimeResult Result = UFastGeoContainer::CreateRuntime(World, *FString::Printf(TEXT("PCG_%s"), *DebugName), [this, NumToCreate, HitProxyTargetActor, &ExecutionBounds](FFastGeoComponentCluster& InCluster) { for (int32 DescIndex = 0; DescIndex < NumToCreate; ++DescIndex) { FPCGPrimitiveInfo& PrimitiveInfo = PrimitiveInfos[DescIndex]; FPCGProceduralISMComponentDescriptor& Desc = PrimitiveInfo.Descriptor; TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> SpatialHashes; FBox BoundsOfAllCells(EForceInit::ForceInit); PopulateHashes(PrimitiveInfo, ExecutionBounds, SpatialHashes, BoundsOfAllCells); if (BoundsOfAllCells.IsValid) { Desc.WorldBounds = Desc.WorldBounds.Overlap(BoundsOfAllCells); } FFastGeoProceduralISMComponent& FastGeoComponent = static_cast<FFastGeoProceduralISMComponent&>(InCluster.AddComponent(FFastGeoProceduralISMComponent::Type)); FastGeoComponent.InitializeFromComponentDescriptor(Desc); FastGeoComponent.SetCustomPrimitiveData(CustomPrimitiveData.GetViewForIndex(DescIndex)); FastGeoComponent.SetSpatialHashes(MoveTemp(SpatialHashes)); #if WITH_EDITOR FastGeoComponent.SetHitProxyTargetActor(HitProxyTargetActor); #endif MeshBounds[DescIndex] = Desc.StaticMesh->GetBoundingBox(); } ensure(InCluster.HasComponents()); }, /*bCollectReferences=*/false);
172 Если (!Result.Container)
174   Вызывает UE_LOGF(LogPCG, Error, "Failed to create a runtime FastGeoContainer, geometry will not be created.")
175   Возвращает true
178 Записывает в *bFastGeoRegistered значение Result.Container->IsFullyRegistered()
179 Если (!*bFastGeoRegistered)
181   Вызывает Result.Container->GetOnRegistered().AddLambda([Flag = bFastGeoRegistered]() { *Flag = true; })
184 Цикл — for (int32 Index = 0; Index < Result.Components.Num(); ++Index)
186   Вызывает check(PrimitiveInfos.IsValidIndex(Index))
187   Вызывает Components.Add(Result.Components[Index])
188   Вызывает InstanceCounts.Add(PrimitiveInfos[Index].Descriptor.NumInstances)
191 Объявляет — UPCGManagedFastGeoContainer* ManagedPrimitives = FPCGContext::NewObject_AnyThread<UPCGManagedFastGeoContainer>(InContext, Cast<UObject>(ExecutionSource));
192 Вызывает ManagedPrimitives->SetFastGeoContainer(Result.Container)
193 Вызывает ManagedPrimitives->SetObjectReferences(CollectObjectReferences())
195 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(ExecutionSource);
196 Если (ensure(ContainerHelper.IsValid()))
198   Вызывает ContainerHelper.AddManagedResource(ManagedPrimitives)
201 Возвращает true
```

<a id="sym-302929"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::Create::__anon7902d5750102

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 143 · function

```
FPCGPrimitiveFactoryFastGeoPISMC::Create::__anon7902d5750102(FFastGeoComponentCluster& InCluster)
```

Лямбда AST · строки 143–170

```
142 Захват лямбды — [this, NumToCreate, HitProxyTargetActor, &ExecutionBounds]
144 Цикл — for (int32 DescIndex = 0; DescIndex < NumToCreate; ++DescIndex)
146   Объявляет — FPCGPrimitiveInfo& PrimitiveInfo = PrimitiveInfos[DescIndex];
147   Объявляет — FPCGProceduralISMComponentDescriptor& Desc = PrimitiveInfo.Descriptor;
149   Объявляет — TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> SpatialHashes;
150   Объявляет — FBox BoundsOfAllCells(EForceInit::ForceInit);
152   Вызывает PopulateHashes(PrimitiveInfo, ExecutionBounds, SpatialHashes, BoundsOfAllCells)
154   Если (BoundsOfAllCells.IsValid)
156     Записывает в Desc.WorldBounds значение Desc.WorldBounds.Overlap(BoundsOfAllCells)
159   Объявляет — FFastGeoProceduralISMComponent& FastGeoComponent = static_cast<FFastGeoProceduralISMComponent&>(InCluster.AddComponent(FFastGeoProceduralISMComponent::Type));
160   Вызывает FastGeoComponent.InitializeFromComponentDescriptor(Desc)
161   Вызывает FastGeoComponent.SetCustomPrimitiveData(CustomPrimitiveData.GetViewForIndex(DescIndex))
162   Вызывает FastGeoComponent.SetSpatialHashes(MoveTemp(SpatialHashes))
163   Ветка препроцессора — #if WITH_EDITOR
164     Вызывает FastGeoComponent.SetHitProxyTargetActor(HitProxyTargetActor)
166   Записывает в MeshBounds[DescIndex] значение Desc.StaticMesh->GetBoundingBox()
169 Вызывает ensure(InCluster.HasComponents())
```

<a id="sym-302930"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::Create::__anon7902d5750202

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 181 · function

```
FPCGPrimitiveFactoryFastGeoPISMC::Create::__anon7902d5750202()
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [Flag = bFastGeoRegistered]
181 Записывает в *Flag значение true
```

<a id="sym-302931"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::GetMeshBounds

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 204 · function

```
FBox FPCGPrimitiveFactoryFastGeoPISMC::GetMeshBounds(int32 InPrimitiveIndex) const
```

AST · строки 204–207

```
206 Возвращает ensure(MeshBounds.IsValidIndex(InPrimitiveIndex)) ? MeshBounds[InPrimitiveIndex] : FBox()
```

<a id="sym-302932"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::CollectObjectReferences

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.cpp, строка 209 · function

```
TArray<TObjectPtr<UObject>> FPCGPrimitiveFactoryFastGeoPISMC::CollectObjectReferences()
```

AST · строки 209–229

```
211 Объявляет — TArray<TObjectPtr<UObject>> ObjectReferences;
212 Вызывает ObjectReferences.Reserve(PrimitiveInfos.Num() * 4)
214 Перебор — for (const FPCGPrimitiveInfo& PrimitiveInfo : PrimitiveInfos)
216   Объявляет — const FPCGProceduralISMComponentDescriptor& Descriptor = PrimitiveInfo.Descriptor;
218   Вызывает ObjectReferences.Add(Descriptor.StaticMesh.Get())
220   Если (Descriptor.OverlayMaterial)
222     Вызывает ObjectReferences.Add(Descriptor.OverlayMaterial)
225   Вызывает ObjectReferences.Append(Descriptor.OverrideMaterials)
228 Возвращает ObjectReferences
```

<a id="sym-302933"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::IsRenderStateCreated

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 19 · prototype

```
bool FPCGPrimitiveFactoryFastGeoPISMC::IsRenderStateCreated() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302922)

Комментарий исходника

```
~ Begin IPCGRuntimePrimitiveFactory interface
```

<a id="sym-302934"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::GetNumPrimitives

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 20 · function

```
int32 FPCGPrimitiveFactoryFastGeoPISMC::GetNumPrimitives() const
```

Возвращает результат Components.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает Components.Num()
```

<a id="sym-302935"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::GetSceneProxy

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 21 · prototype

```
FPrimitiveSceneProxy * FPCGPrimitiveFactoryFastGeoPISMC::GetSceneProxy(int32 InPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302924)

<a id="sym-302936"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::IsPrimitiveValid

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 22 · function

```
bool FPCGPrimitiveFactoryFastGeoPISMC::IsPrimitiveValid(int32 InPrimitiveIndex) const
```

AST · строки 22–22

```
22 Возвращает Components.IsValidIndex(InPrimitiveIndex) && Components[InPrimitiveIndex].Get() != nullptr
```

<a id="sym-302937"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::GetNumInstances

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 23 · prototype

```
int32 FPCGPrimitiveFactoryFastGeoPISMC::GetNumInstances(int32 InPrimitiveIndex,int32 InCellID) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302925)

<a id="sym-302938"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::GetNumInstancesTotal

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 24 · prototype

```
int32 FPCGPrimitiveFactoryFastGeoPISMC::GetNumInstancesTotal(int32 InPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302926)

<a id="sym-302939"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::IsAnyRenderStateDirty

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 25 · prototype

```
bool FPCGPrimitiveFactoryFastGeoPISMC::IsAnyRenderStateDirty() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302923)

<a id="sym-302940"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::Initialize

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 29 · prototype

```
void FPCGPrimitiveFactoryFastGeoPISMC::Initialize(FParameters && InParameters)
```

[Разбор связанной реализации](symbols-0303.md#sym-302927)

Комментарий исходника

```
~ Begin IPCGPrimitiveFactoryISMBase interface
```

<a id="sym-302941"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::Create

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 30 · prototype

```
bool FPCGPrimitiveFactoryFastGeoPISMC::Create(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0303.md#sym-302928)

<a id="sym-302942"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::GetMeshBounds

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 31 · prototype

```
FBox FPCGPrimitiveFactoryFastGeoPISMC::GetMeshBounds(int32 InPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302931)

<a id="sym-302943"></a>

## FPCGPrimitiveFactoryFastGeoPISMC::CollectObjectReferences

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/Compute/PrimitiveFactories/PCGPrimitiveFactoryFastGeoPISMC.h, строка 35 · prototype

```
TArray<TObjectPtr<UObject>> FPCGPrimitiveFactoryFastGeoPISMC::CollectObjectReferences()
```

[Разбор связанной реализации](symbols-0303.md#sym-302932)

<a id="sym-302944"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/PCGFastGeoInteropModule.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FPCGFastGeoInteropModule,PCGFastGeoInterop)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-302945"></a>

## FPCGFastGeoInteropModule::StartupModule

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/PCGFastGeoInteropModule.cpp, строка 15 · function

```
void FPCGFastGeoInteropModule::StartupModule()
```

AST · строки 15–25

```
17 Вызывает PCGPrimitiveFactoryHelpers::Private::SetupFastGeoPrimitiveFactory([]() { return MakeShared<FPCGPrimitiveFactoryFastGeoPISMC>(); })
22 Ветка препроцессора — #if WITH_EDITOR
23   Вызывает UFastGeoWorldSubsystem::ComponentsPreRecreateEvent.AddRaw(this, &FPCGFastGeoInteropModule::OnFastGeoComponentsPreRecreate)
```

<a id="sym-302946"></a>

## FPCGFastGeoInteropModule::StartupModule::__anon2a93387b0102

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/PCGFastGeoInteropModule.cpp, строка 18 · function

```
FPCGFastGeoInteropModule::StartupModule::__anon2a93387b0102()
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — []
19 Возвращает MakeShared<FPCGPrimitiveFactoryFastGeoPISMC>()
```

<a id="sym-302947"></a>

## FPCGFastGeoInteropModule::ShutdownModule

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/PCGFastGeoInteropModule.cpp, строка 27 · function

```
void FPCGFastGeoInteropModule::ShutdownModule()
```

AST · строки 27–34

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Вызывает UFastGeoWorldSubsystem::ComponentsPreRecreateEvent.RemoveAll(this)
33 Вызывает PCGPrimitiveFactoryHelpers::Private::ResetFastGeoPrimitiveFactory()
```

<a id="sym-302948"></a>

## FPCGFastGeoInteropModule::OnFastGeoComponentsPreRecreate

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Private/PCGFastGeoInteropModule.cpp, строка 37 · function

```
void FPCGFastGeoInteropModule::OnFastGeoComponentsPreRecreate(const TArray<FFastGeoRegisteredComponent> & InComponents) const
```

AST · строки 37–44

```
39 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
42   Вызывает PCGSubsystem->DirtyRuntimeGenExecutionSources(EPCGChangeType::None, ERuntimeGenRefreshReason::RenderStateRefresh)
```

<a id="sym-302949"></a>

## FPCGFastGeoInteropModule::StartupModule

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Public/PCGFastGeoInteropModule.h, строка 13 · prototype

```
void FPCGFastGeoInteropModule::StartupModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302945)

Комментарий исходника

```
~ IModuleInterface implementation
```

<a id="sym-302950"></a>

## FPCGFastGeoInteropModule::ShutdownModule

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Public/PCGFastGeoInteropModule.h, строка 14 · prototype

```
void FPCGFastGeoInteropModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0303.md#sym-302947)

<a id="sym-302951"></a>

## FPCGFastGeoInteropModule::SupportsDynamicReloading

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Public/PCGFastGeoInteropModule.h, строка 15 · function

```
bool FPCGFastGeoInteropModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-302952"></a>

## FPCGFastGeoInteropModule::OnFastGeoComponentsPreRecreate

Plugins/Experimental/PCGInterops/PCGFastGeoInterop/Source/PCGFastGeoInterop/Public/PCGFastGeoInteropModule.h, строка 19 · prototype

```
void FPCGFastGeoInteropModule::OnFastGeoComponentsPreRecreate(const TArray<struct FFastGeoRegisteredComponent> & InComponents) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302948)

<a id="sym-302953"></a>

## UPCGSpawnInstancedActorsSettings::CreateElement

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/Elements/PCGSpawnInstanceActors.cpp, строка 19 · function

```
FPCGElementPtr UPCGSpawnInstancedActorsSettings::CreateElement() const
```

AST · строки 19–22

```
21 Возвращает MakeShared<FPCGSpawnInstancedActorsElement>()
```

<a id="sym-302954"></a>

## UPCGSpawnInstancedActorsSettings::OutputPinProperties

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/Elements/PCGSpawnInstanceActors.cpp, строка 24 · function

```
TArray<FPCGPinProperties> UPCGSpawnInstancedActorsSettings::OutputPinProperties() const
```

AST · строки 24–31

```
26 Объявляет — TArray<FPCGPinProperties> PinProperties;
27 Объявляет — FPCGPinProperties& DependencyPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true);
28 Записывает в DependencyPin.Usage значение EPCGPinUsage::DependencyOnly
30 Возвращает PinProperties
```

<a id="sym-302955"></a>

## UPCGSpawnInstancedActorsSettings::GetNodeTooltipText

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/Elements/PCGSpawnInstanceActors.cpp, строка 34 · function

```
FText UPCGSpawnInstancedActorsSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "SpawnInstancedActorsNodeTooltip", "Spawns instanced actors from the input data. Note that the actor classes should be previously registered and that this node does not work at runtime.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("SpawnInstancedActorsNodeTooltip", "Spawns instanced actors from the input data. Note that the actor classes should be previously registered and that this node does not work at runtime.")
```

<a id="sym-302956"></a>

## FPCGSpawnInstancedActorsElement::ExecuteInternal

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/Elements/PCGSpawnInstanceActors.cpp, строка 40 · function

```
bool FPCGSpawnInstancedActorsElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 40–151

```
42 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpawnInstancedActorsElement::Execute)
43 Ветка препроцессора — #if WITH_EDITOR
44   Вызывает check(Context)
46   Объявляет — const UPCGSpawnInstancedActorsSettings* Settings = Context->GetInputSettings<UPCGSpawnInstancedActorsSettings>();
47   Вызывает check(Settings)
49   Если (PCGHelpers::IsRuntimeOrPIE())
51     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("CannotSpawnInstancedActorsAtRuntime", "It is not currently supported to spawn instanced actors at runtime."), Context)
52     Возвращает true
55   Объявляет — TSubclassOf<AActor> ActorSubclass = Settings->ActorClass;
57   Объявляет — UWorld* World = Context->ExecutionSource.Get() ? Context->ExecutionSource->GetExecutionState().GetWorld() : nullptr;
58   Объявляет — UInstancedActorsSubsystem* IASubsystem = World ? UInstancedActorsSubsystem::Get(World) : nullptr;
60   Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(Context->ExecutionSource.Get());
62   Если (!IASubsystem || !SourceComponent)
64     Возвращает true
68   Если (!Settings->bSpawnByAttribute && !ActorSubclass)
70     Если (!Settings->bMuteOnEmptyClass)
72       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidActorSubclass", "Invalid actor subclass, nothing will be spawned."), Context)
75     Возвращает true
78   Объявляет — TArray<FSoftClassPath> ActorClassPaths;
79   Объявляет — TMap<FSoftClassPath, TSubclassOf<AActor>> ActorClassesMap;
80   Объявляет — const bool bUseActorClassesMap = Settings->bSpawnByAttribute;
82   Объявляет — TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
83   Объявляет — TArray<FInstancedActorsInstanceHandle> Handles;
85   Перебор — for (const FPCGTaggedData& Input : Inputs)
87     Объявляет — const UPCGBasePointData* Data = Cast<UPCGBasePointData>(Input.Data);
89     Если (!Data)
91       Переходит к следующей итерации — continue;
94     Объявляет — const FPCGAttributePropertyInputSelector Selector = Settings->SpawnAttributeSelector.CopyAndFixLast(Data);
95     Вызывает ActorClassPaths.Reset()
97     Если (Settings->bSpawnByAttribute)
99       Если (!PCGAttributeAccessorHelpers::ExtractAllValues(Data, Selector, ActorClassPaths, Context))
101         Переходит к следующей итерации — continue;
105       Перебор — for (const FSoftClassPath& ClassPath : ActorClassPaths)
107         Если (!ActorClassesMap.Contains(ClassPath))
109           Объявляет — TSubclassOf<AActor> LoadedActorClass = ClassPath.TryLoadClass<AActor>();
110           Вызывает ActorClassesMap.Add(ClassPath, LoadedActorClass)
112           Если (!LoadedActorClass && !Settings->bMuteOnEmptyClass)
114             Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("InvalidLoadedActorClass", "Invalid loaded actor class from path '{0}'."), FText::FromString(ClassPath.ToString())), Context)
121     Объявляет — TConstPCGValueRange<FTransform> PointTransforms = Data->GetConstTransformValueRange();
123     Цикл — for (int32 Index = 0; Index < PointTransforms.Num(); ++Index)
125       Объявляет — const FTransform& CurrentTransform = PointTransforms[Index];
126       Объявляет — TSubclassOf<AActor> CurrentActorClass = bUseActorClassesMap ? ActorClassesMap[ActorClassPaths[Index]] : ActorSubclass;
127       Если (CurrentActorClass)
129         Объявляет — FInstancedActorsInstanceHandle Handle = IASubsystem->InstanceActor(CurrentActorClass, CurrentTransform, SourceComponent->GetOwner()->GetLevel());
131         Если (Handle.IsValid())
133           Вызывает Handles.Add(Handle)
140   Если (!Handles.IsEmpty())
142     Объявляет — UPCGInstancedActorsManagedResource* ManagedInstances = FPCGContext::NewObject_AnyThread<UPCGInstancedActorsManagedResource>(Context, SourceComponent);
144     Записывает в ManagedInstances->Handles значение std::move(Handles)
145     Вызывает SourceComponent->AddToManagedResources(ManagedInstances)
147   Ветка препроцессора — #else
148     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InstancedActorsCannotSpawnInNonEditorBuilds", "Instanced actors cannot be spawned in non-editor builds."), Context)
150 Возвращает true
```

<a id="sym-302957"></a>

## UPCGInstancedActorsManagedResource::PostEditImport

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/PCGInstanceActorsResource.cpp, строка 12 · function

```
void UPCGInstancedActorsManagedResource::PostEditImport()
```

AST · строки 12–18

```
16 Вызывает Super::PostEditImport()
17 Вызывает Handles.Reset()
```

<a id="sym-302958"></a>

## UPCGInstancedActorsManagedResource::Release

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/PCGInstanceActorsResource.cpp, строка 20 · function

```
bool UPCGInstancedActorsManagedResource::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 20–46

```
22 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGInstancedActorsManagedResource::Release)
25 Ветка препроцессора — #if WITH_EDITOR
28   Если (PCGHelpers::IsRuntimeOrPIE())
30     Возвращает false
33   Перебор — for (const FInstancedActorsInstanceHandle& Handle : Handles)
35     Объявляет — UInstancedActorsSubsystem* IASubsystem = UInstancedActorsSubsystem::Get(Handle.GetManager());
36     Если (IASubsystem)
38       Вызывает IASubsystem->RemoveActorInstance(Handle, /*bDestroyManagerIfEmpty=*/true)
42   Вызывает Handles.Reset()
45 Возвращает true
```

<a id="sym-302959"></a>

## UPCGInstancedActorsManagedResource::ReleaseIfUnused

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/PCGInstanceActorsResource.cpp, строка 48 · function

```
bool UPCGInstancedActorsManagedResource::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 48–51

```
50 Возвращает Handles.IsEmpty() && Super::ReleaseIfUnused(OutActorsToDelete)
```

<a id="sym-302960"></a>

## UPCGInstancedActorsManagedResource::MoveResource

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/PCGInstanceActorsResource.cpp, строка 53 · function

```
bool UPCGInstancedActorsManagedResource::MoveResource(const FPCGMoveResourceParams & Params)
```

AST · строки 53–72

```
55 Вызывает Super::MoveResource(Params)
57 Перебор — for (FInstancedActorsInstanceHandle& Handle : Handles)
59   Если (AActor* Manager = Handle.GetManager())
61     Объявляет — AActor* TargetActor = Params.GetTarget<AActor>();
62     Если (!Manager->IsAttachedTo(TargetActor))
64       Вызывает Manager->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
65       Вызывает Manager->SetOwner(nullptr)
66       Вызывает Manager->AttachToActor(TargetActor, FAttachmentTransformRules::KeepWorldTransform)
71 Возвращает true
```

<a id="sym-302961"></a>

## UPCGInstancedActorsManagedResource::MarkAsUsed

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/PCGInstanceActorsResource.cpp, строка 74 · function

```
void UPCGInstancedActorsManagedResource::MarkAsUsed()
```

AST · строки 74–78

```
76 Вызывает Super::MarkAsUsed()
77 Вызывает ensure(0)
```

<a id="sym-302962"></a>

## UPCGInstancedActorsManagedResource::MarkTransientOnLoad

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/PCGInstanceActorsResource.cpp, строка 81 · function

```
void UPCGInstancedActorsManagedResource::MarkTransientOnLoad()
```

AST · строки 81–85

```
83 Вызывает UE_LOGF(LogPCGInstancedActorsInterop, Warning, "Instanced actors cannot currently be marked as transient on load.")
84 Вызывает Super::MarkTransientOnLoad()
```

<a id="sym-302963"></a>

## UPCGInstancedActorsManagedResource::ChangeTransientState

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/PCGInstanceActorsResource.cpp, строка 87 · function

```
void UPCGInstancedActorsManagedResource::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

AST · строки 87–97

```
89 Если (NewEditingMode != EPCGEditorDirtyMode::Normal)
91   Вызывает UE_LOGF(LogPCGInstancedActorsInterop, Warning, "Instanced actors cannot currently be marked as transient or load as preview. Will flush instances to prevent data corruption.")
92   Объявляет — TSet<TSoftObjectPtr<AActor>> Dummy;
93   Вызывает Release(/*bHardRelease=*/true, Dummy)
96 Вызывает Super::ChangeTransientState(NewEditingMode)
```

<a id="sym-302964"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/PCGInstancedActorsInteropModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FPCGInstancedActorsInteropModule,PCGInstancedActorsInterop)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-302965"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Private/PCGInstancedActorsInteropModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGInstancedActorsInterop)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-302966"></a>

## UPCGSpawnInstancedActorsSettings::GetDefaultNodeName

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 25 · function

```
FName UPCGSpawnInstancedActorsSettings::GetDefaultNodeName() const
```

AST · строки 25–25

```
25 Возвращает FName(TEXT("SpawnInstancedActors"))
```

<a id="sym-302967"></a>

## UPCGSpawnInstancedActorsSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 26 · function

```
FText UPCGSpawnInstancedActorsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSpawnInstancedActorsElement", "NodeTitle", "Spawn Instanced Actors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("PCGSpawnInstancedActorsElement", "NodeTitle", "Spawn Instanced Actors")
```

<a id="sym-302968"></a>

## UPCGSpawnInstancedActorsSettings::GetNodeTooltipText

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 27 · prototype

```
FText UPCGSpawnInstancedActorsSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302955)

<a id="sym-302969"></a>

## UPCGSpawnInstancedActorsSettings::GetType

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 28 · function

```
EPCGSettingsType UPCGSpawnInstancedActorsSettings::GetType() const
```

AST · строки 28–28

```
28 Возвращает EPCGSettingsType::Spawner
```

<a id="sym-302970"></a>

## UPCGSpawnInstancedActorsSettings::InputPinProperties

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 32 · function

```
TArray<FPCGPinProperties> UPCGSpawnInstancedActorsSettings::InputPinProperties() const
```

Возвращает результат DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает DefaultPointInputPinProperties()
```

<a id="sym-302971"></a>

## UPCGSpawnInstancedActorsSettings::OutputPinProperties

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGSpawnInstancedActorsSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302954)

<a id="sym-302972"></a>

## UPCGSpawnInstancedActorsSettings::CreateElement

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 34 · prototype

```
FPCGElementPtr UPCGSpawnInstancedActorsSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302953)

<a id="sym-302973"></a>

## FPCGSpawnInstancedActorsElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 58 · function

```
bool FPCGSpawnInstancedActorsElement::CanExecuteOnlyOnMainThread(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-302974"></a>

## FPCGSpawnInstancedActorsElement::IsCacheable

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 59 · function

```
bool FPCGSpawnInstancedActorsElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-302975"></a>

## FPCGSpawnInstancedActorsElement::SupportsBasePointDataInputs

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 62 · function

```
bool FPCGSpawnInstancedActorsElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-302976"></a>

## FPCGSpawnInstancedActorsElement::ExecuteInternal

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/Elements/PCGSpawnInstancedActors.h, строка 63 · prototype

```
bool FPCGSpawnInstancedActorsElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302956)

<a id="sym-302977"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsInteropModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGInstancedActorsInterop,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-302978"></a>

## FPCGInstancedActorsInteropModule::SupportsDynamicReloading

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsInteropModule.h, строка 14 · function

```
bool FPCGInstancedActorsInteropModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-302979"></a>

## UPCGInstancedActorsManagedResource::PostEditImport

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsResource.h, строка 20 · prototype

```
UE_API void UPCGInstancedActorsManagedResource::PostEditImport()
```

[Разбор связанной реализации](symbols-0303.md#sym-302957)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-302980"></a>

## UPCGInstancedActorsManagedResource::Release

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsResource.h, строка 24 · prototype

```
UE_API bool UPCGInstancedActorsManagedResource::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0303.md#sym-302958)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-302981"></a>

## UPCGInstancedActorsManagedResource::ReleaseIfUnused

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsResource.h, строка 25 · prototype

```
UE_API bool UPCGInstancedActorsManagedResource::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0303.md#sym-302959)

<a id="sym-302982"></a>

## UPCGInstancedActorsManagedResource::MoveResource

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsResource.h, строка 26 · prototype

```
UE_API bool UPCGInstancedActorsManagedResource::MoveResource(const FPCGMoveResourceParams & Params)
```

[Разбор связанной реализации](symbols-0303.md#sym-302960)

<a id="sym-302983"></a>

## UPCGInstancedActorsManagedResource::MarkAsUsed

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsResource.h, строка 27 · prototype

```
UE_API void UPCGInstancedActorsManagedResource::MarkAsUsed()
```

[Разбор связанной реализации](symbols-0303.md#sym-302961)

<a id="sym-302984"></a>

## UPCGInstancedActorsManagedResource::ChangeTransientState

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsResource.h, строка 30 · prototype

```
UE_API void UPCGInstancedActorsManagedResource::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

[Разбор связанной реализации](symbols-0303.md#sym-302963)

<a id="sym-302985"></a>

## UPCGInstancedActorsManagedResource::MarkTransientOnLoad

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsResource.h, строка 31 · prototype

```
UE_API void UPCGInstancedActorsManagedResource::MarkTransientOnLoad()
```

[Разбор связанной реализации](symbols-0303.md#sym-302962)

<a id="sym-302986"></a>

## UPCGInstancedActorsManagedResource::MoveResourceToNewActor

Plugins/Experimental/PCGInterops/PCGInstancedActorsInterop/Source/PCGInstancedActorsInterop/Public/PCGInstancedActorsResource.h, строка 35 · function

```
UE_API bool UPCGInstancedActorsManagedResource::MoveResourceToNewActor(AActor * NewActor)
```

AST · строки 35–35

```
35 Вызывает ensure(0)
35 Возвращает false
```

<a id="sym-302987"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::GetDefaultNodeName

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 19 · function

```
FName UPCGNaniteAssemblyStaticMeshBuilderSettings::GetDefaultNodeName() const
```

AST · строки 19–22

```
21 Возвращает FName(TEXT("NaniteAssemblyStaticMeshBuilder"))
```

<a id="sym-302988"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 24 · function

```
FText UPCGNaniteAssemblyStaticMeshBuilderSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Nanite Assembly Static Mesh Builder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("NodeTitle", "Nanite Assembly Static Mesh Builder")
```

<a id="sym-302989"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::GetNodeTooltipText

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 29 · function

```
FText UPCGNaniteAssemblyStaticMeshBuilderSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "[EXPERIMENTAL] Create a Static Mesh using Nanite assemblies from the input point data. Points are expected to be in local coordinates.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("NodeTooltip", "[EXPERIMENTAL] Create a Static Mesh using Nanite assemblies from the input point data. Points are expected to be in local coordinates.")
```

<a id="sym-302990"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::CreateElement

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 35 · function

```
FPCGElementPtr UPCGNaniteAssemblyStaticMeshBuilderSettings::CreateElement() const
```

AST · строки 35–38

```
37 Возвращает MakeShared<FPCGNaniteAssemblyStaticMeshBuilderElement>()
```

<a id="sym-302991"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::InputPinProperties

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 40 · function

```
TArray<FPCGPinProperties> UPCGNaniteAssemblyStaticMeshBuilderSettings::InputPinProperties() const
```

AST · строки 40–45

```
42 Объявляет — TArray<FPCGPinProperties> Properties;
43 Вызывает Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point, /*bInAllowMultipleConnections=*/false, /*bInAllowMultipleData=*/false).SetRequiredPin()
44 Возвращает Properties
```

<a id="sym-302992"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::OutputPinProperties

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 47 · function

```
TArray<FPCGPinProperties> UPCGNaniteAssemblyStaticMeshBuilderSettings::OutputPinProperties() const
```

AST · строки 47–52

```
49 Объявляет — TArray<FPCGPinProperties> Properties;
50 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Param)
51 Возвращает Properties
```

<a id="sym-302993"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::PrepareDataInternal

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 54 · function

```
bool FPCGNaniteAssemblyStaticMeshBuilderElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 54–197

```
56 Объявляет — FPCGNaniteAssemblyStaticMeshBuilderContext* Context = static_cast<FPCGNaniteAssemblyStaticMeshBuilderContext*>(InContext);
58 Вызывает check(Context)
59 Ветка препроцессора — #if WITH_EDITOR
60   Объявляет — const UPCGNaniteAssemblyStaticMeshBuilderSettings* Settings = InContext->GetInputSettings<UPCGNaniteAssemblyStaticMeshBuilderSettings>();
61   Вызывает check(Settings)
63   Объявляет — TArray<FSoftObjectPath> ObjectsToLoad;
65   Если (!Context->bPartitionDone)
67     Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
68     Если (Inputs.IsEmpty())
70       Возвращает true
73     Если (Inputs.Num() > 1)
75       Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGPinConstants::DefaultInputLabel, InContext)
78     Объявляет — const UPCGBasePointData* PointData = Cast<const UPCGBasePointData>(Inputs[0].Data);
79     Если (!PointData)
81       Вызывает PCGLog::InputOutput::LogTypedDataNotFoundWarning(EPCGDataType::Point, PCGPinConstants::DefaultInputLabel, InContext)
82       Возвращает true
85     Объявляет — const int32 NumPoints = PointData->GetNumPoints();
87     Если (NumPoints == 0)
90       Возвращает true
94     Объявляет — constexpr int32 MaxNumInstances = NANITE_HIERARCHY_MAX_ASSEMBLY_TRANSFORMS;
96     Если (NumPoints > MaxNumInstances)
98       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("TooManyTransforms", "Too many input points ({0}) ; Nanite assemblies have a limit of {1} instances. No assembly generated."), NumPoints, MaxNumInstances), InContext)
99       Возвращает true
102     Объявляет — TArray<const FPCGAttributePropertySelector> MeshAndMaterialOverrides;
103     Вызывает MeshAndMaterialOverrides.Reserve(Settings->MaterialOverrides.Num() + 1)
104     Вызывает MeshAndMaterialOverrides.Emplace(Settings->MeshAttribute.CopyAndFixLast(PointData))
106     Перебор — for (const FPCGAttributePropertyInputSelector& MaterialOverride : Settings->MaterialOverrides)
108       Вызывает MeshAndMaterialOverrides.Emplace(MaterialOverride.CopyAndFixLast(PointData))
111     Объявляет — TArray<TArray<int32>> Partitions = PCGMetadataPartitionCommon::AttributeGenericPartition(PointData, MeshAndMaterialOverrides, Context);
113     Если (Partitions.IsEmpty())
115       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("PartitionFailed", "When partitioning attributes for each mesh and material, it fails. Make sure the attributes exist and are of the right type."), InContext)
116       Возвращает true
119     Объявляет — TArray<const FPCGMetadataAttribute<FSoftObjectPath>*> Attributes;
120     Вызывает Attributes.Reserve(MeshAndMaterialOverrides.Num())
121     Перебор — for (const FPCGAttributePropertySelector& Selector : MeshAndMaterialOverrides)
123       Объявляет — const FPCGMetadataDomain* MetadataDomain = PointData->ConstMetadata()->GetConstMetadataDomainFromSelector(Selector);
124       Если (!MetadataDomain)
126         Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(Selector, InContext)
127         Возвращает true
130       Объявляет — const FPCGMetadataAttribute<FSoftObjectPath>* Attribute = MetadataDomain->GetConstTypedAttribute<FSoftObjectPath>(Selector.GetAttributeName());
131       Если (!Attribute)
133         Вызывает PCGLog::Metadata::LogFailToGetAttributeError(Selector, InContext)
134         Возвращает true
137       Вызывает Attributes.Emplace(Attribute)
140     Объявляет — TConstPCGValueRange<int64> MetadataEntries = PointData->GetConstMetadataEntryValueRange();
142     Перебор — for (TArray<int32>& Indices : Partitions)
144       Если (!ensure(!Indices.IsEmpty()))
146         Переходит к следующей итерации — continue;
149       Объявляет — const PCGMetadataEntryKey EntryKey = MetadataEntries[Indices[0]];
151       Объявляет — auto& NewEntry = Context->Mapping.Emplace_GetRef();
154       Объявляет — FSoftObjectPath Mesh = Attributes[0]->GetValueFromItemKey(EntryKey);
155       Если (!Mesh.IsNull())
157         Вызывает ObjectsToLoad.AddUnique(Mesh)
160       Записывает в NewEntry.Get<0>() значение MoveTemp(Mesh)
163       Вызывает NewEntry.Get<1>().Reserve(Attributes.Num() - 1)
164       Цикл — for (int32 i = 1; i < Attributes.Num(); ++i)
166         Объявляет — FSoftObjectPath Material = Attributes[i]->GetValueFromItemKey(EntryKey);
168         Если (!Material.IsNull())
170           Вызывает ObjectsToLoad.AddUnique(Material)
173         Вызывает NewEntry.Get<1>().Emplace(MoveTemp(Material))
177       Записывает в NewEntry.Get<2>() значение MoveTemp(Indices)
180     Записывает в Context->bPartitionDone значение true
183   Если (!Context->WasLoadRequested() && !ObjectsToLoad.IsEmpty())
185     Если (!Context->RequestResourceLoad(Context, MoveTemp(ObjectsToLoad), /*bAsynchronous=*/!Settings->bSynchronousLoad))
187       Возвращает false
191   Записывает в Context->bPrepareValid значение true
192   Ветка препроцессора — #else
193     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("CannotExportInNonEditor", "Can't export an asset in non editor build."), InContext)
196 Возвращает true
```

<a id="sym-302994"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 199 · function

```
bool FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 199–286

```
201 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGNaniteAssemblyStaticMeshBuilderElement::Execute)
203 Объявляет — FPCGNaniteAssemblyStaticMeshBuilderContext* Context = static_cast<FPCGNaniteAssemblyStaticMeshBuilderContext*>(InContext);
205 Вызывает check(Context)
207 Если (!Context->bPrepareValid)
209   Возвращает true
213 Ветка препроцессора — #if WITH_EDITOR
214   Объявляет — const UPCGNaniteAssemblyStaticMeshBuilderSettings* Settings = InContext->GetInputSettings<UPCGNaniteAssemblyStaticMeshBuilderSettings>();
215   Вызывает check(Settings)
217   Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
218   Объявляет — const UPCGBasePointData* PointData = CastChecked<const UPCGBasePointData>(Inputs[0].Data);
219   Объявляет — TConstPCGValueRange<FTransform> PointTransformRange = PointData->GetConstTransformValueRange();
221   Объявляет — UObject* OutObject = nullptr;
223   Объявляет — UPackage* OutPackage = UPCGAssetExporterUtils::CreateAsset<UStaticMesh>(Settings->ExportParams, [&PointTransformRange, Context, &OutObject, Settings](const FString&, UObject* Asset) { // Export options, make sure we don't emit a transaction. bool bSuccess = false; UNaniteAssemblyStaticMeshBuilder* Builder = FPCGContext::NewObject_AnyThread<UNaniteAssemblyStaticMeshBuilder>(Context); UStaticMesh* OutMesh = CastChecked<UStaticMesh>(Asset); if (!Builder->BeginAssemblyBuild(OutMesh)) { PCGLog::LogErrorOnGraph(LOCTEXT("BeginAssemblyFailed", "Failed to initialize the assembly builder.")); return false; } for (const auto& [Mesh, Materials, Indices] : Context->Mapping) { const UStaticMesh* InMesh = Mesh.Get(); if (!InMesh) { PCGLog::LogWarningOnGraph(LOCTEXT("InvalidMesh", "Mesh asset was null or not a static mesh. Skipped.")); continue; } TArray<UMaterialInterface*> MaterialOverrides; MaterialOverrides.Reserve(Materials.Num()); Algo::Transform(Materials, MaterialOverrides, [&PointTransformRange](const TSoftObjectPtr<UMaterialInterface>& Material) { return Material.Get(); }); TArray<FTransform, TInlineAllocator<128>> Transforms; Transforms.Reserve(Indices.Num()); Algo::Transform(Indices, Transforms, [&PointTransformRange](const int32 Index) { return PointTransformRange[Index]; }); FNaniteAssemblyMaterialMergeOptions Options{}; Options.MaterialOverrides = MoveTemp(MaterialOverrides); if (!Builder->AddAssemblyParts(InMesh, Transforms, Options)) { PCGLog::LogWarningOnGraph(LOCTEXT("AddAssemblyFailed", "Failed to add the parts for the assembly builder. Skipped.")); } } if (!Builder->FinishAssemblyBuild(OutMesh)) { PCGLog::LogErrorOnGraph(LOCTEXT("EndAssemblyFailed", "Failed to finalize the assembly builder.")); return false; } OutObject = Asset; return true; }, InContext);
273   Если (!OutPackage || !OutObject)
275     Возвращает true
278   Объявляет — UPCGParamData* OutParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(Context);
279   Вызывает OutParamData->Metadata->CreateAttribute<FSoftObjectPath>(TEXT("AssetPath"), FSoftObjectPath(OutObject), false, false)
280   Вызывает OutParamData->Metadata->AddEntry()
282   Записывает в InContext->OutputData.TaggedData.Emplace_GetRef(Inputs[0]).Data значение OutParamData
285 Возвращает true
```

<a id="sym-302995"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal::__anon844394ee0102

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 224 · function

```
FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal::__anon844394ee0102(const FString&, UObject* Asset)
```

Лямбда AST · строки 224–271

```
223 Захват лямбды — [&PointTransformRange, Context, &OutObject, Settings]
227 Объявляет — bool bSuccess = false;
228 Объявляет — UNaniteAssemblyStaticMeshBuilder* Builder = FPCGContext::NewObject_AnyThread<UNaniteAssemblyStaticMeshBuilder>(Context);
229 Объявляет — UStaticMesh* OutMesh = CastChecked<UStaticMesh>(Asset);
231 Если (!Builder->BeginAssemblyBuild(OutMesh))
233   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("BeginAssemblyFailed", "Failed to initialize the assembly builder."))
234   Возвращает false
237 Перебор — for (const auto& [Mesh, Materials, Indices] : Context->Mapping)
239   Объявляет — const UStaticMesh* InMesh = Mesh.Get();
240   Если (!InMesh)
242     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("InvalidMesh", "Mesh asset was null or not a static mesh. Skipped."))
243     Переходит к следующей итерации — continue;
246   Объявляет — TArray<UMaterialInterface*> MaterialOverrides;
247   Вызывает MaterialOverrides.Reserve(Materials.Num())
248   Вызывает Algo::Transform(Materials, MaterialOverrides, [&PointTransformRange](const TSoftObjectPtr<UMaterialInterface>& Material) { return Material.Get(); })
250   Объявляет — TArray<FTransform, TInlineAllocator<128>> Transforms;
251   Вызывает Transforms.Reserve(Indices.Num())
252   Вызывает Algo::Transform(Indices, Transforms, [&PointTransformRange](const int32 Index) { return PointTransformRange[Index]; })
254   Объявляет — FNaniteAssemblyMaterialMergeOptions Options{};
255   Записывает в Options.MaterialOverrides значение MoveTemp(MaterialOverrides)
257   Если (!Builder->AddAssemblyParts(InMesh, Transforms, Options))
259     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("AddAssemblyFailed", "Failed to add the parts for the assembly builder. Skipped."))
263 Если (!Builder->FinishAssemblyBuild(OutMesh))
265   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("EndAssemblyFailed", "Failed to finalize the assembly builder."))
266   Возвращает false
269 Записывает в OutObject значение Asset
270 Возвращает true
```

<a id="sym-302996"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal::__anon844394ee0102::__anon844394ee0202

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 248 · function

```
FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal::__anon844394ee0102::__anon844394ee0202(const TSoftObjectPtr<UMaterialInterface>& Material)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [&PointTransformRange]
248 Возвращает Material.Get()
```

<a id="sym-302997"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal::__anon844394ee0102::__anon844394ee0302

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.cpp, строка 252 · function

```
FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal::__anon844394ee0102::__anon844394ee0302(const int32 Index)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [&PointTransformRange]
252 Возвращает PointTransformRange[Index]
```

<a id="sym-302998"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::GetDefaultNodeName

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 24 · prototype

```
FName UPCGNaniteAssemblyStaticMeshBuilderSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302987)

<a id="sym-302999"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 25 · prototype

```
FText UPCGNaniteAssemblyStaticMeshBuilderSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302988)

<a id="sym-303000"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::GetNodeTooltipText

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 26 · prototype

```
FText UPCGNaniteAssemblyStaticMeshBuilderSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302989)

